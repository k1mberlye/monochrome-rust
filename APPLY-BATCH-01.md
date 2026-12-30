# Apply Native Integration Batch 01

Extract this archive at the repository root and allow it to overwrite these three existing files:
- `native/desktop/Cargo.toml`
- `native/desktop/src/main.rs`
- `native/desktop/ui/main.slint`

It also adds:
- `native/desktop/src/catalog.rs`
- `native/desktop/INTEGRATION-BATCH-01.md`

Then commit the whole batch together. Do not compile between individual file copies.

Suggested commit:
`feat(native): integrate catalog search into Slint desktop`

After pushing, wait for both Linux and Windows CI jobs to finish before proceeding to audio integration.
