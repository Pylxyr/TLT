mod error;
mod export;
mod geo;
mod parse;

use std::time::{SystemTime, UNIX_EPOCH};
use tauri::Manager;

pub use error::{Error, Result};

#[tauri::command(async)]
fn convert(mode: String, text: String, utm_zone: u32, de: f64, dn: f64) -> Result<geo::Out> {
    Ok(geo::run(mode.parse()?, &text, utm_zone, de, dn))
}

#[tauri::command(async)]
fn p2p(a: String, b: String, utm_zone: u32) -> Result<geo::P2p> {
    geo::p2p(&a, &b, utm_zone)
}

#[tauri::command(async)]
fn kmz_to_text(bytes: Vec<u8>) -> Result<String> {
    parse::kmz_to_text(&bytes)
}

/// Writes CSV or KML into the user's Downloads folder and returns the path.
#[tauri::command(async)]
fn export_file(app: tauri::AppHandle, kind: String, mode: String, text: String, utm_zone: u32, de: f64, dn: f64) -> Result<String> {
    let mode: geo::Mode = mode.parse()?;
    let out = geo::run(mode, &text, utm_zone, de, dn);
    if out.pts.is_empty() {
        return Err(Error::NothingToExport);
    }
    let (ext, body) = match kind.as_str() {
        "kml" => ("kml", export::kml(&out, "TL Tools line")),
        "csv" => ("csv", export::csv(&out, mode.to == geo::Crs::Wgs)),
        other => return Err(Error::input(format!("unknown export type '{other}'"))),
    };
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let path = app.path().download_dir()?.join(format!("tl-tools-{stamp}.{ext}"));
    std::fs::write(&path, body)?;
    Ok(path.display().to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .invoke_handler(tauri::generate_handler![convert, p2p, export_file, kmz_to_text])
        .run(tauri::generate_context!())
        .expect("failed to run TL Tools");
}
