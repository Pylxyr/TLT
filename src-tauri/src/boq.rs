//! Bill of quantities: counts structures, applies the assembly database, and returns a plan the xlsx writer lays out.
use crate::error::{Error, Result};
use crate::geo::{Kind, Out};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Deserialize, Serialize, Clone)]
pub struct Item {
    pub n: String,
    pub q: f64,
    pub u: String,
}
type Items = Vec<Item>;
#[derive(Deserialize)]
struct Lh {
    susp: Items,
    tens30: Items,
    tens60: Items,
    dead: Items,
}
#[derive(Deserialize)]
struct Ohgw {
    tangent: Items,
    tension: Items,
    deadend: Items,
    #[serde(rename = "singleDE")]
    single_de: Items,
}
#[derive(Deserialize)]
struct Opgw {
    susp: Items,
    tension: Items,
    jbox: Items,
    downlead: Items,
    #[serde(rename = "cableRack")]
    cable_rack: Items,
}
#[derive(Deserialize)]
struct Found {
    d03: Items,
    d430: Items,
    d3160: Items,
    d6190: Items,
}
#[derive(Deserialize)]
struct Single {
    #[serde(rename = "guy3Down")]
    guy3_down: Items,
    #[serde(rename = "guy4Down")]
    guy4_down: Items,
    lh: Lh,
    ohgw: Ohgw,
    opgw: Opgw,
    foundations: Found,
}
#[derive(Deserialize)]
struct Double {
    lh: Lh,
}
#[derive(Deserialize)]
struct Db {
    single: Single,
    double: Double,
}

static DB: LazyLock<Db> = LazyLock::new(|| serde_json::from_str(include_str!("boq_data.json")).expect("boq_data.json is valid"));

#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Conductor {
    Linnet,
    Condor,
}
#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Ground {
    Ohgw,
    Opgw,
}
#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Circuit {
    Single,
    Double,
}
#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mount {
    Db,
    Ss,
    Both,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Params {
    pub project: String,
    pub voltage: String,
    pub pole_height: String,
    pub conductor: Conductor,
    pub ground: Ground,
    pub circuit: Circuit,
    pub mount: Mount,
    pub sde: u32,
    pub with_cost: bool,
    pub ckm: Option<f64>,
}

pub struct Group {
    pub title: String,
    pub sets: f64,
    pub items: Vec<Item>,
}
pub struct Section {
    pub title: String,
    pub sheet: &'static str,
    pub groups: Vec<Group>,
}
pub struct Plan {
    pub counts: [u32; 4],
    pub info: Vec<(&'static str, String)>,
    pub sections: Vec<Section>,
    pub cond_len: u64,
    pub gnd_len: u64,
}

fn item(n: &str, q: f64, u: &str) -> Item {
    Item { n: n.into(), q, u: u.into() }
}

pub fn plan(out: &Out, p: &Params) -> Result<Plan> {
    let mut c = [0u32; 4];
    for pt in &out.pts {
        c[match pt.kind {
            Kind::Suspension => 0,
            Kind::Tension => 1,
            Kind::TensionHeavy => 2,
            Kind::DeadEnd => 3,
        }] += 1;
    }
    let total: u32 = c.iter().sum();
    if total == 0 {
        return Err(Error::input("no towers to build a BOQ from"));
    }
    let ckm = match p.ckm {
        Some(k) if k > 0. => k,
        Some(_) => return Err(Error::input("circuit length must be above 0 km")),
        None => out.total / 1000.,
    };
    let (double, opgw) = (p.circuit == Circuit::Double, p.ground == Ground::Opgw);
    let sde = if double || p.mount == Mount::Ss || opgw { 0 } else { p.sde };
    let mult = if double { 2. } else { 1. };
    let cond_len = (ckm * mult * 3. * 1.2 * 1000.).round() as u64;
    let gnd_len = (ckm * mult * 1.2 * 1000.).round() as u64;
    let (cond_conn, gnd_conn) = ((cond_len as f64 / 800.).ceil() * 3., (gnd_len as f64 / 800.).ceil());
    let jbox = if opgw { (ckm / 2.).ceil() as u32 + 2 } else { 0 };
    let db = &*DB;
    let lh = if double { &db.double.lh } else { &db.single.lh };
    let linnet = p.conductor == Conductor::Linnet;
    let cond_label = if linnet { "Conductor, Bare, 336.4 MCM ACSR \"Linnet\"" } else { "Conductor, Bare, 795 MCM ACSR \"Condor\"" };
    let gnd_label = if opgw { "Overhead Fiber Optic Wire, 24 Fiber (OPGW)" } else { "Overhead Wire, 7/16\" High Grade Steel Galvanized" };
    let conn_label = if linnet { "Conductor Connector, for 336.4 MCM ACSR" } else { "Conductor Connector, for 795 MCM ACSR" };
    let mount_label = match p.mount {
        Mount::Db => "Direct Buried",
        Mount::Ss => "Self-Support",
        Mount::Both => "Direct Buried / Self-Support",
    };
    let (db_poles, ss_poles) = (p.mount != Mount::Ss, p.mount != Mount::Db);
    let n = |i: usize| f64::from(c[i]);
    let grp = |title: &str, items: &Items, sets: f64| (sets > 0.).then(|| Group { title: title.into(), sets, items: items.clone() });
    let sec = |title: &str, sheet: &'static str, groups: Vec<Option<Group>>| Section {
        title: title.into(),
        sheet,
        groups: groups.into_iter().flatten().collect(),
    };
    let mut s = vec![];

    s.push(sec(
        "PRIMARY LINE ASSEMBLIES",
        "LINE HARDWARE",
        vec![
            grp("Suspension (Post Type), 0-2°", &lh.susp, n(0)),
            grp("Tension, 4-30°", &lh.tens30, n(1)),
            grp("Tension Heavy, 31-60°", &lh.tens60, n(2)),
            grp("Deadend, 61-90°", &lh.dead, n(3)),
        ],
    ));
    if opgw {
        s.push(sec(
            "OVERHEAD SHIELD WIRE ASSEMBLIES (OPGW)",
            "SHIELD WIRE",
            vec![
                grp("OPGW Suspension", &db.single.opgw.susp, n(0)),
                grp("OPGW Tension & Deadends", &db.single.opgw.tension, n(1) + n(2) + n(3)),
            ],
        ));
        s.push(sec(
            "OPGW ACCESSORIES",
            "OPGW ACCESSORIES",
            vec![
                grp("Junction Box (TO-OJTHG)", &db.single.opgw.jbox, f64::from(jbox)),
                grp("Downlead Clamp (TO-OYGD)", &db.single.opgw.downlead, f64::from(jbox * 10)),
                grp("Rest Cable Rack (TO-OYJG)", &db.single.opgw.cable_rack, f64::from(jbox)),
            ],
        ));
    } else {
        let o = &db.single.ohgw;
        s.push(sec(
            "OVERHEAD SHIELD WIRE ASSEMBLIES (OHGW)",
            "SHIELD WIRE",
            vec![
                grp("OHGW Tangent (0-3°)", &o.tangent, n(0)),
                grp("OHGW Tension (4-60°)", &o.tension, n(1) + n(2)),
                grp("OHGW Deadend (61-90°)", &o.deadend, n(3)),
                grp("OHGW Single Deadend", &o.single_de, f64::from(sde)),
            ],
        ));
    }
    let ang = ["0-3°", "4-30°", "31-60°", "61-90°"];
    let poles = (0..4)
        .map(|i| {
            grp(
                &format!("Poles {}", ang[i]),
                &vec![item(&format!("Steel Pole, {} ({}), {mount_label}", p.pole_height, ang[i]), 1., "set")],
                n(i),
            )
        })
        .collect();
    s.push(sec("POLES & STRUCTURES", "POLES & STRUCTURES", poles));
    if ss_poles {
        let f = &db.single.foundations;
        s.push(sec(
            "POLE FOUNDATIONS (SELF-SUPPORT)",
            "POLES & STRUCTURES",
            vec![
                grp("Foundation for SSSP (0-3°)", &f.d03, n(0)),
                grp("Foundation for SSSP (4-30°)", &f.d430, n(1)),
                grp("Foundation for SSSP (31-60°)", &f.d3160, n(2)),
                grp("Foundation for SSSP (61-90°)", &f.d6190, n(3)),
            ],
        ));
    }
    if db_poles && c[1] + c[2] + c[3] > 0 {
        s.push(sec(
            "GUY & ANCHOR ASSEMBLIES (DIRECT BURIED)",
            "POLES & STRUCTURES",
            vec![
                grp("3-Down Guy, 4-30° poles", &db.single.guy3_down, n(1) * mult),
                grp("4-Down Guy, 31-60° poles", &db.single.guy4_down, n(2) * mult),
                grp("4-Down Guy, 61-90° poles (2 sets per pole)", &db.single.guy4_down, n(3) * 2. * mult),
            ],
        ));
    }
    if ss_poles {
        s.push(sec(
            "POLE GROUNDING ASSEMBLIES (SELF-SUPPORT)",
            "POLE GROUNDING",
            vec![grp(
                &format!("Pole Grounding Assembly, 2 sets per pole x {total} poles"),
                &vec![item("Pole Grounding Assembly, complete set", 2., "set")],
                f64::from(total),
            )],
        ));
    }
    let mut cond =
        vec![item(cond_label, cond_len as f64, "meters"), item(gnd_label, gnd_len as f64, "meters"), item(conn_label, cond_conn, "pcs")];
    if !opgw {
        cond.push(item("Ground Wire Connector, for 7/16\" Steel", gnd_conn, "pcs"));
    }
    s.push(sec("POWER CONDUCTORS & GROUND WIRE", "CONDUCTORS", vec![grp("Conductor & Ground Wire", &cond, 1.)]));
    s.push(sec(
        "TESTING & COMMISSIONING",
        "T&C",
        vec![grp(
            "T&C, 1 lot for the entire project",
            &vec![
                item("Clearing of Lines - Primary Lines", 1., "lot"),
                item("Testing & Commissioning - Primary Lines", 1., "lot"),
                item("Testing & Commissioning - Overhead Ground Cables & Assemblies", 1., "lot"),
            ],
            1.,
        )],
    ));

    let info = vec![
        ("Project", p.project.clone()),
        ("Voltage Level", p.voltage.clone()),
        ("Pole Configuration", format!("Steel Pole, {} - {mount_label}", p.pole_height)),
        ("Primary Conductor", cond_label.into()),
        ("Ground Wire", gnd_label.into()),
        ("Circuit Type", if double { "Double Circuit" } else { "Single Circuit" }.into()),
        ("Circuit Length", format!("{ckm:.3} km ({})", if p.ckm.is_some() { "user defined" } else { "from cumulative span" })),
    ];
    Ok(Plan { counts: c, info, sections: s, cond_len, gnd_len })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{Mode, run};
    fn params(c: Circuit, m: Mount, g: Ground) -> Params {
        Params {
            project: "T".into(),
            voltage: "69kV".into(),
            pole_height: "22m".into(),
            conductor: Conductor::Linnet,
            ground: g,
            circuit: c,
            mount: m,
            sde: 2,
            with_cost: false,
            ckm: None,
        }
    }
    #[test]
    fn database_loads_and_counts() {
        let o = run("wgs2utm".parse::<Mode>().unwrap(), "121.00,14.60\n121.01,14.60\n121.02,14.60\n121.02,14.61", 51, 0., 0.);
        let p = plan(&o, &params(Circuit::Single, Mount::Db, Ground::Ohgw)).unwrap();
        assert_eq!(p.counts.iter().sum::<u32>(), 4);
        let titles: Vec<_> = p.sections.iter().map(|s| s.title.as_str()).collect();
        assert!(titles.contains(&"GUY & ANCHOR ASSEMBLIES (DIRECT BURIED)") && !titles.contains(&"POLE FOUNDATIONS (SELF-SUPPORT)"));
        let d = plan(&o, &params(Circuit::Double, Mount::Ss, Ground::Opgw)).unwrap();
        assert!(d.sections.iter().any(|s| s.title == "OPGW ACCESSORIES") && d.cond_len == p.cond_len * 2);
    }
}
