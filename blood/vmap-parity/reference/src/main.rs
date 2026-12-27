// SPDX-License-Identifier: GPL-3.0-or-later
//! Runs the synthetic cases through the Rust crate. main.blood writes the same layout.
use forever_vmap::{M2Collision, RawM2, bih, vmo, wmo::{self, doodads, liquid::LiquidLookup, raw}};
mod places;
mod stores;
type Out = Vec<u8>;
type Fail = &'static str;
fn p(o: &mut Out, v: u32) { o.extend_from_slice(&v.to_le_bytes()) }
fn all(o: &mut Out, v: &[u32]) { for x in v { p(o, *x) } }
fn blob(o: &mut Out, b: &[u8]) { p(o, b.len() as u32); o.extend_from_slice(b) }
fn w(d: &[u8], at: usize) -> u32 { u32::from_le_bytes(d[at..at + 4].try_into().unwrap()) }

/// Both lookup tables come from one number of the case.
struct Table(u32);
impl LiquidLookup for Table {
    fn material_id(&self, t: u32) -> Option<u8> { if (t ^ self.0) % 5 == 0 { None } else { Some((t.wrapping_mul(7) ^ self.0) as u8) } }
    fn material_flags(&self, m: u8) -> Option<u32> { if (m as u32 ^ self.0) % 7 == 0 { None } else { Some(m as u32 ^ (self.0 >> 3)) } }
}
struct Case<'a> { op: u32, arg: u32, memory: usize, changes: &'a [u8], data: &'a [u8] }

fn change(b: &[u8], c: &Case) -> Vec<u8> {
    let mut v = b.to_vec();
    for m in c.changes.chunks(8) {
        if v.is_empty() { break }
        let at = w(m, 0) as usize; let value = w(m, 4);
        match value >> 24 {
            0 => { let n = v.len(); v[at % n] = value as u8 }
            1 => { let n = v.len(); v.truncate(at % n) }
            2 => v.push(value as u8),
            // A float or index replaced as a whole.
            k => { let n = v.len() / 4; if n != 0 { let a = at % n * 4; let x = match k { 3 => 0x7f80_0000, 4 => 0xff80_0000, 5 => 0x7fc0_0000, 6 => 0x8000_0000, 7 => value & 0xffff, _ => w(&v, a).wrapping_add(value & 7).wrapping_sub(3) }; v[a..a + 4].copy_from_slice(&x.to_le_bytes()) } }
        }
    }
    v
}
fn vlimits(c: &Case) -> vmo::Limits { let mut l = vmo::Limits::default(); if c.memory != 0 { l.max_memory_bytes = c.memory } l }
fn blimits(c: &Case) -> bih::Limits { let mut l = bih::Limits::default(); if c.memory != 0 { l.max_memory_bytes = c.memory } l }
fn vstats(o: &mut Out, s: vmo::Stats) { all(o, &[s.groups, s.vertices, s.triangles, s.liquid_groups, s.bytes, s.resident_bytes, s.peak_bytes, s.build_work as usize].map(|v| v as u32)) }
fn bview(o: &mut Out, v: &bih::View) {
    let s = v.stats();
    all(o, &[s.primitive_count, s.tree_words, s.node_count, s.max_depth, s.validation_peak_bytes].map(|v| v as u32));
    all(o, &v.bounds_bits());
    for x in v.tree_words() { p(o, x) }
    for x in v.objects() { p(o, x) }
}
fn read(o: &mut Out, b: &[u8], c: &Case) -> Result<(), Fail> {
    let v = vmo::View::parse(b, vlimits(c)).map_err(|e| e.code())?;
    vstats(o, v.stats()); p(o, v.flags()); p(o, v.root_wmo_id());
    for g in v.groups() {
        all(o, &g.bounds_bits()); p(o, g.flags()); p(o, g.group_wmo_id());
        for i in 0..g.vertex_count() { all(o, &g.vertex_bits(i).unwrap()) }
        for i in 0..g.triangle_count() { all(o, &g.triangle(i).unwrap()) }
        if let Some(t) = g.mesh_bih() { bview(o, t) }
        if let Some(l) = g.liquid() { all(o, &l.dimensions()); all(o, &l.corner_bits()); p(o, l.type_id()); for i in 0..l.height_count() { p(o, l.height_bits(i).unwrap()) } blob(o, l.tiles()) }
    }
    if let Some(t) = v.group_bih() { bview(o, t) }
    Ok(())
}
/// The model, then the same bytes with the case's changes read back.
fn model(o: &mut Out, m: Result<vmo::Model, vmo::Error>, c: &Case) -> Result<(), Fail> {
    let m = m.map_err(|e| e.code())?;
    blob(o, m.bytes()); vstats(o, m.stats());
    read(o, &change(m.bytes(), c), c)
}
fn run(o: &mut Out, c: &Case, base: &std::path::Path) -> Result<(), Fail> {
    match c.op {
        0 => {
            let Some(m) = M2Collision::parse(c.data, Default::default()).map_err(|e| e.code())? else { o.extend_from_slice(b"none"); return Ok(()) };
            p(o, m.header_offset() as u32);
            let raw = m.write_raw(if c.arg == 0 { forever_vmap::MAX_RAW_BYTES } else { c.arg as usize }).map_err(|e| e.code())?;
            blob(o, &raw);
            let r = RawM2::parse(&raw, Default::default()).map_err(|e| e.code())?;
            model(o, vmo::convert_m2(&r, vlimits(c)), c)
        }
        1 => {
            let m = M2Collision::parse(c.data, Default::default()).map_err(|e| e.code())?.ok_or("none")?;
            let raw = change(&m.write_raw(forever_vmap::MAX_RAW_BYTES).map_err(|e| e.code())?, c);
            let r = RawM2::parse(&raw, Default::default()).map_err(|e| e.code())?;
            blob(o, vmo::convert_m2(&r, vlimits(c)).map_err(|e| e.code())?.bytes()); Ok(())
        }
        7 => places::object_file(o, c), 8 => places::numbers(o, c), 9 => places::map(o, c), 10 => places::model_lists(o, c), 11 => places::rays(o, c), 12 => stores::run(o, c, base),
        2 | 3 | 6 => {
            let mut at = 0; let mut parts = vec![];
            while at < c.data.len() { let n = w(c.data, at) as usize; parts.push(&c.data[at + 4..at + 4 + n]); at += 4 + n }
            let e = |e: wmo::Error| e.code();
            let root = wmo::Root::parse(parts[0], Default::default()).map_err(e)?;
            let groups = parts[1..].iter().map(|b| wmo::Group::parse(b, Default::default())).collect::<Result<Vec<_>, _>>().map_err(e)?;
            let ids = root.detailed_group_ids().collect::<Vec<_>>();
            let inputs = groups.iter().enumerate().map(|(i, group)| wmo::GroupInput { file_data_id: ids.get(i).copied().unwrap_or(1), group }).collect::<Vec<_>>();
            if c.op == 6 {
                let mut names = vec![];
                for (i, r) in doodads::requests(&root).enumerate() {
                    p(o, r.name_index);
                    match r.target { doodads::Target::FileDataId(v) => p(o, v), doodads::Target::Name(v) => blob(o, v) }
                    if c.arg >> (i % 24) & 1 != 0 { names.push(r.name_index) }
                }
                if c.arg >> 28 == 0 { names.push(c.arg & 63) }
                let mut l = wmo::Limits::default(); if c.memory != 0 { l.max_projection_bytes = c.memory }
                let s = doodads::resolve(&root, &inputs, &names, l).map_err(e)?;
                p(o, s.resident_bytes() as u32); p(o, s.outcome(false) as u32); p(o, s.outcome(true) as u32);
                for k in 0..4 { for r in s.set_references(k) { p(o, r.set_index as u32); p(o, r.reference as u32) } p(o, 0xffff_ffff) }
                return Ok(());
            }
            let mut l = raw::ConversionLimits::default(); if c.memory != 0 { l.max_memory_bytes = c.memory }
            let Some(m) = raw::convert(&root, &inputs, &Table(c.arg), l).map_err(e)? else { o.extend_from_slice(b"none"); return Ok(()) };
            blob(o, m.bytes()); p(o, m.group_count()); p(o, m.triangle_count());
            let bytes = if c.op == 3 { change(m.bytes(), c) } else { m.bytes().to_vec() };
            let r = raw::RawWmo::parse(&bytes, Default::default()).map_err(e)?;
            let out = vmo::convert_wmo(&r, vlimits(c));
            if c.op == 3 { blob(o, out.map_err(|e| e.code())?.bytes()); Ok(()) } else { model(o, out, c) }
        }
        _ => {
            let boxes = c.data.chunks_exact(24).map(|b| bih::Bounds::from_bits(std::array::from_fn(|i| w(b, i * 4)))).collect::<Result<Vec<_>, _>>().map_err(|e| e.code())?;
            let mut l = blimits(c); if c.arg >> 8 != 0 { l.max_work = (c.arg >> 8) as u64 }
            let t = bih::build(&boxes, c.arg & 255, l).map_err(|e| e.code())?;
            let s = t.stats();
            blob(o, t.bytes()); all(o, &[s.primitive_count, s.tree_words, s.node_count, s.max_depth, s.build_work as usize, s.resident_bytes, s.peak_bytes].map(|v| v as u32));
            bview(o, &bih::View::parse_intrinsic(&change(t.bytes(), c), blimits(c)).map_err(|e| e.code())?); Ok(())
        }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    // pack SEED COUNT NEW_DIR CASES, or CASES OUTPUT [PACKAGES]
    if a[1] == "pack" { return stores::pack(a[2].parse().unwrap(), a[3].parse().unwrap(), a[4].as_ref(), a[5].as_ref()) }
    let base = std::path::Path::new(a.get(3).map_or("", |v| v));
    let d = std::fs::read(&a[1]).unwrap();
    let mut o = vec![]; let mut at = 0;
    while at < d.len() {
        let (n, k) = (w(&d, at) as usize, w(&d, at + 16) as usize * 8);
        let body = at + 20 + k;
        let c = Case { op: w(&d, at + 4), arg: w(&d, at + 8), memory: w(&d, at + 12) as usize, changes: &d[at + 20..body], data: &d[body..body + n] };
        // Output before a failure stays, so every stage is compared.
        match run(&mut o, &c, base) { Ok(()) => o.extend_from_slice(b"ok\n"), Err(e) => { o.extend_from_slice(e.as_bytes()); o.push(b'\n') } }
        at = body + n;
        o.extend_from_slice(format!("#{at}\n").as_bytes());
    }
    std::fs::write(&a[2], o).unwrap();
}
