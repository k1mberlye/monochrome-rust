# Native integration batch 01 — catalog search

This batch turns the Slint search control into a real native catalog request.

## Included
- `src/catalog.rs`: reusable blocking Reqwest client with connection pooling, bounded timeouts, catalog endpoint, legacy fallback, defensive JSON parsing, and track summaries.
- `src/main.rs`: runs search on a named worker thread and posts results back to Slint using `invoke_from_event_loop`; the UI thread is not blocked by network I/O.
- `ui/main.slint`: displays search state and returned tracks.
- `Cargo.toml`: adds Reqwest with rustls and JSON support plus serde_json.

## API compatibility
The route follows the existing `TracksStreamerAPI.search()` behavior:
`GET https://apiv2.monochrome.st/catalog/search?q=<query>`
with fallback to `/default/search` for non-success responses other than HTTP 400.

Only public catalog metadata is requested. This batch does not attempt to create, forge, or bypass protected playback sessions.

## Validation
Run once after applying the complete batch:

```sh
cargo fmt --manifest-path native/desktop/Cargo.toml -- --check
cargo test --manifest-path native/desktop/Cargo.toml
cargo build --manifest-path native/desktop/Cargo.toml --release
```

The environment used to prepare this archive does not have the Rust toolchain installed, so local compilation was not possible. Use the repository's Linux and Windows CI matrix as the authoritative compile validation before merging.

## Next batch
The next isolated milestone is the native playback core: adapt the official Rust decoder/mixer/output modules to the Slint application without importing Tauri or any WebView runtime. Preserve the existing frontend until parity tests pass.
