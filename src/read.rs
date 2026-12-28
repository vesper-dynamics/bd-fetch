//! Bounded reads from explicitly named Linux virtual files and PCI name data.
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

pub(crate) const SMALL: usize = 16 * 1024;
pub(crate) const BULK: usize = 4 * 1024 * 1024;

pub(crate) struct Source<'a>(pub &'a Path);
impl Source<'_> {
    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
    pub fn read(&self, name: &str, limit: usize) -> Option<String> {
        let mut data = Vec::new();
        fs::File::open(self.path(name))
            .ok()?
            .take((limit + 1) as u64)
            .read_to_end(&mut data)
            .ok()?;
        (data.len() <= limit).then(|| String::from_utf8_lossy(&data).into_owned())
    }
    pub fn text(&self, name: &str) -> Option<String> {
        clean(self.read(name, SMALL)?.trim())
    }
    pub fn number(&self, name: &str) -> Option<u64> {
        self.text(name)?.parse().ok()
    }
    pub fn names(&self, name: &str) -> Option<Vec<String>> {
        let mut names = Vec::new();
        // Refuse oversized scans rather than returning arbitrarily incomplete rows.
        for entry in fs::read_dir(self.path(name)).ok()?.take(513) {
            names.push(entry.ok()?.file_name().into_string().ok()?);
        }
        if names.len() > 512 {
            return None;
        }
        names.sort();
        Some(names)
    }
    pub fn link_name(&self, name: &str) -> Option<String> {
        clean(fs::read_link(self.path(name)).ok()?.file_name()?.to_str()?)
    }
}

/// Values originate from the OS and are never allowed to inject terminal escapes
/// or new lines. Limit displayable bytes independent of kernel formatting.
pub(crate) fn clean(text: &str) -> Option<String> {
    let value: String = text
        .chars()
        .filter(|c| {
            !c.is_control()
                && !matches!(*c,
        '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
        .take(240)
        .collect();
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

pub(crate) fn numbered(name: &str, prefix: &str) -> bool {
    name.strip_prefix(prefix)
        .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()))
}
