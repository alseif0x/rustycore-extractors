// SPDX-License-Identifier: GPL-3.0-or-later
//! Synthetic schema-bound plan admission with terrain.
use super::*;

const MAP: &str = include_str!("../../../../tests/contracts/fixtures/forever-product-v61/map2.tsv");
const ALL: &str =
    include_str!("../../../../tests/contracts/fixtures/forever-product-v61/available.tsv");

#[test]
fn v61_roundtrips_one_map_and_all_available_maps() {
    for (source, terrain) in [(MAP, Selection::Map(2)), (ALL, Selection::All)] {
        let plan = Plan::parse(source).unwrap();
        assert_eq!(
            (plan.version(), plan.build, plan.components),
            (61, 71_619, 15)
        );
        assert_eq!(plan.contract(), "forever-product-v61");
        assert_eq!(plan.terrain, terrain);
        assert!(plan.is_schema_bound() && plan.is_gt_cameras() && plan.is_available_terrain());
        assert!(plan.has_authenticated_map_terrain() && !plan.is_v60() && !plan.is_v27());
        assert_eq!(plan.render(), source);
    }
}

#[test]
fn v61_scope_build_and_tables_are_closed() {
    let plan = Plan::parse(MAP).unwrap();
    for components in (0..=u8::MAX).filter(|mask| *mask != 15) {
        assert_eq!(
            Plan {
                components,
                ..plan.clone()
            }
            .validate(),
            Err("product_plan_component_scope")
        );
    }
    for build in [70_450, 70_862] {
        assert_eq!(
            Plan {
                build,
                ..plan.clone()
            }
            .validate(),
            Err("product_plan_build")
        );
    }
    for source in [
        MAP.replace("db2\tMap\t1349477\n", ""),
        MAP.replace("db2\tCinematicCamera\t1294214\n", ""),
    ] {
        assert_eq!(Plan::parse(&source), Err("product_plan_dependencies"));
    }
}

#[test]
fn v61_rejects_other_terrain_selections_and_older_revisions() {
    let plan = Plan::parse(MAP).unwrap();
    assert_eq!(
        Plan {
            terrain: Selection::None,
            ..plan
        }
        .validate(),
        Err("product_terrain_selection")
    );
    for text in ["all", "none", "tile:2:3:2"] {
        assert!(Plan::parse(&MAP.replace("terrain\tmap:2", &format!("terrain\t{text}"))).is_err());
    }
    for version in [59, 60] {
        let older = MAP.replace(
            "forever-product\t61",
            &format!("forever-product\t{version}"),
        );
        assert_eq!(Plan::parse(&older), Err("product_plan_component_scope"));
    }
}
