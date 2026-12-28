//! Root filesystem capacity, no mount source paths or volume identifiers.
use crate::read::{BULK, Source, clean};
use serde::Serialize;
#[derive(Debug, Serialize)]
pub struct Storage {
    pub filesystem: Option<String>,
    pub total_bytes: Option<u64>,
    pub available_bytes: Option<u64>,
    pub used_bytes: Option<u64>,
}
fn filesystem(text: &str) -> Option<String> {
    // mountinfo field 5 is mountpoint, separator marks filesystem type.
    text.lines().rev().find_map(|line| {
        let (fields, after) = line.split_once(" - ")?;
        (fields.split_whitespace().nth(4)? == "/")
            .then(|| after.split_whitespace().next().and_then(clean))
            .flatten()
    })
}
pub(crate) fn collect(source: &Source) -> Storage {
    let fs = rustix::fs::statvfs(source.0).ok();
    Storage {
        filesystem: source
            .read("proc/self/mountinfo", BULK)
            .as_deref()
            .and_then(filesystem),
        total_bytes: fs.as_ref().and_then(|f| f.f_blocks.checked_mul(f.f_frsize)),
        available_bytes: fs.as_ref().and_then(|f| f.f_bavail.checked_mul(f.f_frsize)),
        used_bytes: fs
            .as_ref()
            .and_then(|f| f.f_blocks.checked_sub(f.f_bfree)?.checked_mul(f.f_frsize)),
    }
}
#[test]
fn mount_source_is_not_exposed() {
    assert_eq!(
        filesystem("45 0 8:1 / / rw - btrfs /dev/private rw"),
        Some("btrfs".into())
    );
    assert_eq!(
        filesystem("46 45 8:2 / /home rw - ext4 /dev/private rw"),
        None
    );
}
