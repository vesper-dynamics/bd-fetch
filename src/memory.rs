//! Linux memory capacity and pressure; available is not the same as free.
use crate::read::{SMALL, Source};
use serde::Serialize;
#[derive(Debug, Serialize)]
pub struct Memory {
    pub total_bytes: Option<u64>,
    pub available_bytes: Option<u64>,
    pub used_estimate_bytes: Option<u64>,
    pub swap_total_bytes: Option<u64>,
    pub swap_free_bytes: Option<u64>,
}
fn parse(text: &str) -> Memory {
    let bytes = |key: &str| {
        let line = text.lines().find_map(|line| line.strip_prefix(key))?;
        let mut values = line.split_whitespace();
        let kib = values.next()?.parse::<u64>().ok()?;
        (values.next()? == "kB").then_some(kib)?.checked_mul(1024)
    };
    let total_bytes = bytes("MemTotal:");
    let available_bytes = bytes("MemAvailable:");
    let used_estimate_bytes = total_bytes
        .zip(available_bytes)
        .and_then(|(total, available)| total.checked_sub(available));
    Memory {
        total_bytes,
        available_bytes,
        used_estimate_bytes,
        swap_total_bytes: bytes("SwapTotal:"),
        swap_free_bytes: bytes("SwapFree:"),
    }
}
pub(crate) fn collect(source: &Source) -> Option<Memory> {
    Some(parse(&source.read("proc/meminfo", SMALL)?))
}
#[test]
fn missing_capacity_is_not_zero() {
    let memory = parse("MemTotal: 64 kB\nMemAvailable: 24 kB\nSwapTotal: 0 kB");
    assert_eq!(memory.used_estimate_bytes, Some(40 * 1024));
    assert_eq!(memory.swap_total_bytes, Some(0));
    assert_eq!(parse("MemFree: 2 kB").available_bytes, None);
    assert_eq!(
        parse("MemTotal: 1 kB\nMemAvailable: 2 kB").used_estimate_bytes,
        None
    );
}
