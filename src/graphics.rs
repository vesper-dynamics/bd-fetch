//! DRM card and connector observations. No devices are opened and no X11,
//! Wayland or GPU driver requests are issued.
use crate::read::{BULK, SMALL, Source, clean, numbered};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Temperature {
    pub label: Option<String>,
    pub milli_celsius: i64,
}
#[derive(Debug, Serialize)]
pub struct Gpu {
    pub card: String,
    pub vendor_id: Option<String>,
    pub device_id: Option<String>,
    pub vendor: Option<String>,
    pub model: Option<String>,
    pub driver: Option<String>,
    pub vram_total_bytes: Option<u64>,
    pub vram_used_bytes: Option<u64>,
    pub busy_percent: Option<u64>,
    pub temperatures: Vec<Temperature>,
}
#[derive(Debug, Serialize)]
pub struct Display {
    pub connector: String,
    /// Modes advertised by DRM, not the active resolution or refresh rate.
    pub advertised_modes: Vec<String>,
}

fn id(value: &str) -> Option<String> {
    let value = value.strip_prefix("0x").unwrap_or(value);
    (value.len() == 4 && value.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| value.to_ascii_lowercase())
}
fn pci_name(text: &str, vendor: &str, device: &str) -> (Option<String>, Option<String>) {
    let mut current = false;
    let mut name = None;
    let mut model = None;
    for line in text.lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if line.starts_with("\t\t") {
            continue;
        }
        if let Some(line) = line.strip_prefix('\t') {
            if current
                && let Some((key, value)) = line.split_once(char::is_whitespace)
                && key.eq_ignore_ascii_case(device)
            {
                model = clean(value);
                break;
            }
        } else {
            current = false;
            if let Some((key, value)) = line.split_once(char::is_whitespace)
                && key.eq_ignore_ascii_case(vendor)
            {
                name = clean(value);
                current = true;
            }
        }
    }
    (name, model)
}
fn temperatures(source: &Source, base: &str) -> Vec<Temperature> {
    let hwmon = format!("{base}/hwmon");
    let mut readings = Vec::new();
    for chip in source
        .names(&hwmon)
        .unwrap_or_default()
        .into_iter()
        .filter(|name| numbered(name, "hwmon"))
        .take(8)
    {
        let path = format!("{hwmon}/{chip}");
        for name in source.names(&path).unwrap_or_default() {
            let Some(sensor) = name.strip_suffix("_input") else {
                continue;
            };
            if !numbered(sensor, "temp") {
                continue;
            }
            let Some(value) = source
                .text(&format!("{path}/{name}"))
                .and_then(|v| v.parse::<i64>().ok())
                .filter(|v| (-40_000..=200_000).contains(v))
            else {
                continue;
            };
            readings.push(Temperature {
                label: source.text(&format!("{path}/{sensor}_label")),
                milli_celsius: value,
            });
        }
    }
    readings
}
pub(crate) fn gpus(source: &Source) -> Option<Vec<Gpu>> {
    let names = source.names("sys/class/drm")?;
    let pci = source
        .read("usr/share/hwdata/pci.ids", BULK)
        .or_else(|| source.read("usr/share/misc/pci.ids", BULK));
    Some(
        names
            .into_iter()
            .filter(|name| numbered(name, "card"))
            .map(|card| {
                let base = format!("sys/class/drm/{card}/device");
                let vendor_id = source
                    .text(&format!("{base}/vendor"))
                    .as_deref()
                    .and_then(id);
                let device_id = source
                    .text(&format!("{base}/device"))
                    .as_deref()
                    .and_then(id);
                let (vendor, model) = vendor_id
                    .as_deref()
                    .zip(device_id.as_deref())
                    .zip(pci.as_deref())
                    .map_or((None, None), |((v, d), p)| pci_name(p, v, d));
                Gpu {
                    card,
                    vendor_id,
                    device_id,
                    vendor,
                    model,
                    driver: source.link_name(&format!("{base}/driver")),
                    vram_total_bytes: source.number(&format!("{base}/mem_info_vram_total")),
                    vram_used_bytes: source.number(&format!("{base}/mem_info_vram_used")),
                    busy_percent: source
                        .number(&format!("{base}/gpu_busy_percent"))
                        .filter(|n| *n <= 100),
                    temperatures: temperatures(source, &base),
                }
            })
            .collect(),
    )
}
pub(crate) fn displays(source: &Source) -> Option<Vec<Display>> {
    let names = source.names("sys/class/drm")?;
    Some(
        names
            .into_iter()
            .filter(|name| {
                name.split_once('-').is_some_and(|(card, connector)| {
                    numbered(card, "card") && !connector.is_empty()
                })
            })
            .filter_map(|connector| {
                let base = format!("sys/class/drm/{connector}");
                (source.text(&format!("{base}/status"))?.as_str() == "connected").then(|| {
                    let modes = source
                        .read(&format!("{base}/modes"), SMALL)
                        .unwrap_or_default();
                    let mut advertised_modes = Vec::new();
                    for mode in modes.lines().filter_map(clean) {
                        if !advertised_modes.contains(&mode) {
                            advertised_modes.push(mode);
                        }
                    }
                    Display {
                        connector,
                        advertised_modes,
                    }
                })
            })
            .collect(),
    )
}
#[test]
fn pci_lookup_ignores_subsystem_rows_and_other_vendors() {
    let data =
        "1002  AMD\n\t744c  Navi 31\n\t\t1234 744c  Subsystem\n8086  Intel\n\t1234  Intel GPU\n";
    assert_eq!(
        pci_name(data, "1002", "744c"),
        (Some("AMD".into()), Some("Navi 31".into()))
    );
    assert_eq!(pci_name(data, "1002", "1234"), (Some("AMD".into()), None));
}
