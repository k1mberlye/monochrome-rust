# Apply the Monochrome Native Desktop Foundation

This archive adds a new isolated desktop app under `native/desktop/` and a CI workflow under `.github/workflows/`.

It deliberately does not overwrite the existing gateway, frontend, or deployment workflow.

## Apply

1. Extract this ZIP into the root of your `monochrome-rust` repository.
2. Allow the files to merge into the existing repository folders.
3. Review the added files, then commit and push.
4. Open GitHub Actions and run/check **Native Desktop**.
5. If the workflow passes, download the `monochrome-desktop-windows-x64` artifact.

## Run locally

```powershell
cargo run --manifest-path native/desktop/Cargo.toml
```

## Important

This is the first native desktop foundation only. It is not yet a replacement for the full Monochrome app. The current frontend and API gateway remain intact while the remaining features are migrated into Rust.
