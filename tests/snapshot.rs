//! Synthetic procfs, sysfs and PCI fixture; no device or private data needed.
use bd_fetch::{Section, from_root, render};
use bd_theme::Theme;
use std::{fs, path::Path};

fn write(root: &Path, name: &str, value: &str) -> std::io::Result<()> {
    let path = root.join(name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, value)
}
#[test]
fn report_observes_driver_fields_and_excludes_identifiers() -> Result<(), Box<dyn std::error::Error>>
{
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    for (name, value) in [
        ("etc/os-release", "PRETTY_NAME=\"Fixture Linux\""),
        ("proc/sys/kernel/osrelease", "6.0-test"),
        ("proc/uptime", "90061.19 0"),
        ("proc/loadavg", "0.25 0.50 0.99 1/2 123"),
        (
            "proc/cpuinfo",
            "processor: 0\nmodel name: Fixture CPU\nphysical id: 0\ncore id: 0\n\nprocessor: 1\nmodel name: Fixture CPU\nphysical id: 0\ncore id: 0",
        ),
        (
            "proc/meminfo",
            "MemTotal: 1048576 kB\nMemAvailable: 524288 kB\nSwapTotal: 0 kB\nSwapFree: 0 kB",
        ),
        ("sys/class/dmi/id/board_name", "Fixture\x1b[31m Board"),
        ("sys/class/dmi/id/board_serial", "DO NOT COLLECT"),
        ("etc/machine-id", "DO NOT COLLECT"),
        ("sys/class/drm/card0/device/vendor", "0x1002"),
        ("sys/class/drm/card0/device/device", "0x744c"),
        (
            "sys/class/drm/card0/device/mem_info_vram_total",
            "25769803776",
        ),
        (
            "sys/class/drm/card0/device/mem_info_vram_used",
            "1073741824",
        ),
        ("sys/class/drm/card0/device/gpu_busy_percent", "42"),
        (
            "sys/class/drm/card0/device/hwmon/hwmon0/temp1_input",
            "53000",
        ),
        (
            "sys/class/drm/card0/device/hwmon/hwmon0/temp1_label",
            "edge",
        ),
        ("usr/share/hwdata/pci.ids", "1002  AMD\n\t744c  Navi 31"),
        ("sys/class/drm/card0-DP-1/status", "connected"),
        (
            "sys/class/drm/card0-DP-1/modes",
            "3440x1440\n1920x1080\n3440x1440",
        ),
        ("sys/class/drm/card0-HDMI-A-1/status", "disconnected"),
        (
            "proc/self/mountinfo",
            "42 0 8:1 / / rw - btrfs /dev/private rw",
        ),
    ] {
        write(root, name, value)?;
    }
    std::os::unix::fs::symlink(
        "../../drivers/amdgpu",
        root.join("sys/class/drm/card0/device/driver"),
    )?;
    let report = from_root(root, &Section::ALL, Some("BabyDragon"), Some("wayland"));
    let json = serde_json::to_value(&report)?;
    assert_eq!(json["schema"], "bd.fetch.v1");
    assert_eq!(json["cpu"]["logical_cpus"], 2);
    assert_eq!(json["cpu"]["physical_cores"], 1);
    assert_eq!(json["memory"]["used_estimate_bytes"], 536870912);
    assert_eq!(json["gpu"][0]["model"], "Navi 31");
    assert_eq!(json["gpu"][0]["driver"], "amdgpu");
    assert_eq!(json["gpu"][0]["vram_total_bytes"], 25769803776u64);
    assert_eq!(json["gpu"][0]["busy_percent"], 42);
    assert_eq!(json["gpu"][0]["temperatures"][0]["milli_celsius"], 53000);
    assert_eq!(json["display"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        json["display"][0]["advertised_modes"]
            .as_array()
            .map(Vec::len),
        Some(2)
    );
    assert_eq!(json["storage"]["filesystem"], "btrfs");
    assert!(!json.to_string().contains("DO NOT COLLECT"));
    assert!(!json.to_string().contains("/dev/private"));
    let text = render::text(&report, true, Theme::Vesper, false, false);
    assert!(text.contains("53.0 °C"));
    assert!(text.contains("3440x1440 (advertised)"));
    assert!(!text.contains('\x1b'));
    assert!(render::text(&report, false, Theme::Vesper, true, true).contains("\x1b["));
    Ok(())
}

#[test]
fn selective_sections_do_not_sample_unselected_sources() -> Result<(), Box<dyn std::error::Error>> {
    let temp = tempfile::tempdir()?;
    write(temp.path(), "etc/os-release", "NAME=SECRET")?;
    let report = from_root(temp.path(), &[Section::Gpu, Section::Memory], None, None);
    let json = serde_json::to_value(report)?;
    assert_eq!(json["collected"], serde_json::json!(["memory", "gpu"]));
    assert!(json["system"].is_null());
    assert!(json["memory"].is_null());
    assert!(json["gpu"].is_null());
    assert!(!json.to_string().contains("SECRET"));
    Ok(())
}
