#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod export;
mod geo;
mod parse;
use std::path::PathBuf;

#[tauri::command]
fn convert(mode: String, text: String, utm_zone: u32, de: f64, dn: f64) -> geo::Out { geo::run(&mode, &text, utm_zone, de, dn) }

#[tauri::command]
fn p2p(a: String, b: String, utm_zone: u32) -> Result<geo::P2p, String> { geo::p2p(&a, &b, utm_zone) }

#[tauri::command]
fn kmz_to_text(bytes: Vec<u8>) -> Result<String, String> { parse::kmz_to_text(&bytes) }

/// Writes CSV or KML into the Downloads folder and returns the path.
#[tauri::command]
fn export_file(kind: String, mode: String, text: String, utm_zone: u32, de: f64, dn: f64) -> Result<String, String> {
    let o = geo::run(&mode, &text, utm_zone, de, dn);
    if o.pts.is_empty() { return Err("nothing to export".into()); }
    let body = if kind == "kml" { export::kml(&o, "TL Tools line") } else { export::csv(&o, mode.ends_with("wgs")) };
    let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_else(|_| ".".into());
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let path = PathBuf::from(home).join("Downloads").join(format!("tl-tools-{t}.{kind}"));
    std::fs::write(&path, body).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .invoke_handler(tauri::generate_handler![convert, p2p, export_file, kmz_to_text])
        .run(tauri::generate_context!())
        .expect("failed to start TL Tools");
}
