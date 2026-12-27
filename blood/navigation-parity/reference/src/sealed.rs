// SPDX-License-Identifier: GPL-3.0-or-later
//! Finished packages: `pack` writes sound and damaged ones, `run` parses and verifies them.
use crate::{Out, Words, packages::{Dice, all, text, text_of}};
use forever_casc::{Locale, integrity, package::{self, Component, Context, Run, Summary}};
use forever_navigation::{mmap, offmesh, package_v23 as v23, package_v56 as v56, package_v57 as v57, tilebuilder::Coordinate};
use std::path::Path;

fn blob(w: &mut Words) -> Vec<u8> { let n = w.n(); let v = (0..n.div_ceil(4)).flat_map(|_| w.u().to_le_bytes()).collect::<Vec<_>>(); v[..n].to_vec() }
fn code<T, E: Into<v23::Error>>(r: Result<T, E>) -> Result<T, &'static str> { r.map_err(|e| e.into().code()) }
fn tiles(o: &mut Out, t: &[v23::TileOutput]) { o.n(t.len()); for t in t { o.u(t.tile.row.into()); o.u(t.tile.column.into()); o.u(t.written.into()); o.q(t.bytes); o.0.extend(t.sha256) } }
pub fn run(w: &mut Words, o: &mut Out, base: &Path) -> Result<(), &'static str> {
    match w.u() {
        0 => {
            let kind = w.u(); let b = blob(w);
            o.b(&match kind { 0 => code(code(v23::Coverage::parse(&b))?.render()), 1 => code(code(v56::Coverage56::parse(&b))?.render()), _ => code(code(v57::Coverage57::parse(&b))?.render()) }?);
        }
        1 => {
            let k = w.n(); let closure = (0..k).map(|_| v23::ClosureMap { id: w.u(), root: w.u(), parent: Some(w.u()).filter(|&v| v != u32::MAX), cosmetic_parent: Some(w.u()).filter(|&v| v != u32::MAX), wdt_file_data_id: 1, output: false, is_parent: false, tiles: 0 }).collect::<Vec<_>>();
            let d = code(v23::closure_depths(&closure))?; for c in closure { o.u(d[&c.id]) }
        }
        _ => {
            let kind = w.u(); let name = text(w); let map = w.u(); let locale = if w.u() == 0 { Locale::EnUs } else { Locale::EsEs }; let plan = [w.u() as u8; 32];
            let how = w.u(); let line = text(w); let context = if how == 0 { None } else { Some(Context::parse(&line).unwrap()) };
            let read = w.u() != 0; let l = v23::ReadLimits { max_requested_tiles: w.n(), max_batch_bytes: w.n(), max_file_bytes: w.n() };
            let k = w.n(); let asked = (0..k).map(|_| Coordinate { row: w.u() as u8, column: w.u() as u8 }).collect::<Vec<_>>();
            let root = base.join(name);
            macro_rules! go { ($m:ident, $t:expr) => {{
                let e = $m::Expected { selected_map: map, locale, plan_sha256: plan, context };
                if read {
                    let b = code($m::read_batch(&root, e, &asked, l))?;
                    o.s(&b.summary().json()); tiles(o, $t(b.coverage(), map)); o.b(b.global_bytes());
                    for t in b.tiles() { o.u(t.tile().row.into()); match t.bytes() { None => o.u(u32::MAX), Some(b) => o.b(b) } }
                } else { let v = code($m::verify(&root, e))?; o.s(&v.summary().json()); tiles(o, $t(v.coverage(), map)) }
            }} }
            match kind { 0 => go!(v23, |c: &v23::Coverage, _| c.tiles.clone().leak() as &[_]), 1 => go!(v56, |c: &v56::Coverage56, m| pick(&c.outputs, |v| v.map == m, |v| &v.tiles)), _ => go!(v57, |c: &v57::Coverage57, m| pick(&c.outputs, |v| v.map == m, |v| &v.tiles)) }
        }
    }
    Ok(())
}
fn pick<T>(v: &[T], f: impl Fn(&T) -> bool, g: impl Fn(&T) -> &Vec<v23::TileOutput>) -> &'static [v23::TileOutput] { g(v.iter().find(|x| f(x)).unwrap()).clone().leak() }

fn global(r: &mut Dice, map: u32) -> Vec<u8> {
    let s = if r.chance(2) { vec![offmesh::Source { map_id: map, row: 1, column: 1, from: [0.; 3], to: [1.; 3], radius: 1., connection_flags: 0, area: 1, flags: 1 }] } else { vec![] };
    mmap::encode_global(map, mmap::Params { origin: [r.real(-9., 9.), 0., 0.], tile_width: 1., tile_height: 1., max_tiles: 4096, max_polys: i32::MIN }, &s, mmap::Limits::default()).unwrap()
}
fn tile(r: &mut Dice) -> Vec<u8> {
    let (vertices, polygons, links, details, points) = (1 + r.below(4) as usize, 1 + r.below(3) as usize, r.below(3) as usize, r.below(3) as usize, r.below(5) as usize);
    let mut p = vec![0u8; 100 + vertices * 12 + polygons * 32 + links * 16 + details * 12 + points * 12];
    for (at, v) in [(0, 0x444e_4156u32), (4, 7), (24, polygons as u32), (28, vertices as u32), (32, links as u32), (36, details as u32), (40, points as u32), (76, (-5f32).to_bits()), (88, 7f32.to_bits())] { p[at..at + 4].copy_from_slice(&v.to_le_bytes()) }
    for (start, n) in [(100, vertices), (100 + vertices * 12 + polygons * 32 + links * 16 + details * 12, points)] { for i in 0..n { let h = r.real(-5., 7.); p[start + i * 12 + 4..start + i * 12 + 8].copy_from_slice(&h.to_le_bytes()) } }
    if r.chance(3) { let at = r.pick(&[76, 88, 104, p.len() - 8]); let v = r.pick(&[f32::NAN, f32::INFINITY, 7.001, -9., 0.]); p[at..at + 4].copy_from_slice(&v.to_le_bytes()) }
    let mut b = vec![]; all(&mut b, &[mmap::MAGIC, 7, mmap::VERSION, p.len() as u32, r.below(2) as u32]); b.extend(p);
    if r.chance(1) { let at = r.below(60) as usize; b[at] ^= 1 << r.below(8) } b
}
fn fact(tile: Coordinate, b: Option<&[u8]>) -> v23::TileOutput { v23::TileOutput { tile, written: b.is_some(), bytes: b.map_or(0, |b| b.len() as u64), sha256: b.map_or([0; 32], integrity::digest) } }
type Files = Vec<(String, Vec<u8>)>;
fn some_tiles(r: &mut Dice, map: u32, files: &mut Files) -> Vec<v23::TileOutput> {
    let mut at = (0..r.below(6)).map(|_| (r.pick(&[0u8, 1, 9, 63]), r.pick(&[0u8, 2, 10, 63]))).collect::<Vec<_>>(); at.sort(); at.dedup();
    at.into_iter().map(|(row, column)| { let c = Coordinate { row, column }; if r.chance(25) { fact(c, None) } else { let b = tile(r); let f = fact(c, Some(&b)); files.push((mmap::tile_path(map, row, column).unwrap(), b)); f } }).collect()
}
fn context(r: &mut Dice, build: u32, components: u8, locale: Locale) -> Context { Context { build, locale, source_sha256: [1 + r.below(9) as u8; 32], plan_sha256: [3; 32], producer_sha256: [4; 32], components } }

fn first(r: &mut Dice, locale: Locale) -> (Files, u32) {
    let map = r.pick(&[0u32, 1, 530, 2222, 12345]); let mut files = vec![]; let t = some_tiles(r, map, &mut files); let g = global(r, map);
    let mut ids = vec![map]; if r.chance(50) { ids.push(1500) } if r.chance(40) { ids.push(9) } ids.sort(); ids.dedup(); let root = r.pick(&ids);
    let chain: Vec<u32> = std::iter::once(root).chain(ids.iter().copied().filter(|&v| v != root)).collect();
    let closure = ids.iter().map(|&id| { let i = chain.iter().position(|&v| v == id).unwrap(); let up = if i == 0 { None } else { Some(chain[i - 1]) }; let both = r.chance(50); v23::ClosureMap { id, root, parent: up.filter(|_| both), cosmetic_parent: up, wdt_file_data_id: 5, output: id == map, is_parent: i + 1 < chain.len(), tiles: if id == map { t.len() } else { 3 } } }).collect::<Vec<_>>();
    let (c8, c16) = (context(r, 70450, 8, locale), context(r, 70450, 16, locale)); let source = [7; 32]; let of = |c: Context| v23::PackageIdentity { context: Context { source_sha256: source, ..c }, plan_sha256: [3; 32], files: 4, bytes: 99, inventory_sha256: [8; 32], coverage_sha256: [9; 32] };
    let whole = r.chance(50); let rows = r.below(9) as usize; let copies = r.below(3) as usize;
    let identity = v23::SourceIdentity { selected_map: map, build: 70450, locale: locale.name().into(), plan_sha256: [3; 32], producer_sha256: [4; 32], current_source_sha256: source,
        map: v23::MapSnapshot { file_data_id: 1349477, declared_bytes: 5000, available_bytes: if whole { 5000 } else { 4000 }, full_ckey_verified: whole, encoded_key_authenticated: !whole || r.chance(50), range_count: 1 + r.below(5) as usize, section_count: 1 + r.below(16) as usize, declared_direct_rows: rows + 1, declared_copy_pairs: copies, direct_rows: rows, copy_pairs: copies, terrain_materialized_rows: rows, vmap_materialized_rows: rows + copies, decoded_sha256: [5; 32], snapshot_sha256: [6; 32] },
        terrain_maps: closure.iter().map(|c| v23::TerrainMap { id: c.id, loaded: true, known_present: 2, converted: 2, missing_root_adts: 0 }).collect(), closure,
        liquid: v23::LiquidSnapshot { file_data_id: 1371380, bytes: 88, direct_rows: 4, copy_pairs: 0, sha256: [2; 32] }, terrain: of(c8), vmap: of(c16) };
    let digest = integrity::digest(identity.render().unwrap().as_bytes()); let bytes = t.iter().map(|t| t.bytes).sum::<u64>() + g.len() as u64; let written = t.iter().filter(|t| t.written).count();
    let c = v23::Coverage { context: Context { source_sha256: digest, ..context(r, 70450, 32, locale) }, identity, global_bytes: g.len() as u64, global_sha256: integrity::digest(&g), maps: 1, written_tiles: written, empty_tiles: t.len() - written, tiles: t, output_bytes: bytes, builder_work: r.below(1 << 40), save_work: r.below(999), metadata_calls: r.below(999) };
    files.insert(0, (v23::COVERAGE_PATH.into(), c.render().unwrap())); files.push((mmap::global_path(map), g)); (files, map)
}
fn later(r: &mut Dice, locale: Locale, old: bool) -> (Files, u32) {
    let build = if old || r.chance(40) { 70450 } else { 71000 }; let last = build != 70450; let mut files = vec![]; let (mut maps, mut outputs) = (vec![], vec![]); let mut chosen = 1;
    for id in [0u32, 1, 530, 9999] { if !r.chance(70) { continue }
        let t = some_tiles(r, id, &mut files); let state = if !t.is_empty() { "planned" } else { r.pick(&["empty", "root-absent", if last { "wdt-encrypted" } else { "empty" }]) };
        let global = if t.is_empty() { None } else { let g = global(r, id); let f = fact(Coordinate { row: 0, column: 0 }, Some(&g)); files.push((mmap::global_path(id), g)); if chosen == 1 || r.chance(50) { chosen = id } Some(f) }; let k = u64::from(global.is_some());
        maps.push((id, r.pick(&[id, 0, 1]), state, t.iter().map(|t| t.tile).collect::<Vec<_>>())); outputs.push((id, global, t, r.below(3) * k, r.below(3) * k, r.below(3) * k)) }
    let source = Summary { context: context(r, build, if last { 31 } else { 25 }, locale), files: 1 + r.below(99) as usize, bytes: r.below(9999), inventory_sha256: [r.below(9) as u8; 32] }; let own = context(r, build, 32, locale); let work = maps.iter().map(|m| m.3.len()).sum::<usize>() as u64;
    let out = if old {
        let id = integrity::digest(format!("rustycore-navigation-v56-sealed-v51\n{}\n", source.json()).as_bytes());
        (v56::COVERAGE_PATH, v56::Coverage56 { context: Context { source_sha256: id, ..own }, source, maps: maps.into_iter().map(|m| v56::MapFact { id: m.0, root: m.1, state: m.2, tiles: m.3 }).collect(), outputs: outputs.into_iter().map(|m| v56::Output { map: m.0, global: m.1, tiles: m.2, partial_triangulations: m.3, detail_center_fallbacks: m.4, unset_height_samples: m.5 }).collect(), builder: work * 9, save: work }.render().unwrap())
    } else {
        let c = v57::Coverage57 { context: Context { source_sha256: v57::identity(&source).unwrap(), ..own }, source, maps: maps.into_iter().map(|m| v57::MapFact { id: m.0, root: m.1, state: m.2, tiles: m.3 }).collect(), outputs: outputs.into_iter().map(|m| v57::Output { map: m.0, global: m.1, tiles: m.2, partial_triangulations: m.3, detail_center_fallbacks: m.4, unset_height_samples: m.5 }).collect(), builder: work * 9, save: work };
        (v57::revision(build).unwrap().coverage_path, c.render().unwrap())
    };
    files.insert(0, (out.0.into(), out.1)); (files, chosen)
}
/// Changes one line in a way that a reader could overlook.
fn spoil(r: &mut Dice, t: &str) -> String {
    let mut l = t.lines().map(String::from).collect::<Vec<_>>(); let mut i = r.below(l.len() as u64) as usize; let any = if r.chance(50) { l.len() } else { l.len().min(12) }; if r.chance(60) { i = l.len() - any + r.below(any as u64) as usize }
    match r.below(12) {
        0 => { l.remove(i); } 1 => { let v = l[i].clone(); l.insert(i, v) } 2 => { let j = r.below(l.len() as u64) as usize; l.swap(i, j) } 3 => l[i].push('\r'), 4 => l[i].push_str("\tx"), 5 => l.push(r.pick(&["", "x", "work\t1\t1", "finish\t1"]).into()),
        6 => { let mut b = std::mem::take(&mut l[i]).into_bytes(); if !b.is_empty() { let at = r.below(b.len() as u64) as usize; b[at] = r.pick(b"0129afAFx\t \r") } l[i] = String::from_utf8(b).unwrap() }
        7 if r.chance(20) => l[i].push('é'),
        _ => { let mut f = l[i].split('\t').map(String::from).collect::<Vec<_>>(); if f.len() > 1 { let at = 1 + r.below(f.len() as u64 - 1) as usize; let zero = "0".repeat(64); let plus = format!("+{}", f[at]); let pad = format!("0{}", f[at]); let up = f[at].to_uppercase();
            f[at] = r.pick(&["0", "1", "2", "", "+", "-1", "64", "255", "256", "4096", "4097", "9999", "10000", "65537", "100001", "262145", "70450", "70862", "71000", "4294967295", "4294967296", "18446744073709551615", "18446744073709551616", "none", "true", "false", "written", "empty", "planned", "root-absent", "wdt-encrypted", "enUS", "esES", "deDE", zero.as_str(), plus.as_str(), pad.as_str(), up.as_str()]).into() } l[i] = f.join("\t") }
    }
    let mut out = l.join("\n"); if !r.chance(3) { out.push('\n') } out
}
fn put_field(t: &str, name: &str, value: &str) -> String { t.split('\n').map(|l| if l.starts_with(&format!("{name}\t")) { format!("{name}\t{value}") } else { l.into() }).collect::<Vec<_>>().join("\n") }
fn field<'a>(t: &'a str, name: &str) -> Option<&'a str> { t.split('\n').find_map(|l| l.strip_prefix(&format!("{name}\t"))) }
fn set_source(t: &str, digest: [u8; 32]) -> String { let Some(c) = field(t, "context") else { return t.into() }; let Some(at) = c.find("source_sha256\":\"") else { return t.into() }; let mut c = c.to_string(); if c.len() < at + 80 { return t.into() } c.replace_range(at + 16..at + 80, &integrity::hex(&digest)); put_field(t, "context", &c) }
/// Damages a coverage file, often with its hashes made right again.
fn damage(r: &mut Dice, t: &[u8], kind: u32) -> Vec<u8> {
    let mut t = String::from_utf8(t.to_vec()).unwrap();
    if kind == 0 && r.chance(60) {
        let hex = field(&t, "identity-hex").unwrap(); let raw = (0..hex.len() / 2).map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap()).collect::<Vec<_>>();
        let mut s = String::from_utf8(raw).unwrap(); for _ in 0..1 + r.below(2) { s = spoil(r, &s) } let digest = integrity::digest(s.as_bytes());
        t = put_field(&t, "identity-hex", &s.bytes().map(|b| format!("{b:02x}")).collect::<String>()); if r.chance(95) { t = put_field(&t, "identity-sha256", &integrity::hex(&digest)) } if r.chance(90) { t = set_source(&t, digest) }
    } else { for _ in 0..1 + r.below(2) { t = spoil(r, &t) } }
    if kind != 0 && r.chance(70) && let (Some(c), Some(s)) = (field(&t, "source-context").and_then(|c| Context::parse(c).ok()), field(&t, "source")) {
        let f = s.split('\t').collect::<Vec<_>>(); if let (3, Ok(files), Ok(bytes), Ok(inventory_sha256)) = (f.len(), f[0].parse(), f[1].parse(), v57::sha(f.get(2).unwrap_or(&""))) { let s = Summary { context: c, files, bytes, inventory_sha256 }; let d = if kind == 1 { integrity::digest(format!("rustycore-navigation-v56-sealed-v51\n{}\n", s.json()).as_bytes()) } else { v57::identity(&s).unwrap_or([1; 32]) }; t = set_source(&t, d) } }
    t.into_bytes()
}
fn push_blob(s: &mut Vec<u8>, b: &[u8]) { all(s, &[b.len() as u32]); s.extend(b); s.resize(s.len().next_multiple_of(4), 0) }
pub fn pack(seed: u64, count: usize, dir: &Path, out: &Path) {
    let mut r = Dice::new(seed); let mut cases = vec![]; std::fs::create_dir_all(dir).unwrap();
    for case in 0..count {
        let r = &mut r; let kind = r.below(3) as u32; let locale = r.pick(&[Locale::EnUs, Locale::EsEs]); let mut s = vec![];
        let (mut files, map) = if kind == 0 { first(r, locale) } else { later(r, locale, kind == 1) };
        if r.chance(5) { // Only the parents of maps.
            let k = r.below(7); all(&mut s, &[1, k as u32]); for i in 0..k { let any = |r: &mut Dice| if r.chance(20) { u32::MAX } else { r.below(k + 1) as u32 }; let up = if i == 0 { u32::MAX } else if r.chance(85) { r.below(i) as u32 } else { any(r) }; let flip = r.chance(30); let id = if r.chance(4) { 0 } else { i as u32 }; all(&mut s, &[id, 0, if flip { u32::MAX } else { up }, if flip { up } else { any(r) }]) }
        } else if r.chance(85) {
            let mut b = files[0].1.clone(); if r.chance(94) { b = damage(r, &b, kind) } if r.chance(2) { let n = b.len(); b.truncate(r.below(n as u64) as usize) } let as_kind = if r.chance(97) { kind } else { r.below(3) as u32 };
            all(&mut s, &[0, as_kind]); push_blob(&mut s, &b);
        } else {
            let name = format!("{case:06}"); let mut own = Context::parse(field(std::str::from_utf8(&files[0].1).unwrap(), "context").unwrap()).unwrap();
            if r.chance(12) { files[0].1 = damage(r, &files[0].1.clone(), kind) } if r.chance(3) { own.producer_sha256 = [77; 32] }
            if r.chance(8) { let at = r.below(files.len() as u64) as usize; files.remove(at); }
            if r.chance(5) { let at = r.below(files.len() as u64) as usize; files[at].1.push(0) }
            if r.chance(15) { let v = r.pick(&["mmaps/0007.mmap", "mmaps/0007_99_00.mmtile", "mmaps/0001_64_00.mmtile", "mmaps/0530_01_99.mmtile", "mmaps/x.mmtile", "mmaps/00001.mmap", "mmaps/0001_0_000.mmtile", "mmaps/0001_00_001.mmtile", "mmaps/0001_+1_00.mmtile", "mmaps/0001_+1_70.mmtile", "mmaps/0001_70_+1.mmtile", "mmaps/0530_++_01.mmtile", "mmaps/0000_33_33.mmtile", "mmaps/a/0001.mmap", "mmaps/12345.mmap", "mmaps/12345_33_01.mmtile", v23::COVERAGE_PATH, v56::COVERAGE_PATH, v57::COVERAGE_PATH, v57::COVERAGE_PATH_V63]); let b = if v.ends_with(".mmap") { global(r, 7) } else { tile(r) }; files.push((v.into(), b)) }
            let mut p = Run::create(&dir.join(&name), own, &[], package::Limits::default()).unwrap(); let mut seen = std::collections::BTreeSet::new();
            for (at, b) in &files { if seen.insert(at.clone()) { p.put(Component::Navigation, at, b).unwrap(); } }
            p.finish_component(Component::Navigation).unwrap(); p.finish().unwrap();
            let room = 4096 - dir.as_os_str().len() - 1 - name.len() - r.below(3) as usize; let shown = match r.below(32) { 8 => format!("{name}{}", "/".repeat(room + r.below(2) as usize)), 9 => format!("{name}{}", "/.".repeat(room / 2)), 0 => format!("{name}/"), 1 => format!("{name}/."), 2 => format!("./{name}"), 3 => format!("{name}/../{name}"), 4 => format!("{name}/mmaps"), 5 => format!("{name}-none"), 6 => { std::os::unix::fs::symlink(&name, dir.join(format!("{name}-link"))).unwrap(); format!("{name}-link") } 7 => format!("{name}/forever-package.json"), _ => name };
            all(&mut s, &[2, if r.chance(97) { kind } else { r.below(3) as u32 }]); text_of(&mut s, &shown);
            all(&mut s, &[if r.chance(93) { map } else { r.pick(&[0, 1, 530, 9999]) }, u32::from((locale == Locale::EsEs) != r.chance(2)), if r.chance(97) { 3 } else { 4 }]);
            let how = r.pick(&[0u32, 0, 1, 1, 1, 2]); let mut c = own; if how == 2 && r.chance(30) { c.plan_sha256 = [9; 32] } all(&mut s, &[how]); text_of(&mut s, &c.json());
            let n = files.iter().map(|f| f.1.len()).max().unwrap_or(0) as u32; let l = if r.chance(85) { [64, 128 << 20, 67_108_884] } else { [r.pick(&[64, 65, 1]), r.pick(&[128 << 20, (128 << 20) + 1, 300, 700]), r.pick(&[67_108_884, 67_108_885, 200, n])] };
            all(&mut s, &[u32::from(r.chance(65)), l[0], l[1], l[2]]);
            let mut asked = files.iter().filter_map(|f| f.0.strip_prefix(&format!("mmaps/{map:04}_"))?.strip_suffix(".mmtile").map(String::from)).filter_map(|t| Some((t.get(..2)?.parse::<u32>().ok()?, t.get(3..)?.parse::<u32>().ok()?))).filter(|_| r.chance(60)).collect::<Vec<_>>();
            if r.chance(20) { asked.push((r.pick(&[0, 1, 9, 63]), r.pick(&[0, 2, 10, 63]))) } if r.chance(3) { asked.push((64, 1)) } if r.chance(3) && !asked.is_empty() { asked.push(asked[0]) }
            all(&mut s, &[asked.len() as u32]); for (a, b) in asked { all(&mut s, &[a, b]) }
        }
        all(&mut cases, &[s.len() as u32 / 4]); cases.extend(s);
    }
    std::fs::write(out, cases).unwrap();
}
