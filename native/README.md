# Monochrome Rust

A Rust-first rewrite project for the Monochrome music application.

> **Status: Phase 1 — native API gateway foundation.** This repository is not yet a feature-complete replacement for Monochrome. The upstream application is a large web/PWA music client with catalog, streaming, downloads, lyrics, library, podcast, social and account features. Those features must be migrated and validated in stages; this starter does not pretend they are already implemented.

## Upstream project and scope

This project studies the public upstream application at [monochrome-music/monochrome](https://github.com/monochrome-music/monochrome). The upstream README describes a browser-based music application with lossless streaming, local files, caching, playlists, podcasts, lyrics, accounts, listening parties, scrobbling and PWA support. Its current source is predominantly JavaScript/TypeScript and browser APIs.

The Rust crate here starts with a native HTTP gateway: configured upstream selection, transient-failure failover, bounded short-lived JSON caching, streaming response forwarding and health endpoints. The browser audio element / Web Audio / Media Session / PWA surface cannot be replaced by a server-side Rust crate alone. A complete migration needs a native desktop/mobile UI or a deliberately retained web UI boundary, plus feature-by-feature parity work.

The upstream repository is licensed under Apache-2.0. See `LICENSE` for the license text and retain upstream attribution when distributing derivative work. This repository is an independent rewrite effort and is not an official Monochrome release.

## Requirements

- Rust 1.85 or newer (edition 2024)
- Cargo

## Run

Configure one or more trusted API origins (comma-separated):

```bash
export MONOCHROME_UPSTREAMS="https://api.monochrome.st"
cargo run --release
```

The server listens on `127.0.0.1:8787` by default.

```bash
curl http://127.0.0.1:8787/healthz
curl http://127.0.0.1:8787/readyz
curl 'http://127.0.0.1:8787/api/health'
```

`/api/{path}` forwards GET requests only to origins explicitly listed in `MONOCHROME_UPSTREAMS`. It does not accept a caller-supplied upstream URL, which avoids turning the service into an open proxy. Audio and download-like paths and all HTTP Range requests bypass the JSON cache; response bodies are streamed instead of being buffered in memory.

## Configuration

| Variable | Default | Description |
|---|---:|---|
| `MONOCHROME_LISTEN` | `127.0.0.1:8787` | Bind address |
| `MONOCHROME_UPSTREAMS` | empty | Comma-separated trusted `http://` or `https://` API origins |
| `MONOCHROME_CONNECT_TIMEOUT_SECS` | `5` | TCP/TLS connection timeout |
| `MONOCHROME_REQUEST_TIMEOUT_SECS` | `30` | Per-request timeout |
| `MONOCHROME_CACHE_TTL_SECS` | `30` | JSON cache TTL; zero disables cache |
| `MONOCHROME_CACHE_CAPACITY` | `256` | Maximum cached JSON responses |
| `RUST_LOG` | `info` | Tracing filter, e.g. `debug` |

Do not expose the gateway to an untrusted network without adding authentication, rate limits and deployment-specific access controls. The default bind address is loopback for that reason.

## Validation

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo build --release
```

## Migration roadmap

1. **Gateway foundation (current):** health, configured upstream routing, bounded cache, failover and streaming passthrough.
2. **API contract inventory:** document the actual upstream routes and response models used by search, tracks, albums, artists, playlists, podcasts and playback.
3. **Typed Rust clients:** migrate catalog and metadata requests into typed modules with contract tests.
4. **Playback and downloads:** implement safe streaming, range/seek support, cancellation, metadata handling and bounded processing. Do not buffer full audio files in memory.
5. **Persistence and library:** migrate local state, queue, history, favorites and offline metadata with explicit schema/version handling.
6. **UI/platform:** decide on native desktop/mobile UI versus a retained browser UI. Browser-only APIs such as Web Audio, Media Session and PWA service workers require platform-specific equivalents.
7. **Parity and release:** compare behavior against upstream, test real workflows and publish platform builds only after the required features pass.

## License

Apache-2.0. See `LICENSE`.
