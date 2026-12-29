# bd-fetch

<img align="right" src="assets/repo-mark.svg" width="96" height="96" alt="Baby Dragon terminal snapshot mark">

**A fast, useful and privacy-conscious Linux system snapshot.** A Baby Dragon
utility for people, scripts and local AI collaborators.

`bdfetch` reads procfs, sysfs and filesystem statistics directly. No command
subprocesses, external network lookups, daemon, GPU device access or root
privileges. It reports CPU core/thread topology, memory availability and swap,
GPU PCI names and driver data (including AMD VRAM, utilization and temperatures),
connected DRM outputs and root filesystem capacity. Missing fields remain
unknown, rather than silently becoming zero.

[Build & run](#build-and-run) · [Architecture](docs/architecture.md) · [Verification](HANDOFF.md) · [Roadmap](ROADMAP.md) · [Baby Dragon](https://github.com/vesper-dynamics/baby-dragon)

**0.5.0-dev · Linux development build · terminal utility.**

![bd-fetch detailed output showing distribution logo, system data and color swatches](assets/screenshots/main.png)

*Actual terminal output from the production bd-fetch renderer and an explicitly synthetic hardware snapshot. The [fixture example](examples/screenshot_fixture.rs) supplies every value; no host data was collected or displayed. Reproduce the colored output with `cargo run --locked --example screenshot_fixture`.*

## Build and run

Clone [bd-cli](https://github.com/vesper-dynamics/bd-cli) and
[bd-theme](https://github.com/vesper-dynamics/bd-theme) beside this checkout,
then build with the pinned toolchain:

```sh
cargo build --release --locked
./target/release/bdfetch
./target/release/bdfetch --detail
./target/release/bdfetch --format json --sections gpu,memory
./target/release/bdfetch --describe
```

Default terminal presentation uses the familiar Fastfetch layout: detected
distribution ASCII art on the left, title, separator, colored key/value rows,
and terminal color swatches on the right. Large and small logos adapt to the
terminal width; very narrow terminals show text only. The title deliberately
shows the distribution instead of exposing a username/hostname.

Example (synthetic data, narrow text-only view):

```text
Fixture Linux
-------------
OS: Fixture Linux x86_64
Host: Fixture board
Kernel: Linux 6.0-test
Uptime: 1d 01h 01m
DE: BabyDragon (wayland)
Display: card0-DP-1 · 3440x1440 (advertised)
CPU: Fixture CPU
Topology: 8 cores / 16 logical
GPU: Fixture GPU · amdgpu
VRAM: 1.0 GiB / 24.0 GiB (4%)
Memory: 9.0 GiB / 32.0 GiB (28%)
Disk (/): btrfs · 80.0 GiB / 256.0 GiB (31%)
```

The key colors follow the current shared Baby Dragon theme via **read-only**
settings. Try `--theme matrix`, `--theme mono`, `--logo-style dragon`,
`--no-logo`, or `--color never`. Logo and color default to automatic terminal
detection and are absent on redirected output. JSON is always undecorated.
The bundled distro ASCII assets are [credited to Fastfetch](assets/logos/README.md)
under its MIT license; no runtime Fastfetch dependency is needed.

Use `--sections system,cpu,memory,gpu,display,storage` to collect only
the named categories. `--detail` expands the human view; JSON always includes
the same selected structured fields. PCI names are optional local data
(`hwdata` on Arch); numeric IDs remain available if the database is absent.

DRM modes are **advertised** capabilities, not the active display mode or
refresh rate. VRAM is driver-reported, not necessarily dedicated memory.
Memory used is total minus available, not total minus free. Values are
snapshots, not live monitoring.

No username, hostname, IP address, MAC, serial, machine ID, mount sources,
file inventory or process command arguments are collected. Hardware details
can still fingerprint a device; choose only the sections needed before
sharing JSON.

## Development

`./scripts/check` verifies formatting, Clippy, synthetic data, CLI contracts,
documentation and the release entry point. The independent library exposes
typed observations for a future About System page or context adapter without
embedding the terminal renderer. MIT licensed.
