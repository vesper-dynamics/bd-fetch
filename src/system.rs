//! Distribution, kernel, session and non-unique platform observations.
use crate::read::{SMALL, Source, clean};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct System {
    pub distribution: Option<String>,
    pub distribution_id: Option<String>,
    pub kernel: Option<String>,
    pub architecture: &'static str,
    pub uptime_seconds: Option<u64>,
    pub load: Option<[f64; 3]>,
    pub desktop: Option<String>,
    pub session_type: Option<String>,
    pub board_vendor: Option<String>,
    pub board_model: Option<String>,
    pub bios_version: Option<String>,
    pub uefi_visible: Option<bool>,
}

fn os_value(text: &str, key: &str) -> Option<String> {
    let value = text.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name == key).then_some(value.trim())
    })?;
    // os-release is data, never shell input. Decode only documented escapes.
    let value = value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
        .unwrap_or(value);
    let mut result = String::new();
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\'
            && chars
                .peek()
                .is_some_and(|c| matches!(*c, '\\' | '"' | '\'' | '$' | '`'))
        {
            if let Some(c) = chars.next() {
                result.push(c);
            }
        } else {
            result.push(c);
        }
    }
    clean(&result)
}
fn os_name(text: &str) -> Option<String> {
    ["PRETTY_NAME", "NAME", "ID"]
        .iter()
        .find_map(|key| os_value(text, key))
}

pub(crate) fn collect(source: &Source, desktop: Option<&str>, session: Option<&str>) -> System {
    let release = source
        .read("etc/os-release", SMALL)
        .or_else(|| source.read("usr/lib/os-release", SMALL));
    let uptime_seconds = source
        .text("proc/uptime")
        .and_then(|s| s.split_whitespace().next()?.split('.').next()?.parse().ok());
    let load = source.text("proc/loadavg").and_then(|s| {
        let mut parts = s.split_whitespace();
        let values = [
            parts.next()?.parse::<f64>().ok()?,
            parts.next()?.parse().ok()?,
            parts.next()?.parse().ok()?,
        ];
        values
            .iter()
            .all(|n| n.is_finite() && *n >= 0.0)
            .then_some(values)
    });
    System {
        distribution: release.as_deref().and_then(os_name),
        distribution_id: release.as_deref().and_then(|text| os_value(text, "ID")),
        kernel: source.text("proc/sys/kernel/osrelease"),
        architecture: std::env::consts::ARCH,
        uptime_seconds,
        load,
        desktop: desktop.and_then(clean),
        session_type: session.and_then(clean),
        board_vendor: source.text("sys/class/dmi/id/board_vendor"),
        board_model: source.text("sys/class/dmi/id/board_name"),
        bios_version: source.text("sys/class/dmi/id/bios_version"),
        uefi_visible: source
            .path("sys/firmware")
            .is_dir()
            .then(|| source.path("sys/firmware/efi").is_dir()),
    }
}

#[test]
fn never_interprets_release_as_shell() {
    assert_eq!(
        os_name(
            r#"NAME=Other
PRETTY_NAME="Arch \"Linux\""
"#
        ),
        Some("Arch \"Linux\"".into())
    );
    assert_eq!(
        os_name("PRETTY_NAME='$(not a command)'"),
        Some("$(not a command)".into())
    );
}
