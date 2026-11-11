// SPDX-License-Identifier: GPL-3.0-or-later
//! Authored 2026-11-11: complete synthetic70862 liquid sources, without client IO.
use super::*;

fn table70862(name: &str) -> CharacterTable {
    CharacterTable::from_catalog_id(crate::catalog::WOWDBDEFS_70862_CATALOG_ID, name)
        .unwrap()
        .unwrap()
}

fn spec70862(name: &str, ids: &[u32]) -> Spec {
    let prior = table(name).schema();
    let target = table70862(name).schema();
    assert_eq!(prior.fields, target.fields);
    assert_eq!(prior.index, target.index);
    assert_eq!(prior.parent, target.parent);
    assert_eq!(prior.layout, target.layout);
    source_spec(name, ids)
}

fn read70862(name: &str, bytes: &[u8], text_limit: usize) -> Result<Collected, RecordError> {
    let role = match name {
        "LiquidMaterial" => Role::LiquidMaterial,
        "LiquidType" => Role::LiquidType,
        _ => panic!("closed liquid fixture name"),
    };
    terrain::read_liquids_70862(bytes, role, text_limit)
}

#[test]
fn liquid70862_catalog_bindings_are_explicit_and_distinct() {
    for (name, file_id, hash, layout, fields) in [
        ("LiquidMaterial", 1_132_538, 0x8C379329, 0x98E5D7AA, 2),
        ("LiquidType", 1_371_380, 0x6613BED3, 0xD1ECEEC9, 21),
    ] {
        let target = table70862(name);
        let previous =
            CharacterTable::from_catalog_id(crate::catalog::WOWDBDEFS_70450_CATALOG_ID, name)
                .unwrap()
                .unwrap();
        let CharacterTable::Catalog(catalog) = target else {
            panic!("expected fixed70862 catalog");
        };
        assert_eq!(
            catalog.catalog_id(),
            crate::catalog::WOWDBDEFS_70862_CATALOG_ID
        );
        assert_ne!(target, previous);
        assert_eq!(target.file_id(), file_id);
        assert_eq!(target.schema().hash, Some(hash));
        assert_eq!(
            (
                target.schema().layout,
                target.schema().index,
                target.schema().parent
            ),
            (layout, -1, -1)
        );
        assert_eq!(target.schema().fields.len(), fields);
        assert_eq!(target.schema().fields, table(name).schema().fields);
        assert!(
            target.matches(
                &crate::Header::parse(
                    assemble(target, &spec70862(name, &[7]))[..HEADER]
                        .try_into()
                        .unwrap()
                )
                .unwrap()
            )
        );
    }
}

#[test]
fn liquid70862_readers_decode_only_their_build_specific_binding() {
    let mut liquid_type = spec70862("LiquidType", &[0, 7, 7]);
    set_byte(&mut liquid_type, 0, 3, 255);
    set_byte(&mut liquid_type, 0, 14, 128);
    liquid_type.copies = vec![(9, 7), (10, 9)];
    let bytes = assemble(table70862("LiquidType"), &liquid_type);
    let source = terrain::read_liquid_types_70862(&bytes).unwrap();
    assert_eq!(source.direct_records()[0].fields.sound_bank, 255);
    assert_eq!(source.direct_records()[0].fields.material_id, 128);
    assert_eq!(source.materialize().unwrap()[&9].sound_bank, 0);

    let mut material = spec70862("LiquidMaterial", &[7]);
    set_word(&mut material, 0, 0, u32::MAX);
    set_byte(&mut material, 0, 1, 0x80);
    let bytes = assemble(table70862("LiquidMaterial"), &material);
    let source = terrain::read_liquid_materials_70862(&bytes).unwrap();
    assert_eq!(source.direct_records()[0].fields.flags_bits, u32::MAX);
    assert_eq!(source.direct_records()[0].fields.lvf, i8::MIN);

    for role in [Role::Map, Role::GameObject] {
        assert_eq!(
            terrain::read_liquids_70862(&bytes, role, 64).err(),
            Some(RecordError::Schema)
        );
    }
}

#[test]
fn liquid70862_hash_layout_and_physical_shape_gates_remain_strict() {
    for name in ["LiquidMaterial", "LiquidType"] {
        let valid = assemble(table70862(name), &spec70862(name, &[7]));
        for (offset, value) in [(152, 0), (156, 0), (140, 0), (176, 0)] {
            let mut invalid = valid.clone();
            put32(&mut invalid, offset, value);
            assert_eq!(
                read70862(name, &invalid, 64).err(),
                Some(RecordError::Schema)
            );
        }
        let mut trailing = valid.clone();
        trailing.push(0);
        assert_eq!(
            read70862(name, &trailing, 64).err(),
            Some(RecordError::Bounds)
        );
        let mut sparse = valid;
        put16(&mut sparse, 172, 1);
        assert_eq!(
            read70862(name, &sparse, 64).err(),
            Some(RecordError::Unsupported)
        );
    }
}
