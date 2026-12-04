//! CSV and KML writers. KML uses <name> and escapes XML; CSV neutralises spreadsheet formulas in labels.
use crate::geo::Out;
use std::fmt::Write as _;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn cell(s: &str) -> String {
    let safe = if s.starts_with(['=', '+', '-', '@']) { format!("'{s}") } else { s.to_owned() };
    format!("\"{}\"", safe.replace('"', "\"\""))
}

pub fn csv(out: &Out, to_geo: bool) -> String {
    let (a, b, prec) = if to_geo { ("Longitude", "Latitude", 7) } else { ("Easting", "Northing", 3) };
    let opt = |v: Option<f64>| v.map(|x| format!("{x:.3}")).unwrap_or_default();
    let mut s = format!("Tower,{a},{b},Zone,Bearing (deg),Deflection (deg),Type,Span (m),Cumulative (m),Check\n");
    for p in &out.pts {
        let _ = writeln!(
            s,
            "{},{:.prec$},{:.prec$},{},{},{},{},{},{},{}",
            cell(&p.name()),
            p.a,
            p.b,
            p.zone,
            opt(p.bearing),
            opt(p.dev),
            p.kind.as_str(),
            opt(p.span),
            opt(p.cum),
            cell(&p.warn),
        );
    }
    s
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
