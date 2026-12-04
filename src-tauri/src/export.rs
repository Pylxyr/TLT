//! Result tables shared by CSV, Excel, tower-schedule HTML and clipboard output; KML writer.
use crate::geo::{Crs, Mode, Out, Pt, quadrant};
use std::fmt::Write as _;

pub enum V {
    S(String),
    N(f64, usize),
    None,
}

pub struct Col {
    pub label: &'static str,
    pub w: f64,
    pub get: fn(&Pt, bool) -> V,
}

fn on(v: Option<f64>, d: usize) -> V {
    v.map_or(V::None, |x| V::N(x, d))
}
fn bearing(v: Option<f64>, az: bool) -> V {
    v.map_or(V::None, |x| V::S(if az { format!("{x:.2}°") } else { quadrant(x) }))
}

/// Column set for a conversion mode. `survey` drops input/status columns (the survey sheet layout).
pub fn columns(mode: Mode, survey: bool) -> Vec<Col> {
    let c = |label, w, get| Col { label, w, get };
    let mut v = vec![c("#", 6., |p, _| V::N(p.idx as f64, 0)), c("Label", 18., |p, _| V::S(p.name()))];
    if !survey {
        v.push(c("Input", 32., |p, _| V::S(p.input.clone())));
    }
    v.extend([
        c("WGS84 Lon", 14., |p, _| V::N(p.lon, 6)),
        c("WGS84 Lat", 14., |p, _| V::N(p.lat, 6)),
        c("DMS Lat", 18., |p, _| V::S(p.dms_lat.clone())),
        c("DMS Lon", 18., |p, _| V::S(p.dms_lon.clone())),
    ]);
    if [mode.from, mode.to].contains(&Crs::Utm) {
        v.extend([
            c("UTM E (m)", 14., |p, _| p.utm.as_ref().map_or(V::None, |g| V::N(g.e, 3))),
            c("UTM N (m)", 14., |p, _| p.utm.as_ref().map_or(V::None, |g| V::N(g.n, 3))),
            c("UTM Zone", 9., |p, _| p.utm.as_ref().map_or(V::None, |g| V::S(g.zone.clone()))),
        ]);
    }
    if [mode.from, mode.to].contains(&Crs::Prs) {
        v.extend([
            c("PRS92 Zone", 10., |p, _| p.prs.as_ref().map_or(V::None, |g| V::S(g.zone.clone()))),
            c("PRS92 E (m)", 14., |p, _| p.prs.as_ref().map_or(V::None, |g| V::N(g.e, 3))),
            c("PRS92 N (m)", 14., |p, _| p.prs.as_ref().map_or(V::None, |g| V::N(g.n, 3))),
        ]);
    }
    v.extend([
        c("Bearing", 16., |p, az| bearing(p.bearing, az)),
        c("Back Bearing", 16., |p, az| bearing(p.back_bearing, az)),
        c("Deviation (°)", 12., |p, _| on(p.dev, 1)),
        c("Line Angle (°)", 13., |p, _| on(p.line_angle, 1)),
        c("Struct Type", 17., |p, _| V::S(p.kind.as_str().into())),
        c(if survey { "Span Dist (m)" } else { "Span (m)" }, 13., |p, _| on(p.span, 1)),
        c(if survey { "Cumulative Dist (m)" } else { "Cumulative (m)" }, 17., |p, _| on(p.cum, 1)),
    ]);
    if !survey {
        v.push(c("Status", 9., |p, _| V::S(if p.warn.is_empty() { "OK" } else { "WARN" }.into())));
        v.push(c("Warning", 34., |p, _| V::S(p.warn.clone())));
    }
    v
}

pub fn text(v: &V) -> String {
    match v {
        V::S(s) => s.clone(),
        V::N(x, d) => format!("{x:.d$}"),
        V::None => String::new(),
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn csv_cell(s: &str) -> String {
    let safe = if s.starts_with(['=', '+', '-', '@']) { format!("'{s}") } else { s.to_owned() };
    format!("\"{}\"", safe.replace('"', "\"\""))
}

/// UTF-8 CSV with BOM so Excel opens degree signs correctly. Text cells are quoted and formula-safe.
pub fn csv(out: &Out, cols: &[Col], az: bool) -> String {
    let mut s = format!("\u{feff}{}\n", cols.iter().map(|c| csv_cell(c.label)).collect::<Vec<_>>().join(","));
    for p in &out.pts {
        let row: Vec<String> = cols
            .iter()
            .map(|c| match (c.get)(p, az) {
                V::S(t) => csv_cell(&t),
                v => text(&v),
            })
            .collect();
        let _ = writeln!(s, "{}", row.join(","));
    }
    s
}

pub fn schedule(out: &Out, cols: &[Col], az: bool, title: &str) -> String {
    let mut s = format!(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><title>{t}</title><style>body{{font:13px Arial,sans-serif;margin:28px;color:#111}}h1{{font-size:20px;margin:0 0 4px}}p{{color:#444;margin:0 0 16px}}\
         table{{border-collapse:collapse;width:100%}}th{{background:#1b2a4a;color:#fff;padding:6px 8px;text-align:left;font-weight:600}}td{{padding:5px 8px;border-bottom:1px solid #d6e0ea}}tr:nth-child(even) td{{background:#f5f9ff}}\
         @media print{{body{{margin:8mm}}}}</style><h1>{t}</h1><p>{n} towers | length {l:.1} m | longest span {g:.1} m | ruling span {r:.1} m | max deflection {d:.1}°</p><table><tr>",
        t = esc(title),
        n = out.pts.len(),
        l = out.total,
        g = out.longest,
        r = out.ruling,
        d = out.max_dev
    );
    for c in cols {
        let _ = write!(s, "<th>{}</th>", esc(c.label));
    }
    s.push_str("</tr>");
    for p in &out.pts {
        s.push_str("<tr>");
        for c in cols {
            let _ = write!(s, "<td>{}</td>", esc(&text(&(c.get)(p, az))));
        }
        s.push_str("</tr>");
    }
    s + "</table></html>\n"
}

/// Clipboard text: "bare" coordinates, "label: coordinates", or a tab-separated table.
pub fn copy_text(out: &Out, mode: Mode, what: &str, az: bool) -> String {
    let d = if mode.to == Crs::Wgs { 7 } else { 3 };
    let pair = |p: &Pt| format!("{:.d$}, {:.d$}", p.a, p.b);
    match what {
        "bare" => out.pts.iter().map(pair).collect::<Vec<_>>().join("\n"),
        "label" => out.pts.iter().map(|p| format!("{}: {}", p.name(), pair(p))).collect::<Vec<_>>().join("\n"),
        _ => {
            let cols = columns(mode, false);
            let head = cols.iter().map(|c| c.label).collect::<Vec<_>>().join("\t");
            let rows = out.pts.iter().map(|p| cols.iter().map(|c| text(&(c.get)(p, az))).collect::<Vec<_>>().join("\t"));
            std::iter::once(head).chain(rows).collect::<Vec<_>>().join("\n")
        }
    }
}

pub fn kml(out: &Out, name: &str) -> String {
    let mut s = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<kml xmlns=\"http://www.opengis.net/kml/2.2\"><Document><name>{}</name>\n",
        esc(name)
    );
    for p in &out.pts {
        let _ = writeln!(
            s,
            "<Placemark><name>{}</name><description>{} | {}</description><Point><coordinates>{:.8},{:.8},0</coordinates></Point></Placemark>",
            esc(&p.name()),
            p.kind.as_str(),
            esc(&p.warn),
            p.lon,
            p.lat,
        );
    }
    let line = out.pts.iter().map(|p| format!("{:.8},{:.8},0", p.lon, p.lat)).collect::<Vec<_>>().join(" ");
    let _ = writeln!(
        s,
        "<Placemark><name>{}</name><LineString><tessellate>1</tessellate><coordinates>{line}</coordinates></LineString></Placemark></Document></kml>",
        esc(name)
    );
    s
}
