# TL Tools (Tauri 2 + Svelte 5 + Rust)

    npm install
    npm run tauri dev        # development
    npm run tauri build      # installer

Requires Node 18+, Rust stable, and the Tauri prerequisites for your OS (https://tauri.app/start/prerequisites/).

Rust core: `geo.rs` (geodesy), `parse.rs` (labels, DMS, CSV, KML), `export.rs` (CSV, KML); KMZ is unzipped in Rust. Run `cargo test` inside `src-tauri`; geodesy tests compare against PROJ (EPSG:3123, 3124, 32651).
PRS92 datum: NAMRIA / EPSG:15708 Coordinate Frame rotations (+3.068, -4.903, -1.578 arc-sec).
