// SPDX-License-Identifier: GPL-3.0-or-later
//! Whole packages: `pool` writes sound parts, `make` turns the cases of packages.py into packages.
use crate::{Dice, Words, plans, shapes::{self, ground, shape}};
use forever_casc::package::{Component, Context, Limits, PartialEncryptedSection, Run};
use forever_extractor::plan::Plan;
use forever_navigation::mmap;
use forever_vmap::{assembly, gameobject_models as lists, placement};
use std::{fs, path::Path};

/// A few maps, with parents that lend them tiles: `maps` has a line for each, with its parent and its models.
fn world(r: &mut shapes::Dice, put: &dyn Fn(String, &[u8])) {
    let n = r.pick(&[1usize, 2, 3, 4]); let (mut own, mut parents, mut lines) = (Vec::<Vec<Vec<u8>>>::new(), vec![], String::new());
    for j in 0..n {
        let parent = if j > 0 && r.chance(70) { Some(r.below(j as u64) as usize) } else { None }; parents.push(parent); let mut records = vec![]; let mut lent = vec![]; let mut models = vec![];
        let mut at = parent; while let Some(p) = at { for b in &own[p] { if r.chance(80) { let mut b = b.clone(); b[0] |= 2; lent.push(b) } } at = parents[p] }
        let mine = (0..r.pick(&[0, 1, 1, 2, 5])).map(|k| {
            let at = [r.real(100., 1500.), r.real(100., 1500.), r.real(-20., 40.)]; let mut b = vec![1u8, 0]; shapes::all(&mut b, &[1000 * (j as u32 + 1) + k]);
            shapes::all(&mut b, &at.map(f32::to_bits)); shapes::all(&mut b, &[0f32, 0., 0., 1.].map(f32::to_bits)); shapes::all(&mut b, &[at[0] - 60., at[1] - 60., at[2] - 60., at[0] + 60., at[1] + 60., at[2] + 60.].map(f32::to_bits));
            let name = format!("FILE{:08X}.xxx", 100 + r.below(6)); shapes::all(&mut b, &[name.len() as u32]); b.extend(name.as_bytes()); b }).collect::<Vec<_>>();
        records.extend(lent); records.extend(mine.iter().cloned()); own.push(mine); let records = records.concat();
        let bin = placement::DirBin::parse(&records, Default::default()).unwrap(); let made = assembly::build(j as u32, &bin.records().collect::<Vec<_>>(), Default::default()).unwrap();
        for p in bin.records() { models.push(String::from_utf8(p.name().to_vec()).unwrap()) } models.sort(); models.dedup();
        put(format!("{j}.bin"), made.ordered_dir_bin()); put(format!("{j}.tree"), made.tree_bytes());
        for t in made.tiles() { let stem = format!("{j}_{:02}_{:02}.vmtile", t.x(), t.y()); put(format!("{stem}idx"), t.index_bytes()); if let Some(b) = t.payload() { put(stem, b) } }
        lines += &format!("{}\t{}\t{}\n", parent.map_or(-1, |p| p as i32), made.stats().unique_spawns, models.join(","));
    }
    put("maps".into(), lines.as_bytes());
}
pub fn pool(seed: u64, dir: &Path) {
    let mut r = shapes::Dice::new(seed); let put = |at: String, b: &[u8]| { let to = dir.join(at); fs::create_dir_all(to.parent().unwrap()).unwrap(); fs::write(to, b).unwrap() };
    for build in [70170, 70205, 70374, 70450, 71000] { for i in 0..6 { put(format!("maps/{build}/{i}"), &ground(&mut r, build, false)) } }
    for i in 0..6 { put(format!("vmo/{i}"), &shape(&mut r)) }
    for i in 0..10 {
        let records = (0..r.pick(&[0, 1, 2, 5])).map(|k| {
            let at = [r.real(0., 1500.), r.real(0., 1500.), r.real(-20., 40.)]; let mut b = vec![1u8, 0]; shapes::all(&mut b, &[100 + k]);
            shapes::all(&mut b, &at.map(f32::to_bits)); shapes::all(&mut b, &[0f32, 0., 0., 1.].map(f32::to_bits)); shapes::all(&mut b, &[at[0] - 60., at[1] - 60., at[2] - 60., at[0] + 60., at[1] + 60., at[2] + 60.].map(f32::to_bits)); shapes::all(&mut b, &[2]); b.extend(b"m1"); b }).collect::<Vec<_>>().concat();
        let bin = placement::DirBin::parse(&records, Default::default()).unwrap(); let made = assembly::build(i, &bin.records().collect::<Vec<_>>(), Default::default()).unwrap();
        put(format!("sets/{i}/tree"), made.tree_bytes());
        for t in made.tiles() { let stem = format!("sets/{i}/{:02}_{:02}.vmtile", t.x(), t.y()); put(format!("{stem}idx"), t.index_bytes()); if let Some(b) = t.payload() { put(stem, b) } }
    }
    for i in 0..24 { world(&mut r, &|at, b| put(format!("worlds/{i}/{at}"), b)) }
    let none = lists::build(&[], Default::default()).unwrap(); put("dtree".into(), none.dtree_bytes());
    for i in 0..4 {
        let (v, p, l, d, n) = (1 + i, 1 + i % 2, i % 3, i, 2 * i); let mut b = vec![0u8; 100 + v * 12 + p * 32 + l * 16 + d * 12 + n * 12];
        for (at, x) in [(0, 0x444e_4156u32), (4, 7), (24, p as u32), (28, v as u32), (32, l as u32), (36, d as u32), (40, n as u32)] { b[at..at + 4].copy_from_slice(&x.to_le_bytes()) }
        let mut t = vec![]; shapes::all(&mut t, &[mmap::MAGIC, 7, mmap::VERSION, b.len() as u32, (i % 2) as u32]); t.extend(b); mmap::TileView::parse(&t, Default::default()).unwrap(); put(format!("tiles/{i}"), &t);
    }
    // Sound plans of every version, to be given other tables and maps.
    let mut r = Dice::new(seed); let mut left = [6usize; 64];
    for _ in 0..200_000 {
        let p = plans::plan(&mut r); if p.validate().is_err() { continue }
        let t = p.render(); let v = p.version() as usize; if left[v] == 0 || t.len() > 9000 || Plan::parse(&t).is_err() { continue }
        left[v] -= 1; put(format!("plans/{v}.{}", left[v]), t.as_bytes());
    }
}
fn sections(w: &mut Words) -> Vec<PartialEncryptedSection> {
    (0..w.n()).map(|_| PartialEncryptedSection { lookup: w.text(), frame_ordinal: w.u(), decoded_size: u64::from(w.u()) | u64::from(w.u()) << 32 }).collect()
}
/// Not every case can become a package. Those are left out.
fn make_one(w: &mut Words, dir: &Path) -> Result<(), &'static str> {
    fs::create_dir(dir).unwrap(); fs::write(dir.join("plan"), w.blob()).unwrap(); let c = w.text(); fs::write(dir.join("context"), &c).unwrap();
    let context = Context::parse(&c).map_err(|e| e.code())?; let l = Limits { total_bytes: 1 << 36, ..Default::default() };
    let mut run = Run::create(&dir.join("package"), context, &[], l).map_err(|e| e.code())?;
    for _ in 0..w.n() { let k = Component::ALL[w.n()]; let (path, b) = (w.text(), w.blob()); let _ = run.put(k, &path, &b); }
    let s = sections(w); if !s.is_empty() { run.set_partial_encrypted_sections(&s).map_err(|e| e.code())? }
    let tables = (0..w.n()).map(|_| (w.text(), sections(w))).collect::<Vec<_>>();
    for (path, s) in &tables { let _ = run.set_partial_encrypted_table(path, s); }
    for k in Component::ALL { if context.contains(k) { run.finish_component(k).map_err(|e| e.code())? } }
    run.finish().map(|_| ()).map_err(|e| e.code())
}
pub fn make(cases: &Path, dir: &Path) {
    let b = fs::read(cases).unwrap(); let v: Vec<u32> = b.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect(); let (mut at, mut case, mut lost) = (0, 0, 0);
    while at < v.len() {
        let n = v[at] as usize; let mut w = Words { v: v[at + 1..at + 1 + n].to_vec(), at: 0 }; at += 1 + n;
        if let Err(e) = make_one(&mut w, &dir.join(case.to_string())) { fs::write(dir.join(format!("{case}/lost")), e).unwrap(); lost += 1 }
        case += 1;
    }
    println!("{case} packages, {lost} impossible");
}
