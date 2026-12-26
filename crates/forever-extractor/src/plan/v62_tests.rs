// SPDX-License-Identifier: GPL-3.0-or-later
//! Synthetic schema-bound plan admission with collision geometry.
use super::*;

const ALL: &str =
    include_str!("../../../../tests/contracts/fixtures/forever-product-v62/available.tsv");

#[test]
fn v62_roundtrips_and_extends_v61() {
    let plan = Plan::parse(ALL).unwrap();
    assert_eq!(
        (plan.version(), plan.build, plan.components),
        (62, 71_619, 31)
    );
    assert_eq!(plan.contract(), "forever-product-v62");
    assert_eq!(plan.terrain, Selection::All);
    assert!(plan.is_schema_bound() && plan.is_schema_bound_terrain() && plan.is_gt_cameras());
    assert!(plan.has_authenticated_map_terrain() && !plan.is_v61() && !plan.is_v51());
    assert_eq!(plan.render(), ALL);
}

#[test]
fn v62_scope_build_and_storage_are_closed() {
    let plan = Plan::parse(ALL).unwrap();
    for components in (0..=u8::MAX).filter(|mask| *mask != 31) {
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
    assert_eq!(
        Plan {
            collision_storage: CollisionStorage::Resident,
            ..plan.clone()
        }
        .validate(),
        Err("product_plan_component_scope")
    );
    assert_eq!(
        Plan {
            terrain: Selection::Map(2),
            ..plan
        }
        .validate(),
        Err("product_terrain_selection")
    );
}

#[test]
fn v62_requires_every_geometry_table_and_its_own_labels() {
    for line in [
        "db2\tCinematicCamera\t1294214\n",
        "db2\tGameObjectDisplayInfo\t1266277\n",
        "db2\tLiquidMaterial\t1132538\n",
        "db2\tLiquidType\t1371380\n",
        "db2\tMap\t1349477\n",
    ] {
        assert!(ALL.contains(line));
        assert_eq!(
            Plan::parse(&ALL.replace(line, "")),
            Err("product_plan_dependencies"),
            "{line}"
        );
    }
    for (from, to, error) in [
        (
            SCHEMA_BOUND_GEOMETRY_PRODUCT_PROFILE,
            DB2_TERRAIN_LIQUID_VMAP_PRODUCT_PROFILE,
            "product_plan_collision_profile",
        ),
        (
            SCHEMA_BOUND_GEOMETRY_COVERAGE_PROFILE,
            DB2_TERRAIN_LIQUID_VMAP_COVERAGE_PROFILE,
            "product_plan_collision_coverage",
        ),
        (
            "collision-output-bytes\t2147483648",
            "collision-output-bytes\t2147483649",
            "product_plan_disk_budget",
        ),
    ] {
        assert!(ALL.contains(from));
        assert_eq!(Plan::parse(&ALL.replace(from, to)), Err(error));
    }
    for version in [51, 61] {
        let older = ALL.replace(
            "forever-product\t62",
            &format!("forever-product\t{version}"),
        );
        assert!(Plan::parse(&older).is_err());
    }
}
