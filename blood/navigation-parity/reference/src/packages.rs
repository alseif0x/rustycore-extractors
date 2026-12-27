// SPDX-License-Identifier: GPL-3.0-or-later
//! Whole packages on disk: `pack` writes synthetic ones with a script each, `run` builds their navigation.
use crate::{Out, Words, shapes::{ground, shape}};
pub use crate::shapes::{Dice, all};
use forever_db2::{availability, terrain_sources::{self, DirectRecord, LiquidTypeFields}};
use forever_navigation::{inventory::{self, fs::{self, available::AvailableSelectedPackage, run::{self, *}}}, models::liquid::Table, offmesh, pipeline, recast::Slopes, tilebuilder::Coordinate};
use forever_vmap::{assembly, placement};
use std::path::Path;

struct Holed(Vec<u8>);
impl availability::Source for Holed {
    fn declared_bytes(&self) -> u64 { self.0.len() as u64 }
    fn range(&self, at: u64, n: usize) -> Result<&[u8], availability::Unavailable> { self.0.get(at as usize..at as usize + n).ok_or(availability::Unavailable) }
}
struct Keep<'a> { o: &'a mut Out, seen: u32, changes: Vec<(u32, usize, u32)>, files: Vec<String>, root: std::path::PathBuf }
pub fn disturb(at: &Path, how: u32) {
    if let Ok(mut b) = std::fs::read(at) {
        match how { 0 => std::fs::remove_file(at).unwrap(), 1 => { b.push(0); std::fs::write(at, b).unwrap() } 2 => std::fs::write(at, b).unwrap(), _ => { b.pop(); std::fs::write(at, b).unwrap() } }
    } else if at.parent().unwrap().is_dir() { std::fs::write(at, b"new").unwrap() }
}
impl Sink for Keep<'_> {
    type Error = ();
    fn emit(&mut self, e: Event<'_>) -> Result<(), ()> {
        match e {
            Event::Global { map_id, bytes } => { self.o.s("global"); self.o.u(map_id); self.o.b(bytes) }
            Event::Tile { map_id, tile, outcome } => {
                let o = &mut *self.o; o.s("tile"); o.u(map_id); o.u(tile.row.into()); o.u(tile.column.into());
                let s = match outcome { pipeline::Outcome::Empty { reason, statistics } => { o.u(1 + *reason as u32); statistics } pipeline::Outcome::Tile { bytes, statistics } => { o.u(0); o.b(bytes); statistics } };
                for v in s.terrain_origins { o.u(v.unwrap_or(u32::MAX)) }
                let t = s.terrain; for v in [t.reads, t.read_bytes, t.peak_source_capacity, t.found_files] { o.n(v) }
                match s.collision { None => o.u(u32::MAX), Some(c) => { o.u(c.used_map_id); for v in [c.records, c.references_added, c.new_models, c.repeated as usize] { o.n(v) } } }
                for v in s.geometry { o.n(v) } o.n(s.connections);
                let b = s.builder; o.u(b.subtiles.into()); o.u(b.nonempty_subtiles.into()); o.u(b.discarded_detail_faces); for v in [b.partial_triangulations, b.detail_center_fallbacks, b.unset_height_samples, b.work, b.heap_reservation as u64] { o.q(v) }
                o.n(s.save.links); o.n(s.save.snapped_endpoints); o.q(s.save.work); o.n(s.output_bytes);
            }
        }
        for (at, file, how) in &self.changes { if *at == self.seen { disturb(&self.root.join(&self.files[file % self.files.len()]), *how) } }
        self.seen += 1; Ok(())
    }
}
pub fn text(w: &mut Words) -> String { let n = w.n(); (0..n).map(|_| w.u() as u8 as char).collect() }
fn plan(o: &mut Out, p: &inventory::Plan, lists: &[fs::TileListIdentity], s: fs::Statistics) {
    let t = p.statistics(); for v in [t.direct_rows, t.unique_source_maps, t.discovered_maps, t.inventory_tiles, t.output_maps, t.output_tiles] { o.n(v) }
    for m in p.maps() {
        o.u(m.map_id()); o.u(m.root_map_id()); o.u(m.is_output() as u32); o.n(m.tile_count());
        for row in 0..64 { for column in 0..64 { let c = Coordinate { row, column }; if m.contains(c) { o.u(u32::from(row) << 16 | u32::from(column) << 8 | (m.terrain_contains(c) as u32) << 1 | m.collision_contains(c) as u32) } } }
        if let Some(v) = m.params() { o.p(v.origin); o.u(v.tile_width.to_bits()); o.u(v.max_tiles as u32); o.u(v.max_polys as u32) }
    }
    for v in p.parent_rows() { o.u(v.map_id); o.u(v.parent.unwrap_or(u32::MAX)); for a in p.ancestors(v.map_id).unwrap() { o.u(a) } }
    for l in lists { o.u(l.map_id); o.0.extend(l.sha256) }
    for v in [s.entries, s.tilelists, s.tilelist_bytes, s.descriptors, s.metadata_calls as usize] { o.n(v) }
}
fn end<E>(o: &mut Out, r: Result<Completed, Failure<E>>) {
    let p = match &r { Ok(c) => { o.s("done"); c.progress } Err(f) => { o.s(f.code()); f.progress } };
    for v in [p.maps, p.tiles, p.written_tiles, p.empty_tiles, p.output_bytes as usize] { o.n(v) }
}
pub fn run(w: &mut Words, o: &mut Out, base: &Path) -> Result<(), &'static str> {
    let root = base.join(text(w)); let build = w.u(); let one = w.u() != 0; let map = w.u(); let skip = w.u(); let profile = w.u();
    let kind = w.u(); let (row, column) = (w.u() as u8, w.u() as u8);
    let selection = match kind { 0 => Selection::All, 1 => Selection::Map(map), _ => Selection::Tile { map_id: map, tile: Coordinate { row, column } } };
    let options = run::Options { selection, big_base_unit: w.u() != 0, skip_liquids: w.u() != 0, slopes: Slopes { maximum: w.f(), non_steep: w.f() } };
    let (limit, value) = (w.u(), w.u());
    let k = w.n(); let liquids = (0..k).map(|_| DirectRecord { id: w.u(), fields: LiquidTypeFields { sound_bank: w.u() as u8, material_id: 0 } }).collect::<Vec<_>>();
    let k = w.n(); let links = (0..k).map(|_| offmesh::Source { map_id: w.u(), row: w.u(), column: w.u(), from: w.p(), to: w.p(), radius: w.f(), connection_flags: w.u() as u8, area: w.u() as u8, flags: w.u() as u16 }).collect::<Vec<_>>();
    let k = w.n(); let changes = (0..k).map(|_| (w.u(), w.n(), w.u())).collect::<Vec<_>>();
    let k = w.n(); let files = (0..k).map(|_| text(w)).collect::<Vec<_>>();
    let source = std::fs::read(root.join("map.db2")).unwrap();
    let types = Table::from_rows(&liquids, Default::default()).map_err(|e| e.code())?; for v in types.entries() { o.u(v.0); o.u(v.1.into()) }
    let (maps, vmaps) = (root.join("maps"), root.join("vmaps"));
    let mut keep = Keep { o, seen: 0, changes, files, root };
    let tweak = |l: &mut run::Limits| match limit { 1 => l.tiles = value as usize, 2 => l.output_bytes = value.into(), 3 => l.pipeline.builder.work = u64::from(value) * 1000, 4 => l.pipeline.save.work = value.into(), 5 => l.pipeline.heap_bytes = value as usize * 4, 6 => l.pipeline.models.models = value as usize, 7 => l.pipeline.terrain.read_bytes = value as usize, 8 => l.pipeline.compact.vertices = value as usize, _ => {} };
    if one {
        let rows = availability::read_navigation_maps_70450(&Holed(source)).map_err(|e| e.code())?;
        let mut p = if build == 70450 { AvailableSelectedPackage::open_70450(&maps, &vmaps, &rows, map, Default::default()) } else { AvailableSelectedPackage::open_schema_bound(&maps, &vmaps, &rows, map, Default::default(), build) }.map_err(|e| e.code())?;
        keep.o.s(p.plan().profile()); plan(keep.o, p.plan().inventory_plan(), p.tilelists(), p.statistics());
        let mut l = match profile { 0 => AvailableLimits::default(), 1 => AvailableLimits::all_available_v52(1, 4096).unwrap(), 2 => AvailableLimits::all_available_v53(1, 4096).unwrap(), 3 => AvailableLimits::all_available_v54(1, 4096).unwrap(), 4 => AvailableLimits::all_available_v55(1, 4096).unwrap(), 5 => AvailableLimits::all_available_v56(1, 4096).unwrap(), _ => AvailableLimits::all_available_v57(1, 4096).unwrap() };
        match limit { 9 => l.builder_work = u64::from(value) * 1000, 10 => l.save_work = value.into(), _ => tweak(&mut l.run) }
        let r = run::execute_available_selected(&mut p, types.types(), &links, options, l, &mut keep);
        if let Ok(c) = &r { keep.o.q(c.builder_work); keep.o.q(c.save_work); keep.o.q(c.completion.metadata_calls) }
        end(keep.o, r.map(|c| c.completion));
        keep.o.q(p.statistics().metadata_calls);
        keep.o.s(p.verify_unchanged().map_or_else(|e| e.code(), |_| "same"));
    } else {
        let rows = terrain_sources::read_navigation_maps(&source).map_err(|e| e.code())?;
        let o2 = inventory::Options { map: if skip & 8 != 0 { Some(map) } else { None }, skip_continents: skip & 1 != 0, skip_junk: skip & 2 != 0, skip_battlegrounds: skip & 4 != 0 };
        let mut p = fs::Package::open(&maps, &vmaps, &rows, build, o2, Default::default()).map_err(|e| e.code())?;
        plan(keep.o, p.plan(), p.tilelists(), p.statistics());
        let mut l = run::Limits::default(); tweak(&mut l);
        let r = run::execute(&mut p, types.types(), &links, options, l, &mut keep);
        if let Ok(c) = &r { keep.o.q(c.metadata_calls) }
        end(keep.o, r);
        keep.o.q(p.statistics().metadata_calls);
        keep.o.s(p.verify_unchanged().map_or_else(|e| e.code(), |_| "same"));
    }
    Ok(())
}

/// A Map table with its fields one after another. Section `hidden` is encrypted.
fn table(rows: &[(u32, [i32; 5])], copies: &[[u32; 2]], split: usize, hidden: bool) -> Vec<u8> {
    let sizes: Vec<(usize, usize)> = [4, 4, 4, 4, 4, 4].iter().map(|&n| (n, 1)).chain([(4, 2), (1, 1), (1, 1), (1, 1), (2, 1), (2, 1), (2, 1), (2, 1), (2, 1), (1, 1), (4, 1), (2, 1), (1, 1), (2, 1), (4, 1), (4, 1), (4, 1), (4, 1), (4, 1), (4, 3)]).collect();
    let mut at = vec![]; let mut size = 0; for (n, k) in &sizes { at.push(size); size += n * k } let rs = size.div_ceil(4) * 4;
    let parts: Vec<&[(u32, [i32; 5])]> = if split == 0 { vec![rows] } else { vec![&rows[..split], &rows[split..]] };
    let (lo, hi) = (rows.iter().map(|v| v.0).min().unwrap(), rows.iter().map(|v| v.0).max().unwrap());
    let mut b = vec![0u8; 136]; b[..4].copy_from_slice(b"WDC5"); b[4] = 5;
    all(&mut b, &[rows.len() as u32, 26, rs as u32, 0, 0xBD84_CD62, 0xD43A_FAC3, lo, hi, 2, 0, 26, size as u32, 0, 26 * 24, 0, 0, parts.len() as u32]);
    let mut from = b.len() + 40 * parts.len() + 26 * 28; let mut ids = vec![]; if hidden { all(&mut ids, &[0]) } from += ids.len(); let mut body = vec![];
    for (n, part) in parts.iter().enumerate() {
        let secret = hidden && n == parts.len() - 1; let c: &[[u32; 2]] = if n == 0 { copies } else { &[] };
        b.extend([if secret { 7u8 } else { 0 }; 8]); all(&mut b, &[from as u32, part.len() as u32, 0, 0, part.len() as u32 * 4, 0, 0, c.len() as u32]);
        let start = body.len();
        for (_, f) in *part { let mut v = vec![0u8; rs]; v[at[7]] = f[0] as u8; v[at[8]] = f[1] as u8; v[at[13]..at[13] + 2].copy_from_slice(&(f[2] as i16).to_le_bytes()); v[at[14]..at[14] + 2].copy_from_slice(&(f[3] as i16).to_le_bytes()); v[at[25]..at[25] + 4].copy_from_slice(&f[4].to_le_bytes()); body.extend(v) }
        for (id, _) in *part { all(&mut body, &[*id]) } for v in c { all(&mut body, v) }
        if secret { body[start..].fill(0) } from += body.len() - start;
    }
    b.extend([0u8; 26 * 4]); for (i, (n, k)) in sizes.iter().enumerate() { b.extend(((at[i] * 8) as u16).to_le_bytes()); b.extend(((n * k * 8) as u16).to_le_bytes()); all(&mut b, &[0; 5]) }
    b.extend(ids); b.extend(body); b
}
pub fn text_of(b: &mut Vec<u8>, t: &str) { all(b, &[t.len() as u32]); for c in t.bytes() { all(b, &[c.into()]) } }
pub fn pack(seed: u64, count: usize, dir: &Path, out: &Path) {
    let mut r = Dice::new(seed); let mut cases = vec![];
    for case in 0..count {
        let name = format!("{case:05}"); let root = dir.join(&name); let one = r.chance(50);
        let build = if one { r.pick(&[70450, 70450, 70900]) } else { r.pick(&[70205, 70170, 70450, 71000]) };
        for v in ["maps", "vmaps"] { std::fs::create_dir_all(root.join(v)).unwrap() }
        let mut files: Vec<String> = vec![]; let mut write = |at: &str, b: &[u8]| { let to = root.join(at); std::fs::create_dir_all(to.parent().unwrap()).unwrap(); std::fs::write(to, b).unwrap(); files.push(at.into()) };
        for i in 0..5 { if r.chance(98) { write(&format!("vmaps/m{i}.vmo"), &shape(&mut r)) } }
        let first = r.pick(&[0u32, 48, 562, 1]); let mut ids = vec![first, 530, 604, 2222]; ids.truncate(1 + r.below(4) as usize);
        let mut rows: Vec<(u32, [i32; 5])> = vec![]; let mut full = 2; let mut tiles = vec![];
        for (m, &id) in ids.iter().enumerate() {
            let up = if m == 0 || r.chance(40) { -1 } else { ids[r.below(m as u64) as usize] as i32 };
            if r.chance(5) { rows.push((id, [3, 3, -1, -1, 2])) }
            rows.push((id, [r.pick(&[0, 1, 3]), r.pick(&[0, 1, 3]), if r.chance(50) { up } else { -1 }, up, r.pick(&[0, 0, 2])]));
            if rows.last().unwrap().1[2] == -1 && r.chance(3) { rows.last_mut().unwrap().1[3] = r.pick(&[id as i32, 999, -5]) }
            // Terrain, then collision.
            let mut list = vec![b'0'; 4096]; let mut any = false;
            for row in 0..3u8 { for column in 0..3u8 {
                if !r.chance(if m == 0 { 25 } else { 15 }) { continue }
                let whole = full > 0 && r.chance(30); if whole { full -= 1 }
                if r.chance(99) { let mut b = ground(&mut r, build, whole); if r.chance(1) { let at = r.below(b.len() as u64) as usize; b[at] ^= 1 << r.below(8) } write(&format!("maps/{id:04}_{row:02}_{column:02}.map"), &b) }
                if r.chance(98) { list[4095 - (usize::from(row) * 64 + usize::from(column))] = b'1'; any = true; tiles.push((id, row, column)) }
            } }
            if any || r.chance(60) { let mut b = b"MAPS".to_vec(); all(&mut b, &[10, build]); b.extend(&list); if r.chance(1) { b.pop(); } write(&format!("maps/{id:04}.tilelist"), &b) }
            if r.chance(20) { continue }
            let records = (0..r.pick(&[0, 1, 2, 4])).map(|i| {
                let near = tiles.last().filter(|_| r.chance(70)).copied(); let spot = |r: &mut Dice, t: Option<u8>| match t { Some(t) => (f32::from(t) + r.real(0.1, 0.9)) * 533.3333, None => r.real(0., 1500.) };
                let at = [spot(&mut r, near.map(|t| t.1)), spot(&mut r, near.map(|t| t.2)), r.real(-20., 40.)]; let mut b = vec![r.pick(&[1u8, 1, 1, 5]), 0];
                all(&mut b, &[(m as u32 + 1) * 100 + i]); all(&mut b, &at.map(f32::to_bits)); all(&mut b, &[r.real(0., 360.), r.pick(&[0., 0., 20., 90.]), 0.].map(f32::to_bits)); all(&mut b, &[r.pick(&[1f32, 1., 0.5, 2.]).to_bits()]);
                all(&mut b, &[at[0] - 60., at[1] - 60., at[2] - 60., at[0] + 60., at[1] + 60., at[2] + 60.].map(f32::to_bits)); let n = format!("m{}", r.below(5)); all(&mut b, &[n.len() as u32]); b.extend(n.bytes()); b }).collect::<Vec<_>>().concat();
            let bin = placement::DirBin::parse(&records, Default::default()).unwrap(); let made = assembly::build(id, &bin.records().collect::<Vec<_>>(), Default::default()).unwrap();
            if r.chance(97) { write(&format!("vmaps/{id:04}/{id:04}.vmtree"), made.tree_bytes()) }
            for t in made.tiles() { let stem = format!("vmaps/{id:04}/{id:04}_{:02}_{:02}.vmtile", t.x(), t.y()); if r.chance(99) { write(&format!("{stem}idx"), t.index_bytes()) } if let Some(b) = t.payload() { write(&stem, b); tiles.push((id, t.x() as u8, t.y() as u8)) } }
        }
        if r.chance(2) { let v = r.pick(&["maps/junk.tilelist", "maps/0777.tilelist", "vmaps/99999", "vmaps/0530/zz.vmtile", "maps/other.txt", "vmaps/0530/0530_99_00.vmtile"]); write(v, b"x") }
        let hidden = one && r.chance(30); let split = if hidden || r.chance(20) { rows.len() - usize::from(rows.len() > 1 && r.chance(30)) } else { 0 };
        let copies = if r.chance(15) { vec![[r.pick(&[7u32, 800]), ids[0]]] } else { vec![] };
        write("map.db2", &table(&rows, &copies, split, hidden)); files.pop();
        let (map, row, column) = if tiles.is_empty() || r.chance(3) { (r.pick(&[7, 530, 0, 800]), 1, 1) } else { tiles[r.below(tiles.len() as u64) as usize] };
        let mut s = vec![]; text_of(&mut s, &name);
        all(&mut s, &[build, one as u32, map, if r.chance(40) { r.below(16) as u32 } else { 0 }, r.below(7) as u32]);
        all(&mut s, &[if one && r.chance(98) { 1 + r.below(2) as u32 } else { r.below(3) as u32 }, row.into(), column.into(), r.chance(75) as u32, r.chance(15) as u32]);
        all(&mut s, &r.pick(&[[55f32, 55.], [55., 55.], [70., 50.], [80., 20.]]).map(f32::to_bits)); if r.chance(1) { let k = s.len(); s[k - 4..].copy_from_slice(&f32::NAN.to_le_bytes()) }
        let limit = if r.chance(18) { 1 + r.below(10) as u32 } else { 0 };
        all(&mut s, &[limit, [0, r.below(4), r.below(200_000), r.below(400_000), r.below(3000), r.below(134_217_728), r.below(3), r.below(300_000), r.below(40_000), r.below(400_000), r.below(3000)][limit as usize] as u32]);
        let k = 5; all(&mut s, &[k]); for i in 0..k { all(&mut s, &[if i == 4 { r.pick(&[1, 20]) } else { i + 1 }, if r.chance(99) { r.below(9) as u32 } else { 31 }]) }
        let k = r.pick(&[0, 0, 1, 4]); all(&mut s, &[k]);
        for _ in 0..k { let p = [(32. - f32::from(row) - r.real(0., 1.)) * 533.3333, (32. - f32::from(column) - r.real(0., 1.)) * 533.3333, r.real(-20., 30.)]; let q = [p[0] + r.real(-20., 20.), p[1] + r.real(-20., 20.), p[2] + 1.]; all(&mut s, &[map, row.into(), column.into()]); all(&mut s, &p.map(f32::to_bits)); all(&mut s, &q.map(f32::to_bits)); all(&mut s, &[2f32.to_bits(), r.below(2) as u32, r.below(20) as u32, r.below(99) as u32]) }
        let k = if r.chance(12) { 1 } else { 0 }; all(&mut s, &[k]); for _ in 0..k { all(&mut s, &[r.below(4) as u32, r.below(1 << 20) as u32, r.below(4) as u32]) }
        if files.is_empty() { files.push("maps/x".into()) } all(&mut s, &[files.len() as u32]); for f in &files { text_of(&mut s, f) }
        all(&mut cases, &[s.len() as u32 / 4]); cases.extend(s);
    }
    std::fs::write(out, cases).unwrap();
}
