# Monochrome Native Desktop

This is the first native desktop application foundation. It uses Rust + Slint and does **not** embed a browser, WebView, Electron, Tauri, or HTML UI.

## Requirements

- Rust 1.95 or newer installed with `rustup` (use the current stable toolchain).
- On Windows: the MSVC Rust target and Visual Studio C++ Build Tools.
- On Linux: a C/C++ build toolchain and the window-system development libraries required by Slint/Winit (for Debian/Ubuntu, install `libxcb-shape0-dev`, `libxcb-xfixes0-dev`, `libxkbcommon-dev`, `libfontconfig-dev`, and `libssl-dev`).

## Run on Windows

From the repository root:

```powershell
cargo run --manifest-path native/desktop/Cargo.toml
```

Release build:

```powershell
cargo build --release --manifest-path native/desktop/Cargo.toml
```

The executable is written under `native/desktop/target/release/monochrome-desktop.exe`.

## Current scope

- Native desktop window and layout.
- Sidebar navigation events.
- Search input and search-request event boundary.
- Persistent player-bar UI and playback action event boundary.
- No browser engine or WebView dependency.

## Not implemented yet

This is intentionally a foundation, not a finished music player. Search currently emits an event to the Rust layer; it is not connected to the existing Monochrome API. Playback, account/authentication, library persistence, playlists, downloads, lyrics, podcasts, scrobbling, and listening-party support still need to be migrated and tested.

The existing web application and the existing `native/` API gateway are left untouched. This avoids breaking the current app while the native desktop implementation is developed alongside it.

## Next migration milestones

1. Inventory and port the existing API contracts into typed Rust clients.
2. Implement the audio engine and playback state machine.
3. Add persistent library, queue, playlists, cache, and downloads.
4. Connect search, album, artist, and track pages to the API.
5. Migrate account, lyrics, podcasts, scrobbling, and social features.
6. Add installer/signing and release packaging after feature parity testing.
