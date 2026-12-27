// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

const PLAN: &str = include_str!("../../../../tests/contracts/fixtures/forever-product-v63/all.tsv");

#[test]
fn v63_roundtrips_for_every_later_build() {
    for build in [70_863, 71_619] {
        let text = PLAN.replace("build\t71619", &format!("build\t{build}"));
        let plan = Plan::parse(&text).unwrap();
        assert!(plan.is_v63() && !plan.is_v57() && !plan.is_schema_bound());
        assert_eq!(
            (plan.version(), plan.contract()),
            (63, "forever-product-v63")
        );
        assert_eq!((plan.build, plan.components), (build, 32));
        assert_eq!(plan.navigation, Selection::All);
        assert_eq!(plan.render(), text);
    }
}

#[test]
fn v63_rejects_other_builds_catalogs_and_options() {
    for (old, new) in [
        ("build\t71619", "build\t70450"),
        ("build\t71619", "build\t70862"),
        ("build\t71619", "build\t071619"),
        ("wowdbdefs-70862-v1", "wowdbdefs-70450-v1"),
        ("forever-product\t63", "forever-product\t57"),
        ("all-available-maps", "map:0"),
        ("components\tmmaps", "components\tdb2,mmaps"),
        ("terrain\tnone", "terrain\tall-available-maps"),
        ("pack\ttrue", "pack\tfalse"),
        ("skip-liquids\tfalse", "skip-liquids\ttrue"),
        ("maximum-slope\t55", "maximum-slope\t60"),
    ] {
        assert!(PLAN.contains(old));
        assert!(Plan::parse(&PLAN.replacen(old, new, 1)).is_err(), "{new}");
    }
}
