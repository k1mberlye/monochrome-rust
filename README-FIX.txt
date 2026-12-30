# Monochrome CI fixes

Overlay these files onto the repository, preserving the folder structure:

- `vite.config.ts` -> repository root
- `native/src/response_cache.rs` -> `native/src/response_cache.rs`

Fixes:
1. Vitest now launches Chromium headless automatically when `CI=true`, avoiding the missing X server failure on GitHub-hosted runners. Local runs remain headed unless `HEADLESS` is set.
2. `ResponseCache::len()` is compiled only for tests, where it is used. This removes the Rust `dead_code` warning that Clippy treated as an error.

The existing workflow already installs Playwright Chromium and runs `cargo fmt --all`; keep it in place for this patch.
