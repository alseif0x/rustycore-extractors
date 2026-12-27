// SPDX-License-Identifier: GPL-3.0-or-later
//! Authored 2026-11-11: synthetic70862 sections; no client inputs.
use super::*;

fn table70862(name: &str) -> CharacterTable {
    let table = CharacterTable::from_catalog_id(crate::catalog::WOWDBDEFS_70862_CATALOG_ID, name)
        .unwrap()
        .unwrap();
    match table {
        CharacterTable::Catalog(catalog) => assert_eq!(
            catalog.catalog_id(),
            crate::catalog::WOWDBDEFS_70862_CATALOG_ID
        ),
        _ => panic!("expected explicit70862 catalog identity"),
    }
    table
}

fn spec70862(name: &str, ids: &[u32], value: u32) -> Spec {
    let prior = table(name).schema();
    let target = table70862(name).schema();
    assert_eq!(prior.fields, target.fields);
    assert_eq!(prior.index, target.index);
    assert_eq!(prior.parent, target.parent);
    assert_eq!(prior.layout, target.layout);
    assert_eq!(prior.hash, target.hash);
    source_spec(name, ids, value)
}

fn fixture70862(name: &str, specs: Vec<Spec>, tact: &[bool]) -> Input {
    let target = table70862(name).schema();
    let mut input = fixture(name, specs, tact);
    put32(&mut input.data, 152, target.hash.unwrap_or(0));
    put32(&mut input.data, 156, target.layout);
    assert!(
        table70862(name)
            .matches(&crate::Header::parse(input.data[..HEADER].try_into().unwrap()).unwrap())
    );
    input
}

fn one70862(name: &str) -> Input {
    fixture70862(name, vec![spec70862(name, &[7], 1)], &[false])
}

#[test]
fn available70862_identity_and_dispatch_are_independent_of_70450() {
    assert_eq!(
        available::PROFILE_70862,
        "wowdbdefs-70862-available-sections-disabled-v1"
    );
    for (name, file_id, layout) in [
        ("Map", 1_349_477, 0xD43AFAC3),
        ("GameObjectDisplayInfo", 1_266_277, 0x16D1DD61),
    ] {
        let current = table70862(name);
        let previous =
            CharacterTable::from_catalog_id(crate::catalog::WOWDBDEFS_70450_CATALOG_ID, name)
                .unwrap()
                .unwrap();
        assert_ne!(current, previous);
        assert_eq!(current.schema().layout, layout);
        assert_eq!(current.file_id(), file_id);
    }

    let map = one70862("Map");
    let terrain = available::read_map_70862(&map).unwrap();
    let vmap = available::read_vmap_maps_70862(&map).unwrap();
    assert_eq!(terrain.direct_records()[0].fields.wdt_file_data_id, 1);
    assert_eq!(vmap.direct_records()[0].fields.wdt_file_data_id, 1);
    assert!(terrain.all_sections_admitted());
    assert!(vmap.all_sections_admitted());
    let navigation = available::read_navigation_maps_70862(&map).unwrap();
    assert_eq!(navigation.direct_records().len(), 1);
    assert!(navigation.all_sections_admitted());

    let godi = one70862("GameObjectDisplayInfo");
    assert_eq!(
        available::read_gameobject_display_info_70862(&godi)
            .unwrap()
            .direct_records()[0]
            .fields
            .file_data_id,
        1
    );
}

#[test]
fn available70862_preserves_direct_godi_order_and_vmap_copy_policy() {
    let mut godi = spec70862("GameObjectDisplayInfo", &[7, 7, 0], u32::MAX);
    godi.copies = vec![(9, 7), (10, 9)];
    let godi = fixture70862("GameObjectDisplayInfo", vec![godi], &[false]);
    let rows = available::read_gameobject_display_info_70862(&godi).unwrap();
    assert_eq!(
        rows.direct_records()
            .iter()
            .map(|row| (row.id, row.fields.file_data_id))
            .collect::<Vec<_>>(),
        [(7, u32::MAX), (7, u32::MAX), (2, u32::MAX)]
    );
    assert_eq!(rows.copies().len(), 2);

    let mut map = spec70862("Map", &[7], 0);
    map.copies = vec![(8, 7), (9, 8)];
    let map = fixture70862("Map", vec![map], &[false]);
    assert!(
        available::read_map_70862(&map)
            .unwrap()
            .materialize()
            .unwrap()
            .rows()
            .is_empty()
    );
    let vmap = available::read_vmap_maps_70862(&map)
        .unwrap()
        .materialize()
        .unwrap();
    assert_eq!(
        vmap.rows().iter().map(|row| row.id).collect::<Vec<_>>(),
        [7, 8]
    );
    assert_eq!(vmap.direct_records().len(), 1);
}

#[test]
fn available70862_keeps_hole_and_schema_gates_closed() {
    let mut omitted = spec70862("Map", &[5, 6], 0);
    omitted.copies = vec![(20, 5)];
    let admitted = spec70862("Map", &[0], 1);
    let mut input = fixture70862("Map", vec![omitted, admitted], &[true, false]);
    let hole = payload(&input, 0);
    input.holes.push(hole.clone());
    let rows = available::read_vmap_maps_70862(&input).unwrap();
    assert_eq!(rows.sections()[0].state, SectionState::UnknownTact);
    assert_eq!(rows.direct_records()[0].id, 2);
    assert!(
        input
            .reads
            .borrow()
            .iter()
            .all(|range| range.end <= hole.start || range.start >= hole.end)
    );

    for name in ["Map", "GameObjectDisplayInfo"] {
        for (offset, value) in [(152, 0), (156, 0), (140, 1), (176, 1)] {
            let mut invalid = one70862(name);
            put32(&mut invalid.data, offset, value);
            let error = if name == "Map" {
                available::read_map_70862(&invalid).err()
            } else {
                available::read_gameobject_display_info_70862(&invalid).err()
            };
            assert_eq!(error, Some(RecordError::Schema), "{name}@{offset}");
        }
    }
    let mut missing = one70862("Map");
    missing.holes.push(payload(&missing, 0));
    assert_eq!(
        available::read_map_70862(&missing).err(),
        Some(RecordError::Bounds)
    );
}

// The build-70862 v58 table policy uses this build's own demonstrated shapes.
#[test]
fn structural_70862_item_section_budget_is_scoped_and_bounded() {
    for section_count in [17usize, 18] {
        let specs = (0..section_count)
            .map(|index| source_spec("Map", &[index as u32], 1))
            .collect();
        let mut tact = vec![true; section_count];
        tact[0] = false;
        let mut input = fixture("Map", specs, &tact);
        zero_tact_payloads(&mut input);
        if section_count == 17 {
            assert_eq!(
                available::read_structure_70862(&input).err(),
                Some(RecordError::Limit)
            );
            assert_eq!(
                available::read_structure_70862_for_table(&input, "Map").err(),
                Some(RecordError::Limit)
            );
            let facts = available::read_structure_70862_for_table(&input, "Item").unwrap();
            assert_eq!(facts.sections.len(), 17);
            assert_eq!(facts.tact_payload_sizes.len(), 16);
        } else {
            assert_eq!(
                available::read_structure_70862_for_table(&input, "Item").err(),
                Some(RecordError::Limit)
            );
        }
    }
}

#[test]
fn structural_70862_table_value_budgets_are_exact_and_scoped() {
    fn value_fixture(records: usize, fields: usize) -> Input {
        let file_offset = HEADER + SECTION + fields * 4;
        let mut data = vec![0; file_offset];
        data[..4].copy_from_slice(b"WDC5");
        for (at, value) in [
            (4, 5),
            (136, records as u32),
            (140, fields as u32),
            (144, 1),
            (176, fields as u32),
            (200, 1),
            (HEADER + 8, file_offset as u32),
            (HEADER + 12, records as u32),
        ] {
            put32(&mut data, at, value);
        }
        data.resize(file_offset + records, 0);
        Input {
            data,
            holes: Vec::new(),
            reads: RefCell::new(Vec::new()),
        }
    }

    for (table, records, fields) in [
        ("ItemSparse", 19_330usize, 68usize),
        ("SpellEffect", 44_371, 29),
    ] {
        for (extra, admitted) in [(0usize, true), (1, false)] {
            let input = value_fixture(records + extra, fields);
            assert_eq!(
                available::read_structure_70862(&input).err(),
                Some(RecordError::Limit)
            );
            assert_eq!(
                available::read_structure_70862_for_table(&input, "Item").err(),
                Some(RecordError::Limit)
            );
            let result = available::read_structure_70862_for_table(&input, table);
            if admitted {
                assert_eq!(result.unwrap().sections.len(), 1);
            } else {
                assert_eq!(result.err(), Some(RecordError::Limit));
            }
        }
    }
}
