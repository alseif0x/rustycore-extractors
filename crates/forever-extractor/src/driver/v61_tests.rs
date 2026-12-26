// SPDX-License-Identifier: GPL-3.0-or-later
//! Synthetic non-terrain components for the v61 package test in `terrain_v20`.
use super::{
    v19_reader_tests::{camera_source, numeric_table},
    *,
};
use crate::plan::Plan;

/// Map comes from the synthetic store through the production DB2 read.
pub(super) fn publish_small_components(plan: &Plan, store: &mut LocalStore, run: &mut Run) {
    let source = camera_source(&[7, 11]);
    let mut sections = 0;
    for entry in &plan.db2 {
        if entry.name == "CinematicCamera" {
            publish_v26_db2_table(plan, entry, &source, &[], Vec::new(), run, &mut sections)
                .unwrap();
            continue;
        }
        let read = store
            .read_file_data_id_available_schema_bound_with_limit(entry.id, DB2_FILE_BYTES)
            .unwrap();
        let (bytes, frames, coverage) = read.into_zerofilled_with_coverage();
        publish_v26_db2_table(plan, entry, &bytes, &coverage, frames, run, &mut sections).unwrap();
    }
    run.finish_component(Component::Db2).unwrap();
    for table in gt::Table::ALL {
        let bytes = numeric_table(table.value_columns().unwrap_or(1));
        run.put(Component::GameTables, table.relative_path(), &bytes)
            .unwrap();
    }
    run.finish_component(Component::GameTables).unwrap();
    for id in camera_plan(plan, run, &source).unwrap().file_ids() {
        run.put(Component::Cameras, &cameras::relative_path(*id), b"camera")
            .unwrap();
    }
    run.finish_component(Component::Cameras).unwrap();
}
