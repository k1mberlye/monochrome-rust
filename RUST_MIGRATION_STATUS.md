# Monochrome Rust migration status

This repository retains the existing Monochrome application and adds an optional
Rust native API gateway foundation under `native/`.

## Current state

- Existing JavaScript/TypeScript/PWA source is retained.
- `native/` contains the Rust gateway foundation from the supplied Rust source archive.
- The gateway is a separate local service; the frontend is **not yet configured to use it**.
- This is an integration foundation, not a complete Rust rewrite or feature-parity release.

## Build and validate

```bash
cd native
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo build --release
```

Configure trusted upstream origins before running:

```bash
MONOCHROME_UPSTREAMS="https://api.monochrome.st" cargo run --release
```

The default listener is `127.0.0.1:8787`. Do not expose it publicly without
authentication, rate limits, endpoint allowlisting, and deployment hardening.

## Next migration gates

1. Build and test the Rust gateway independently.
2. Inventory frontend API calls and authentication requirements.
3. Add typed endpoint contracts and integration tests.
4. Connect verified API operations through an opt-in frontend adapter.
5. Benchmark CPU and memory against the existing implementation.
6. Migrate further modules only when benchmarks and parity tests justify it.
