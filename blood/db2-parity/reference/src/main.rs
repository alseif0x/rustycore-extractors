// SPDX-License-Identifier: GPL-3.0-or-later
//! The Rust side of the comparison: same cases, same output layout.
use forever_db2::{availability as av, catalog, terrain_sources as ts, CharacterTable, DecodedTable, RecordError, Value};
type Out = Vec<u8>;
const IDS: [&str; 7] = ["pinned-metadata-v1", "wowdbdefs-70205-v1", "wowdbdefs-70338-v1", "wowdbdefs-70374-v1", "wowdbdefs-70425-v1", "wowdbdefs-70450-v1", "wowdbdefs-70862-v1"];
fn p(o: &mut Out, v: u32) { o.extend_from_slice(&v.to_le_bytes()) }
fn s(o: &mut Out, v: &str) { p(o, v.len() as u32); o.extend_from_slice(v.as_bytes()) }
fn table(o: &mut Out, t: &DecodedTable) {
    p(o, t.rows().len() as u32);
    for (id, row) in t.rows() { p(o, *id); p(o, row.len() as u32); for f in row { p(o, f.len() as u32); for v in f { match v {
        Value::Unsigned(v) => { o.push(b'u'); p(o, *v) }
        Value::Unsigned64(v) => { o.push(b'U'); o.extend_from_slice(&v.to_le_bytes()) }
        Value::Signed(v) => { o.push(b'i'); p(o, *v as u32) }
        Value::Signed64(v) => { o.push(b'I'); o.extend_from_slice(&v.to_le_bytes()) }
        Value::FloatBits(v) => { o.push(b'f'); p(o, *v) }
        Value::Text(v) => { o.push(b't'); s(o, v) }
    } } } }
}
trait Dump { fn dump(&self, o: &mut Out); }
impl Dump for ts::MapFields { fn dump(&self, o: &mut Out) { p(o, self.wdt_file_data_id as u32); s(o, &self.name); s(o, &self.directory) } }
impl Dump for ts::VMapFields { fn dump(&self, o: &mut Out) { p(o, self.wdt_file_data_id as u32); p(o, self.parent_map_id as u16 as u32); s(o, &self.name); s(o, &self.directory) } }
impl Dump for ts::NavigationMapFields { fn dump(&self, o: &mut Out) { for v in [self.map_type as u32, self.instance_type as u8 as u32, self.parent_map_id as u16 as u32, self.cosmetic_parent_map_id as u16 as u32, self.flags as u32, self.effective_parent() as u16 as u32] { p(o, v) } } }
impl Dump for ts::GameObjectFields { fn dump(&self, o: &mut Out) { p(o, self.file_data_id) } }
impl Dump for ts::LiquidTypeFields { fn dump(&self, o: &mut Out) { p(o, self.sound_bank as u32); p(o, self.material_id as u32) } }
impl Dump for ts::LiquidMaterialFields { fn dump(&self, o: &mut Out) { p(o, self.flags_bits); p(o, self.lvf as u8 as u32) } }
impl Dump for ts::LiquidObjectFields { fn dump(&self, o: &mut Out) { p(o, self.liquid_type_id as u32) } }
fn rows<T: Dump>(o: &mut Out, r: &[ts::DirectRecord<T>]) { p(o, r.len() as u32); for r in r { p(o, r.id); r.fields.dump(o) } }
fn copies(o: &mut Out, c: &[ts::RecordCopy]) { p(o, c.len() as u32); for c in c { p(o, c.new_id); p(o, c.source_id) } }
fn src<T: Dump>(o: &mut Out, r: &ts::SourceRecords<T>) { rows(o, r.direct_records()); copies(o, r.copies()); p(o, r.decoded_utf8_bytes() as u32) }
fn cover(o: &mut Out, c: &[av::SectionCoverage]) { p(o, c.len() as u32); for c in c { p(o, c.ordinal); p(o, c.declared_records); p(o, c.declared_copies); o.push((c.state == av::SectionState::Admitted) as u8) } }
struct Holed<'a>(&'a [u8], usize, usize);
impl av::Source for Holed<'_> {
    fn declared_bytes(&self) -> u64 { self.0.len() as u64 }
    fn range(&self, at: u64, n: usize) -> Result<&[u8], av::Unavailable> { let a = at as usize; let b = a.checked_add(n).ok_or(av::Unavailable)?; if a < self.2 && b > self.1 { return Err(av::Unavailable) } self.0.get(a..b).ok_or(av::Unavailable) }
}
fn case(o: &mut Out, op: u32, cat: usize, arg: u32, hole: (usize, usize), name: &str, b: &[u8]) -> Result<(), RecordError> {
    let id = IDS[cat];
    let find = || CharacterTable::from_catalog_id(id, name).map_err(|_| RecordError::Unsupported)?.ok_or(RecordError::Schema);
    macro_rules! liquid { ($f:ident) => {{ let r = ts::$f(b)?; src(o, &r); let m = r.materialize()?; p(o, m.len() as u32); for (i, v) in m { p(o, i); v.dump(o) } }} }
    macro_rules! map { ($f:ident) => {{ let r = ts::$f(b)?; src(o, &r); rows(o, &r.materialize()?) }} }
    macro_rules! avail { ($f:ident) => {{ let r = av::$f(&Holed(b, hole.0, hole.1))?; rows(o, r.direct_records()); copies(o, r.copies()); p(o, r.decoded_utf8_bytes() as u32); cover(o, r.sections()); o.push(r.all_sections_admitted() as u8) }} }
    match op {
        0 => table(o, &DecodedTable::read(b, find()?)?),
        1 => { let (t, d) = DecodedTable::read_with_direct_u32_values(b, find()?, arg as usize)?; table(o, &t); p(o, d.len() as u32); for v in d { p(o, v) } }
        2 => match DecodedTable::read_target_high_volume_from_catalog(b, id, name)? { Some(t) => table(o, &t), None => o.extend_from_slice(b"none") },
        3 => DecodedTable::validate_catalog_raw_source_bytes(b, id, name)?,
        4 => DecodedTable::validate_catalog_raw_source_bytes_70450(b, name)?,
        5 => table(o, &DecodedTable::read_regular_sections(b, find()?, arg)?),
        6 => table(o, &DecodedTable::read_regular_sections_with_text(b, find()?, arg)?),
        7 => table(o, &DecodedTable::read_regular_sections_from_catalog(b, id, name, arg)?),
        8 => match (cat, name, arg) {
            (0, "Map", 0) => map!(read_map), (0, "Map", 1) => map!(read_vmap_maps), (0, "Map", _) => src(o, &ts::read_navigation_maps(b)?),
            (5, "Map", 0) => map!(read_map_70450), (5, "Map", 1) => map!(read_vmap_maps_70450), (5, "Map", _) => src(o, &ts::read_navigation_maps_70450(b)?),
            (0, "GameObjectDisplayInfo", _) => src(o, &ts::read_gameobject_display_info(b)?),
            (0, "LiquidType", _) => liquid!(read_liquid_types), (4, "LiquidType", _) => liquid!(read_liquid_types_70425), (5, "LiquidType", _) => liquid!(read_liquid_types_70450), (6, "LiquidType", _) => liquid!(read_liquid_types_70862),
            (0, "LiquidMaterial", _) => liquid!(read_liquid_materials), (4, "LiquidMaterial", _) => liquid!(read_liquid_materials_70425), (5, "LiquidMaterial", _) => liquid!(read_liquid_materials_70450), (6, "LiquidMaterial", _) => liquid!(read_liquid_materials_70862),
            (0, "LiquidObject", _) => liquid!(read_liquid_objects), (5, "LiquidObject", _) => liquid!(read_liquid_objects_70450), (6, "LiquidObject", _) => liquid!(read_liquid_objects_70862),
            _ => o.extend_from_slice(b"skip"),
        },
        9 => match (cat, name, arg) {
            (3, "Map", 0) => avail!(read_map_70374), (4, "Map", 0) => avail!(read_map_70425), (5, "Map", 0) => avail!(read_map_70450), (6, "Map", 0) => avail!(read_map_70862),
            (3, "Map", 1) => avail!(read_vmap_maps_70374), (4, "Map", 1) => avail!(read_vmap_maps_70425), (5, "Map", 1) => avail!(read_vmap_maps_70450), (6, "Map", 1) => avail!(read_vmap_maps_70862),
            (5, "Map", 2) => avail!(read_navigation_maps_70450), (6, "Map", 2) => avail!(read_navigation_maps_70862),
            (3, "GameObjectDisplayInfo", _) => avail!(read_gameobject_display_info_70374), (4, "GameObjectDisplayInfo", _) => avail!(read_gameobject_display_info_70425), (5, "GameObjectDisplayInfo", _) => avail!(read_gameobject_display_info_70450), (6, "GameObjectDisplayInfo", _) => avail!(read_gameobject_display_info_70862),
            _ => o.extend_from_slice(b"skip"),
        },
        _ => {
            let h = Holed(b, hole.0, hole.1);
            let f = match (cat, arg) { (5, 0) => av::read_structure_70450(&h), (5, _) => av::read_structure_70450_for_table(&h, name), (_, 0) => av::read_structure_70862(&h), (_, 1) => av::read_structure_70862_for_table(&h, name), _ => av::read_structure_schema_bound(&h, name) }?;
            p(o, f.tact_payload_sizes.len() as u32);
            for v in f.tact_payload_offsets.iter().chain(&f.tact_payload_sizes) { p(o, *v as u32) }
            cover(o, &f.sections)
        }
    }
    Ok(())
}
fn facts(o: &mut Out) {
    for id in IDS { for t in catalog::tables_for(id).unwrap() {
        s(o, id); s(o, t.name); p(o, t.file_data_id); p(o, t.table_hash.is_some() as u32); p(o, t.table_hash.unwrap_or(0)); p(o, t.layout_hash); p(o, t.index as i32 as u32); p(o, t.parent_index as i32 as u32); p(o, t.file_field_count as u32); p(o, t.field_count as u32);
        for f in t.fields { o.push(f.kind as u8); o.push(f.array_size); o.push(f.signed as u8) }
        if let Some(r) = CharacterTable::named(t.name) { let (h, l, i, n) = r.schema_identity(); s(o, r.name()); for v in [r.file_id(), h, l, i as i32 as u32, n as u32] { p(o, v) } }
    }
        let v = catalog::provenance(id).unwrap(); for t in [v.id, v.source_commit, v.source_blob, v.source_sha256, v.facts_sha256] { s(o, t) } }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = std::fs::read(&a[1]).unwrap();
    let w = |o: usize| u32::from_le_bytes(d[o..o + 4].try_into().unwrap());
    let mut o = Out::new();
    facts(&mut o);
    let mut at = 0;
    while at < d.len() {
        let (n, l) = (w(at) as usize, w(at + 24) as usize);
        let name = std::str::from_utf8(&d[at + 28..at + 28 + l]).unwrap();
        let start = o.len();
        if let Err(e) = case(&mut o, w(at + 4), w(at + 8) as usize, w(at + 12), (w(at + 16) as usize, w(at + 20) as usize), name, &d[at + 28 + l..at + 28 + l + n]) { o.truncate(start); o.extend_from_slice(e.code().as_bytes()); o.push(b'\n') }
        else { o.extend_from_slice(b"ok\n") }
        at += 28 + l + n;
        o.extend_from_slice(format!("#{at}\n").as_bytes());
    }
    std::fs::write(&a[2], o).unwrap();
}
