# Working on bd-fetch

Report a read-only Linux system snapshot.

Follow the [shared rules](../baby-dragon/AGENTS.md). [HANDOFF.md](HANDOFF.md) says what is true now.

**Start in** [src/lib.rs](src/lib.rs) for the contract, [src/read.rs](src/read.rs) for bounded reading; [ownership](docs/architecture.md).

**Rules here**

- No unsafe code, subprocesses, network calls, device opens, unauthorized identifiers or host writes.
- Never store real hardware reports in Git. Unknown facts stay unknown.
- Keep hardware adapters small and independent.
- Preserve the JSON schema, read-only shared theme, compact output and selective collection.
