# TL Tools (Tauri 2 + Svelte 5 + Rust)

    npm install
    npm run tauri dev        # development
    npm run tauri build      # installer

Requires Node 18+, Rust stable, and the Tauri prerequisites for your OS (https://tauri.app/start/prerequisites/).

Rust core: `geo.rs` (geodesy), `parse.rs` (labels, DMS, CSV, KML), `export.rs` (CSV, KML); KMZ is unzipped in Rust. Run `cargo test` inside `src-tauri`; geodesy tests compare against PROJ (EPSG:3123, 3124, 32651).
PRS92 datum: NAMRIA / EPSG:15708 Coordinate Frame rotations (+3.068, -4.903, -1.578 arc-sec).

## Releasing (GitHub Actions, NSIS only)

One-time setup:

1. `npx tauri signer generate -w ~/.tauri/tlt.key` (keep the private key out of git).
2. Paste the **public** key into `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`.
3. In the repo: Settings > Secrets and variables > Actions, add `TAURI_SIGNING_PRIVATE_KEY` (the private key file contents) and, if you set a password, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
4. Settings > Actions > General > Workflow permissions: Read and write.

Each release: `git tag v0.3.0 && git push origin v0.3.0` (or run the Release workflow by hand and type a version).
The workflow runs the geodesy tests, builds `TL Tools_x.y.z_x64-setup.exe`, signs it, publishes the release, and uploads `latest.json`, which installed copies read to update themselves.
The repository must be public for the updater to reach `latest.json`.
