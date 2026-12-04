mod boq;
mod error;
mod export;
mod geo;
mod parse;
mod presets;
mod row;
mod xlsx;

use serde::Deserialize;
use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager};

pub use error::{Error, Result};

/// The inputs every calculation needs.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Job {
    mode: String,
    text: String,
    utm_zone: u32,
    de: f64,
    dn: f64,
    #[serde(default)]
    azimuth: bool,
}

impl Job {
    fn run(&self) -> Result<(geo::Mode, geo::Out)> {
        let mode: geo::Mode = self.mode.parse()?;
        Ok((mode, geo::run(mode, &self.text, self.utm_zone, self.de, self.dn)))
    }
}

fn secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn ymd(secs: u64) -> String {
    let z = (secs / 86_400) as i64 + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}{m:02}{d:02}", yoe + era * 400 + i64::from(m <= 2))
}

fn downloads(app: &AppHandle, name: &str) -> Result<PathBuf> {
    Ok(app.path().download_dir()?.join(name))
}

#[tauri::command(async)]
fn convert(job: Job) -> Result<geo::Out> {
    Ok(job.run()?.1)
}

#[tauri::command(async)]
fn p2p(a: String, b: String, utm_zone: u32) -> Result<geo::P2p> {
    geo::p2p(&a, &b, utm_zone)
}

#[tauri::command(async)]
fn kmz_to_text(bytes: Vec<u8>) -> Result<String> {
    parse::kmz_to_text(&bytes)
}

#[tauri::command(async)]
fn copy_text(job: Job, what: String) -> Result<String> {
    let (mode, out) = job.run()?;
    Ok(export::copy_text(&out, mode, &what, job.azimuth))
}

/// kind: csv, survey_csv, kml, schedule, xlsx or survey_xlsx. Files go to the Downloads folder; the path is returned.
#[tauri::command(async)]
fn export_file(app: AppHandle, kind: String, job: Job) -> Result<String> {
    let (mode, out) = job.run()?;
    if out.pts.is_empty() {
        return Err(Error::NothingToExport);
    }
    let (stem, ext) = match kind.as_str() {
        "csv" => ("results", "csv"),
        "survey_csv" => ("survey", "csv"),
        "kml" => ("line", "kml"),
        "schedule" => ("tower-schedule", "html"),
        "xlsx" => ("results", "xlsx"),
        "survey_xlsx" => ("survey", "xlsx"),
        other => return Err(Error::input(format!("unknown export type '{other}'"))),
    };
    let path = downloads(&app, &format!("tl-tools-{stem}-{}.{ext}", secs()))?;
    let az = job.azimuth;
    match kind.as_str() {
        "xlsx" | "survey_xlsx" => xlsx::table(&out, mode, kind == "survey_xlsx", az, &path)?,
        "csv" => std::fs::write(&path, export::csv(&out, &export::columns(mode, false), az))?,
        "survey_csv" => std::fs::write(&path, export::csv(&out, &export::columns(mode, true), az))?,
        "kml" => std::fs::write(&path, export::kml(&out, "TL Tools line"))?,
        _ => std::fs::write(&path, export::schedule(&out, &export::columns(mode, true), az, "Tower schedule"))?,
    }
    Ok(path.display().to_string())
}

#[tauri::command(async)]
fn boq_file(app: AppHandle, job: Job, boq: boq::Params) -> Result<String> {
    let (_, out) = job.run()?;
    let plan = boq::plan(&out, &boq)?;
    let safe: String = boq.project.chars().map(|c| if c.is_alphanumeric() || c == '-' { c } else { '_' }).collect();
    let path = downloads(&app, &format!("{safe}-BOQ{}.xlsx", ymd(secs())))?;
    xlsx::boq(&plan, &boq, &path)?;
    Ok(path.display().to_string())
}

#[tauri::command]
fn row_presets() -> &'static [row::Preset] {
    &row::PRESETS
}

#[tauri::command(async)]
fn row_corridor(pts: Vec<[f64; 2]>, half_width: f64) -> row::Corridor {
    row::corridor(&pts, half_width)
}

fn presets_path(app: &AppHandle) -> Result<PathBuf> {
    Ok(app.path().app_data_dir()?.join("presets.json"))
}

#[tauri::command(async)]
fn presets_list(app: AppHandle) -> Result<Vec<presets::Preset>> {
    presets::load(&presets_path(&app)?)
}

#[tauri::command(async)]
fn preset_save(app: AppHandle, mut preset: presets::Preset) -> Result<Vec<presets::Preset>> {
    preset.saved = ymd(secs());
    presets::save(&presets_path(&app)?, preset)
}

#[tauri::command(async)]
fn preset_delete(app: AppHandle, name: String) -> Result<Vec<presets::Preset>> {
    presets::delete(&presets_path(&app)?, &name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .invoke_handler(tauri::generate_handler![
            convert,
            p2p,
            kmz_to_text,
            copy_text,
            export_file,
            boq_file,
            row_presets,
            row_corridor,
            presets_list,
            preset_save,
            preset_delete
        ])
        .run(tauri::generate_context!())
        .expect("failed to run TL Tools");
}
