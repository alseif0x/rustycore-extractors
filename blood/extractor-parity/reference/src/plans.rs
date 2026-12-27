// SPDX-License-Identifier: GPL-3.0-or-later
//! Plans of every version, sound and damaged.
use crate::{Dice, Out, Words, blob};
use forever_casc::{Locale, local_index, root};
use forever_db2::catalog;
use forever_extractor::plan::{*, PublicationProfile as P};
use std::path::Path;

pub fn run(w: &mut Words, o: &mut Out) -> Result<(), String> {
    let p = Plan::parse(&w.text())?;
    o.u(p.version().into()); o.s(p.contract()); o.s(&p.render()); o.u(p.requires_keys().into());
    for c in p.offmesh.iter().flatten() { let s = c.source(); for v in [s.map_id, s.row, s.column, s.from[0].to_bits(), s.from[1].to_bits(), s.from[2].to_bits(), s.to[0].to_bits(), s.to[1].to_bits(), s.to[2].to_bits(), s.radius.to_bits(), s.connection_flags.into(), s.area.into(), s.flags.into()] { o.u(v) } }
    Ok(())
}
/// Version, its profile, build, catalogue and parts.
const ALL: &[(u8, P, u32, SchemaCatalog, u8)] = { use SchemaCatalog::*; &[
    (1, P::Legacy, 70170, PinnedMetadataV1, 1), (2, P::Legacy, 70205, PinnedMetadataV1, 7), (3, P::Legacy, 70205, PinnedMetadataV1, 25), (4, P::Legacy, 70205, WowDbDefs70205V1, 9), (5, P::Legacy, 70338, WowDbDefs70338V1, 1), (6, P::Legacy, 70170, PinnedMetadataV1, 57), (8, P::Legacy, 70205, PinnedMetadataV1, 57),
    (9, P::Build70338Db2GtCamerasV1, 70338, WowDbDefs70338V1, 7), (10, P::Build70374Db2OnlyV1, 70374, WowDbDefs70374V1, 1), (11, P::Build70374Db2GtCamerasV1, 70374, WowDbDefs70374V1, 7), (12, P::Build70374AvailableTerrainV1, 70374, WowDbDefs70374V1, 8), (13, P::Build70374CompatibleTerrainV1, 70374, WowDbDefs70374V1, 8), (14, P::Build70425CompatibleCollisionV1, 70425, WowDbDefs70425V1, 16),
    (15, P::Build70450CompatibleCollisionV1, 70450, WowDbDefs70450V1, 16), (16, P::Build70450Db2OnlyV1, 70450, WowDbDefs70450V1, 1), (17, P::Build70450Db2ProvidedKeysV1, 70450, WowDbDefs70450V1, 1), (18, P::Build70450CollisionProvidedKeysV1, 70450, WowDbDefs70450V1, 16), (19, P::Build70450Db2GtCamerasV1, 70450, WowDbDefs70450V1, 7), (20, P::Build70450CompatibleTerrainV1, 70450, WowDbDefs70450V1, 8), (21, P::Build70450NavigationV1, 70450, WowDbDefs70450V1, 57),
    (22, P::Build70450SelectedGeometryV1, 70450, WowDbDefs70450V1, 16), (23, P::Build70450SelectedNavigationV1, 70450, WowDbDefs70450V1, 32), (24, P::Build70450AuthenticatedTerrainV1, 70450, WowDbDefs70450V1, 9), (25, P::Build70450AuthenticatedTerrainPartialMapV1, 70450, WowDbDefs70450V1, 9), (26, P::Build70450Db2PartialV1, 70450, WowDbDefs70450V1, 1), (27, P::Build70450PartialCatalogTerrainV1, 70450, WowDbDefs70450V1, 9),
    (28, P::Build70450AuthenticatedSelectedGeometryV1, 70450, WowDbDefs70450V1, 17), (29, P::Build70450AuthenticatedAvailableGeometryV1, 70450, WowDbDefs70450V1, 17), (30, P::Build70450AvailableRootAbsentGeometryV1, 70450, WowDbDefs70450V1, 17), (31, P::Build70450AvailableModelRootAbsentGeometryV1, 70450, WowDbDefs70450V1, 17), (32, P::Build70450AvailableModelRootAbsentRequestCapacityGeometryV1, 70450, WowDbDefs70450V1, 17),
    (33, P::Build70450AvailableVacatedWmoGeometryV1, 70450, WowDbDefs70450V1, 17), (34, P::Build70450AvailableEmptyWmoGeometryV1, 70450, WowDbDefs70450V1, 17), (35, P::Build70450AvailableUnselectedWmoGeometryV1, 70450, WowDbDefs70450V1, 17), (36, P::Build70450MaterialFilteredWmoGeometryV1, 70450, WowDbDefs70450V1, 17), (37, P::Build70450DependencyHeavyMaterialFilteredWmoGeometryV1, 70450, WowDbDefs70450V1, 17), (38, P::Build70450SourceHeavyMaterialFilteredWmoGeometryV1, 70450, WowDbDefs70450V1, 17),
    (39, P::Build70450ReadHeavyMaterialFilteredWmoGeometryV1, 70450, WowDbDefs70450V1, 17), (40, P::Build70450ModelHeavyMaterialFilteredWmoGeometryV1, 70450, WowDbDefs70450V1, 17), (41, P::Build70450SourceExpandedMaterialFilteredWmoGeometryV1, 70450, WowDbDefs70450V1, 17), (42, P::Build70450ModelOutputExpandedMaterialFilteredWmoGeometryV1, 70450, WowDbDefs70450V1, 17), (43, P::Build70450ModelBytesExpandedMaterialFilteredWmoGeometryV1, 70450, WowDbDefs70450V1, 17), (44, P::Build70450SourceExpandedV2MaterialFilteredWmoGeometryV1, 70450, WowDbDefs70450V1, 17),
    (45, P::Build70450PlacementExpandedMaterialFilteredWmoGeometryV1, 70450, WowDbDefs70450V1, 17), (46, P::Build70450AssemblyExpandedMaterialFilteredWmoGeometryV1, 70450, WowDbDefs70450V1, 17), (47, P::Build70450GameObjectExpandedMaterialFilteredWmoGeometryV1, 70450, WowDbDefs70450V1, 17), (48, P::Build70450GameObjectMissingRootMaterialFilteredWmoGeometryV1, 70450, WowDbDefs70450V1, 17), (49, P::Build70450GameObjectRootAndEncryptedUnavailableMaterialFilteredWmoGeometryV1, 70450, WowDbDefs70450V1, 17),
    (50, P::Build70450LiquidObjectCompleteSourceV1, 70450, WowDbDefs70450V1, 17), (51, P::Build70450LiquidTerrainVmapCombinedV1, 70450, WowDbDefs70450V1, 25), (52, P::Build70450AvailableNavigationV1, 70450, WowDbDefs70450V1, 32), (53, P::Build70450AvailableNavigationV2, 70450, WowDbDefs70450V1, 32), (54, P::Build70450AvailableNavigationV3, 70450, WowDbDefs70450V1, 32), (55, P::Build70450AvailableNavigationV4, 70450, WowDbDefs70450V1, 32), (56, P::Build70450AvailableNavigationV5, 70450, WowDbDefs70450V1, 32), (57, P::Build70450AvailableNavigationV6, 70450, WowDbDefs70450V1, 32),
    (58, P::Build70862Db2PartialV1, 70862, WowDbDefs70862V1, 1), (59, P::SchemaBoundDb2PartialV1, 71000, WowDbDefs70862V1, 1), (60, P::SchemaBoundDb2GtCamerasV1, 71000, WowDbDefs70862V1, 7), (61, P::SchemaBoundDb2GtCamerasTerrainV1, 71000, WowDbDefs70862V1, 15), (62, P::SchemaBoundDb2GtCamerasTerrainVmapV1, 71000, WowDbDefs70862V1, 31), (63, P::SchemaBoundAvailableNavigationV1, 71000, WowDbDefs70862V1, 32),
] };
const CATALOGS: &[SchemaCatalog] = { use SchemaCatalog::*; &[PinnedMetadataV1, WowDbDefs70205V1, WowDbDefs70338V1, WowDbDefs70374V1, WowDbDefs70425V1, WowDbDefs70450V1, WowDbDefs70862V1] };

fn connection(r: &mut Dice, map: u32) -> OffMeshConnection {
    let f = |r: &mut Dice| if r.chance(1) { r.pick(&[f32::NAN, f32::INFINITY]) } else { r.below(9000) as f32 / 7. - 600. }.to_bits();
    OffMeshConnection { map_id: if r.chance(1) { 9 } else { map }, row: if r.chance(1) { 64 } else { r.below(64) as u8 }, column: if r.chance(1) { 200 } else { r.below(64) as u8 }, from_bits: std::array::from_fn(|_| f(r)), to_bits: std::array::from_fn(|_| f(r)), radius_bits: if r.chance(1) { 0 } else { (0.5 + r.below(9) as f32).to_bits() }, direction: if r.chance(1) { 2 } else { r.below(2) as u8 }, area: if r.chance(1) { 64 } else { r.below(64) as u8 }, flags: r.below(65536) as u16 }
}
pub fn plan(r: &mut Dice) -> Plan {
    let (version, publication_profile, build, schema_catalog, components) = r.pick(ALL); let v = u32::from(version); let map = r.pick(&[0u32, 1, 530, 9999]);
    let has = |bit: u8| components & bit != 0; let one = Selection::Map(map);
    let domain = matches!(v, 8 | 21 | 22 | 28) || matches!(v, 14 | 15 | 18) && r.chance(50);
    let decryption = if matches!(v, 2 | 17 | 18) || matches!(v, 3..=6 | 8..=11) && r.chance(30) { Decryption::ProvidedSalsa20V1 } else { Decryption::Disabled };
    let small = r.chance(80); let mut size = |most: u64| if small { 32 + r.below(most) } else { r.pick(&[31, 32, most, most + 1, 128 << 30, (128 << 30) + 1, 64 << 30]) };
    let g = 1u64 << 30; let b = DiskBudget { raw_bytes: size(2 * g), wdt_bytes: size(g / 4), cache_bytes: size(g / 4), placement_bytes: size(g / 4), vmo_bytes: size(g / 2), map_bytes: size(g / 4), output_bytes: size(2 * g) };
    let collision_storage = if has(16) && !(v == 6 && r.chance(50)) { CollisionStorage::LeasedDiskV1(b) } else { CollisionStorage::Resident };
    let mut names: Vec<&str> = vec![];
    if has(1) { names = match v { 24..=25 | 28..=46 => vec!["Map"], 47..=49 => vec!["GameObjectDisplayInfo", "Map"], 50 => vec!["GameObjectDisplayInfo", "Map", "LiquidObject"], 51 => vec!["GameObjectDisplayInfo", "Map", "LiquidObject", "LiquidMaterial", "LiquidType"], 27 | 61 => vec!["Map"], 62 => vec!["GameObjectDisplayInfo", "LiquidMaterial", "LiquidType", "Map"], _ => vec![] }; if has(4) { names.push("CinematicCamera") } if has(32) { names.extend(["Map", "LiquidType"]) } }
    let tables = catalog::tables_for(schema_catalog.id()).unwrap();
    if has(1) && (names.is_empty() || !matches!(v, 24 | 25 | 28..=51) || r.chance(2)) { if r.chance(3) { names = tables.iter().map(|t| t.name).collect() } else { for _ in 0..1 + r.below(5) { names.push(tables[r.below(tables.len() as u64) as usize].name) } } }
    if !matches!(v, 50 | 51) { names.sort(); names.dedup() }
    let db2 = names.iter().map(|n| Entry { name: (*n).into(), id: catalog::tables_for(schema_catalog.id()).unwrap().iter().find(|t| t.name == *n).map_or(7, |t| t.file_data_id) }).collect();
    let navigation = if !has(32) { Selection::None } else if v >= 52 { Selection::All } else if v == 6 { r.pick(&[Selection::All, one, Selection::Tile { map, x: 3, y: 63 }]) } else { one };
    let terrain = if !has(8) { Selection::None } else if matches!(v, 8 | 21) { one } else if matches!(v, 51 | 62 | 6) || r.chance(50) { Selection::All } else { one };
    let mut p = Plan { publication_profile, build, schema_catalog, locale: r.pick(&[Locale::EnUs, Locale::EsEs]), index_layout: r.pick(&[local_index::Layout::Contiguous, local_index::Layout::Paged]), root_layout: r.pick(&[root::Layout::Headerless18125, root::Layout::Header30080, root::Layout::Header50893V1, root::Layout::Header50893V2]), decryption, collision_storage, map_domain: domain.then_some(map), components, db2, terrain, navigation, pack: v >= 14 || r.chance(80), big_base_unit: v == 6 && r.chance(50), skip_liquids: v == 21 && r.chance(50), maximum_slope: if has(32) && v < 22 { r.pick(&[55, 90, 0]) } else { 55 }, non_steep_slope: if has(32) && v < 22 { r.pick(&[55, 0, 90]) } else { 55 }, offmesh: matches!(v, 6 | 8 | 21).then(|| (0..r.pick(&[0, 1, 2, 3])).map(|_| connection(r, map)).collect()) };
    if r.chance(45) { match r.below(14) { // One part that does not belong.
        0 => p.build = r.pick(&[70170, 70205, 70338, 70374, 70425, 70450, 70862, 70863, 0]), 1 => p.schema_catalog = r.pick(CATALOGS), 2 => p.components ^= 1 << r.below(6), 3 => p.decryption = r.pick(&[Decryption::Disabled, Decryption::ProvidedSalsa20V1]), 4 => p.map_domain = r.pick(&[None, Some(map), Some(7)]),
        5 => p.terrain = r.pick(&[Selection::None, Selection::All, one, Selection::Map(77), Selection::Tile { map, x: 1, y: 2 }]), 6 => p.navigation = r.pick(&[Selection::None, Selection::All, one, Selection::Map(77), Selection::Tile { map, x: 1, y: 2 }]), 7 => p.pack ^= true, 8 => p.big_base_unit ^= true, 9 => p.skip_liquids ^= true, 10 => p.maximum_slope = r.pick(&[90, 91, 54]), 11 => p.non_steep_slope = r.pick(&[90, 91, 54, 56]), 12 => p.collision_storage = if has(16) { CollisionStorage::Resident } else { CollisionStorage::LeasedDiskV1(b) }, _ => p.offmesh = r.pick(&[None, Some(())]).map(|()| vec![connection(r, map)]) } }
    p
}
fn spoil(r: &mut Dice, t: &str) -> String {
    let mut l = t.lines().map(String::from).collect::<Vec<_>>(); if l.is_empty() { return "x".into() } let few = l.len().min(28) as u64; let i = if r.chance(85) { r.below(few) } else { r.below(l.len() as u64) } as usize;
    match r.below(26) {
        0 => { l.remove(i); } 1 => { let v = l[i].clone(); l.insert(i, v) } 2 => { let j = r.below(l.len() as u64) as usize; l.swap(i, j) } 3 => l[i].push('\r'), 4 => l[i].push_str("\tx"), 5 => l.push(r.pick(&["", "x", "db2\tMap\t1349477", "db2\tNothing\t1", "db2\tMap"]).into()), 6 => l[i].push('é'),
        7 => { let n = r.pick(&["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "16", "20", "21", "26", "47", "49", "50", "51", "52", "53", "57", "58", "59", "60", "61", "62", "63", "64", "+1", "01", "256"]); l[0] = format!("forever-product\t{n}") }
        8 => { let mut b = std::mem::take(&mut l[i]).into_bytes(); if !b.is_empty() { let at = r.below(b.len() as u64) as usize; b[at] = r.pick(b"0129afAFx:,\t \r") } l[i] = String::from_utf8(b).unwrap_or_default() }
        9 => { let mut f = l[i].split('\t').map(String::from).collect::<Vec<_>>(); f[0] = r.pick(&["collision-storage", "offmesh", "db2", "build", ""]).into(); l[i] = f.join("\t") }
        _ => { let mut f = l[i].split('\t').map(String::from).collect::<Vec<_>>(); if f.len() > 1 { let at = 1 + r.below(f.len() as u64 - 1) as usize; let plus = format!("+{}", f[at]); let pad = format!("0{}", f[at]);
            f[at] = r.pick(&["0", "1", "", "+", "-1", "31", "32", "54", "55", "64", "90", "91", "255", "256", "70450", "70862", "71000", "4294967295", "4294967296", "18446744073709551615", "18446744073709551616", "true", "false", "none", "all", "all-available-maps", "map:0", "map:1", "map:01", "map:", "map", "tile:0:1:2", "tile:0:64:2", "tile:0:1:64", "tile:x:1:2", "tile:0:1", "db2", "db2,vmaps", "vmaps,db2", "db2,db2", "db2,", "gt", "mmaps", "disabled", "provided-salsa20-v1", "declared-skip", "wowdbdefs-70450-v1", "wowdbdefs-70862-v1", "pinned-metadata-v1", "enUS", "deDE", "contiguous", "header-30080", "7f800000", "3F800000", "Map", "LiquidType", "1349477", plus.as_str(), pad.as_str()]).into() } l[i] = f.join("\t") }
    }
    let mut out = l.join("\n"); if !r.chance(4) { out.push('\n') } out
}
pub fn pack(r: &mut Dice, _: usize, _: &Path) -> Vec<u8> {
    let mut t = plan(r).try_render().unwrap_or_else(|e| e.into());
    if r.chance(45) { for _ in 0..1 + r.below(2) { t = spoil(r, &t) } }
    if r.chance(1) { t = r.pick(&["", "\n", "forever-product\t63", "forever-product\t57", "forever-product\t63\n", "forever-product\t57\n", "forever-product\t23\n"]).into() }
    if r.chance(6) { let (a, b) = r.pick(&[("navigation\tall-available-maps", "navigation\tmap:0"), ("navigation\tall-available-maps", "navigation\tmap:5"), ("schema-catalog\twowdbdefs-70862-v1", "schema-catalog\twowdbdefs-70450-v1"), ("components\tdb2,gt", "components\tgt,db2"), ("db2,vmaps", "vmaps,db2"), ("db2,maps", "maps,db2"), ("\n", "\r\n"), ("forever-product\t3", "forever-product\t1"), ("forever-product\t5\n", "forever-product\t4\n"), ("decryption\tdisabled", "decryption\tprovided-salsa20-v1"), ("collision-domain\tall-available-maps", "collision-domain\tmap:1")]); t = t.replace(a, b) }
    if r.chance(1) { let line = t.lines().last().unwrap_or("").to_string(); while t.len() < 131_072 - 200 { t.push_str(&line); t.push('\n'); if line.is_empty() { t.push_str("db2\tMap\t1\n") } } if r.chance(50) { t.push_str(&"x".repeat(131_072 - t.len() + r.below(2) as usize)) } }
    let mut s = vec![]; blob(&mut s, t.as_bytes()); s
}
