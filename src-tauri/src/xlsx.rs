//! Excel workbooks (rust_xlsxwriter): results, survey, and the multi-sheet BOQ.
use crate::boq::{Params, Plan, Section};
use crate::error::Result;
use crate::export::{V, columns};
use crate::geo::{Kind, Mode, Out};
use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Formula, Workbook, Worksheet};
use std::path::Path;

const NAVY: u32 = 0x1B2A4A;
const STEEL: u32 = 0x2D5F8A;
const BLUE: u32 = 0x4A86C8;
const LBLUE: u32 = 0xD6E9F8;
const GOLD: u32 = 0xF9F0D6;
const INPUT: u32 = 0xFFFDE7;

fn base() -> Format {
    Format::new().set_font_name("Arial").set_font_size(9).set_border(FormatBorder::Thin).set_border_color(Color::RGB(0xB8C8D8))
}
fn solid(bg: u32, fg: u32) -> Format {
    base().set_background_color(Color::RGB(bg)).set_font_color(Color::RGB(fg))
}
/// (background, text) colours per structure type.
fn tone(k: Kind) -> (u32, u32) {
    match k {
        Kind::Suspension => (0xE8F5E9, 0x1A5C2A),
        Kind::Tension => (0xE3F2FD, 0x0C3547),
        Kind::TensionHeavy => (0xFFF3E0, 0x7A3D0E),
        Kind::DeadEnd => (0xFFEBEE, 0x7A1B1B),
    }
}

pub fn table(out: &Out, mode: Mode, survey: bool, az: bool, path: &Path) -> Result<()> {
    let cols = columns(mode, survey);
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name(if survey { "Survey" } else { "Results" })?;
    let head = solid(NAVY, 0xFFFFFF).set_bold().set_align(FormatAlign::Center).set_text_wrap();
    let txt = base().set_align(FormatAlign::Center);
    let nf: Vec<Format> =
        (0..=7).map(|d| txt.clone().set_num_format(if d == 0 { "0".to_owned() } else { format!("0.{}", "0".repeat(d)) })).collect();
    for (c, col) in cols.iter().enumerate() {
        ws.write_with_format(0, c as u16, col.label, &head)?;
        ws.set_column_width(c as u16, col.w)?;
    }
    ws.set_row_height(0, 32)?;
    let type_col = cols.iter().position(|c| c.label == "Struct Type");
    for (r, p) in out.pts.iter().enumerate() {
        let (row, (bg, fg)) = (r as u32 + 1, tone(p.kind));
        for (c, col) in cols.iter().enumerate() {
            let cc = c as u16;
            match (col.get)(p, az) {
                V::S(s) if Some(c) == type_col => {
                    ws.write_with_format(row, cc, s, &solid(bg, fg).set_bold().set_align(FormatAlign::Center))?
                }
                V::S(s) => ws.write_with_format(row, cc, s, &txt)?,
                V::N(x, d) => ws.write_with_format(row, cc, x, &nf[d])?,
                V::None => ws.write_blank(row, cc, &txt)?,
            };
        }
    }
    ws.set_freeze_panes(1, 2)?;
    ws.autofilter(0, 0, out.pts.len() as u32, cols.len() as u16 - 1)?;
    if !survey {
        let s = wb.add_worksheet();
        s.set_name("Summary")?;
        s.set_column_width(0, 24)?;
        s.set_column_width(1, 20)?;
        let (k, v) = (solid(LBLUE, NAVY).set_bold(), base().set_align(FormatAlign::Right).set_num_format("#,##0.0"));
        let rows = [
            ("Towers", out.pts.len() as f64),
            ("Total length (m)", out.total),
            ("Longest span (m)", out.longest),
            ("Average span (m)", out.avg),
            ("Ruling span (m)", out.ruling),
            ("Max deflection (deg)", out.max_dev),
            ("Duplicates", out.dups as f64),
            ("Zone changes", out.zone_changes as f64),
            ("Rows skipped", out.errors.len() as f64),
        ];
        for (i, (label, val)) in rows.iter().enumerate() {
            s.write_with_format(i as u32, 0, *label, &k)?;
            s.write_with_format(i as u32, 1, *val, &v)?;
        }
        for (i, e) in out.errors.iter().enumerate() {
            s.write(rows.len() as u32 + 1 + i as u32, 0, e.as_str())?;
        }
    }
    wb.save(path)?;
    Ok(())
}

struct St {
    title: Format,
    sub: Format,
    info_l: Format,
    info_v: Format,
    sec: Format,
    group: Format,
    head: Format,
    txt: Format,
    name: Format,
    num: Format,
    num_b: Format,
    cost_in: Format,
    cost_tot: Format,
}

impl St {
    fn new() -> Self {
        let c = || base().set_align(FormatAlign::Center).set_align(FormatAlign::VerticalCenter);
        Self {
            title: solid(NAVY, 0xFFFFFF).set_bold().set_font_size(15).set_align(FormatAlign::Center),
            sub: solid(STEEL, 0xFFFFFF).set_align(FormatAlign::Center),
            info_l: solid(GOLD, NAVY).set_bold().set_indent(1),
            info_v: solid(GOLD, NAVY).set_indent(1),
            sec: solid(NAVY, 0xFFFFFF).set_bold().set_font_size(12).set_indent(1),
            group: solid(BLUE, 0xFFFFFF).set_bold().set_font_size(10).set_indent(1),
            head: solid(LBLUE, NAVY).set_bold().set_align(FormatAlign::Center).set_text_wrap(),
            txt: c(),
            name: base().set_text_wrap().set_indent(1),
            num: base().set_align(FormatAlign::Right).set_num_format("#,##0"),
            num_b: base().set_bold().set_align(FormatAlign::Right).set_num_format("#,##0").set_font_color(Color::RGB(NAVY)),
            cost_in: base().set_background_color(Color::RGB(INPUT)).set_num_format("#,##0.00"),
            cost_tot: base().set_align(FormatAlign::Right).set_num_format("#,##0.00"),
        }
    }
}

fn setup(ws: &mut Worksheet, cost: bool) -> Result<()> {
    for (i, w) in [6., 54., 10., 12., 10., 14., 14., 16.].iter().take(if cost { 8 } else { 6 }).enumerate() {
        ws.set_column_width(i as u16, *w)?;
    }
    Ok(())
}

fn title(ws: &mut Worksheet, t1: &str, t2: &str, last: u16, st: &St) -> Result<u32> {
    ws.merge_range(0, 0, 0, last, t1, &st.title)?;
    ws.set_row_height(0, 40)?;
    ws.merge_range(1, 0, 1, last, t2, &st.sub)?;
    ws.set_row_height(1, 20)?;
    Ok(3)
}

fn emit(ws: &mut Worksheet, r: &mut u32, sec: &Section, letter: Option<char>, cost: bool, last: u16, st: &St) -> Result<()> {
    let head = letter.map_or(sec.title.clone(), |l| format!("{l}.  {}", sec.title));
    ws.merge_range(*r, 0, *r, last, &head, &st.sec)?;
    ws.set_row_height(*r, 24)?;
    *r += 1;
    for g in &sec.groups {
        ws.merge_range(*r, 0, *r, last, &format!("{}  ({} set{})", g.title, g.sets, if g.sets == 1. { "" } else { "s" }), &st.group)?;
        *r += 1;
        let hdr = ["#", "Description", "Unit", "Qty / Set", "Sets", "Total Qty", "Unit Cost", "Total Cost"];
        for (c, h) in hdr.iter().take(last as usize + 1).enumerate() {
            ws.write_with_format(*r, c as u16, *h, &st.head)?;
        }
        ws.set_row_height(*r, 28)?;
        *r += 1;
        for (i, m) in g.items.iter().enumerate() {
            ws.write_with_format(*r, 0, (i + 1) as f64, &st.txt)?;
            ws.write_with_format(*r, 1, m.n.as_str(), &st.name)?;
            ws.write_with_format(*r, 2, m.u.as_str(), &st.txt)?;
            ws.write_with_format(*r, 3, m.q, &st.num)?;
            ws.write_with_format(*r, 4, g.sets, &st.num)?;
            ws.write_with_format(*r, 5, m.q * g.sets, &st.num_b)?;
            if cost {
                ws.write_blank(*r, 6, &st.cost_in)?;
                ws.write_formula_with_format(*r, 7, Formula::new(format!("IF(G{0}=\"\",\"\",F{0}*G{0})", *r + 1)), &st.cost_tot)?;
            }
            *r += 1;
        }
        *r += 1;
    }
    Ok(())
}

pub fn boq(plan: &Plan, p: &Params, path: &Path) -> Result<()> {
    let (cost, st) = (p.with_cost, St::new());
    let last: u16 = if cost { 7 } else { 5 };
    let mut wb = Workbook::new();
    let subtitle = format!(
        "Project: {}  |  {}  |  {}",
        p.project,
        p.voltage,
        if plan.info[5].1.starts_with("Double") { "Double Circuit" } else { "Single Circuit" }
    );
    {
        let ws = wb.add_worksheet();
        ws.set_name("SUMMARY")?;
        ws.set_tab_color(Color::RGB(NAVY));
        setup(ws, cost)?;
        let mut r = title(ws, "BILL OF QUANTITIES - CONSOLIDATED SUMMARY", &subtitle, last, &st)?;
        for (k, v) in &plan.info {
            ws.merge_range(r, 0, r, 1, k, &st.info_l)?;
            ws.merge_range(r, 2, r, last, v, &st.info_v)?;
            r += 1;
        }
        r += 1;
        ws.merge_range(r, 0, r, last, "STRUCTURE COUNT", &st.group)?;
        r += 1;
        let total: u32 = plan.counts.iter().sum();
        let kinds = [
            (Kind::Suspension, "Suspension / Post Type", "0-2°"),
            (Kind::Tension, "Tension", "3-30°"),
            (Kind::TensionHeavy, "Tension / Heavy Angle", "31-60°"),
            (Kind::DeadEnd, "Deadend / Anchor", "61-90° and line ends"),
        ];
        for (i, (k, lbl, range)) in kinds.iter().enumerate() {
            let (bg, fg) = tone(*k);
            let f = solid(bg, fg);
            ws.write_with_format(r, 0, "", &f)?;
            ws.write_with_format(r, 1, *lbl, &f.clone().set_bold().set_indent(1))?;
            ws.write_with_format(r, 2, *range, &f)?;
            ws.write_with_format(r, 3, f64::from(plan.counts[i]), &f.clone().set_num_format("#,##0"))?;
            ws.write_with_format(r, 4, format!("{:.1}%", f64::from(plan.counts[i]) * 100. / f64::from(total)), &f)?;
            r += 1;
        }
        r += 1;
        for (i, s) in plan.sections.iter().enumerate() {
            emit(ws, &mut r, s, Some((b'A' + i as u8) as char), cost, last, &st)?;
        }
    }
    let mut names: Vec<&str> = vec![];
    for s in &plan.sections {
        if !names.contains(&s.sheet) {
            names.push(s.sheet);
        }
    }
    for name in names {
        let ws = wb.add_worksheet();
        ws.set_name(name)?;
        setup(ws, cost)?;
        let mut r = title(ws, name, &subtitle, last, &st)?;
        for s in plan.sections.iter().filter(|s| s.sheet == name) {
            emit(ws, &mut r, s, None, cost, last, &st)?;
        }
        if name == "CONDUCTORS" {
            let note = format!(
                "Note: conductor = {} m and ground wire = {} m (circuit length x circuits x 3 phases x 1.2 allowance).",
                plan.cond_len, plan.gnd_len
            );
            ws.merge_range(r, 0, r, last, &note, &st.info_v)?;
        }
    }
    wb.save(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boq::{Circuit, Conductor, Ground, Mount};
    use crate::geo::run;

    fn sheets(path: &Path) -> Vec<String> {
        let z = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
        let mut v: Vec<String> = z
            .file_names()
            .filter_map(std::result::Result::ok)
            .map(|n| n.into_owned())
            .filter(|n| n.starts_with("xl/worksheets/sheet"))
            .collect();
        v.sort();
        v
    }

    #[test]
    fn writes_valid_workbooks() {
        let mode: Mode = "wgs2prs".parse().unwrap();
        let out = run(mode, "A: 121.00,14.60\nB: 121.01,14.60\nC: 121.02,14.60\n=cmd: 121.02,14.61", 51, 0., 0.);
        let dir = std::env::temp_dir();
        let (r, s, b) = (dir.join("tlt-r.xlsx"), dir.join("tlt-s.xlsx"), dir.join("tlt-b.xlsx"));
        table(&out, mode, false, false, &r).unwrap();
        table(&out, mode, true, true, &s).unwrap();
        let p = Params {
            project: "T".into(),
            voltage: "69kV".into(),
            pole_height: "22m".into(),
            conductor: Conductor::Condor,
            ground: Ground::Ohgw,
            circuit: Circuit::Single,
            mount: Mount::Both,
            sde: 1,
            with_cost: true,
            ckm: None,
        };
        boq(&crate::boq::plan(&out, &p).unwrap(), &p, &b).unwrap();
        assert_eq!(sheets(&r).len(), 2);
        assert_eq!(sheets(&s).len(), 1);
        assert!(sheets(&b).len() >= 6, "{:?}", sheets(&b));
        let csv = crate::export::csv(&out, &columns(mode, true), false);
        assert!(csv.starts_with('\u{feff}') && csv.contains("\"'=cmd\""));
        for f in [r, s, b] {
            std::fs::remove_file(f).ok();
        }
    }
}
