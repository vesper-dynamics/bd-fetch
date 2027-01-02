//! Render the real terminal presentation from synthetic hardware observations.
//! This development example does not call the live system collectors.
use bd_fetch::{
    Section, Snapshot,
    cpu::Cpu,
    graphics::{Display, Gpu, Temperature},
    memory::Memory,
    render,
    storage::Storage,
    system::System,
};
use bd_theme::Theme;

fn main() {
    let gib = 1u64 << 30;
    let report = Snapshot {
        schema: "bd.fetch.v1",
        collected: Section::ALL.to_vec(),
        system: Some(System {
            distribution: Some("Arch Linux (fixture)".into()),
            distribution_id: Some("arch".into()),
            kernel: Some("6.12.0-demo".into()),
            architecture: "x86_64",
            uptime_seconds: Some(90_061),
            load: Some([0.25, 0.5, 0.75]),
            desktop: Some("Baby Dragon".into()),
            session_type: Some("wayland".into()),
            board_vendor: Some("Demo".into()),
            board_model: Some("Example workstation".into()),
            bios_version: None,
            uefi_visible: Some(true),
        }),
        cpu: Some(Cpu {
            models: vec!["Example 8-core processor".into()],
            logical_cpus: Some(16),
            physical_cores: Some(8),
            sockets: Some(1),
            max_frequency_khz: Some(5_000_000),
        }),
        memory: Some(Memory {
            total_bytes: Some(32 * gib),
            available_bytes: Some(23 * gib),
            used_estimate_bytes: Some(9 * gib),
            swap_total_bytes: Some(8 * gib),
            swap_free_bytes: Some(8 * gib),
        }),
        gpu: Some(vec![Gpu {
            card: "card0".into(),
            vendor_id: Some("0x1002".into()),
            device_id: Some("0x744c".into()),
            vendor: Some("AMD".into()),
            model: Some("Example GPU".into()),
            driver: Some("amdgpu".into()),
            vram_total_bytes: Some(24 * gib),
            vram_used_bytes: Some(gib),
            busy_percent: Some(42),
            temperatures: vec![Temperature {
                label: Some("edge".into()),
                milli_celsius: 53_000,
            }],
        }]),
        display: Some(vec![Display {
            connector: "card0-DP-1".into(),
            advertised_modes: vec!["3440x1440".into(), "1920x1080".into()],
        }]),
        storage: Some(Storage {
            filesystem: Some("btrfs".into()),
            total_bytes: Some(256 * gib),
            available_bytes: Some(176 * gib),
            used_bytes: Some(80 * gib),
        }),
    };
    print!(
        "{}",
        render::text_for_width(
            &report,
            true,
            Theme::PRODUCT_DEFAULT,
            true,
            true,
            Some(110),
            false
        )
    );
}
