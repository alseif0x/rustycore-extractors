// SPDX-License-Identifier: GPL-3.0-or-later
//! Synthetic schema-bound DB2, GameTables and camera plan admission.
use super::*;

const PLAN: &str =
    include_str!("../../../../tests/contracts/fixtures/forever-product-v60/selected.tsv");

#[test]
fn v60_roundtrips_later_builds_with_the_exact_component_set() {
    for build in [70_863, 71_619] {
        let source = PLAN.replace("build\t71619", &format!("build\t{build}"));
        let plan = Plan::parse(&source).unwrap();
        assert_eq!(
            (plan.version(), plan.build, plan.components),
            (60, build, 7)
        );
        assert_eq!(plan.contract(), "forever-product-v60");
        assert!(plan.is_v60() && plan.is_schema_bound() && plan.is_gt_cameras());
        assert!(!plan.is_v59() && !plan.is_v19());
        assert_eq!(plan.render(), source);
    }
    assert_eq!(
        Plan::parse(&PLAN.replace("build\t71619", "build\t70862")),
        Err("product_plan_build")
    );
}

#[test]
fn v59_and_v60_component_sets_are_separate() {
    let plan = Plan::parse(PLAN).unwrap();
    for components in (0..=u8::MAX).filter(|mask| *mask != 7) {
        assert_eq!(
            Plan {
                components,
                ..plan.clone()
            }
            .validate(),
            Err("product_plan_component_scope")
        );
    }
    assert_eq!(
        Plan::parse(&PLAN.replace("forever-product\t60", "forever-product\t59")),
        Err("product_plan_component_scope")
    );
}

#[test]
fn v60_requires_the_camera_source_table() {
    let other = PLAN.replace(
        "db2\tCinematicCamera\t1294214",
        "db2\tAccountStoreCategory\t6220124",
    );
    assert_eq!(Plan::parse(&other), Err("product_plan_dependencies"));
    assert_eq!(
        Plan::parse(&PLAN.replace("decryption\tdisabled", "decryption\tprovided-salsa20-v1")),
        Err("product_plan_component_scope")
    );
}
