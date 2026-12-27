// SPDX-License-Identifier: GPL-3.0-or-later
//! The Rust side of the comparison: the same cases, the same output.
use forever_navigation::{detour, mmap, offmesh, recast::*};

mod packages;
mod sealed;
mod shapes;

pub struct Words { pub v: Vec<u32>, pub at: usize }
impl Words {
    pub fn u(&mut self) -> u32 { self.at += 1; self.v[self.at - 1] }
    pub fn n(&mut self) -> usize { self.u() as usize }
    pub fn f(&mut self) -> f32 { f32::from_bits(self.u()) }
    pub fn p(&mut self) -> [f32; 3] { [self.f(), self.f(), self.f()] }
    pub fn t(&mut self) -> [u32; 3] { [self.u(), self.u(), self.u()] }
}
#[derive(Default)]
pub struct Out(pub Vec<u8>);
impl Out {
    pub fn u(&mut self, v: u32) { self.0.extend(v.to_le_bytes()) }
    pub fn n(&mut self, v: usize) { self.u(v as u32) }
    pub fn q(&mut self, v: u64) { self.0.extend(v.to_le_bytes()) }
    pub fn p(&mut self, v: [f32; 3]) { for x in v { self.u(x.to_bits()) } }
    pub fn s(&mut self, v: &str) { self.n(v.len()); self.0.extend(v.as_bytes()) }
    pub fn b(&mut self, v: &[u8]) { self.n(v.len()); self.0.extend(v) }
}

fn field(o: &mut Out, h: &Heightfield) {
    o.q(h.work_used()); o.n(h.capacity_bytes()); o.n(h.span_count());
    for z in 0..h.grid().height { for x in 0..h.grid().width {
        for s in h.spans(x, z).unwrap() { o.u(u32::from(s.min) | u32::from(s.max) << 16); o.u(s.area.into()) }
        o.u(u32::MAX);
    } }
}
fn compact(o: &mut Out, c: &Compact) {
    o.q(c.work_used()); o.n(c.capacity_bytes());
    for v in c.cells() { o.u(v.index); o.u(v.count.into()) }
    for s in c.spans() { o.u(u32::from(s.y) | u32::from(s.region) << 16); o.0.extend(s.connections); o.u(u32::from(s.height) | u32::from(s.area) << 8) }
}
fn header(o: &mut Out, h: MeshHeader) {
    o.p(h.min); o.p(h.max); o.p([h.cell_size, h.cell_height, h.maximum_edge_error]);
    o.u(h.vertices_per_polygon.into()); o.n(h.maximum_polygons); o.u(h.border_size.into());
}
fn polygons(o: &mut Out, v: &[[u16; 3]], p: &[Polygon]) {
    o.n(v.len()); for x in v { for y in x { o.u((*y).into()) } }
    o.n(p.len()); for x in p {
        o.n(x.vertices().len()); for y in x.vertices().iter().chain(x.neighbors()) { o.u((*y).into()) }
        o.u(x.region().into()); o.u(x.area().into()); o.u(x.flags().into());
    }
}
fn detail(o: &mut Out, s: &[DetailSubmesh], v: &[[f32; 3]], t: &[[u8; 4]]) {
    o.n(s.len()); for x in s { o.u(x.vertex_base); o.u(x.vertex_count); o.u(x.triangle_base); o.u(x.triangle_count) }
    o.n(v.len()); for x in v { o.p(*x) }
    o.n(t.len()); for x in t { o.0.extend(x) }
}
fn tile(o: &mut Out, t: &TileMesh) {
    header(o, t.header()); polygons(o, t.vertices(), t.polygons()); detail(o, t.submeshes(), t.detail_vertices(), t.detail_triangles());
    o.u(t.discarded_faces()); o.q(t.partial_triangulations()); o.q(t.center_fallbacks()); o.q(t.unset_height_samples());
    o.q(t.processing_work()); o.q(t.merge_work()); o.n(t.capacity_bytes());
}

struct World { spans: Vec<SpanInput>, threshold: u16, v: Vec<[f32; 3]>, t: Vec<[u32; 3]>, lv: Vec<[f32; 3]>, lt: Vec<[u32; 3]>, la: Vec<u8> }
struct Recipe { limits: Limits, slopes: Slopes, agent: Agent, radius: u16, regions: RegionOptions, contours: ContourOptions, nvp: u8, partial: bool, detail: DetailOptions, lenient: u32 }

fn part(o: &mut Out, w: &World, r: &Recipe, grid: Grid) -> Result<TileMesh, Error> {
    let h = Heightfield::new(grid, r.limits)?;
    let h = h.add_spans(&w.spans, w.threshold)?;
    let h = h.rasterize_solid(&w.v, &w.t, r.slopes, r.agent.climb)?; field(o, &h);
    let h = h.filter_low_obstacles(r.agent.climb)?;
    let h = h.filter_ledges(r.agent)?;
    let h = h.filter_clearance(r.agent.height)?;
    let h = h.rasterize(&w.lv, &w.lt, &w.la, r.agent.climb)?; field(o, &h);
    let c = h.compact(r.agent)?; compact(o, &c);
    let c = c.erode(r.radius)?; let c = c.median_filter()?; compact(o, &c);
    let d = c.build_distance_field()?; o.q(d.compact().work_used()); o.n(d.capacity_bytes()); o.u(d.maximum().into()); for v in d.values() { o.u((*v).into()) }
    let g = d.build_regions(r.regions)?; compact(o, g.distance_field().compact()); o.n(g.capacity_bytes()); o.u(g.maximum().into());
    o.n(g.overlapping_regions().len()); for v in g.overlapping_regions() { o.u((*v).into()) }
    let s = g.build_contours(r.contours)?; o.q(s.regions().distance_field().compact().work_used()); o.n(s.capacity_bytes()); o.n(s.contours().len());
    for c in s.contours() { for l in [c.vertices(), c.raw_vertices()] { o.n(l.len()); for v in l { for x in v { o.u(*x as u32) } } } o.u(c.region().into()); o.u(c.area().into()) }
    let p = if r.partial { s.build_mesh_v53(r.nvp)? } else { s.build_mesh(r.nvp)? };
    o.q(p.contours().regions().distance_field().compact().work_used()); o.n(p.capacity_bytes()); o.n(p.partial_triangulations()); polygons(o, p.vertices(), p.polygons());
    let d = match r.lenient { 0 => p.build_detail(r.detail)?, 1 => p.build_detail_v55(r.detail)?, _ => p.build_detail_v56(r.detail)? };
    o.n(d.capacity_bytes()); detail(o, d.submeshes(), d.vertices(), d.triangles());
    let t = d.into_tile_mesh(); tile(o, &t); Ok(t)
}

fn recast_case(w: &mut Words, o: &mut Out) {
    let n = w.n();
    let grids: Vec<Grid> = (0..n).map(|_| Grid { width: w.u() as u16, height: w.u() as u16, min: w.p(), max: w.p(), cell_size: w.f(), cell_height: w.f() }).collect();
    let limits = Limits { cells: w.n(), spans: w.n(), vertices: w.n(), triangles: w.n(), heap_bytes: w.n(), work: w.u().into() };
    let r = Recipe { limits, slopes: Slopes { maximum: w.f(), non_steep: w.f() }, agent: Agent { height: w.u() as u16, climb: w.u() as u16 }, radius: w.u() as u16,
        regions: RegionOptions { border_size: w.u() as u16, minimum_area: w.u(), merge_area: w.u() },
        contours: ContourOptions { maximum_error: w.f(), maximum_edge_length: w.u() as u16, tessellate_walls: w.u() != 0, tessellate_areas: w.u() != 0 },
        nvp: w.u() as u8, partial: w.u() != 0, detail: DetailOptions { sample_distance: w.f(), maximum_error: w.f() }, lenient: w.u() };
    let threshold = w.u() as u16;
    let k = w.n(); let spans = (0..k).map(|_| SpanInput { x: w.u() as u16, z: w.u() as u16, span: Span { min: w.u() as u16, max: w.u() as u16, area: w.u() as u8 } }).collect();
    let k = w.n(); let v = (0..k).map(|_| w.p()).collect(); let k = w.n(); let t = (0..k).map(|_| w.t()).collect();
    let k = w.n(); let lv = (0..k).map(|_| w.p()).collect(); let k = w.n(); let lt = (0..k).map(|_| w.t()).collect();
    let k = w.n(); let la = (0..k).map(|_| w.u() as u8).collect();
    let world = World { spans, threshold, v, t, lv, lt, la };
    let ml = MergeLimits { subtiles: w.n(), heap_bytes: w.n(), work: w.u().into() };
    let opts = detour::Options { tile: [w.u() as i32, w.u() as i32, w.u() as i32], user_id: w.u(), min: w.p(), max: w.p(), walkable_height: w.f(), walkable_radius: w.f(), walkable_climb: w.f(), build_bv_tree: w.u() != 0, flags: if w.u() != 0 { detour::FlagPolicy::Forever } else { detour::FlagPolicy::Preserve } };
    let dl = detour::Limits { connections: w.n(), output_bytes: w.n(), heap_bytes: w.n(), work: w.u().into() };
    let target = offmesh::Target { map_id: w.u(), row: w.u() as u8, column: w.u() as u8 };
    let k = w.n(); let sources: Vec<_> = (0..k).map(|_| offmesh::Source { map_id: w.u(), row: w.u(), column: w.u(), from: w.p(), to: w.p(), radius: w.f(), connection_flags: w.u() as u8, area: w.u() as u8, flags: w.u() as u16 }).collect();
    let ol = offmesh::Limits { input_records: w.n(), output_records: w.n(), heap_bytes: w.n() };
    let save = u64::from(w.u());
    let params = mmap::Params { origin: w.p(), tile_width: w.f(), tile_height: w.f(), max_tiles: w.u() as i32, max_polys: w.u() as i32 };
    let liquids = w.u() != 0;
    let l = mmap::Limits { records: w.n(), file_bytes: w.n(), heap_bytes: w.n() };
    let k = w.n(); let changes: Vec<_> = (0..k).map(|_| (w.n(), w.u())).collect();

    let mut parts = Vec::with_capacity(n);
    for g in grids { match part(o, &world, &r, g) { Ok(t) => parts.push(t), Err(e) => o.s(e.code()) } }
    global(o, target.map_id, params, &sources, l, &changes);
    let links = match offmesh::select(target, &sources, ol) { Ok(v) => v, Err(e) => return o.s(e.code()) };
    let whole = match TileMesh::merge(parts, ml) { Ok(v) => v, Err(e) => return o.s(e.code()) };
    tile(o, &whole);
    let data = match detour::build(&whole, links.values(), opts, dl) { Ok(v) => v, Err(e) => return o.s(e.code()) };
    let s = data.statistics();
    for v in [s.stored_connections, s.culled_connections, s.maximum_links, s.extra_detail_vertices] { o.n(v) }
    o.u(s.detail_base_wraps); o.u(s.neighbor_marker_collisions); o.q(s.work); o.b(data.bytes());
    match mmap::encode_tile(&data, liquids, l) { Ok(v) => o.b(&v), Err(e) => o.s(e.code()) }
    let saved = match data.prepare_for_save(params, detour::SaveLimits { work: save }) { Ok(v) => v, Err(e) => return o.s(e.code()) };
    let s = saved.statistics(); o.n(s.links); o.n(s.snapped_endpoints); o.q(s.work); o.b(saved.bytes());
    match mmap::encode_saved_tile(&saved, liquids, l) {
        Ok(mut v) => { change(&mut v, &changes); match mmap::TileView::parse(&v, l) { Ok(t) => { o.u(t.uses_liquids().into()); o.b(t.payload()) } Err(e) => o.s(e.code()) } }
        Err(e) => o.s(e.code()),
    }
}
/// Changes some bytes, or cuts the end off.
fn change(v: &mut Vec<u8>, changes: &[(usize, u32)]) {
    for (at, x) in changes { if v.is_empty() { return } let n = v.len(); if *x > 255 { v.truncate(at % n) } else { let k = if at & 1 != 0 { at % n } else { at % 64 % n }; v[k] = *x as u8 } }
}
fn global(o: &mut Out, map: u32, p: mmap::Params, s: &[offmesh::Source], l: mmap::Limits, changes: &[(usize, u32)]) {
    match mmap::encode_global(map, p, s, l) {
        Ok(mut v) => { o.b(&v); change(&mut v, changes);
            match mmap::GlobalView::parse(&v, map, l) {
                Ok(g) => { let p = g.params(); o.p(p.origin); o.u(p.tile_width.to_bits()); o.u(p.tile_height.to_bits()); o.u(p.max_tiles as u32); o.u(p.max_polys as u32);
                    for s in g.sources() { o.u(s.row); o.u(s.column); o.p(s.from); o.p(s.to); o.u(s.radius.to_bits()); o.0.extend([s.connection_flags, s.area]); o.u(s.flags.into()) } }
                Err(e) => o.s(e.code()) } }
        Err(e) => o.s(e.code()),
    }
    o.s(&mmap::global_path(map)); for (r, c) in [(map as u8, 63), (3, 41)] { match mmap::tile_path(map, r, c) { Ok(v) => o.s(&v), Err(e) => o.s(e.code()) } }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "pack" { return packages::pack(a[2].parse().unwrap(), a[3].parse().unwrap(), a[4].as_ref(), a[5].as_ref()) }
    if a[1] == "seal" { return sealed::pack(a[2].parse().unwrap(), a[3].parse().unwrap(), a[4].as_ref(), a[5].as_ref()) }
    let b = std::fs::read(&a[1]).unwrap();
    let v: Vec<u32> = b.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
    let (mut out, mut at) = (Vec::new(), 0);
    while at < v.len() {
        let n = v[at] as usize; let mut w = Words { v: v[at + 1..at + 1 + n].to_vec(), at: 0 }; at += 1 + n;
        let mut o = Out::default(); 
        if let Some(base) = a.get(3) { let run = if a.len() > 4 { sealed::run } else { packages::run }; if let Err(e) = run(&mut w, &mut o, base.as_ref()) { o.s(e) } } else { recast_case(&mut w, &mut o) }
        assert_eq!(w.at, n);
        out.extend((o.0.len() as u32).to_le_bytes()); out.extend(o.0);
    }
    std::fs::write(&a[2], out).unwrap();
}
