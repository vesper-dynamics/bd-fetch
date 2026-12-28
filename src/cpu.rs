//! CPU inventory from procfs, without lscpu or privileged instructions.
use crate::read::{BULK, Source, clean};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Debug, Serialize)]
pub struct Cpu {
    pub models: Vec<String>,
    pub logical_cpus: Option<usize>,
    pub physical_cores: Option<usize>,
    pub sockets: Option<usize>,
    pub max_frequency_khz: Option<u64>,
}

fn parse(text: &str) -> Cpu {
    let (mut models, mut logical, mut cores, mut sockets) = (
        BTreeSet::new(),
        BTreeSet::new(),
        BTreeSet::new(),
        BTreeSet::new(),
    );
    let mut topology_complete = true;
    for block in text.split("\n\n") {
        let mut id = None;
        let mut socket = None;
        let mut core = None;
        for line in block.lines() {
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "processor" => id = value.parse::<usize>().ok(),
                "physical id" => socket = value.parse::<usize>().ok(),
                "core id" => core = value.parse::<usize>().ok(),
                "model name" | "Hardware" | "Processor" => {
                    if let Some(v) = clean(value) {
                        models.insert(v);
                    }
                }
                _ => {}
            }
        }
        if let Some(id) = id {
            logical.insert(id);
            if let (Some(socket), Some(core)) = (socket, core) {
                sockets.insert(socket);
                cores.insert((socket, core));
            } else {
                topology_complete = false;
            }
        }
    }
    Cpu {
        models: models.into_iter().collect(),
        logical_cpus: (!logical.is_empty()).then_some(logical.len()),
        physical_cores: (topology_complete && !cores.is_empty()).then_some(cores.len()),
        sockets: (topology_complete && !sockets.is_empty()).then_some(sockets.len()),
        max_frequency_khz: None,
    }
}

pub(crate) fn collect(source: &Source) -> Option<Cpu> {
    let mut cpu = parse(&source.read("proc/cpuinfo", BULK)?);
    // Policy maxima are reported independently of current frequency or boost.
    let base = "sys/devices/system/cpu/cpufreq";
    cpu.max_frequency_khz = source
        .names(base)
        .unwrap_or_default()
        .into_iter()
        .filter(|name| crate::read::numbered(name, "policy"))
        .filter_map(|name| source.number(&format!("{base}/{name}/cpuinfo_max_freq")))
        .max();
    Some(cpu)
}

#[test]
fn distinguish_cores_and_threads() {
    let cpu = parse(
        "processor: 0\nmodel name: CPU\nphysical id: 0\ncore id: 3\n\nprocessor: 1\nmodel name: CPU\nphysical id: 0\ncore id: 3",
    );
    assert_eq!(cpu.logical_cpus, Some(2));
    assert_eq!(cpu.physical_cores, Some(1));
    assert_eq!(cpu.models, ["CPU"]);
    assert_eq!(parse("processor: 0\n").physical_cores, None);
}
