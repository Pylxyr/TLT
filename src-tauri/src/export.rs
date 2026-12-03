//! CSV and KML writers. KML uses <name>, escapes XML; CSV neutralises spreadsheet formulas in labels.
use crate::geo::Out;
fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") }
fn cell(s: &str) -> String { let t = if s.starts_with(['=', '+', '-', '@']) { format!("'{s}") } else { s.to_string() }; format!("\"{}\"", t.replace('"', "\"\"")) }

pub fn csv(o: &Out, to_geo: bool) -> String {
    let (a, b) = if to_geo { ("Longitude", "Latitude") } else { ("Easting", "Northing") };
    let mut s = format!("Tower,{a},{b},Zone,Bearing (deg),Deflection (deg),Type,Span (m),Cumulative (m),Check\n");
    let f = |v: Option<f64>| v.map(|x| format!("{x:.3}")).unwrap_or_default();
    for p in &o.pts {
        let (d, dp) = if to_geo { (7, 7) } else { (3, 3) };
        s += &format!("{},{:.d$},{:.dp$},{},{},{},{},{},{},{}\n", cell(&if p.label.is_empty() { p.idx.to_string() } else { p.label.clone() }), p.a, p.b, p.zone, f(p.bearing), f(p.dev), p.kind, f(p.span), f(p.cum), cell(&p.warn));
    }
    s
}

pub fn kml(o: &Out, name: &str) -> String {
    let mut s = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<kml xmlns=\"http://www.opengis.net/kml/2.2\"><Document><name>{}</name>\n", esc(name));
    for p in &o.pts {
        let l = if p.label.is_empty() { p.idx.to_string() } else { p.label.clone() };
        s += &format!("<Placemark><name>{}</name><description>{} | {}</description><Point><coordinates>{:.8},{:.8},0</coordinates></Point></Placemark>\n", esc(&l), esc(&p.kind), esc(&p.warn), p.lon, p.lat);
    }
    let line: Vec<String> = o.pts.iter().map(|p| format!("{:.8},{:.8},0", p.lon, p.lat)).collect();
    s + &format!("<Placemark><name>{}</name><LineString><tessellate>1</tessellate><coordinates>{}</coordinates></LineString></Placemark></Document></kml>\n", esc(name), line.join(" "))
}
