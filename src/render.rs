//! Stateless human presentation, separate from collectors and JSON.
use crate::{Section, Snapshot};
use bd_theme::{Role, Theme};
mod layout;

fn value(v: Option<&str>) -> &str {
    v.unwrap_or("Unavailable")
}
fn bytes(v: Option<u64>) -> String {
    let Some(v) = v else {
        return "Unavailable".into();
    };
    for (unit, scale) in [
        ("TiB", 1u64 << 40),
        ("GiB", 1 << 30),
        ("MiB", 1 << 20),
        ("KiB", 1 << 10),
    ] {
        if v >= scale {
            return format!("{:.1} {unit}", v as f64 / scale as f64);
        }
    }
    format!("{v} B")
}
fn count(v: Option<usize>) -> String {
    v.map_or("?".into(), |v| v.to_string())
}
fn usage(used: Option<u64>, total: Option<u64>) -> String {
    let percentage = used
        .zip(total)
        .filter(|&(_, total)| total != 0)
        .map_or(String::new(), |(u, t)| {
            format!(" ({:.0}%)", u as f64 / t as f64 * 100.0)
        });
    format!("{} / {}{percentage}", bytes(used), bytes(total))
}
fn uptime(sec: Option<u64>) -> String {
    sec.map_or("Unavailable".into(), |s| {
        format!(
            "{}d {:02}h {:02}m",
            s / 86400,
            s % 86400 / 3600,
            s % 3600 / 60
        )
    })
}
fn accent(s: &str, theme: Theme, color: bool) -> String {
    match theme.ansi_fg(Role::Accent) {
        cue if color && !cue.is_empty() => format!("{cue}{s}\x1b[0m"),
        _ => s.into(),
    }
}

/// Format a compact or detailed snapshot. No color unless explicitly enabled.
pub fn text(report: &Snapshot, detail: bool, theme: Theme, color: bool, logo: bool) -> String {
    text_for_width(report, detail, theme, color, logo, None, false)
}

/// Render the full or compact distro logo at the available terminal width.
pub fn text_for_width(
    report: &Snapshot,
    detail: bool,
    theme: Theme,
    color: bool,
    logo: bool,
    columns: Option<usize>,
    dragon: bool,
) -> String {
    let mut rows: Vec<(&str, String)> = vec![];
    let requested = |section| report.collected.contains(&section);
    if let Some(s) = &report.system {
        rows.push((
            "OS",
            format!("{} {}", value(s.distribution.as_deref()), s.architecture),
        ));
        if let Some(board) = s.board_model.as_deref() {
            rows.push(("Host", board.into()));
        }
        rows.push(("Kernel", format!("Linux {}", value(s.kernel.as_deref()))));
        if let Some(desktop) = s.desktop.as_deref().or(s.session_type.as_deref()) {
            rows.push((
                "DE",
                format!(
                    "{}{}",
                    desktop,
                    s.session_type
                        .as_deref()
                        .filter(|t| *t != desktop)
                        .map_or(String::new(), |t| format!(" ({t})"))
                ),
            ));
        }
        rows.push(("Uptime", uptime(s.uptime_seconds)));
        if detail {
            if let Some(load) = s.load {
                rows.push((
                    "Load",
                    format!("{:.2} / {:.2} / {:.2}", load[0], load[1], load[2]),
                ));
            }
            if let Some(board) = s.board_model.as_deref() {
                rows.push((
                    "Board",
                    format!("{} {}", s.board_vendor.as_deref().unwrap_or(""), board)
                        .trim()
                        .into(),
                ));
            }
            if let Some(bios) = &s.bios_version {
                rows.push(("Firmware", bios.clone()));
            }
            if let Some(true) = s.uefi_visible {
                rows.push(("Boot", "UEFI visible".into()));
            }
        }
    } else if requested(Section::System) {
        rows.push(("System", "Unavailable".into()));
    }
    if let Some(c) = &report.cpu {
        rows.push((
            "CPU",
            if c.models.is_empty() {
                "Unknown model".into()
            } else {
                c.models.join(" / ")
            },
        ));
        rows.push((
            "Topology",
            format!(
                "{} cores / {} logical",
                count(c.physical_cores),
                count(c.logical_cpus)
            ),
        ));
        if detail {
            if let Some(s) = c.sockets {
                rows.push(("Sockets", s.to_string()));
            }
            if let Some(khz) = c.max_frequency_khz {
                rows.push(("CPU max", format!("{:.2} GHz (reported)", khz as f64 / 1e6)));
            }
        }
    } else if requested(Section::Cpu) {
        rows.push(("CPU", "Unavailable".into()));
    }
    if let Some(m) = &report.memory {
        rows.push(("Memory", usage(m.used_estimate_bytes, m.total_bytes)));
        if detail {
            rows.push(("Available", bytes(m.available_bytes)));
            if m.swap_total_bytes.is_some() {
                rows.push((
                    "Swap",
                    usage(
                        m.swap_total_bytes
                            .zip(m.swap_free_bytes)
                            .and_then(|(t, f)| t.checked_sub(f)),
                        m.swap_total_bytes,
                    ),
                ));
            }
        }
    } else if requested(Section::Memory) {
        rows.push(("Memory", "Unavailable".into()));
    }
    if let Some(gpus) = &report.gpu {
        if gpus.is_empty() {
            rows.push(("GPU", "No DRM cards observed".into()));
        }
        for gpu in gpus {
            let name = gpu
                .model
                .clone()
                .or_else(|| {
                    gpu.vendor_id
                        .as_ref()
                        .zip(gpu.device_id.as_ref())
                        .map(|(v, d)| format!("PCI {v}:{d}"))
                })
                .unwrap_or_else(|| gpu.card.clone());
            rows.push((
                "GPU",
                format!("{} · {}", name, value(gpu.driver.as_deref())),
            ));
            if gpu.vram_total_bytes.is_some() {
                rows.push(("VRAM", usage(gpu.vram_used_bytes, gpu.vram_total_bytes)));
            }
            if detail {
                if let Some(busy) = gpu.busy_percent {
                    rows.push(("GPU busy", format!("{busy}% (driver snapshot)")));
                }
                for t in &gpu.temperatures {
                    rows.push((
                        "GPU temp",
                        format!(
                            "{} {:.1} °C",
                            t.label.as_deref().unwrap_or("Sensor"),
                            t.milli_celsius as f64 / 1000.0
                        ),
                    ));
                }
            }
        }
    } else if requested(Section::Gpu) {
        rows.push(("GPU", "Unavailable".into()));
    }
    if let Some(displays) = &report.display {
        if displays.is_empty() {
            rows.push(("Display", "No connected DRM outputs observed".into()));
        }
        for display in displays {
            let mode = display
                .advertised_modes
                .first()
                .map_or("mode unavailable", String::as_str);
            rows.push((
                "Display",
                format!("{} · {} (advertised)", display.connector, mode),
            ));
            if detail && display.advertised_modes.len() > 1 {
                rows.push((
                    "Modes",
                    display
                        .advertised_modes
                        .iter()
                        .take(8)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", "),
                ));
            }
        }
    } else if requested(Section::Display) {
        rows.push(("Display", "Unavailable".into()));
    }
    if let Some(s) = &report.storage {
        rows.push((
            "Disk (/)",
            format!(
                "{} · {}",
                value(s.filesystem.as_deref()),
                usage(s.used_bytes, s.total_bytes)
            ),
        ));
        if detail {
            rows.push(("Available (/)", bytes(s.available_bytes)));
        }
    } else if requested(Section::Storage) {
        rows.push(("Disk (/)", "Unavailable".into()));
    }
    let title = report
        .system
        .as_ref()
        .and_then(|s| s.distribution.as_deref())
        .unwrap_or("bdfetch");
    let id = report
        .system
        .as_ref()
        .and_then(|s| s.distribution_id.as_deref())
        .unwrap_or("");
    // Stable groups follow the familiar fetch sequence, preserving individual GPU rows.
    rows.sort_by_key(|(key, _)| match *key {
        "OS" => 0,
        "Host" | "Board" | "Firmware" | "Boot" => 1,
        "Kernel" => 2,
        "Uptime" | "Load" => 3,
        "DE" => 4,
        "Display" | "Modes" => 5,
        "CPU" | "Topology" | "Sockets" | "CPU max" => 6,
        "GPU" | "VRAM" | "GPU busy" | "GPU temp" => 7,
        "Memory" | "Available" | "Swap" => 8,
        _ => 9,
    });
    layout::compose(
        &rows,
        title,
        id,
        layout::Appearance {
            theme,
            color,
            logo,
            columns,
            dragon,
        },
    )
}
