// SPDX-License-Identifier: GPL-3.0-or-later
//! Synthetic schema-bound DB2, GameTables and camera packages; no client inputs.
use super::{
    v19_reader_tests::{camera_source, numeric_table},
    *,
};
use crate::{plan::Plan, verify::verify};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

struct Lab(PathBuf);
impl Lab {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "rce-v60-synthetic-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
}
impl Drop for Lab {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn plan() -> Plan {
    Plan::parse(include_str!(
        "../../../../tests/contracts/fixtures/forever-product-v60/selected.tsv"
    ))
    .unwrap()
}

/// Publish through the driver's DB2 path and camera discovery, then verify.
fn package(tables: usize, published_cameras: &[u32]) -> Result<usize, &'static str> {
    let (lab, plan) = (Lab::new(), plan());
    let output = lab.0.join("package");
    let context = Context {
        build: plan.build,
        locale: plan.locale,
        components: plan.components,
        source_sha256: [1; 32],
        plan_sha256: integrity::digest(plan.render().as_bytes()),
        producer_sha256: [2; 32],
    };
    let mut run = Run::create(&output, context, &[], Default::default()).unwrap();
    admit_partial_manifest_scope(&plan, &mut run).unwrap();
    let source = camera_source(&[7, 11, 11]);
    publish_v26_db2_table(
        &plan,
        &plan.db2[0],
        &source,
        &[],
        Vec::new(),
        &mut run,
        &mut 0,
    )
    .unwrap();
    run.finish_component(Component::Db2).unwrap();
    for table in gt::Table::ALL.into_iter().take(tables) {
        let bytes = numeric_table(table.value_columns().unwrap_or(1));
        run.put(Component::GameTables, table.relative_path(), &bytes)
            .unwrap();
    }
    run.finish_component(Component::GameTables).unwrap();
    let discovered = camera_plan(&plan, &mut run, &source).unwrap();
    assert_eq!(discovered.file_ids(), &[7, 11].into_iter().collect());
    for id in published_cameras {
        run.put(Component::Cameras, &cameras::relative_path(*id), b"camera")
            .unwrap();
    }
    run.finish_component(Component::Cameras).unwrap();
    run.finish().unwrap();
    verify(&plan, &output, Some(context))
        .map(|summary| summary.files)
        .map_err(|error| error.code)
}

#[test]
fn v60_verifies_one_package_with_all_three_components() {
    assert_eq!(package(20, &[7, 11]), Ok(23));
}

#[test]
fn v60_rejects_missing_tables_and_a_camera_set_unlike_its_source() {
    assert_eq!(package(19, &[7, 11]), Err("product_inventory"));
    assert_eq!(package(20, &[7]), Err("product_inventory"));
    assert_eq!(package(20, &[7, 11, 12]), Err("product_inventory"));
}

#[test]
fn v60_rejects_a_camera_source_with_a_changed_schema() {
    let mut source = camera_source(&[7]);
    source[156] ^= 1;
    let error = require_schema_bound(&source, "CinematicCamera").unwrap_err();
    assert_eq!(error.code, "product_db2_schema_mismatch");
    assert!(cameras::discover_70862(&source).is_err());
}
