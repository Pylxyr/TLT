//! Right-of-way corridor and PLC clearances.
use serde::Serialize;

#[derive(Serialize)]
pub struct Preset {
    pub kv: &'static str,
    pub half_width: f64,
    pub label: &'static str,
    pub horiz: &'static str,
    pub vert: &'static str,
}

pub const PRESETS: [Preset; 4] = [
    Preset { kv: "69kV", half_width: 20., label: "69 kV (line-to-line)", horiz: "2.48 m", vert: "4.28 m (accessible)" },
    Preset { kv: "115kV", half_width: 35., label: "115 kV (line-to-line)", horiz: "2.78 m", vert: "4.58 m (accessible)" },
    Preset { kv: "230kV", half_width: 50., label: "230 kV (line-to-line)", horiz: "3.49 m", vert: "5.29 m (accessible)" },
    Preset { kv: "500kV", half_width: 80., label: "500 kV (line-to-line)", horiz: "5.26 m", vert: "7.05 m (accessible)" },
];

#[derive(Serialize, Default)]
pub struct Corridor {
    pub ring: Vec<[f64; 2]>,
    pub length_m: f64,
    pub area_ha: f64,
}

const M_PER_DEG: f64 = 111_320.;

/// Mitred offset polygon around a polyline of [lat, lon] points, `half` metres each side.
pub fn corridor(pts: &[[f64; 2]], half: f64) -> Corridor {
    let n = pts.len();
    if n < 2 || half <= 0. {
        return Corridor::default();
    }
    let enu = |i: usize, j: usize| {
        let (a, b) = (pts[i], pts[j]);
        [(b[1] - a[1]) * M_PER_DEG * a[0].to_radians().cos(), (b[0] - a[0]) * M_PER_DEG]
    };
    let unit = |v: [f64; 2]| {
        let l = v[0].hypot(v[1]).max(1e-9);
        [v[0] / l, v[1] / l]
    };
    let dirs: Vec<[f64; 2]> = (0..n - 1).map(|i| unit(enu(i, i + 1))).collect();
    let (mut left, mut right) = (vec![], vec![]);
    for i in 0..n {
        let (d0, d1) = (dirs[i.saturating_sub(1)], dirs[i.min(n - 2)]);
        let (n0, n1) = ([-d0[1], d0[0]], [-d1[1], d1[0]]);
        let m = unit([n0[0] + n1[0], n0[1] + n1[1]]);
        let cos_half = (m[0] * n0[0] + m[1] * n0[1]).max(0.5); // miter limit 2x
        let off = half / cos_half;
        let k = [M_PER_DEG * pts[i][0].to_radians().cos(), M_PER_DEG];
        let at = |s: f64| [pts[i][0] + s * m[1] * off / k[1], pts[i][1] + s * m[0] * off / k[0]];
        left.push(at(1.));
        right.push(at(-1.));
    }
    right.reverse();
    left.extend(right);
    let length_m = (0..n - 1).map(|i| enu(i, i + 1)).map(|v| v[0].hypot(v[1])).sum::<f64>();
    Corridor { ring: left, length_m, area_ha: length_m * 2. * half / 10_000. }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn straight_corridor_area() {
        let c = corridor(&[[14.0, 121.0], [14.0, 121.01]], 35.);
        assert!((c.area_ha - c.length_m * 70. / 1e4).abs() < 1e-9 && c.ring.len() == 4);
        let w = (c.ring[0][0] - c.ring[3][0]).abs() * M_PER_DEG;
        assert!((w - 70.).abs() < 0.01, "{w}");
    }
}
