# Development checkpoint · 0.5.0-dev

Vesper Linux (\`ID=vesper\`) now selects a distribution-labelled variation of
the existing Baby Dragon text mark. Wide, compact and explicit dragon override
rendering tests pass; no actual host OS identity was changed.

Classic fetch presentation milestone: large/small distribution logos (credited
Fastfetch MIT artwork), title/separator, colored key-value rows, width-aware
wrapping and ANSI palette swatches. Real 80- and 132-column PTY checks passed
with CachyOS art and all swatches, no overflow. JSON remains undecorated; the
distribution ID is additive, no identity fields added. Ten tests passed.

Initial Linux snapshot implementation. Nine synthetic/CLI tests passed,
formatting, Clippy, documentation and optimized build passed. Real local
release summary reported CPU topology, memory, two DRM cards (including
driver-exposed VRAM, utilization, temperatures), a connected output's advertised
modes and root filesystem capacity. No actual hardware outputs are saved in this
repository. Twenty warm full JSON invocations on a shared workstation measured a
median about 2.86 ms and maximum about 3.87 ms including process startup;
not a comparison benchmark or performance promise. The tool performs no
subprocesses, external requests, installs or writes. Other Linux platforms,
physical active display refresh, non-AMD sensor coverage and cold-start timing
are not verified.
