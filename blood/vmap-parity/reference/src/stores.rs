// SPDX-License-Identifier: GPL-3.0-or-later
//! Whole packages on disk: `pack` writes synthetic ones with a script each, `run` plays a script.
use crate::{Case, Fail, Out, all, blob, p, w};
use forever_vmap::{Limits as RawLimits, RAW_MAGIC, RawM2, assembly, placement, query, store::{self, *}, vmo};
use std::{cell::RefCell, path::{Path, PathBuf}, rc::Rc};
#[derive(Clone)] struct Shared(Rc<RefCell<fs::RootedSource>>);
impl Source for Shared {
    fn read(&mut self, a: Artifact<'_>, out: &mut ReadBuffer<'_>) -> Result<Presence, SourceError> { self.0.borrow_mut().read(a, out) }
    fn verify_unchanged(&mut self) -> Result<(), SourceError> { self.0.borrow_mut().verify_unchanged() }
}
fn source_error(e: SourceError) -> Fail { match e { SourceError::Io => "io", SourceError::InputChanged => "changed", SourceError::Limit => "limit" } }
fn refuse(o: &mut Out, e: store::Error) {
    o.extend_from_slice(e.code().as_bytes());
    match e { store::Error::Source(e) => o.extend_from_slice(source_error(e).as_bytes()), store::Error::Assembly(e) => o.extend_from_slice(e.code().as_bytes()), store::Error::Model(e) => o.extend_from_slice(e.code().as_bytes()), store::Error::Query(e) => o.extend_from_slice(e.code().as_bytes()), _ => {} }
}
struct Script<'a> { d: &'a [u8], at: usize }
impl<'a> Script<'a> {
    fn n(&mut self) -> u32 { self.at += 4; w(self.d, self.at - 4) }
    fn u(&mut self) -> usize { self.n() as usize }
    fn text(&mut self) -> &'a str { let n = self.u(); self.at += n; std::str::from_utf8(&self.d[self.at - n..self.at]).unwrap() }
    fn point(&mut self) -> [f32; 3] { [self.n(), self.n(), self.n()].map(f32::from_bits) }
}
pub fn run(o: &mut Out, c: &Case, base: &Path) -> Result<(), Fail> {
    let mut s = Script { d: c.data, at: 0 };
    let root = base.join(s.text()); let bits = s.n();
    let mut l = store::Limits::default(); let (k, v) = (s.n(), s.u());
    match k { 0 => {} 1 => l.max_file_bytes = v, 2 => l.max_memory_bytes = v, 3 => l.max_maps = v, 4 => l.max_tiles = v, 5 => l.max_models = v, 6 => l.max_slots = v, 7 => l.max_references = v, 8 => l.max_parent_depth = v, 9 => l.max_load_bytes = v, _ => l.max_load_work = v as u64 }
    let mut f = fs::FsLimits::default(); let (k, v) = (s.n(), s.u());
    match k { 0 => {} 1 => f.max_metadata_bytes = v, 2 => f.max_entries = v, 3 => f.max_root_bytes = v, _ => f.max_verify_steps = v }
    let none = |v: u32| if v == u32::MAX { None } else { Some(v) };
    let parents = (0..s.u()).map(|_| MapParent { map_id: s.n(), parent: none(s.n()), cosmetic_parent: none(s.n()) }).collect::<Vec<_>>();
    let files = (0..s.u()).map(|_| s.text()).collect::<Vec<_>>();
    let source = Shared(Rc::new(RefCell::new(fs::RootedSource::new(&root, f).map_err(source_error)?)));
    let mut t = StaticStore::new(source.clone(), &parents, Options { load_path_only_models: bits & 1 != 0, enable_line_of_sight: bits & 2 == 0, enable_height: bits & 4 == 0 }, l).map_err(|e| e.code())?;
    for _ in 0..s.u() {
        let (op, map, x, y) = (s.n(), s.n(), s.n(), s.n()); let (a, b) = (s.point(), s.point()); let (far, flags) = (f32::from_bits(s.n()), s.n());
        let mut q = query::Budget::new(query::Limits { max_node_visits: if flags >> 8 & 255 == 0 { query::MAX_NODE_VISITS } else { (flags >> 8 & 255) as u64 }, max_triangle_tests: if flags >> 16 == 0 { query::MAX_TRIANGLE_TESTS } else { (flags >> 16) as u64 } }).unwrap();
        let (tx, ty) = (x as u16, y as u8);
        let done: Result<(), store::Error> = (|| {
            match op {
                0 => t.init_map(map)?,
                1 | 2 => {
                    let r = if op == 1 { Some(t.load_tile(map, tx, ty)?) } else { t.load_optional_tile(map, tx, ty)? };
                    match r { Some(r) => all(o, &[r.used_map_id, r.records as u32, r.references_added as u32, r.new_models as u32, r.repeated as u32]), None => o.extend_from_slice(b"none") }
                }
                3 => p(o, t.unload_tile(map, tx, ty)? as u32),
                4 => p(o, t.unload_map(map)? as u32),
                5 => {
                    let ray = query::Ray::new(a, b)?;
                    match t.intersect(map, &ray, far, if flags & 2 != 0 { query::Mode::Any } else { query::Mode::Nearest }, flags & 4 != 0, &mut q)? { None => p(o, 0), Some(h) => all(o, &[1, h.spawn_id(), h.slot(), h.hit().distance_bits(), h.hit().group_index(), h.hit().triangle_index()]) }
                }
                6 => p(o, if flags & 1 != 0 { t.line_of_sight_world(map, a, b, flags & 4 != 0, &mut q)? } else { t.line_of_sight_internal(map, a, b, flags & 4 != 0, &mut q)? } as u32),
                7 => match if flags & 1 != 0 { t.height_world(map, a, far, &mut q)? } else { t.height_internal(map, a, far, &mut q)? } { None => p(o, 0), Some(h) => all(o, &[1, h.to_bits()]) },
                8 => { let h = if flags & 1 != 0 { t.object_hit_world(map, a, b, far, &mut q)? } else { t.object_hit_internal(map, a, b, far, &mut q)? }; p(o, h.hit() as u32); all(o, &h.position_bits()) }
                9 => for m in t.loaded_models(map)? {
                    p(o, m.slot()); blob(o, &placement::encode(&[m.placement()], Default::default()).unwrap()); crate::vstats(o, m.geometry().stats());
                    for r in m.transform().inverse_rotation() { all(o, &r.map(f32::to_bits)) }
                },
                10 => t.verify_source()?,
                11 => {
                    p(o, t.effective_parent(map)?.unwrap_or(u32::MAX)); p(o, t.contains_map(map) as u32); p(o, t.is_declared(map) as u32);
                    if let Some(m) = t.map_stats(map) { all(o, &[m.primitive_slots, m.active_instances, m.tiles, m.tile_references].map(|v| v as u32)) }
                    for n in 0..5 { p(o, t.model_references(format!("m{n}").as_bytes()).map_or(u32::MAX, |v| v as u32)) }
                }
                _ => {
                    let at = root.join(files[x as usize % files.len()]);
                    if let Ok(mut b) = std::fs::read(&at) {
                        match y { 0 => std::fs::remove_file(&at).unwrap(), 1 => { b.push(0); std::fs::write(&at, b).unwrap() } 2 => std::fs::write(&at, b).unwrap(), _ => { b.pop(); std::fs::write(&at, b).unwrap() } }
                    } else if at.parent().unwrap().is_dir() { std::fs::write(&at, b"new").unwrap() }
                }
            }
            Ok(())
        })();
        if let Err(e) = done { refuse(o, e) }
        p(o, q.stats().node_visits as u32); p(o, q.stats().triangle_tests as u32);
        let v = t.stats(); all(o, &[v.maps, v.tiles, v.models, v.primitive_slots, v.active_instances, v.model_references, v.tile_references, v.resident_bytes, v.peak_bytes, v.source_reads as usize, v.source_bytes as usize, v.load_work as usize].map(|v| v as u32));
        let v = source.0.borrow().stats(); all(o, &[v.entries, v.resident_bytes, v.peak_bytes, v.read_calls as usize, v.read_bytes as usize, v.verify_calls as usize, v.verify_steps as usize].map(|v| v as u32));
    }
    Ok(())
}

struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 16 }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
    fn chance(&mut self, percent: u64) -> bool { self.below(100) < percent }
    fn real(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * (self.below(1 << 20) as f32 / 1048576.) }
    fn point(&mut self, z: f32) -> [f32; 3] { std::array::from_fn(|_| self.real(-z, z)) }
}
fn shape(r: &mut Dice) -> Vec<u8> {
    let (n, t) = (3 + r.below(9) as u32, 1 + r.below(12) as u32);
    let mut b = RAW_MAGIC.to_vec();
    all(&mut b, &[n, 1, 0, 1, 0, 0]); all(&mut b, &[-9f32, -9., -9., 9., 9., 9.].map(f32::to_bits)); p(&mut b, 0);
    b.extend_from_slice(b"GRP "); all(&mut b, &[8, 1, t * 3]); b.extend_from_slice(b"INDX"); all(&mut b, &[4 + t * 6, t * 3]);
    for _ in 0..t * 3 { p(&mut b, r.below(n as u64) as u32) }
    b.extend_from_slice(b"VERT"); all(&mut b, &[4 + n * 12, n]); for _ in 0..n { all(&mut b, &r.point(9.).map(f32::to_bits)) }
    vmo::convert_m2(&RawM2::parse(&b, RawLimits::default()).unwrap(), Default::default()).unwrap().into_bytes()
}
fn text(o: &mut Out, t: &str) { blob(o, t.as_bytes()) }
/// One package per case. The maps share placements, models and, sometimes, tiles of a parent.
pub fn pack(seed: u64, count: usize, dir: &Path, out: &Path) {
    let mut r = Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1); let mut cases = vec![];
    for case in 0..count {
        let name = format!("{case:05}"); let root = dir.join(&name); std::fs::create_dir_all(&root).unwrap();
        let mut files: Vec<String> = vec![]; let mut write = |at: &str, b: &[u8]| { let to: PathBuf = root.join(at); std::fs::create_dir_all(to.parent().unwrap()).unwrap(); std::fs::write(to, b).unwrap(); files.push(at.into()) };
        for i in 0..5 { if r.chance(94) { let mut b = shape(&mut r); if r.chance(2) { let at = r.below(b.len() as u64) as usize; b[at] ^= 1 << r.below(8) } write(&format!("m{i}.vmo"), &b) } }
        let ids = [1u32, 7, 530, 12345]; let maps = 1 + r.below(4) as usize;
        // Rows of the first map; the others take some of them as a parent's.
        let mut rows: Vec<(u32, u8, [f32; 3], usize)> = vec![]; let mut places = vec![]; let mut parents = vec![];
        let odd = r.chance(4);
        for m in 0..maps {
            let mine = if m == 0 || r.chance(30) { vec![] } else { rows.iter().filter(|_| r.chance(60)).map(|v| (v.0, v.1 | 2, v.2, v.3)).collect::<Vec<_>>() };
            let mut list = mine;
            for _ in 0..[0, 1, 2, 5, 9, 14][r.below(6) as usize] {
                let id = 100 * (m as u32 + 1) + list.len() as u32; let at = [r.real(0., 1100.), r.real(0., 1100.), r.real(-50., 50.)];
                list.push((id, [1, 1, 1, 1, 5][r.below(5) as usize], at, r.below(5) as usize));
            }
            if m == 0 { rows = list.clone() }
            let names = (0..5).map(|i| if odd && i == 4 { "a/b".into() } else { format!("m{i}") }).collect::<Vec<_>>();
            let records = list.iter().map(|v| {
                let mut b = vec![v.1, 0]; p(&mut b, v.0); all(&mut b, &v.2.map(f32::to_bits)); let turn = [(v.0 * 37 % 360) as f32, (v.0 % 3 * 45) as f32, 0.]; all(&mut b, &turn.map(f32::to_bits)); p(&mut b, 1f32.to_bits());
                all(&mut b, &[v.2[0] - 16., v.2[1] - 16., v.2[2] - 16., v.2[0] + 16., v.2[1] + 16., v.2[2] + 16.].map(f32::to_bits)); blob(&mut b, names[v.3].as_bytes()); b }).collect::<Vec<_>>().concat();
            let bin = placement::DirBin::parse(&records, Default::default()).unwrap(); let all_rows = bin.records().collect::<Vec<_>>();
            let id = ids[m]; let made = match assembly::build(id, &all_rows, Default::default()) { Ok(v) => v, Err(_) => assembly::build(id, &[], Default::default()).unwrap() };
            let damage = |r: &mut Dice, b: &[u8]| { let mut b = b.to_vec(); if r.chance(1) && !b.is_empty() { let at = r.below(b.len() as u64) as usize; b[at] ^= 1 << r.below(8) } b };
            if r.chance(97) { let b = damage(&mut r, made.tree_bytes()); write(&format!("{id:04}/{id:04}.vmtree"), &b) }
            for t in made.tiles() {
                let stem = format!("{id:04}/{id:04}_{:02}_{:02}.vmtile", t.x(), t.y());
                if r.chance(98) { let b = damage(&mut r, t.index_bytes()); write(&format!("{stem}idx"), &b) }
                if let Some(b) = t.payload() { if r.chance(98) { let b = damage(&mut r, b); write(&stem, &b) } }
                places.push((id, t.x(), t.y()));
            }
            for v in &list { places.push((id, v.2[0].to_bits(), v.2[1].to_bits())) }
            let up = if m == 0 { u32::MAX } else { ids[r.below(m as u64) as usize] };
            parents.push(match r.below(4) { 0 => [id, u32::MAX, up], 1 => [id, up, up], _ => [id, up, u32::MAX] });
        }
        if r.chance(3) { let i = r.below(maps as u64) as usize; parents[i] = [ids[i], [ids[i], 9, ids[maps - 1]][r.below(3) as usize], u32::MAX] }
        let mut s = vec![]; text(&mut s, &name); p(&mut s, (r.below(2) | if r.chance(5) { 2 } else { 0 } | if r.chance(5) { 4 } else { 0 }) as u32);
        let (mut k, mut v) = (0, 0u64);
        if r.chance(25) { k = 1 + r.below(10); v = [0, r.below(900), r.below(20000), r.below(4), r.below(7), r.below(6), r.below(40), r.below(40), r.below(4), r.below(9000), r.below(9000)][k as usize] }
        all(&mut s, &[k as u32, v as u32]);
        let (mut k, mut v) = (0, 0u64);
        if r.chance(6) { k = 1 + r.below(4); v = [0, r.below(12000), r.below(12), r.below(90), r.below(60)][k as usize] }
        all(&mut s, &[k as u32, v as u32]);
        p(&mut s, parents.len() as u32); for v in &parents { all(&mut s, v) }
        if files.is_empty() { files.push("m0.vmo".into()) }
        p(&mut s, files.len() as u32); for f in &files { text(&mut s, f) }
        let tiles = places.iter().filter(|v| v.1 < 64).copied().collect::<Vec<_>>(); let spots = places.iter().filter(|v| v.1 >= 64).copied().collect::<Vec<_>>();
        let n = 6 + r.below(30); p(&mut s, n as u32); let changes = r.chance(12);
        for i in 0..n {
            let op = if i < 3 || r.chance(35) { [1, 1, 2][r.below(3) as usize] } else { [0, 3, 3, 4, 5, 5, 5, 6, 6, 7, 7, 8, 8, 9, 10, 11, 12][r.below(17) as usize] };
            let op = if op == 12 && !changes { 9 } else { op };
            let (mut map, mut x, mut y) = (ids[r.below(4) as usize], r.below(3) as u32, r.below(3) as u32);
            if !tiles.is_empty() && r.chance(92) { (map, x, y) = tiles[r.below(tiles.len() as u64) as usize] }
            if r.chance(1) { x = 40000 }
            if op == 12 { x = r.next() as u32; y = r.below(4) as u32 }
            let mut a = r.point(1200.); if !spots.is_empty() && r.chance(95) { let v = spots[r.below(spots.len() as u64) as usize]; map = if op < 5 { map } else { v.0 }; a = [f32::from_bits(v.1), f32::from_bits(v.2), 0.] }
            let j = r.point(12.); a = [a[0] + j[0], a[1] + j[1], a[2] + 80. * j[2].signum()];
            let j = r.point(9.); let mut b = if op == 5 { [j[0] / 90., j[1] / 90., -j[2].signum()] } else { [a[0] + j[0], a[1] + j[1], -a[2]] };
            if r.chance(2) { b = a } if r.chance(1) { a[r.below(3) as usize] = f32::from_bits([0x7fc0_0000, 0x7f80_0000, 0x7f7f_ffff][r.below(3) as usize]) }
            let mut flags = r.below(8) as u32; if flags & 1 != 0 && (6..=8).contains(&op) { let m = WORLD_MIDPOINT; a = [m - a[0], m - a[1], a[2]]; b = [m - b[0], m - b[1], b[2]] }
            if r.chance(4) { flags |= ((1 + r.below(20)) << 8) as u32 } if r.chance(4) { flags |= ((1 + r.below(20)) << 16) as u32 }
            let far = if op == 8 { [0., -1., 1., -500., r.real(-90., 90.)][r.below(5) as usize] } else if r.chance(2) { [-1., f32::INFINITY, f32::NAN, 0.][r.below(4) as usize] } else { [500., 200., 60., r.real(0., 200.)][r.below(4) as usize] };
            all(&mut s, &[op, map, x, y]); all(&mut s, &a.map(f32::to_bits)); all(&mut s, &b.map(f32::to_bits)); all(&mut s, &[far.to_bits(), flags]);
        }
        all(&mut cases, &[s.len() as u32, 12, 0, 0, 0]); cases.extend_from_slice(&s);
    }
    std::fs::write(out, cases).unwrap();
}
