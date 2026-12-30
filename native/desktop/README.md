# Monochrome Rust — Native Desktop

A native desktop client built with Rust and Slint. This package keeps the existing web application intact while adding a separate native application under `native/desktop`.

## Current implemented functionality

- Native Slint desktop shell with Home, Search, Discover, Library, Playlists, Queue, and Settings views.
- Native catalog search against the Monochrome catalog endpoint, including the legacy `/default/search` fallback used by the existing client.
- Background search execution so the UI thread remains responsive.
- Persistent local Favorites and Queue data stored as JSON in the platform application-data directory (`Monochrome/library.json`).
- Add/remove favorite, enqueue first search result, clear queue, and refresh collection views when navigating.
- Unit tests for catalog response parsing and saved-track serialization.

## Important scope boundary

This is a native application foundation with working catalog and local collection flows, not yet a complete replacement for every feature in the original web application. Audio streaming/playback, OAuth/account handoff, lyrics, podcast playback, downloads, DSP/EQ, scrobbling, and listening-party features are not represented as working controls here. The official protected streaming/session flow must be integrated before playback can be implemented correctly; this client does not invent stream URLs or bypass authentication. The original frontend remains untouched.

## Build

Install a current stable Rust toolchain and the native build prerequisites for Slint on your OS. Then:

```sh
cd native/desktop
cargo test
cargo run
cargo build --release
```

Slint uses its native renderer; this application does not embed a browser, WebView, Electron, or Tauri runtime.

## Platform notes

- Windows: install the Visual Studio C++ Build Tools workload and Windows SDK required by Slint.
- Linux: install the system development packages required by Slint's selected renderer (see the Slint platform documentation for your distribution).
- macOS: install Xcode Command Line Tools.
