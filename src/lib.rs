//! Explicit, read-only system snapshots. No commands, network, background tasks,
//! serials, usernames, hostnames, machine IDs, IP addresses or process records.
pub mod cpu;
pub mod graphics;
pub mod memory;
mod read;
pub mod render;
pub mod storage;
pub mod system;

use read::Source;
use serde::Serialize;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Section {
    System,
    Cpu,
    Memory,
    Gpu,
    Display,
    Storage,
}
impl Section {
    pub const ALL: [Self; 6] = [
        Self::System,
        Self::Cpu,
        Self::Memory,
        Self::Gpu,
        Self::Display,
        Self::Storage,
    ];
    pub const NAMES: [&'static str; 6] = ["system", "cpu", "memory", "gpu", "display", "storage"];
    pub fn parse(name: &str) -> Option<Self> {
        Self::NAMES
            .iter()
            .position(|n| *n == name)
            .map(|i| Self::ALL[i])
    }
}

#[derive(Debug, Serialize)]
pub struct Snapshot {
    pub schema: &'static str,
    /// Requested sections, independent of availability.
    pub collected: Vec<Section>,
    pub system: Option<system::System>,
    pub cpu: Option<cpu::Cpu>,
    pub memory: Option<memory::Memory>,
    pub gpu: Option<Vec<graphics::Gpu>>,
    pub display: Option<Vec<graphics::Display>>,
    pub storage: Option<storage::Storage>,
}

/// Read only the requested sections from the current Linux system.
pub fn snapshot(sections: &[Section]) -> Snapshot {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok();
    let session = std::env::var("XDG_SESSION_TYPE").ok();
    from_root(
        Path::new("/"),
        sections,
        desktop.as_deref(),
        session.as_deref(),
    )
}

/// Explicit root and session inputs allow tests and offline fixture inspection.
pub fn from_root(
    root: &Path,
    sections: &[Section],
    desktop: Option<&str>,
    session: Option<&str>,
) -> Snapshot {
    let source = Source(root);
    let has = |section| sections.contains(&section);
    Snapshot {
        schema: "bd.fetch.v1",
        collected: Section::ALL.into_iter().filter(|s| has(*s)).collect(),
        system: has(Section::System).then(|| system::collect(&source, desktop, session)),
        cpu: has(Section::Cpu).then(|| cpu::collect(&source)).flatten(),
        memory: has(Section::Memory)
            .then(|| memory::collect(&source))
            .flatten(),
        gpu: has(Section::Gpu).then(|| graphics::gpus(&source)).flatten(),
        display: has(Section::Display)
            .then(|| graphics::displays(&source))
            .flatten(),
        storage: has(Section::Storage).then(|| storage::collect(&source)),
    }
}
