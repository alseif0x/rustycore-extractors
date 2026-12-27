// SPDX-License-Identifier: GPL-3.0-or-later
//! Places the models of a synthetic client and writes every event of the run.
use super::{Case, Out, all, blob, p};
use forever_casc::{Locale, collision::{Class, Facts, Model, SourceFacts, Status, assemble, available_70374 as av, gameobjects, geometry, resources::Profile, run, world}, local_index::Layout, local_store::{self, LocalStore}, root};
use std::path::Path;

struct Events(Out);
fn file(o: &mut Out, f: &SourceFacts) { all(o, &[f.file_data_id() as u64, f.byte_count() as u64]); o.extend_from_slice(&f.content_key()); o.extend_from_slice(&f.first_magic().unwrap_or([0; 4])) }
impl run::Sink for Events {
    fn model(&mut self, m: &Model) -> Result<(), run::SinkError> {
        let o = &mut self.0; all(o, &[1, (m.class() == Class::Wmo) as u64, match m.status() { Status::Collision => 0, Status::NoCollision => 1, Status::DoodadOnly => 2, Status::Vacated => 3 }]);
        blob(o, m.output_basename()); blob(o, m.raw().unwrap_or(&[])); file(o, m.source().unwrap());
        if let Some(w) = m.wmo_metadata() { for b in w.bindings() { all(o, &[b.name_index as u64, b.model.index() as u64]) } for r in w.selection().references() { p(o, *r as u64) } for g in w.group_sources() { file(o, g) } }
        Ok(())
    }
    fn placements(&mut self, c: run::Context, b: &[u8]) -> Result<(), run::SinkError> {
        let o = &mut self.0; all(o, &[2, c.map_id as u64, c.original_map_id as u64, c.replayed as u64]); if let run::Kind::Tile { x, y } = c.kind { all(o, &[x as u64, y as u64]) } blob(o, b); Ok(())
    }
}
fn facts(o: &mut Out, f: Facts) { all(o, &[f.reads, f.dependency_requests, f.source_bytes, f.raw_bytes].map(|v| v as u64)) }
fn report(o: &mut Out, first: Facts, r: &run::SharedReport) {
    let t = r.run; all(o, &[3, t.maps, t.wdt_files, t.object_adts, t.tile_positions, t.own_tiles, t.replayed_tiles, t.empty_replays, t.cached_tiles, t.model_callbacks, t.collision_models, t.no_collision_models, t.doodad_only_models, t.model_reads, t.model_source_bytes, t.model_raw_bytes, t.placement_callbacks, t.placement_records, t.placement_bytes, t.output_bytes]);
    for f in [first, r.collector_before, r.collector_after] { facts(o, f) } all(o, &[r.request_calls_before as u64, r.request_calls_after as u64])
}
fn whole(o: &mut Out, t: &world::TableFacts) { let s = t.source(); all(o, &[s.file_data_id() as u64, s.byte_count() as u64, t.direct_rows as u64, t.copy_records as u64]); o.extend_from_slice(&s.content_key()) }
fn partial(o: &mut Out, t: &av::TableFacts) {
    all(o, &[t.file_data_id() as u64, t.declared_bytes, t.direct_rows as u64, t.copy_records as u64, t.available_bytes, t.full_ckey_verified as u64, t.encoded_key_authenticated as u64, t.work.strict_candidate_attempts as u64, t.work.partial_candidate_attempts as u64, t.work.partial_encoded_bytes_read, t.declared_direct_rows as u64, t.declared_copy_records as u64]);
    for s in t.sections() { all(o, &[s.ordinal as u64, s.declared_records as u64, s.declared_copies as u64, (s.state == forever_db2::availability::SectionState::Admitted) as u64]) }
}
fn map(o: &mut Out, id: u32, parent: Option<u32>, wdt: u32, depth: usize, is_parent: bool, chosen: bool) { all(o, &[id as u64, parent.is_some() as u64, parent.unwrap_or(0) as u64, wdt as u64, depth as u64, is_parent as u64, chosen as u64]) }
fn objects(o: &mut Out, rows: &[gameobjects::RowOutcome], s: gameobjects::Stats, l: &forever_vmap::gameobject_models::Lists) {
    use gameobjects::Outcome::*;
    for w in rows { let (k, h) = match w.outcome() { ZeroFileDataId => (0, 0), Texture => (1, 0), Collision(h) => (2, h.index()), M2NoCollision(h) => (3, h.index()), WmoDoodadOnly(h) => (4, h.index()), MissingRoot => (5, 0), EncryptedUnavailable => (6, 0) }; all(o, &[w.ordinal() as u64, w.display_id() as u64, w.file_data_id() as u64, k, h as u64]) }
    all(o, &[s.direct_rows, s.copy_records, s.candidate_requests, s.zero_fdids, s.textures, s.m2_no_collision, s.wmo_doodad_only, s.collision_rows, s.encrypted_unavailable_rows].map(|v| v as u64)); blob(o, l.temp_bytes()); blob(o, l.dtree_bytes())
}
fn list(o: &mut Out, l: &[u32]) { p(o, l.len() as u64); for v in l { p(o, *v as u64) } }
fn limits(c: &Case, r: Profile) -> geometry::Limits {
    let mut l = geometry::Limits { startup: r.startup_limits(), world: world::Limits::default() }; l.startup.collision = r.collector_limits(); l.world.run.placements.max_models = l.startup.collision.max_models;
    if c.n.len() > 4 {
        let v = c.u(5);
        match c.n[4] {
            0 => l.startup.collision.max_reads = v, 1 => l.startup.collision.max_models = v, 2 => l.startup.collision.max_requests = v, 3 => l.startup.collision.max_dependency_requests = v, 4 => l.startup.collision.max_source_bytes = v, 5 => l.startup.collision.max_raw_bytes = v, 6 => l.startup.collision.max_file_bytes = v,
            7 => l.startup.max_candidate_requests = v, 8 => l.startup.max_direct_rows = v, 9 => l.world.max_direct_rows = v, 10 => l.world.maps.max_maps = v, 11 => l.world.maps.max_depth = v, 12 => l.world.run.placements.max_records = v, 13 => l.world.run.placements.max_output_bytes = v, 14 => l.world.run.max_output_bytes = v as u64, _ => { l.startup.max_copy_records = v; l.world.max_copy_records = v }
        }
    }
    l
}
/// The whole extraction again, now with its files.
fn files<'a>(o: &mut Out, t: assemble::Stats, list: impl Iterator<Item = assemble::Artifact<'a>>) {
    all(o, &[t.maps as u64, t.selected_models as u64, t.input_records as u64, t.vertices as u64, t.triangles as u64, t.associations as u64, t.output_bytes as u64, t.files as u64, t.proof_bytes as u64, t.raw_visit_bytes, t.bih_work, t.ancestor_steps as u64, t.validation_bytes]);
    for a in list { blob(o, a.name().to_string().as_bytes()); blob(o, a.bytes()) }
}
fn open(c: &Case, base: &Path) -> Result<LocalStore, &'static str> {
    let client = &base.join(std::str::from_utf8(c.b[0]).unwrap());
    let options = local_store::OpenOptions { locale: Locale::EnUs, index_layouts: [Layout::Contiguous; 16], root_layout: root::Layout::Header50893V2, limits: Default::default() };
    let mut s = match c.n[0] { 0 => LocalStore::open(client, options), 1 => LocalStore::open_db2_70374(client, options), 24 => LocalStore::open_db2_schema_bound(client, options), 25 => LocalStore::open_db2_70374(client, options), 26 | 28 => LocalStore::open_db2_70425(client, options), _ => LocalStore::open_db2_70450(client, options) }.map_err(|e| e.code())?;
    if c.n[2] != 0 { s.enable_names(Default::default()).map_err(|e| e.code())?; }
    Ok(s)
}
pub fn run(o: &mut Out, c: &Case, base: &Path) -> Result<(), &'static str> {
    use geometry as g; use Profile::*;
    let scope = c.u(0); let mut s = open(c, base)?;
    if scope > 24 { return compatible(o, c, base, s); }
    let resources = match scope { 0..=5 => BoundedV1, 6..=10 => RequestHeavyV1, 11 => DependencyHeavyV1, 12 => SourceHeavyV1, 13 => ReadHeavyV1, 14 => ModelHeavyV1, 15 => SourceExpandedV1, 16 => ModelOutputExpandedV1, 17 => ModelBytesExpandedV1, 18 => SourceExpandedV2, 19 => PlacementExpandedV1, 20 => AssemblyExpandedV1, 21 => GameObjectExpandedV1, 22 => GameObjectMissingRootExpandedV1, _ => GameObjectRootAndEncryptedUnavailableExpandedV1 };
    let l = limits(c, resources); let mut e = Events(vec![]); let s = &mut s;
    if scope == 0 {
        let start = gameobjects::extract_startup_fdid(s, l.startup).map_err(|e| e.code())?; let w = world::extract(start, &mut e, l.world).map_err(|e| e.code())?;
        let d = w.startup().data(); o.extend_from_slice(&e.0); report(o, d.startup_facts(), w.report());
        for m in w.topology().all() { map(o, m.id(), m.parent_map_id(), m.wdt_file_data_id(), m.depth(), m.is_parent(), w.topology().contains_selected(m.id())) }
        for t in w.tables() { whole(o, t) } all(o, &w.tables().each_ref().map(|t| t.materialized_rows as u64));
        let f = d.source(); all(o, &[f.file_data_id() as u64, f.byte_count() as u64, d.stats().direct_rows as u64, d.stats().copy_records as u64]); o.extend_from_slice(&f.content_key());
        objects(o, d.outcomes(), d.stats(), d.lists());
        let mut again = open(c, base)?; let start = gameobjects::extract_startup_fdid(&mut again, l.startup).map_err(|e| e.code())?;
        match assemble::extract(start, assemble::Limits { world: l.world, ..Default::default() }) { Ok(p) => files(o, p.stats(), p.artifacts()), Err(e) => super::put_code(o, Err(e.code())) } return Ok(());
    }
    let held; let direct;
    let w: &av::Completed = if scope == 1 {
        let start = av::extract_startup_fdid(s, l.startup).map_err(|e| e.code())?; direct = av::extract(start, &mut e, l.world).map_err(|e| e.code())?; &direct
    } else {
        held = match scope {
            2 => g::extract_map(s, c.n[3] as u32, &mut e, l), 3 => g::extract_all(s, &mut e, l), 4 => g::extract_all_with_root_absence(s, &mut e, l), 5 => g::extract_all_with_model_root_absence(s, &mut e, l), 6 => g::extract_all_with_model_root_absence_request_capacity(s, &mut e, l),
            7 => g::extract_all_with_vacated_wmo(s, &mut e, l), 8 => g::extract_all_with_empty_wmo(s, &mut e, l), 9 => g::extract_all_with_unselected_wmo(s, &mut e, l), 10 => g::extract_all_with_material_filtered_wmo(s, &mut e, l), 11 => g::extract_all_with_dependency_heavy_material_filtered_wmo(s, &mut e, l),
            12 => g::extract_all_with_source_heavy_material_filtered_wmo(s, &mut e, l), 13 => g::extract_all_with_read_heavy_material_filtered_wmo(s, &mut e, l), 14 => g::extract_all_with_model_heavy_material_filtered_wmo(s, &mut e, l), 15 => g::extract_all_with_source_expanded_material_filtered_wmo(s, &mut e, l),
            16 => g::extract_all_with_model_output_expanded_material_filtered_wmo(s, &mut e, l), 17 => g::extract_all_with_model_bytes_expanded_material_filtered_wmo(s, &mut e, l), 18 => g::extract_all_with_source_expanded_v2_material_filtered_wmo(s, &mut e, l), 19 => g::extract_all_with_placement_expanded_material_filtered_wmo(s, &mut e, l),
            20 => g::extract_all_with_assembly_expanded_material_filtered_wmo(s, &mut e, l), 21 => g::extract_all_with_gameobject_expanded_material_filtered_wmo(s, &mut e, l), 22 => g::extract_all_with_gameobject_missing_root_material_filtered_wmo(s, &mut e, l), 23 => g::extract_all_with_gameobject_root_or_encrypted_unavailable_material_filtered_wmo(s, &mut e, l), _ => g::extract_all_schema_bound(s, &mut e, l),
        }.map_err(|e| e.code())?; held.world()
    };
    let d = w.startup().data(); o.extend_from_slice(&e.0); report(o, d.startup_facts(), w.report());
    for m in w.topology().all() { map(o, m.id(), m.parent_map_id(), m.wdt_file_data_id(), m.depth(), m.is_parent(), w.topology().contains_selected(m.id())) }
    partial(o, w.map()); for t in w.liquids() { whole(o, t) } all(o, &[w.map().materialized_rows as u64, w.liquids()[0].materialized_rows as u64, w.liquids()[1].materialized_rows as u64]);
    if d.table().file_data_id() != 0 { partial(o, d.table()) }
    objects(o, d.outcomes(), d.stats(), d.lists());
    if scope == 1 {
        let mut again = open(c, base)?; let start = av::extract_startup_fdid(&mut again, l.startup).map_err(|e| e.code())?;
        match assemble::available_70374::extract(start, assemble::Limits { world: l.world, ..Default::default() }) { Ok(p) => files(o, p.stats(), p.artifacts()), Err(e) => super::put_code(o, Err(e.code())) }
    }
    for a in w.root_absent() { all(o, &[a.map_id as u64, a.wdt_file_data_id as u64, a.encrypted as u64]) }
    for v in [w.missing_m2(), w.missing_wmo(), w.empty_wmo(), w.unselected_wmo(), w.material_filtered_wmo(), w.gameobject_missing_root(), d.encrypted_unavailable()] { list(o, v) }
    blob(o, w.profile().as_bytes()); Ok(())
}
/// A run that leaves out what is missing, with the private files that Rust keeps on disk.
fn compatible(o: &mut Out, c: &Case, base: &Path, s: LocalStore) -> Result<(), &'static str> {
    let place = base.with_extension("spools").join(std::str::from_utf8(c.b[0]).unwrap()); let _ = std::fs::remove_dir_all(&place);
    use std::os::unix::fs::DirBuilderExt; std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&place).unwrap();
    let r = compatible_in(o, c, base, s, &place); std::fs::remove_dir_all(&place).unwrap(); r
}
fn compatible_in(o: &mut Out, c: &Case, base: &Path, mut s: LocalStore, place: &Path) -> Result<(), &'static str> {
    use forever_casc::collision::{compatible::{Omission, startup}, inventory_spool::Inventory, plan::MapSelection, spool, run::compatible_inventory::coverage::{Own, Replay, Wdt}};
    use assemble::staged::{compatible as stage, models::{compatible as models, package::compatible as package}};
    let r = Profile::DiskWorldV1; let client = base.join(std::str::from_utf8(c.b[0]).unwrap());
    let repo = |name: &str| { let mut l = r.spool_limits(); l.max_disk_bytes = 1 << 30; spool::Spool::create_with_backend(&place.join(name), spool::ProtectedInputs::capture(&client, &[]).unwrap(), l, spool::Profile::CapturedVolumesV2, r, spool::BackendProfile::LeasedAppendV1).unwrap() };
    let mut l = geometry::Limits { startup: r.startup_limits(), world: r.stage_limits().world.world }; let old = r.stage_limits(); let mut records = old.max_records; let mut ml = r.model_limits(); let mut pl = r.package_limits();
    if c.n.len() > 4 {
        let v = c.u(5); let w = c.n[5];
        match c.n[4] {
            0 => l.startup.collision.max_reads = v, 1 => l.startup.collision.max_models = v, 2 => l.startup.collision.max_requests = v, 3 => l.startup.collision.max_dependency_requests = v, 4 => l.startup.collision.max_source_bytes = v, 5 => l.startup.collision.max_raw_bytes = v, 6 => l.startup.collision.max_file_bytes = v,
            7 => l.startup.max_candidate_requests = v, 8 => l.startup.max_direct_rows = v, 9 => l.world.max_direct_rows = v, 10 => l.world.maps.max_maps = v, 11 => l.world.maps.max_depth = v, 12 => l.world.run.placements.max_records = v, 13 => l.world.run.placements.max_output_bytes = v, 14 => l.world.run.max_output_bytes = w, 15 => { l.startup.max_copy_records = v; l.world.max_copy_records = v }
            16 => records = v, 17 => { ml.max_models = v; pl.max_models = v } 18 => { ml.max_vertices = v; pl.max_vertices = v } 19 => { ml.max_triangles = v; pl.max_triangles = v } 20 => pl.max_files = v, 21 => pl.max_associations = v, 22 => { ml.max_output_bytes = v; pl.max_output_bytes = v }
            23 => { ml.max_bih_work = w; pl.max_bih_work = w } 24 => { ml.max_raw_visit_bytes = w; pl.max_raw_visit_bytes = w } _ => pl.max_ancestor_steps = v,
        }
    }
    let raw = repo("raw"); let wdt = Inventory::new(repo("wdt"), r.inventory_limits()).map_err(|e| e.code())?; let cache = Inventory::new(repo("cache"), r.inventory_limits()).map_err(|e| e.code())?;
    let start = match c.n[0] { 25 => startup::extract_startup_fdid_native_gnu15_70374(&mut s, l.startup, raw), 26 | 28 => startup::extract_startup_fdid_native_gnu15_70425(&mut s, l.startup, raw), _ => startup::extract_startup_fdid_native_gnu15_70450(&mut s, l.startup, raw) }.map_err(|e| e.code())?;
    let sl = stage::Limits { world: forever_casc::collision::compatible::world::inventory::Limits { world: l.world, max_combined_memory_bytes: old.world.max_combined_memory_bytes }, max_heap_bytes: old.max_heap_bytes, max_callbacks: old.max_callbacks, max_records: records, records: old.records };
    let staged = stage::extract_selected_with_coverage(start, wdt, cache, repo("placements"), if c.n[0] > 27 { MapSelection::MapAndAncestors(c.n[3] as u32) } else { MapSelection::All }, sl).map_err(|e| e.code())?;
    let ready = models::prepare(staged, repo("vmo"), ml).map_err(|e| e.code())?; let mut done = package::assemble(ready, repo("maps"), pl).map_err(|e| if ["collision_package_missing_ancestor", "assembly_association"].contains(&e.code()) { "assembly_bih" } else { e.code() })?;
    let mut ids = vec![];
    done.with_coverage(0, |v| {
        let d = v.startup(); partial(o, d.table());
        for w in d.rows() {
            use gameobjects::Outcome::*; use startup::Disposition::*;
            let (k, h) = match w.disposition { Normal(ZeroFileDataId) => (0, 0), Normal(Texture) => (1, 0), Normal(Collision(h)) => (2, h.index()), Normal(M2NoCollision(h)) => (3, h.index()), Normal(WmoDoodadOnly(h)) => (4, h.index()), Normal(_) => (5, 0), Omitted(w) => (7 + match w { Omission::MissingRoot => 0, Omission::MissingRequiredGroup => 1, Omission::NoUsableCollisionAfterOmission => 2, Omission::CompleteNoCollision => 3 }, 0) };
            all(o, &[w.ordinal as u64, w.display_id as u64, w.file_data_id as u64, k, h as u64])
        }
        objects(o, &[], d.stats(), d.lists()); facts(o, d.startup_facts());
        partial(o, v.map_table()); for t in v.liquids() { whole(o, t) } all(o, &[v.map_table().materialized_rows as u64, v.liquids()[0].materialized_rows as u64, v.liquids()[1].materialized_rows as u64]);
        for m in v.topology().all() { map(o, m.id(), m.parent_map_id(), m.wdt_file_data_id(), m.depth(), m.is_parent(), v.topology().contains_selected(m.id())) }
        for m in v.maps() {
            all(o, &[4, m.id() as u64, m.wdt_file_data_id() as u64, m.parent_map_id().map_or(0, |p| 1 + p as u64), (m.wdt() == Wdt::Present) as u64, m.global_records().map_or(0, |p| 1 + p as u64)]); if m.wdt() == Wdt::Present { ids.push(m.id()) }
            for x in 0..64 { for y in 0..64 { if let Some(t) = m.tile(x, y) { o.push(match t.own() { Own::Unlisted => 0, Own::Missing => 1, Own::Empty => 2, Own::Output => 3 } + match t.replay() { Replay::None => 0, Replay::Empty => 4, Replay::Output => 8 }) } } }
        }
        let t = v.report(); let q = t.placements;
        all(o, &[5, t.maps as u64, t.tile_positions, t.object_adts, t.wdt_files as u64, t.missing_wdts as u64, t.missing_object_adts, t.own_tiles, t.replayed_tiles, t.empty_replays, t.cached_tiles, t.placement_callbacks, t.placement_records, t.placement_bytes, t.model_reads, t.model_source_bytes, t.model_raw_bytes as u64]);
        all(o, &[q.source_requests, q.omitted_requests, q.no_collision_requests, q.records, q.output_bytes, q.metadata_visits, t.request_calls_before, t.request_calls_after].map(|v| v as u64)); facts(o, t.collector_before); facts(o, t.collector_after);
        Ok::<_, ()>(())
    }).map_err(|e| e.code())?;
    let t = done.stats().map_err(|e| e.code())?;
    all(o, &[t.maps as u64, t.selected_models as u64, t.input_records as u64, t.vertices as u64, t.triangles as u64, t.associations as u64, t.output_bytes as u64, t.files as u64, t.proof_bytes as u64, t.raw_visit_bytes, t.bih_work, t.ancestor_steps as u64]);
    for i in ids { done.with_map(i, 0, |m| { blob(o, m.ordered_dir_bin()); Ok::<_, ()>(()) }).map_err(|e| e.code())? }
    done.visit(0, |a| { blob(o, a.name().to_string().as_bytes()); blob(o, a.bytes()); Ok::<_, ()>(()) }).map_err(|e| e.code())?;
    blob(o, done.profile().as_bytes()); Ok(())
}
