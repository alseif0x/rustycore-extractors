// SPDX-License-Identifier: GPL-3.0-or-later
//! Cases for objects, numbering, placements, map assembly, model lists and rays.
use crate::{Case, Fail, Out, Table, all, blob, change, p, w};
use forever_vmap::{M2Collision, assembly, gameobject_models as lists, objects, placement::{self, Context, Placement, bounds, cache, doodads, ids}, query::{self, model}, vmo, wmo::{self, DoodadSpawn, raw}};
fn sizes(o: &mut Out, v: &[usize]) { for x in v { p(o, *x as u32) } }
fn record(o: &mut Out, r: &Placement) -> Result<(), Fail> { blob(o, &placement::encode(&[*r], Default::default()).map_err(|e| e.code())?); Ok(()) }
fn context(c: &Case) -> Context { Context { map_id: 5, original_map_id: 5 + (c.arg >> 1 & 1), global_wmo: c.arg & 1 != 0 } }

pub fn object_file(o: &mut Out, c: &Case) -> Result<(), Fail> {
    let mut l = objects::Limits::default(); if c.memory != 0 { l.max_memory_bytes = c.memory }
    if c.arg >> 8 != 0 { l.max_records = (c.arg >> 8 & 15) as usize; l.max_names = (c.arg >> 12 & 15) as usize }
    let b = change(c.data, c);
    let f = if c.arg & 1 != 0 { objects::Objects::parse_wdt(&b, l) } else { objects::Objects::parse_adt(&b, l) }.map_err(|e| e.code())?;
    let s = f.stats(); sizes(o, &[s.chunks, s.records, s.names, s.resident_bytes, s.peak_bytes]);
    for (i, r) in f.requests().iter().enumerate() {
        match r.target() { objects::Target::FileDataId(v) => p(o, v), objects::Target::Name(v) => blob(o, v) }
        let x = Context { global_wmo: r.global_wmo(), ..context(c) };
        let q = match r.source() {
            objects::Source::M2(m) => { p(o, m.unique_id()); placement::project_m2(&m, i as u32, b"a.m2", x, Default::default()) }
            objects::Source::Wmo(m) => { p(o, m.unique_id()); p(o, m.doodad_set() as u32); placement::project_wmo(&m, i as u32, b"b.wmo", x, Default::default()) }
        }.map_err(|e| e.code())?;
        record(o, &q)?;
    }
    Ok(())
}
pub fn numbers(o: &mut Out, c: &Case) -> Result<(), Fail> {
    let mut l = ids::Limits::default(); if c.memory != 0 { l.max_memory_bytes = c.memory }
    if c.arg & 255 != 0 { l.max_probes = (c.arg & 255) as usize } if c.arg >> 8 != 0 { l.max_entries = (c.arg >> 8) as usize }
    let mut a = ids::IdAllocator::new(l).map_err(|e| e.code())?;
    let mut last = Ok(());
    for r in c.data.chunks_exact(8) {
        match a.assign(w(r, 0), r[4] as u16 | (r[5] as u16) << 8, r[6] & 1 != 0) { Ok(v) => p(o, v), Err(e) => { o.extend_from_slice(e.code().as_bytes()); last = Err(e.code()) } }
        let s = a.stats(); sizes(o, &[s.entries, s.calls as usize, s.m2_counter_consumed as usize, s.next_m2_id.unwrap_or(0) as usize, s.resident_bytes, s.peak_bytes]);
    }
    last
}
pub fn map(o: &mut Out, c: &Case) -> Result<(), Fail> {
    let d = c.data; let n = w(d, 24) as usize; let at = 28 + n * 32;
    let model = std::array::from_fn(|i| w(d, i * 4));
    let b = if c.arg & 4 != 0 { change(&d[at + 64..], c) } else { d[at + 64..].to_vec() };
    let e = |e: placement::Error| e.code();
    let records = placement::DirBin::parse(&b, Default::default()).map_err(e)?;
    let mut l = cache::Limits::default(); if c.memory != 0 { l.max_memory_bytes = c.memory }
    match cache::Cached::from_bytes(&b, l) {
        Ok(k) => { blob(o, k.bytes()); match k.replay(5, context(c).original_map_id, l) { Ok(v) => blob(o, &v), Err(e) => o.extend_from_slice(e.code().as_bytes()) } }
        Err(e) => o.extend_from_slice(e.code().as_bytes()),
    }
    let mut full = vec![];
    for r in records.records() { let r = bounds::complete(r, if c.arg >> 3 & 31 == 0 { None } else { Some(model) }, Default::default()).map_err(|e| e.code())?; record(o, &r)?; full.push(r) }
    if n != 0 {
        let parent = placement::Modf::parse(&d[at..at + 64], Default::default()).map_err(e)?;
        for i in 0..n {
            let v = |k: usize| w(d, 28 + i * 32 + k * 4);
            let s = DoodadSpawn { name_index: 0, name_flags: 0, position_bits: [v(0), v(1), v(2)], rotation_bits: [v(3), v(4), v(5), v(6)], scale_bits: v(7), color: 0 };
            let r = doodads::project(&parent, &s, 7000 + i as u32, b"d.m2", context(c), Default::default()).map_err(e)?;
            record(o, &r)?;
            let r = bounds::complete(r, Some(model), Default::default()).map_err(|e| e.code())?; record(o, &r)?;
            if c.arg & 8 != 0 { full.push(r) }
        }
    }
    let mut l = assembly::Limits::default(); if c.memory != 0 { l.max_memory_bytes = c.memory * 16 }
    let m = assembly::build(9, &full, l).map_err(|e| e.code())?;
    blob(o, m.tree_bytes()); blob(o, m.ordered_dir_bin());
    let s = m.stats();
    sizes(o, &[s.input_records, s.unique_spawns, s.duplicates, s.tiles, s.associations, s.payload_tiles, s.parent_only_tiles, s.output_bytes, s.proof_bytes, s.resident_bytes, s.peak_bytes, s.bih_nodes, s.bih_depth, s.bih_work as usize]);
    match assembly::OwnedTree::parse(change(m.tree_bytes(), c).into_boxed_slice().into_vec(), l) { Ok(t) => sizes(o, &[t.primitive_count(), t.validation_peak_bytes(), t.bih().stats().node_count]), Err(e) => o.extend_from_slice(e.code().as_bytes()) }
    for t in m.tiles() {
        p(o, t.x()); p(o, t.y()); blob(o, t.index_bytes());
        let (payload, inherited) = match t.payload() {
            Some(b) => { blob(o, b); (b.to_vec(), false) }
            None => {
                let mut v = t.index_bytes()[..12].to_vec();
                let all = placement::DirBin::parse(m.ordered_dir_bin(), Default::default()).unwrap().records().collect::<Vec<_>>();
                for k in t.index_bytes()[12..].chunks(4) { let at = v.len(); v.extend(placement::encode(&[all[w(k, 0) as usize]], Default::default()).unwrap()); v[at] &= !2 }
                (v, true)
            }
        };
        let (mut a, mut i, mut r) = (payload, t.index_bytes().to_vec(), m.ordered_dir_bin().to_vec());
        match c.arg >> 8 & 3 { 0 => a = change(&a, c), 1 => i = change(&i, c), 2 => r = change(&r, c), _ => {} }
        let done = if inherited { assembly::verify_inherited_associations(&a, &i, &r, Default::default()) } else { assembly::verify_associations(&a, &i, &r, Default::default()) };
        o.extend_from_slice(match done { Ok(()) => "good", Err(e) => e.code() }.as_bytes());
    }
    Ok(())
}
/// Class 0 is an M2 file, class 1 a WMO bundle; None when it has no geometry.
fn raw_model(b: &[u8], class: u32) -> Result<Option<Vec<u8>>, Fail> {
    if class == 0 { return M2Collision::parse(b, Default::default()).map_err(|e| e.code())?.map(|m| m.write_raw(forever_vmap::MAX_RAW_BYTES)).transpose().map_err(|e| e.code()) }
    let mut at = 0; let mut parts = vec![];
    while at < b.len() { let n = w(b, at) as usize; parts.push(&b[at + 4..at + 4 + n]); at += 4 + n }
    let e = |e: wmo::Error| e.code();
    let root = wmo::Root::parse(parts[0], Default::default()).map_err(e)?;
    let groups = parts[1..].iter().map(|b| wmo::Group::parse(b, Default::default())).collect::<Result<Vec<_>, _>>().map_err(e)?;
    let ids = root.detailed_group_ids().collect::<Vec<_>>();
    let inputs = groups.iter().enumerate().map(|(i, group)| wmo::GroupInput { file_data_id: ids.get(i).copied().unwrap_or(1), group }).collect::<Vec<_>>();
    Ok(raw::convert(&root, &inputs, &Table(77), Default::default()).map_err(e)?.map(|m| m.bytes().to_vec()))
}
fn list_stats(o: &mut Out, l: &lists::Lists) {
    let s = l.stats(); blob(o, l.temp_bytes()); blob(o, l.dtree_bytes());
    sizes(o, &[s.rows, s.m2_rows, s.wmo_rows, s.vertex_visits as usize, s.raw_visit_bytes as usize, s.temp_bytes, s.dtree_bytes, s.resident_bytes, s.peak_bytes]);
}
pub fn model_lists(o: &mut Out, c: &Case) -> Result<(), Fail> {
    use lists::streaming::{BudgetProfile, Builder, Class, Metadata, ModelInfo, Plan};
    let d = c.data; let mut at = 0; let mut rows = vec![];
    while at < d.len() {
        let (id, class, n, size) = (w(d, at), w(d, at + 4), w(d, at + 8) as usize, w(d, at + 12) as usize); at += 16;
        let raw = raw_model(&d[at + n..at + n + size], class)?;
        rows.push((id, class, &d[at..at + n], if raw.is_none() && c.arg & 1 == 0 { Some(vec![]) } else { raw })); at += n + size;
    }
    let mut l = lists::Limits::default(); if c.memory != 0 { l.max_memory_bytes = c.memory } if c.arg >> 8 != 0 { l.max_vertex_visits = (c.arg >> 8) as u64 }
    let model = |r: &(u32, u32, &[u8], Option<Vec<u8>>)| -> Option<Vec<u8>> { r.3.clone() };
    let raws = rows.iter().map(model).collect::<Vec<_>>();
    let made = |i: usize| raws[i].as_ref().map(|b| if rows[i].1 == 0 { lists::RawModel::M2(b) } else { lists::RawModel::Wmo(b) });
    let input = rows.iter().enumerate().map(|(i, r)| lists::ResolvedRow { display_id: r.0, name: r.2, model: made(i) }).collect::<Vec<_>>();
    match lists::build(&input, l) {
        Ok(v) => { list_stats(o, &v);
            let f = change(v.dtree_bytes(), c);
            match lists::Dtree::parse(&f, l) { Ok(t) => for r in t.rows() { p(o, r.display_id()); blob(o, r.name()); all(o, &r.bounds_bits()) }, Err(e) => o.extend_from_slice(e.code().as_bytes()) } }
        Err(e) => o.extend_from_slice(e.code().as_bytes()),
    }
    let meta = rows.iter().enumerate().map(|(i, r)| Metadata { display_id: r.0, name: r.2, model: raws[i].as_ref().map(|b| ModelInfo { class: if r.1 == 0 { Class::M2 } else { Class::Wmo }, raw_bytes: b.len() }) }).collect::<Vec<_>>();
    let e = |e: lists::streaming::Error| e.code();
    let profile = if c.arg & 2 != 0 { BudgetProfile::RepeatedRowsV1 } else { BudgetProfile::BoundedV1 };
    let plan = Plan::preflight_with_profile(&meta, l, profile).map_err(e)?;
    let mut b = Builder::new_with_profile(plan, &meta, l, profile).map_err(e)?;
    sizes(o, &[plan.planned_bytes(), b.resident_bytes().map_err(e)?]);
    let skip = (c.arg >> 2 & 63) as usize;
    for i in 0..rows.len() { if i + 1 != skip { if let Err(e) = b.push(made(i).unwrap()) { o.extend_from_slice(e.code().as_bytes()) } } }
    list_stats(o, &b.finish().map_err(e)?); Ok(())
}
pub fn rays(o: &mut Out, c: &Case) -> Result<(), Fail> {
    let d = c.data; let n = w(d, 4) as usize; let at = 8 + n * 40; let size = w(d, at) as usize;
    let Some(raw) = raw_model(&d[at + 4 + size..], w(d, 0))? else { return Err("none") };
    let vertices = |g: &vmo::Group, i: usize| g.vertex_bits(i % g.vertex_count()).unwrap().map(f32::from_bits);
    let bytes = if w(d, 0) == 0 { vmo::convert_m2(&forever_vmap::RawM2::parse(&raw, Default::default()).map_err(|e| e.code())?, Default::default()) } else { vmo::convert_wmo(&raw::RawWmo::parse(&raw, Default::default()).map_err(|e| e.code())?, Default::default()) }.map_err(|e| e.code())?.bytes().to_vec();
    let mut l = vmo::Limits::default(); if c.memory != 0 { l.max_memory_bytes = c.memory * 16 }
    let owned = vmo::Owned::parse(bytes.clone(), l).map_err(|e| e.code())?;
    crate::vstats(o, owned.stats());
    let view = vmo::View::parse(&bytes, Default::default()).unwrap();
    let place = placement::DirBin::parse(&d[at + 4..at + 4 + size], Default::default()).map_err(|e| e.code())?.records().next().ok_or("none")?;
    let instance = model::Instance::new(&place);
    match &instance { Ok(i) => { for r in i.inverse_rotation() { all(o, &r.map(f32::to_bits)) } p(o, i.scale().to_bits()) } Err(e) => o.extend_from_slice(e.code().as_bytes()) }
    let mut budget = query::Budget::new(query::Limits { max_node_visits: if c.arg & 0xffff != 0 { (c.arg & 0xffff) as u64 } else { query::MAX_NODE_VISITS }, max_triangle_tests: if c.arg >> 16 != 0 { (c.arg >> 16) as u64 } else { query::MAX_TRIANGLE_TESTS } }).unwrap();
    for i in 0..n {
        let v = |k: usize| w(d, 8 + i * 40 + k * 4);
        let origin = [v(0), v(1), v(2)].map(f32::from_bits); let mut direction = [v(3), v(4), v(5)].map(f32::from_bits); let flags = v(7);
        // Half of the rays aim at a vertex of the model.
        if flags & 1 != 0 && owned.group_count() != 0 { let g = owned.group(v(8) as usize % owned.group_count()).unwrap(); if g.vertex_count() != 0 { let t = vertices(&g, v(9) as usize); direction = std::array::from_fn(|k| t[k] - origin[k]) } }
        let mode = if flags & 2 != 0 { query::Mode::Any } else { query::Mode::Nearest };
        let ray = match query::Ray::new(origin, direction) { Ok(r) => r, Err(e) => { o.extend_from_slice(e.code().as_bytes()); continue } };
        let mut put = |r: Result<Option<model::Hit>, query::Error>, b: &query::Budget| { match r { Ok(None) => p(o, 0), Ok(Some(h)) => all(o, &[1, h.distance_bits(), h.group_index(), h.triangle_index()]), Err(e) => o.extend_from_slice(e.code().as_bytes()) } p(o, b.stats().node_visits as u32); p(o, b.stats().triangle_tests as u32) };
        let (far, skip) = (f32::from_bits(v(6)), flags & 4 != 0);
        put(model::intersect(&view, &ray, far, mode, skip, &mut budget), &budget);
        put(model::intersect_owned(&owned, &ray, far, mode, skip, &mut budget), &budget);
        if let Ok(i) = &instance { put(i.intersect_owned(&owned, &ray, far, mode, skip, &mut budget), &budget) }
    }
    Ok(())
}
