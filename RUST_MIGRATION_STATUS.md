# Monochrome Rust — integration and build status

This repository keeps the original Monochrome web application and adds the supplied
Rust API-gateway foundation in `native/`.

## GitHub Actions

The workflow at `.github/workflows/monochrome-rust.yml` runs on pushes, pull requests,
and manual dispatch. It independently:

- checks Rust formatting;
- runs Clippy with warnings denied;
- runs Rust tests and builds the optimized Rust gateway;
- installs the frontend dependencies using the committed Bun lockfile;
- runs the existing frontend test suite and production Vite build;
- uploads the Rust executable and frontend `dist/` as workflow artifacts.

Open the repository's **Actions** tab to see the workflow run and download artifacts
from a successful run.

## Local commands

Rust gateway:

```bash
cd native
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo build --release
```

Frontend (from repository root):

```bash
bun install --frozen-lockfile
bun run test
bun run build
```

## Important scope boundary

This is a buildable hybrid foundation, not a completed full Rust rewrite. The original
frontend remains the user-facing application. The Rust gateway is a separate service
and is not yet wired into frontend requests. It requires trusted upstream origins to
serve API proxy requests:

```bash
MONOCHROME_UPSTREAMS="https://api.monochrome.st" cargo run --release
```

The Rust service defaults to `127.0.0.1:8787`. Keep it on loopback unless deployment
security controls (authentication, rate limiting, and network policy) are configured.

No claim of reduced application RAM/CPU or feature parity should be made until the
frontend integration, behavior tests, and before/after benchmarks are completed.
