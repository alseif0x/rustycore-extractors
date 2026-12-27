// SPDX-License-Identifier: GPL-3.0-or-later
//! Converts the maps of a synthetic client and writes every event of the run.
use super::{Case, Out, all, blob, opt, p, put_code};
use forever_casc::{Locale, local_index::Layout, local_store::{self, LocalStore}, root, terrain::{available_70374 as a4, available_70450 as a5, available_schema_bound as sb, plan, run, tilelist}};
use forever_terrain::conversion::{Context, ConvertedTile};
use std::path::Path;

struct Events<'a>(&'a mut Out);
fn step(o: &mut Out, s: run::Step) {
    let v = match s { run::Step::Admission => [0, 0, 0, 0], run::Step::Map => [1, 0, 0, 0], run::Step::Material => [2, 0, 0, 0], run::Step::Object => [3, 0, 0, 0], run::Step::Type => [4, 0, 0, 0], run::Step::Wdt { map } => [5, map as u64, 0, 0], run::Step::Adt { map, x, y } => [6, map as u64, x as u64, y as u64], run::Step::TileList { map } => [7, map as u64, 0, 0], run::Step::Finish => [8, 0, 0, 0] };
    all(o, &v)
}
fn source(o: &mut Out, f: run::SourceFacts) { step(o, f.step); p(o, f.file_data_id as u64); o.extend_from_slice(&f.content_key); p(o, f.bytes as u64) }
fn table(o: &mut Out, t: &run::TableFacts) { source(o, t.source); all(o, &[t.direct_rows, t.copy_records, t.materialized_rows].map(|v| v as u64)) }
fn stats(o: &mut Out, s: run::Stats) { all(o, &[s.read_attempts, s.source_bytes, s.output_bytes, s.converted_tiles, s.tile_lists]) }
impl Events<'_> {
    fn one(&mut self, c: Context, t: &ConvertedTile) { p(self.0, 11); all(self.0, &[c.map_id as u64, c.tile_x as u64, c.tile_y as u64, c.build as u64]); blob(self.0, t.bytes()) }
    fn listed(&mut self, map: u32, b: &[u8]) { all(self.0, &[12, map as u64]); blob(self.0, b) }
}
impl run::Sink for Events<'_> {
    fn source(&mut self, f: run::SourceFacts) -> Result<(), run::SinkError> { p(self.0, 10); source(self.0, f); Ok(()) }
    fn tile(&mut self, c: Context, _: run::SourceFacts, t: &ConvertedTile) -> Result<(), run::SinkError> { self.one(c, t); Ok(()) }
    fn tile_list(&mut self, map: u32, b: &[u8; tilelist::BYTES]) -> Result<(), run::SinkError> { self.listed(map, b); Ok(()) }
}
fn map(o: &mut Out, f: &a4::MapFacts) {
    all(o, &[f.declared_bytes, f.available_bytes, f.full_ckey_verified as u64, f.encoded_key_authenticated as u64, f.work.strict_candidate_attempts as u64, f.work.partial_candidate_attempts as u64, f.work.partial_encoded_bytes_read, f.direct_rows as u64, f.copy_records as u64]);
    for s in f.sections.iter().flatten() { all(o, &[s.ordinal as u64, s.declared_records as u64, s.declared_copies as u64, (s.state == forever_db2::availability::SectionState::Admitted) as u64]) }
}
impl a4::Sink for Events<'_> {
    fn map_source(&mut self, f: a4::MapFacts) -> Result<(), run::SinkError> { p(self.0, 9); map(self.0, &f); p(self.0, f.materialized_rows as u64); Ok(()) }
    fn source(&mut self, f: run::SourceFacts) -> Result<(), run::SinkError> { p(self.0, 10); source(self.0, f); Ok(()) }
    fn tile(&mut self, c: Context, _: run::SourceFacts, t: &ConvertedTile) -> Result<(), run::SinkError> { self.one(c, t); Ok(()) }
    fn tile_list(&mut self, map: u32, l: &tilelist::TileList) -> Result<(), run::SinkError> { self.listed(map, l.bytes()); Ok(()) }
    fn compatible_map_outcome(&mut self, m: a4::CompatibleMapOutcome) -> Result<(), run::SinkError> {
        all(self.0, &[13, m.map_id as u64, m.plan_index as u64, m.materialized_ordinal as u64, match m.wdt { a4::WdtDisposition::Loaded => 0, a4::WdtDisposition::Unavailable => 1, a4::WdtDisposition::Encrypted => 2 }]); opt(self.0, m.known_present_tiles.map(|v| v as u64)); all(self.0, &[m.converted_tiles as u64, m.missing_root_adts as u64]); Ok(())
    }
}
fn plain(o: &mut Out, c: plan::Completion) { all(o, &[c.maps as u64, c.selected_coordinates, c.present_tiles, c.absent_tiles, 0, 0]) }
fn failed(o: &mut Out, s: run::Step, t: run::Stats, code: &'static str) -> &'static str { p(o, 15); step(o, s); stats(o, t); code }
pub fn run(o: &mut Out, c: &Case, base: &Path) -> Result<(), &'static str> {
    let client = &base.join(std::str::from_utf8(c.b[0]).unwrap()); let (target, mode, build) = (c.n[0], c.n[1], c.n[3]);
    let options = local_store::OpenOptions { locale: Locale::EnUs, index_layouts: [Layout::Contiguous; 16], root_layout: root::Layout::Header50893V2, limits: Default::default() };
    let mut s = match (target, build) { (0, 70450) | (2, _) => LocalStore::open_db2_70450(client, options), (0, _) => LocalStore::open(client, options), (1, _) => LocalStore::open_db2_70374(client, options), _ => LocalStore::open_db2_schema_bound(client, options) }.map_err(|e| e.code())?;
    if c.n[4] != 0 { code!(o, s.enable_names(Default::default()).map(|_| ()).map_err(|e| e.code())) }
    let mut l = if mode == 0 { a4::Limits::default().resources } else { run::Limits::default() };
    l.max_db2_bytes = c.u(5); l.max_wdt_bytes = c.u(6); l.max_direct_rows = c.u(7); l.max_copy_records = c.u(8); l.max_lookup_rows = c.u(9); l.max_reads = c.n[10]; l.max_source_bytes = c.n[11]; l.max_output_bytes = c.n[12]; l.plan.max_maps = c.u(13);
    let ids: Vec<u32> = c.n[15..].iter().map(|v| *v as u32).collect(); let tiles: Vec<plan::TileRequest> = ids.chunks_exact(3).map(|v| plan::TileRequest { map_id: v[0], x: v[1] as u8, y: v[2] as u8 }).collect();
    let chosen = match c.n[14] { 0 => plan::Selection::AllMaps, 1 => plan::Selection::MapIds(&ids), _ => plan::Selection::Tiles(&tiles) }; let pack = c.n[2] != 0; let mut e = Events(o);
    if target == 0 {
        return match run::run(&mut s, chosen, pack, l, &mut e) {
            Ok(d) => { p(o, 14); plain(o, d.plan()); stats(o, d.stats()); for t in d.tables() { table(o, t) } Ok(()) }
            Err(f) => Err(failed(o, f.step, f.stats, f.error.code())),
        };
    }
    let full = a4::FullMapLimits { resources: l };
    let (d, st, m, q, name) = match mode {
        0 => {
            if c.n[14] != 2 { return Err("selected") }
            let r = if target == 1 { a4::run_selected(&mut s, &tiles, pack, a4::Limits { resources: l }, &mut e) } else if target == 2 { a5::run_selected(&mut s, &tiles, pack, a4::Limits { resources: l }, &mut e) } else { return Err("private") };
            match r { Ok(d) => { p(o, 14); plain(o, d.plan()); (None, d.stats(), d.map(), *d.liquids(), d.profile()) } Err(f) => return Err(failed(o, f.step, f.stats, f.error.code())) }
        }
        1 => {
            let r = if target == 1 { a4::run_full_maps(&mut s, chosen, pack, full, &mut e) } else if target == 2 { a5::run_full_maps(&mut s, chosen, pack, full, &mut e) } else { return Err("private") };
            match r { Ok(d) => { p(o, 14); plain(o, d.plan()); (None, d.stats(), d.map(), *d.liquids(), d.profile()) } Err(f) => return Err(failed(o, f.step, f.stats, f.error.code())) }
        }
        _ => {
            let r = if target == 1 { a4::run_compatible_full_maps(&mut s, chosen, pack, full, &mut e) } else if target == 2 { a5::run_compatible_full_maps(&mut s, chosen, pack, full, &mut e) } else { sb::run_compatible_full_maps(&mut s, chosen, pack, full, &mut e) };
            match r { Ok(d) => { p(o, 14); let c = d.plan(); all(o, &[c.maps as u64, c.selected_coordinates, c.known_present_tiles, c.known_absent_tiles, c.unknown_coordinates, c.unavailable_wdts as u64]); (Some(d.outcomes()), d.stats(), d.map(), *d.liquids(), d.profile()) } Err(f) => return Err(failed(o, f.step, f.stats, f.error.code())) }
        }
    };
    stats(o, st); map(o, &m); p(o, m.materialized_rows as u64); for t in &q { table(o, t) }
    let v = d.unwrap_or_default(); all(o, &[v.loaded_wdts as u64, v.unavailable_wdts as u64, v.known_present_tiles, v.converted_tiles, v.missing_root_adts]); blob(o, name.as_bytes()); Ok(())
}
