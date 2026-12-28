# Ownership and data contracts

- `src/read.rs`: bounded proc/sys reads, directory enumeration limits, sanitized
  values. All paths are fixed by collectors; never execute data or open devices.
- `src/system.rs`, `cpu.rs`, `memory.rs`, `graphics.rs`, `storage.rs`: independent
  snapshots. `rustix::fs::statvfs` provides root capacity without a subprocess.
  DRM information is observed from sysfs. PCI database lookup never uses network.
- `src/lib.rs`: versioned `bd.fetch.v1` JSON; requested categories are listed in
  `collected` and unavailable/omitted values serialize as null. Empty GPU/display
  arrays mean none observed, null means directory unavailable or not selected.
  The snapshot is local and not atomic across all devices.
- `src/render.rs`: stateless human presentation; default compact view, optional
  detail, semantic accent drawn from bd-theme. `src/render/layout.rs` owns
  static distro artwork, adaptive side-by-side layout, terminal swatches and
  line wrapping. No terminal escape bytes in
  collected fields or JSON.
- `src/main.rs`: bd-cli's typed argument builder and output; help/discovery
  return before sampling. Shared settings read only when rendering text.

Counters are bytes; frequency is kHz; temperatures are millidegrees Celsius;
percentages are driver observations. CPU topology requires complete socket/core
IDs; no guessed physical core count. Display mode lists do not identify live
resolution or refresh. Never infer a GPU SKU from ambiguous PCI model names.
Partial memory fields preserve missing values and reject underflow.

Synthetic fixtures exercise parsing, privacy and independent collection.
The program does not record snapshots, make network requests, or take control
of the system. An explicit caller may opt into reading individual sections.
