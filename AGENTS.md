# Working on bd-fetch

Start in [src/lib.rs](src/lib.rs) for the snapshot contract, [src/read.rs](src/read.rs)
for bounded reading and [docs/architecture.md](docs/architecture.md) for ownership.
Keep hardware adapters small and independent. No unsafe code, subprocesses,
network calls, device opens, unauthorized identifiers or host writes. Use fixture
data in tests; never store actual user hardware reports in Git. Unknown facts
stay unknown. Preserve the JSON schema, read-only shared theme, compact
terminal output and selective collection. Run `./scripts/check`, inspect the
staged changes and update HANDOFF.md. Commit with Agent and Requested-by trailers.
