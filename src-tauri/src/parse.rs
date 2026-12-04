//! Input parsing: labels, DMS, CSV (header-aware), KML placemarks, KMZ.
use crate::error::{Error, Result};
fn hemi_of(g: &str) -> Option<char> {
    g.chars().rev().find(|c| "NSEWnsew".contains(*c)).map(|c| c.to_ascii_uppercase())
}

fn one_dms(g: &str) -> Option<(f64, Option<char>)> {
    let nums: Vec<f64> =
        g.split(|c: char| !(c.is_ascii_digit() || c == '.')).filter(|t| !t.is_empty()).filter_map(|t| t.parse().ok()).collect();
    if nums.is_empty() || nums.len() > 3 {
        return None;
    }
    let h = hemi_of(g);
    let mut v = nums[0] + nums.get(1).copied().unwrap_or_default() / 60. + nums.get(2).copied().unwrap_or_default() / 3600.;
    if g.trim_start().starts_with('-') || matches!(h, Some('S') | Some('W')) {
        v = -v;
    }
    Some((v, h))
}

/// "14°35'12.5\"N 121°3'0\"E" (either order) -> (lon, lat)
pub fn dms_pair(s: &str) -> Option<(f64, f64)> {
    if !s.contains('°') {
        return None;
    }
    let (mut segs, mut cur) = (vec![], String::new());
    for c in s.chars() {
        cur.push(c);
        if "NSEWnsew".contains(c) {
            segs.push(std::mem::take(&mut cur));
        }
    }
    if !cur.trim().is_empty() {
        segs.push(cur);
    }
    if segs.len() == 1 && s.contains(',') {
        segs = s.split(',').map(String::from).collect();
    }
    if segs.len() != 2 {
        return None;
    }
    let (a, b) = (one_dms(&segs[0])?, one_dms(&segs[1])?);
    Some(match (a.1, b.1) {
        (Some('N') | Some('S'), _) => (b.0, a.0),
        (_, Some('E') | Some('W')) => (b.0, a.0),
        _ => (a.0, b.0),
    })
}

pub fn split_label(line: &str) -> (String, &str) {
    match line.split_once(':') {
        Some((l, r)) if l.len() <= 80 && l.chars().any(|c| !c.is_ascii_digit() && c != '.' && c != ' ') && !l.contains('°') => {
            (l.trim().into(), r)
        }
        _ => (String::new(), line),
    }
}

fn fields(line: &str, d: char) -> Vec<String> {
    let (mut v, mut cur, mut q) = (vec![], String::new(), false);
    for c in line.chars() {
        match c {
            '"' => q = !q,
            c if c == d && !q => v.push(std::mem::take(&mut cur).trim().to_string()),
            c => cur.push(c),
        }
    }
    v.push(cur.trim().to_string());
    v
}

fn csv_lines(text: &str) -> String {
    let first = text.lines().next().unwrap_or("");
    let d = if first.contains('\t') {
        '\t'
    } else if first.contains(';') {
        ';'
    } else {
        ','
    };
    let rows: Vec<Vec<String>> = text.lines().filter(|l| !l.trim().is_empty()).map(|l| fields(l, d)).collect();
    let head: Vec<String> = rows[0].iter().map(|h| h.to_lowercase()).collect();
    let find = |keys: &[&str]| head.iter().position(|h| keys.iter().any(|k| h == k));
    let (li, xi, yi, zi) = (
        find(&["label", "name", "id", "tower"]),
        find(&["lon", "lng", "longitude", "x", "easting", "e"]),
        find(&["lat", "latitude", "y", "northing", "n"]),
        find(&["zone"]),
    );
    let has_header = xi.is_some() && yi.is_some();
    let (xi, yi) = (xi.unwrap_or(if li == Some(0) { 1 } else { 0 }), yi.unwrap_or(if li == Some(0) { 2 } else { 1 }));
    rows.iter()
        .skip(has_header as usize)
        .filter_map(|r| {
            let (x, y) = (r.get(xi)?, r.get(yi)?);
            let l = li.and_then(|i| r.get(i)).map(|s| s.replace(':', "-")).unwrap_or_default();
            let z = zi.and_then(|i| r.get(i)).cloned().unwrap_or_default();
            Some(format!(
                "{}{x}, {y}{}",
                if l.is_empty() { String::new() } else { format!("{l}: ") },
                if z.is_empty() { String::new() } else { format!(", {z}") }
            ))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn unxml(s: &str) -> String {
    s.replace("<![CDATA[", "").replace("]]>", "").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&").trim().to_string()
}
fn between<'a>(s: &'a str, a: &str, b: &str) -> Option<(&'a str, usize)> {
    let i = s.find(a)? + a.len();
    let j = s[i..].find(b)?;
    Some((&s[i..i + j], i + j + b.len()))
}

fn kml_lines(text: &str) -> String {
    let (mut out, mut rest) = (vec![], text);
    while let Some((pm, end)) = between(rest, "<Placemark", "</Placemark>") {
        let name = between(pm, "<name>", "</name>").map(|(n, _)| unxml(n).replace(':', "-")).unwrap_or_default();
        let mut pts = vec![];
        let mut r = pm;
        while let Some((c, e)) = between(r, "<coordinates>", "</coordinates>") {
            for t in c.split_whitespace() {
                let p: Vec<&str> = t.split(',').collect();
                if p.len() >= 2 {
                    pts.push(format!("{}, {}", p[0], p[1]));
                }
            }
            r = &r[e..];
        }
        let n = pts.len();
        for (i, p) in pts.into_iter().enumerate() {
            out.push(if name.is_empty() {
                p
            } else if n > 1 {
                format!("{name}-{}: {p}", i + 1)
            } else {
                format!("{name}: {p}")
            });
        }
        rest = &rest[end..];
    }
    out.join("\n")
}

/// Accepts plain lines, CSV/TSV (with or without header) or KML text and returns plain "label: a, b[, zone]" lines.
pub fn normalize(text: &str) -> String {
    let t = text.trim_start_matches('\u{feff}');
    if t.contains("<Placemark") {
        return kml_lines(t);
    }
    let first = t.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let alpha_header = first.split([',', ';', '\t']).any(|f| {
        f.trim().chars().next().is_some_and(char::is_alphabetic)
            && f.parse::<f64>().is_err()
            && !first.contains(':')
            && !first.contains('°')
    });
    if first.contains('\t') || first.contains(';') || alpha_header { csv_lines(t) } else { t.to_string() }
}

/// Unzips a KMZ in memory and returns its KML text (doc.kml first, otherwise any .kml, case-insensitive).
pub fn kmz_to_text(bytes: &[u8]) -> Result<String> {
    use std::io::Read;
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes))?;
    let names: Vec<String> = z.file_names().filter_map(std::result::Result::ok).map(std::borrow::Cow::into_owned).collect();
    let pick = names
        .iter()
        .find(|n| n.eq_ignore_ascii_case("doc.kml"))
        .or_else(|| names.iter().find(|n| n.to_lowercase().ends_with(".kml")))
        .ok_or_else(|| Error::input("KMZ contains no .kml file"))?;
    let mut s = String::new();
    z.by_name(pick)?.read_to_string(&mut s)?;
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kmz_roundtrip() {
        use std::io::Write;
        let mut buf = std::io::Cursor::new(vec![]);
        {
            let mut w = zip::ZipWriter::new(&mut buf);
            w.start_file("Files/Tower.KML", zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(b"<Placemark><name>A</name><Point><coordinates>121,14,0</coordinates></Point></Placemark>").unwrap();
            w.finish().unwrap();
        }
        assert_eq!(normalize(&kmz_to_text(buf.get_ref()).unwrap()), "A: 121, 14");
        assert!(kmz_to_text(b"nope").is_err());
    }
    #[test]
    fn dms() {
        let (lo, la) = dms_pair("14°35'12.5\"N 121°3'0\"E").unwrap();
        assert!((la - 14.586806).abs() < 1e-5 && (lo - 121.05).abs() < 1e-6);
        let (lo, _) = dms_pair("121°3'0\"E, 14°35'N").unwrap();
        assert!((lo - 121.05).abs() < 1e-6);
    }
    #[test]
    fn csv_header_and_semicolon() {
        assert_eq!(normalize("name;lon;lat\nA;121.1;14.2"), "A: 121.1, 14.2");
    }
    #[test]
    fn kml_colon_names() {
        let k = "<Placemark><name>Tower: 1</name><Point><coordinates>121.1,14.2,0</coordinates></Point></Placemark>";
        assert_eq!(normalize(k), "Tower- 1: 121.1, 14.2");
    }
    #[test]
    fn labels() {
        assert_eq!(split_label("T-01: 1, 2").0, "T-01");
        assert_eq!(split_label("1.5, 2").0, "");
    }
}
