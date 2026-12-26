// SPDX-License-Identifier: GPL-3.0-or-later
//! Synthetic schema-bound DB2-only plan admission for later `wowf` builds.
use super::*;

const SINGLE: &str =
    include_str!("../../../../tests/contracts/fixtures/forever-product-v59/single.tsv");
const MULTIPLE: &str =
    include_str!("../../../../tests/contracts/fixtures/forever-product-v59/multiple.tsv");
const V58: &str =
    include_str!("../../../../tests/contracts/fixtures/forever-product-v58/single.tsv");

#[test]
fn v59_roundtrips_any_later_build_as_its_own_revision() {
    for source in [SINGLE, MULTIPLE] {
        for build in [70_863, 71_542, 71_619, 80_000] {
            let source = source.replace("build\t71542", &format!("build\t{build}"));
            let plan = Plan::parse(&source).unwrap();
            assert_eq!((plan.version(), plan.build), (59, build));
            assert_eq!(plan.contract(), "forever-product-v59");
            assert_eq!(plan.schema_catalog, SchemaCatalog::WowDbDefs70862V1);
            assert!(plan.is_v59() && !plan.is_v58() && !plan.is_v26());
            assert_eq!(plan.render(), source);
        }
    }
}

#[test]
fn v59_and_v58_do_not_admit_each_others_builds() {
    for build in [70_170, 70_450, 70_861, 70_862] {
        assert_eq!(
            Plan::parse(&SINGLE.replace("build\t71542", &format!("build\t{build}"))),
            Err("product_plan_build")
        );
    }
    assert_eq!(
        Plan::parse(&V58.replace("build\t70862", "build\t71542")),
        Err("product_plan_build")
    );
}

#[test]
fn v59_keeps_the_exact_db2_only_scope() {
    let base = Plan::parse(SINGLE).unwrap();
    for (from, to, error) in [
        (
            "wowdbdefs-70862-v1",
            "wowdbdefs-70450-v1",
            "product_plan_schema_catalog",
        ),
        (
            "decryption\tdisabled",
            "decryption\tprovided-salsa20-v1",
            "product_plan_component_scope",
        ),
        (
            "partial_encrypted_sections\tdeclared-skip\n",
            "",
            "product_plan_partial_encrypted_sections",
        ),
    ] {
        assert_eq!(Plan::parse(&SINGLE.replace(from, to)), Err(error));
    }
    for components in (0..=u8::MAX).filter(|mask| *mask != Component::Db2.bit()) {
        assert_eq!(
            Plan {
                components,
                ..base.clone()
            }
            .validate(),
            Err("product_plan_component_scope")
        );
    }
    for changed in [
        Plan {
            terrain: Selection::All,
            ..base.clone()
        },
        Plan {
            pack: false,
            ..base.clone()
        },
        Plan {
            maximum_slope: 54,
            ..base.clone()
        },
    ] {
        assert_eq!(changed.validate(), Err("product_plan_component_scope"));
    }
}
