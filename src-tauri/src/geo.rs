//! Geodesy core: WGS84 / UTM / PRS92 conversion, ellipsoidal spans and bearings, deflection.
//! Pure Rust: Helmert datum shift + Kruger-series transverse Mercator.
use serde::Serialize;
use std::f64::consts::PI;

const D: f64 = PI / 180.;
const AS: f64 = PI / 180. / 3600.;
const CM: [f64; 5] = [117., 119., 121., 123., 125.];
const ROMAN: [&str; 5] = ["I", "II", "III", "IV", "V"];
struct El { a: f64, f: f64 }
const WGS: El = El { a: 6378137.0, f: 1. / 298.257223563 };
const CLK: El = El { a: 6378206.4, f: (6378206.4 - 6356583.8) / 6378206.4 };
// NAMRIA / EPSG:15708, PRS92 to WGS84, Coordinate Frame rotations (arc-sec), scale in ppm.
const T: [f64; 3] = [-127.62, -67.24, -47.04];
const R: [f64; 3] = [3.068 * AS, -4.903 * AS, -1.578 * AS];
const S: f64 = -1.06e-6;

pub fn prs_zone(lon: f64) -> usize { if lon < 118. {1} else if lon < 120. {2} else if lon < 122. {3} else if lon < 124. {4} else {5} }
fn cart(e: &El, lon: f64, lat: f64) -> [f64; 3] {
    let e2 = e.f * (2. - e.f); let (sp, cp) = (lat * D).sin_cos(); let (sl, cl) = (lon * D).sin_cos();
    let n = e.a / (1. - e2 * sp * sp).sqrt(); [n * cp * cl, n * cp * sl, n * (1. - e2) * sp]
}
fn geod(e: &El, x: [f64; 3]) -> (f64, f64) {
    let e2 = e.f * (2. - e.f); let p = x[0].hypot(x[1]); let mut lat = x[2].atan2(p * (1. - e2));
    for _ in 0..8 { let s = lat.sin(); let n = e.a / (1. - e2 * s * s).sqrt(); lat = (x[2] + e2 * n * s).atan2(p); }
    (x[1].atan2(x[0]) / D, lat / D)
}
fn helmert(x: [f64; 3], inverse: bool) -> [f64; 3] {
    let (rx, ry, rz, m) = (R[0], R[1], R[2], 1. + S);
    if !inverse { return [T[0] + m * (x[0] + rz * x[1] - ry * x[2]), T[1] + m * (-rz * x[0] + x[1] + rx * x[2]), T[2] + m * (ry * x[0] - rx * x[1] + x[2])]; }
    let u = [(x[0] - T[0]) / m, (x[1] - T[1]) / m, (x[2] - T[2]) / m];
    let mut v = u;
    for _ in 0..5 { v = [u[0] - (rz * v[1] - ry * v[2]), u[1] - (-rz * v[0] + rx * v[2]), u[2] - (ry * v[0] - rx * v[1])]; }
    v
}
fn kr(e: &El) -> (f64, f64, [f64; 4], [f64; 4]) {
    let n = e.f / (2. - e.f); let (n2, n3, n4) = (n * n, n * n * n, n * n * n * n);
    let a = e.a / (1. + n) * (1. + n2 / 4. + n4 / 64.);
    let al = [n / 2. - 2. * n2 / 3. + 5. * n3 / 16. + 41. * n4 / 180., 13. * n2 / 48. - 3. * n3 / 5. + 557. * n4 / 1440., 61. * n3 / 240. - 103. * n4 / 140., 49561. * n4 / 161280.];
    let be = [n / 2. - 2. * n2 / 3. + 37. * n3 / 96. - n4 / 360., n2 / 48. + n3 / 15. - 437. * n4 / 1440., 17. * n3 / 480. - 37. * n4 / 840., 4397. * n4 / 161280.];
    (n, a, al, be)
}
fn tm(e: &El, lon0: f64, k0: f64, fe: f64, lon: f64, lat: f64) -> (f64, f64) {
    let (n, a, al, _) = kr(e); let c = 2. * n.sqrt() / (1. + n); let (phi, dl) = (lat * D, (lon - lon0) * D);
    let s = phi.sin(); let t = (s.atanh() - c * (c * s).atanh()).sinh();
    let (xi0, eta0) = (t.atan2(dl.cos()), (dl.sin() / t.hypot(dl.cos())).asinh());
    let (mut xi, mut eta) = (xi0, eta0);
    for j in 1..=4 { let k = 2. * j as f64; xi += al[j - 1] * (k * xi0).sin() * (k * eta0).cosh(); eta += al[j - 1] * (k * xi0).cos() * (k * eta0).sinh(); }
    (fe + k0 * a * eta, k0 * a * xi)
}
fn tm_inv(e: &El, lon0: f64, k0: f64, fe: f64, x: f64, y: f64) -> (f64, f64) {
    let (n, a, _, be) = kr(e); let (xi, eta) = (y / (k0 * a), (x - fe) / (k0 * a));
    let (mut xi0, mut eta0) = (xi, eta);
    for j in 1..=4 { let k = 2. * j as f64; xi0 -= be[j - 1] * (k * xi).sin() * (k * eta).cosh(); eta0 -= be[j - 1] * (k * xi).cos() * (k * eta).sinh(); }
    let chi = (xi0.sin() / eta0.cosh()).asin(); let (n2, n3, n4) = (n * n, n * n * n, n * n * n * n);
    let dl = [2. * n - 2. * n2 / 3. - 2. * n3 + 116. * n4 / 45., 7. * n2 / 3. - 8. * n3 / 5. - 227. * n4 / 45., 56. * n3 / 15. - 136. * n4 / 35., 4279. * n4 / 630.];
    let mut phi = chi; for j in 1..=4 { phi += dl[j - 1] * (2. * j as f64 * chi).sin(); }
    (lon0 + eta0.sinh().atan2(xi0.cos()) / D, phi / D)
}
pub fn to_utm(lon: f64, lat: f64, z: u32) -> (f64, f64) { tm(&WGS, z as f64 * 6. - 183., 0.9996, 500000., lon, lat) }
pub fn from_utm(e: f64, n: f64, z: u32) -> (f64, f64) { tm_inv(&WGS, z as f64 * 6. - 183., 0.9996, 500000., e, n) }
pub fn to_prs(lon: f64, lat: f64, z: usize) -> (f64, f64) { let (lo, la) = geod(&CLK, helmert(cart(&WGS, lon, lat), true)); tm(&CLK, CM[z - 1], 0.99995, 500000., lo, la) }
pub fn from_prs(e: f64, n: f64, z: usize) -> (f64, f64) { let (lo, la) = tm_inv(&CLK, CM[z - 1], 0.99995, 500000., e, n); geod(&WGS, helmert(cart(&CLK, lo, la), false)) }

/// Vincenty inverse on WGS84: (distance m, initial azimuth, final azimuth)
pub fn inv(la1: f64, lo1: f64, la2: f64, lo2: f64) -> (f64, f64, f64) {
    let (a, f) = (6378137.0_f64, 1. / 298.257223563);
    let b = (1. - f) * a;
    let (u1, u2) = (((1. - f) * la1.to_radians().tan()).atan(), ((1. - f) * la2.to_radians().tan()).atan());
    let l = (lo2 - lo1).to_radians();
    let (s1, c1, s2, c2) = (u1.sin(), u1.cos(), u2.sin(), u2.cos());
    let (mut lam, mut ss, mut cs, mut sg, mut c2a, mut c2m) = (l, 0., 1., 0., 0., 0.);
    for _ in 0..100 {
        let (sl, cl) = lam.sin_cos();
        ss = ((c2 * sl).powi(2) + (c1 * s2 - s1 * c2 * cl).powi(2)).sqrt();
        if ss == 0. { return (0., 0., 0.); }
        cs = s1 * s2 + c1 * c2 * cl;
        sg = ss.atan2(cs);
        let sa = c1 * c2 * sl / ss;
        c2a = 1. - sa * sa;
        c2m = if c2a == 0. { 0. } else { cs - 2. * s1 * s2 / c2a };
        let c = f / 16. * c2a * (4. + f * (4. - 3. * c2a));
        let p = lam;
        lam = l + (1. - c) * f * sa * (sg + c * ss * (c2m + c * cs * (-1. + 2. * c2m * c2m)));
        if (lam - p).abs() < 1e-12 { break; }
    }
    let u = c2a * (a * a - b * b) / (b * b);
    let aa = 1. + u / 16384. * (4096. + u * (-768. + u * (320. - 175. * u)));
    let bb = u / 1024. * (256. + u * (-128. + u * (74. - 47. * u)));
    let ds = bb * ss * (c2m + bb / 4. * (cs * (-1. + 2. * c2m * c2m) - bb / 6. * c2m * (-3. + 4. * ss * ss) * (-3. + 4. * c2m * c2m)));
    let (sl, cl) = lam.sin_cos();
    let a1 = (c2 * sl).atan2(c1 * s2 - s1 * c2 * cl);
    let a2 = (c1 * sl).atan2(-s1 * c2 + c1 * s2 * cl);
    (b * aa * (sg - ds), (a1.to_degrees() + 360.) % 360., (a2.to_degrees() + 360.) % 360.)
}

#[derive(Serialize, Default, Clone)]
pub struct Pt {
    pub idx: usize, pub label: String, pub lon: f64, pub lat: f64,
    pub a: f64, pub b: f64, pub zone: String,
    pub span: Option<f64>, pub cum: Option<f64>, pub bearing: Option<f64>,
    pub dev: Option<f64>, pub dir: String, pub kind: String, pub warn: String, pub rt: f64,
}
#[derive(Serialize, Default)]
pub struct Out { pub pts: Vec<Pt>, pub errors: Vec<String>, pub total: f64, pub longest: f64, pub avg: f64, pub ruling: f64, pub max_dev: f64, pub dups: usize, pub zone_changes: usize }

fn zone_tok(t: &str) -> Option<usize> {
    let u = t.trim().to_uppercase();
    ROMAN.iter().position(|r| *r == u).map(|i| i + 1).or_else(|| u.parse::<usize>().ok().filter(|n| (1..=5).contains(n)))
}

fn finish(mode: &str, lon: f64, lat: f64, de: f64, dn: f64) -> Result<Pt, String> {
    if lon.abs() > 180. || lat.abs() > 90. { return Err("coordinates out of range".into()); }
    let (a, b, zone, back) = match &mode[4..] {
        "utm" => { let z = ((lon + 180.) / 6.).floor() as u32 + 1; let (e, n) = to_utm(lon, lat, z); (e + de, n + dn, format!("{z}{}", if lat < 0. { "S" } else { "N" }), from_utm(e, n, z)) }
        "prs" => { let z = prs_zone(lon); let (e, n) = to_prs(lon, lat, z); (e + de, n + dn, ROMAN[z - 1].to_string(), from_prs(e, n, z)) }
        _ => (lon, lat, String::new(), (lon, lat)),
    };
    Ok(Pt { lon, lat, a, b, zone, rt: inv(lat, lon, back.1, back.0).0, ..Default::default() })
}

fn one(mode: &str, rest: &str, utm_zone: u32, de: f64, dn: f64) -> Result<Pt, String> {
    if mode.starts_with("wgs") { if let Some((lo, la)) = crate::parse::dms_pair(rest) { return finish(mode, lo, la, de, dn); } }
    let toks: Vec<&str> = rest.split(|c: char| c == ',' || c == ';' || c.is_whitespace()).filter(|t| !t.is_empty()).collect();
    let n = |i: usize| toks.get(i).and_then(|t| t.parse::<f64>().ok()).ok_or("expected two numbers");
    let (x, y) = (n(0)?, n(1)?);
    let (lon, lat) = match &mode[..3] {
        "wgs" => if y.abs() > 90. || (x < 30. && y > 100.) { (y, x) } else { (x, y) },
        "utm" => { let z = toks.get(2).map(|t| t.trim_end_matches(|c: char| c.is_alphabetic())).and_then(|t| t.parse().ok()).unwrap_or(utm_zone); from_utm(x + de, y + dn, z) }
        _ => { let z = toks.get(2).and_then(|t| zone_tok(t)).ok_or("PRS92 needs a zone (I to V)")?; from_prs(x + de, y + dn, z) }
    };
    finish(mode, lon, lat, de, dn)
}

pub fn run(mode: &str, text: &str, utm_zone: u32, de: f64, dn: f64) -> Out {
    let mut o = Out::default();
    let text = crate::parse::normalize(text);
    for (i, line) in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).enumerate() {
        let (label, rest) = crate::parse::split_label(line);
        match one(mode, rest, utm_zone, de, dn) {
            Ok(mut p) => { p.idx = i + 1; p.label = label; o.pts.push(p); }
            Err(e) => o.errors.push(format!("line {}: {e}", i + 1)),
        }
    }
    let n = o.pts.len();
    let mut seen = std::collections::HashMap::new();
    for i in 0..n {
        let key = ((o.pts[i].lon * 1e6).round() as i64, (o.pts[i].lat * 1e6).round() as i64);
        let mut w = vec![];
        if let Some(k) = seen.insert(key, o.pts[i].idx) { w.push(format!("duplicate of #{k}")); o.dups += 1; }
        if i > 0 && !o.pts[i].zone.is_empty() && o.pts[i].zone != o.pts[i - 1].zone { w.push(format!("zone change {} to {}", o.pts[i - 1].zone, o.pts[i].zone)); o.zone_changes += 1; }
        if o.pts[i].rt > 0.01 { w.push(format!("round-trip {:.3} m", o.pts[i].rt)); }
        o.pts[i].warn = w.join("; ");
    }
    let mut fin = vec![0.; n];
    let mut spans = vec![];
    for i in 1..n {
        let (d, az1, az2) = inv(o.pts[i - 1].lat, o.pts[i - 1].lon, o.pts[i].lat, o.pts[i].lon);
        fin[i] = az2; spans.push(d); o.total += d;
        o.pts[i].span = Some(d); o.pts[i].cum = Some(o.total); o.pts[i].bearing = Some(az1);
    }
    for i in 1..n.saturating_sub(1) {
        let d = (o.pts[i + 1].bearing.unwrap() - fin[i] + 540.) % 360. - 180.;
        o.pts[i].dev = Some(d.abs()); o.pts[i].dir = if d > 0. { "R" } else { "L" }.into(); o.max_dev = o.max_dev.max(d.abs());
    }
    for i in 0..n {
        o.pts[i].kind = match o.pts[i].dev {
            _ if i == 0 || i + 1 == n => "Dead-end",
            Some(d) if d <= 2. => "Suspension", Some(d) if d <= 30. => "Tension", Some(d) if d <= 60. => "Tension (heavy)", _ => "Dead-end",
        }.into();
    }
    if !spans.is_empty() {
        o.longest = spans.iter().cloned().fold(0., f64::max); o.avg = o.total / spans.len() as f64;
        o.ruling = (spans.iter().map(|l| l.powi(3)).sum::<f64>() / o.total).sqrt();
    }
    o
}

#[derive(Serialize)]
pub struct P2p { pub dist: f64, pub az1: f64, pub az2: f64, pub a: (f64, f64), pub b: (f64, f64) }

/// Point-to-point: each end may be decimal/DMS WGS84, "E N 51N" (UTM) or "E N III" (PRS92).
pub fn p2p(a: &str, b: &str, utm_zone: u32) -> Result<P2p, String> {
    let pt = |s: &str| -> Result<(f64, f64), String> {
        if let Some(p) = crate::parse::dms_pair(s) { return Ok(p); }
        let t: Vec<&str> = s.split(|c: char| c == ',' || c == ';' || c.is_whitespace()).filter(|t| !t.is_empty()).collect();
        let n = |i: usize| t.get(i).and_then(|x| x.parse::<f64>().ok()).ok_or_else(|| format!("cannot read '{s}'"));
        let (x, y) = (n(0)?, n(1)?);
        match t.get(2) {
            None if x.abs() <= 180. && y.abs() <= 180. => Ok(if y.abs() > 90. || (x < 30. && y > 100.) { (y, x) } else { (x, y) }),
            None => Ok(from_utm(x, y, utm_zone)),
            Some(z) if ROMAN.contains(&z.to_uppercase().as_str()) => Ok(from_prs(x, y, zone_tok(z).unwrap())),
            Some(z) if z.ends_with(['N', 'n']) => z[..z.len() - 1].parse().map(|z| from_utm(x, y, z)).map_err(|_| format!("bad zone '{z}'")),
            Some(z) => match z.parse::<u32>() { Ok(v) if v > 5 && v <= 60 => Ok(from_utm(x, y, v)), _ => Err(format!("zone '{z}' is ambiguous: write UTM as 51N and PRS92 as a Roman numeral (III)")) },
        }
    };
    let (p, q) = (pt(a)?, pt(b)?);
    let (dist, az1, az2) = inv(p.1, p.0, q.1, q.0);
    Ok(P2p { dist, az1, az2, a: p, b: q })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prs92_matches_epsg_3123() {
        // Reference from PROJ using EPSG:15708 (NAMRIA CGS) + EPSG:3123
        let (e, n) = to_prs(121.0, 14.6, 3);
        assert!((e - 499853.537).abs() < 0.005 && (n - 1614717.322).abs() < 0.005, "{e} {n}");
        let (lo, la) = from_prs(e, n, 3);
        let (rl, rb) = (120.9999999900, 14.6000000095); // PROJ inverse
        assert!((lo - rl).abs() < 1e-8 && (la - rb).abs() < 1e-8, "{lo} {la}");
    }
    #[test]
    fn prs92_off_meridian_zone4() {
        let (e, n) = to_prs(122.4, 10.3, 4);
        assert!((e - 434119.194).abs() < 0.005 && (n - 1139101.584).abs() < 0.005, "{e} {n}");
        let (lo, la) = from_prs(e, n, 4);
        let (rl, rb) = (122.3999999883, 10.3000000067); // PROJ inverse
        assert!((lo - rl).abs() < 1e-8 && (la - rb).abs() < 1e-8, "{lo} {la}");
    }
    #[test]
    fn utm_matches_proj() {
        let (e, n) = to_utm(121.0, 14.6, 51);
        assert!((e - 284552.125).abs() < 0.005 && (n - 1615033.119).abs() < 0.005, "{e} {n}");
    }
    #[test]
    fn ellipsoidal_span() {
        let (d, _, _) = inv(14.5, 121., 14.5 + 400. / 110600., 121.);
        assert!((d - 400.16).abs() < 0.05, "{d}");
    }
}
