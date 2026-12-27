// SPDX-License-Identifier: GPL-3.0-or-later
// Modified by the RustyCore Extractors project, 2026-10-19.
// Authored 2026-10-11: product inventory and bounded intrinsic format checks.
//! Does not prove VMap associations, Detour topology, original output parity,
//! full selected geometry inventories or runtime/client completeness.
#[cfg(target_os = "linux")]
use crate::driver::CompleteDb2Source;
use crate::{
    Error,
    driver::validate_db2,
    plan::{CollisionStorage, OffMeshConnection, Plan, Selection},
};
use forever_casc::{
    cameras,
    gametables::catalog as gt,
    integrity,
    package::{self, Artifact, Component, Context},
    terrain,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Read,
    path::Path,
};

#[cfg(target_os = "linux")]
mod compatible_vmaps;
#[cfg(target_os = "linux")]
mod trinity_compat;
#[cfg(target_os = "linux")]
pub use trinity_compat::verify_trinity_compat;
#[cfg(test)]
mod tests;
#[cfg(target_os = "linux")]
mod v10;
#[cfg(all(test, target_os = "linux"))]
#[path = "verify/v26_tests.rs"]
mod v26_tests;
#[cfg(all(test, target_os = "linux"))]
#[path = "verify/v27_tests.rs"]
mod v27_tests;
#[cfg(all(test, target_os = "linux"))]
#[path = "verify/v58_tests.rs"]
mod v58_tests;
#[cfg(target_os = "linux")]
mod v9;

#[cfg(target_os = "linux")]
pub mod links;

#[cfg(target_os = "linux")]
type ArtifactReader<'a> = &'a mut std::fs::File;
#[cfg(not(target_os = "linux"))]
type ArtifactReader<'a> = &'a mut (dyn Read + 'a);

#[derive(Clone, Copy)]
enum Scope {
    Intrinsic,
    #[cfg(target_os = "linux")]
    Links,
}

pub fn verify(
    plan: &Plan,
    output: &Path,
    expected: Option<Context>,
) -> Result<package::Summary, Error> {
    verify_inner(plan, output, expected, Scope::Intrinsic)
}

#[cfg(target_os = "linux")]
pub fn verify_available_navigation_links(
    plan: &Plan,
    source: &Path,
    source_plan: &Path,
    output: &Path,
    expected: Option<Context>,
) -> Result<package::Summary, Error> {
    if plan.is_v57() || plan.is_v63() {
        crate::driver::navigation_v23::v57::verify_links(
            plan,
            source,
            source_plan,
            output,
            expected,
        )
    } else if plan.is_v56() {
        crate::driver::navigation_v23::v56::verify_links(
            plan,
            source,
            source_plan,
            output,
            expected,
        )
    } else if plan.is_v55() {
        crate::driver::navigation_v23::v55::verify_links(
            plan,
            source,
            source_plan,
            output,
            expected,
        )
    } else if plan.is_v54() {
        crate::driver::navigation_v23::v54::verify_links(
            plan,
            source,
            source_plan,
            output,
            expected,
        )
    } else if plan.is_v53() {
        crate::driver::navigation_v23::v53::verify_links(
            plan,
            source,
            source_plan,
            output,
            expected,
        )
    } else {
        crate::driver::navigation_v23::v52::verify_links(
            plan,
            source,
            source_plan,
            output,
            expected,
        )
    }
}

#[cfg(target_os = "linux")]
pub fn verify_links(
    plan: &Plan,
    output: &Path,
    expected: Option<Context>,
) -> Result<package::Summary, Error> {
    verify_inner(plan, output, expected, Scope::Links)
}

/// Linux-only offline verification that also pins and deeply verifies the
/// sealed terrain and VMap packages named by a v23 package's coverage.
#[cfg(target_os = "linux")]
pub fn verify_selected_navigation_links(
    plan: &Plan,
    output: &Path,
    expected: Option<Context>,
    inputs: &crate::driver::SelectedNavigationInputs<'_>,
) -> Result<package::Summary, Error> {
    if !plan.is_v23() {
        return Err("product_navigation_profile".into());
    }
    crate::driver::admit(plan)?;
    crate::driver::navigation_v23::verify_links(plan, output, expected, inputs)
}

#[cfg(target_os = "linux")]
fn uses_target_metadata_preflight(plan: &Plan) -> bool {
    plan.is_gt_cameras()
        || plan.is_v10()
        || plan.is_v16()
        || plan.is_v17()
        || plan.is_available_terrain()
}

#[cfg(target_os = "linux")]
fn verify_existing_package(
    plan: &Plan,
    output: &Path,
    expected: Option<Context>,
    limits: package::Limits,
    metadata_failure: &mut Option<Error>,
    inspect: impl FnMut(&Artifact, &mut std::fs::File) -> Result<(), package::Error>,
) -> Result<package::Summary, package::Error> {
    #[cfg(target_os = "linux")]
    let verified = if uses_target_metadata_preflight(plan) {
        package::verify_with_preflight(
            output,
            expected,
            limits,
            |artifacts| {
                let admitted = if plan.is_v24() {
                    crate::driver::terrain_v20::admit_metadata_v24(plan, artifacts)
                } else {
                    let admitted = if plan.is_v13() {
                        crate::driver::terrain_v13::admit_metadata(plan, artifacts)
                    } else if plan.is_v12() {
                        crate::driver::terrain_v12::admit_metadata(plan, artifacts)
                    } else if plan.is_v10() || plan.is_v16() || plan.is_v17() {
                        v10::admit_metadata(plan, artifacts)
                    } else {
                        v9::admit_metadata(plan, artifacts)
                    };
                    if plan.is_v20() {
                        crate::driver::terrain_v20::admit_metadata(plan, artifacts)
                    } else {
                        admitted
                    }
                };
                admitted.map_err(|error| {
                    *metadata_failure = Some(error);
                    package::Error::Schema
                })
            },
            inspect,
        )
    } else {
        package::verify_with(output, expected, limits, inspect)
    };
    verified
}

fn verify_inner(
    plan: &Plan,
    output: &Path,
    expected: Option<Context>,
    scope: Scope,
) -> Result<package::Summary, Error> {
    plan.validate()?;
    #[cfg(target_os = "linux")]
    if plan.is_v57() || plan.is_v63() {
        if matches!(scope, Scope::Links) {
            return Err("product_navigation_inputs_required".into());
        }
        return crate::driver::navigation_v23::v57::verify(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v56() {
        if matches!(scope, Scope::Links) {
            return Err("product_navigation_inputs_required".into());
        }
        return crate::driver::navigation_v23::v56::verify(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v55() {
        if matches!(scope, Scope::Links) {
            return Err("product_navigation_inputs_required".into());
        }
        return crate::driver::navigation_v23::v55::verify(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v54() {
        if matches!(scope, Scope::Links) {
            return Err("product_navigation_inputs_required".into());
        }
        return crate::driver::navigation_v23::v54::verify(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v53() {
        if matches!(scope, Scope::Links) {
            return Err("product_navigation_inputs_required".into());
        }
        return crate::driver::navigation_v23::v53::verify(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v52() {
        if matches!(scope, Scope::Links) {
            return Err("product_navigation_inputs_required".into());
        }
        return crate::driver::navigation_v23::v52::verify(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v50() || plan.is_v51() {
        return compatible_vmaps::verify_selected_geometry_v50(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v49() {
        return compatible_vmaps::verify_selected_geometry_v49(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v48() {
        return compatible_vmaps::verify_selected_geometry_v48(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v47() {
        return compatible_vmaps::verify_selected_geometry_v47(plan, output, expected);
    }
    crate::driver::admit(plan)?;
    #[cfg(target_os = "linux")]
    if plan.is_v23() {
        if matches!(scope, Scope::Links) {
            return Err("product_navigation_inputs_required".into());
        }
        return crate::driver::navigation_v23::verify_intrinsic(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v22() {
        return compatible_vmaps::verify_selected_geometry_v22(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v28() {
        return compatible_vmaps::verify_selected_geometry_v28(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v29() {
        return compatible_vmaps::verify_selected_geometry_v29(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v30() {
        return compatible_vmaps::verify_selected_geometry_v30(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v31() {
        return compatible_vmaps::verify_selected_geometry_v31(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v32() {
        return compatible_vmaps::verify_selected_geometry_v32(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v33() {
        return compatible_vmaps::verify_selected_geometry_v33(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v34() {
        return compatible_vmaps::verify_selected_geometry_v34(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v35() {
        return compatible_vmaps::verify_selected_geometry_v35(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v46() {
        return compatible_vmaps::verify_selected_geometry_v46(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v45() {
        return compatible_vmaps::verify_selected_geometry_v45(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v44() {
        return compatible_vmaps::verify_selected_geometry_v44(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v43() {
        return compatible_vmaps::verify_selected_geometry_v43(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v42() {
        return compatible_vmaps::verify_selected_geometry_v42(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v41() {
        return compatible_vmaps::verify_selected_geometry_v41(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v40() {
        return compatible_vmaps::verify_selected_geometry_v40(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v39() {
        return compatible_vmaps::verify_selected_geometry_v39(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v38() {
        return compatible_vmaps::verify_selected_geometry_v38(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v37() {
        return compatible_vmaps::verify_selected_geometry_v37(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v36() {
        return compatible_vmaps::verify_selected_geometry_v36(plan, output, expected);
    }
    #[cfg(target_os = "linux")]
    if plan.is_v14() || plan.is_v15() || plan.is_v18() {
        return compatible_vmaps::verify(plan, output, expected);
    }
    let mut limits = package::Limits::default();
    if let CollisionStorage::LeasedDiskV1(budget) = plan.collision_storage {
        limits.total_bytes = budget.output_bytes;
    }
    #[cfg(target_os = "linux")]
    if let (true, CollisionStorage::LeasedDiskV1(budget)) = (plan.is_v62(), plan.collision_storage)
    {
        limits = crate::driver::terrain_v20::package_limits_v51(budget);
    } else if plan.is_v27() || plan.is_v61() {
        limits = crate::driver::terrain_v20::package_limits_v27();
    } else if plan.has_authenticated_map_terrain() {
        limits = crate::driver::terrain_v20::package_limits_v24();
    } else if plan.is_v20() {
        limits = crate::driver::terrain_v20::package_limits();
    } else if plan.is_available_terrain() {
        limits = crate::driver::terrain_v12::package_limits();
    }
    let mut facts = Facts::default();
    #[cfg(target_os = "linux")]
    let mut link_facts = (!plan.is_available_terrain()
        && (matches!(scope, Scope::Links) || plan.map_domain.is_some()))
    .then(links::Facts::default);
    #[cfg(target_os = "linux")]
    if plan.is_v20() {
        link_facts = None;
    }
    #[cfg(not(target_os = "linux"))]
    let _ = scope;
    let mut failure = None;
    #[cfg(target_os = "linux")]
    let partial_db2_paths = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
    #[cfg(target_os = "linux")]
    {
        facts.partial_db2_paths = std::rc::Rc::clone(&partial_db2_paths);
    }
    let inspect = |artifact: &Artifact, file: ArtifactReader<'_>| {
        let mut bytes = Vec::new();
        let result = (|| {
            bytes
                .try_reserve_exact(artifact.bytes as usize)
                .map_err(|_| Error::from("product_allocation"))?;
            file.take(artifact.bytes + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| Error::from("product_input_io"))?;
            if bytes.len() as u64 != artifact.bytes {
                return Err("product_input_changed".into());
            }
            facts.inspect(plan, artifact, &bytes)?;
            #[cfg(target_os = "linux")]
            if let Some(links) = &mut link_facts {
                links.inspect(artifact, &bytes)?;
            }
            Ok(())
        })();
        result.map_err(|mut error: Error| {
            error.component = Some(artifact.component);
            failure = Some(error);
            package::Error::Schema
        })
    };
    #[cfg(target_os = "linux")]
    let mut metadata_failure = None;
    #[cfg(target_os = "linux")]
    let mut manifest_partial_sections = Vec::new();
    #[cfg(target_os = "linux")]
    let mut manifest_partial_tables = Vec::new();
    #[cfg(target_os = "linux")]
    let verified = if plan.is_v25() {
        package::verify_with_preflight_and_partial_sections(
            output,
            expected,
            limits,
            |sections| {
                manifest_partial_sections
                    .try_reserve_exact(sections.len())
                    .map_err(|_| package::Error::Allocation)?;
                manifest_partial_sections.extend_from_slice(sections);
                Ok(())
            },
            |artifacts| {
                crate::driver::terrain_v20::admit_metadata_v24(plan, artifacts).map_err(|error| {
                    metadata_failure = Some(error);
                    package::Error::Schema
                })
            },
            inspect,
        )
    } else if plan.is_v26() || plan.is_v27() || plan.is_v58() || plan.is_schema_bound() {
        package::verify_with_preflight_and_partial_declarations(
            output,
            expected,
            limits,
            |sections| {
                manifest_partial_sections
                    .try_reserve_exact(sections.len())
                    .map_err(|_| package::Error::Allocation)?;
                manifest_partial_sections.extend_from_slice(sections);
                Ok(())
            },
            |tables| {
                manifest_partial_tables
                    .try_reserve_exact(tables.len())
                    .map_err(|_| package::Error::Allocation)?;
                manifest_partial_tables.extend_from_slice(tables);
                let mut paths = partial_db2_paths.borrow_mut();
                paths
                    .try_reserve_exact(tables.len())
                    .map_err(|_| package::Error::Allocation)?;
                paths.extend(tables.iter().map(|table| table.path.clone()));
                Ok(())
            },
            |artifacts| {
                if plan.is_v60() {
                    v9::admit_metadata(plan, artifacts).map_err(|error| {
                        metadata_failure = Some(error);
                        package::Error::Schema
                    })?;
                }
                if plan.is_schema_bound_terrain() {
                    let (terrain, others): (Vec<_>, Vec<_>) = artifacts
                        .iter()
                        .filter(|artifact| {
                            !(plan.is_v62() && artifact.component == Component::Collision)
                        })
                        .cloned()
                        .partition(|artifact| artifact.component == Component::Terrain);
                    v9::admit_metadata(plan, &others)
                        .and_then(|()| {
                            crate::driver::terrain_v20::admit_metadata_v61(plan, &terrain)
                        })
                        .map_err(|error| {
                            metadata_failure = Some(error);
                            package::Error::Schema
                        })?;
                }
                if plan.is_v27() {
                    crate::driver::terrain_v20::admit_metadata_v24(plan, artifacts).map_err(
                        |error| {
                            metadata_failure = Some(error);
                            package::Error::Schema
                        },
                    )?;
                }
                Ok(())
            },
            inspect,
        )
    } else {
        verify_existing_package(
            plan,
            output,
            expected,
            limits,
            &mut metadata_failure,
            inspect,
        )
    };
    #[cfg(not(target_os = "linux"))]
    let verified = package::verify_with(output, expected, limits, inspect);
    #[cfg(target_os = "linux")]
    let summary = verified.map_err(|e| metadata_failure.or(failure).unwrap_or_else(|| e.into()))?;
    #[cfg(not(target_os = "linux"))]
    let summary = verified.map_err(|e| failure.unwrap_or_else(|| e.into()))?;
    let context = summary.context;
    if context.build != plan.build
        || context.locale != plan.locale
        || context.components != plan.components
        || context.plan_sha256 != integrity::digest(plan.render().as_bytes())
    {
        return Err("product_plan_mismatch".into());
    }
    if facts.db2 != plan.db2.iter().map(|e| e.name.clone()).collect()
        || (plan.contains(Component::GameTables) && facts.gt != gt::Table::ALL.len())
        || (plan.contains(Component::Cameras)
            && &facts.cameras
                != facts
                    .camera_source
                    .as_ref()
                    .ok_or("product_camera_source")?)
        || (plan.contains(Component::Collision) && !plan.is_v62() && !facts.dtree)
    {
        return Err("product_inventory".into());
    }
    #[cfg(target_os = "linux")]
    if plan.is_v25() {
        let tact_sizes = facts
            .partial_map_section_sizes
            .as_deref()
            .ok_or("product_partial_map_db2")?;
        if !manifest_partial_sections.is_empty() && tact_sizes.is_empty() {
            return Err("product_partial_tact_sections".into());
        }
        if !tact_sizes.is_empty() && manifest_partial_sections.is_empty() {
            return Err("product_partial_undeclared".into());
        }
        if tact_sizes.len() != manifest_partial_sections.len()
            || manifest_partial_sections
                .iter()
                .zip(tact_sizes)
                .any(|(declaration, decoded_size)| declaration.decoded_size != *decoded_size)
        {
            return Err("product_partial_section_count".into());
        }
    }
    #[cfg(target_os = "linux")]
    if plan.is_v26() || plan.is_v27() || plan.is_v58() || plan.is_schema_bound() {
        verify_v26_partial_declarations(
            &facts.partial_db2_payload_sizes,
            &manifest_partial_sections,
            &manifest_partial_tables,
        )?;
    }
    #[cfg(target_os = "linux")]
    if plan.is_v13() {
        facts
            .terrain_v13
            .take()
            .ok_or("product_terrain_coverage")?
            .finish(plan, context)?;
    }
    #[cfg(target_os = "linux")]
    if plan.is_v20() {
        facts
            .terrain_v20
            .take()
            .ok_or("product_terrain_coverage")?
            .finish(plan, context)?;
    } else if plan.has_authenticated_map_terrain() {
        let map = facts
            .authenticated_map
            .as_ref()
            .ok_or("product_terrain_coverage_authentication")?;
        facts
            .terrain_v20
            .take()
            .ok_or("product_terrain_coverage")?
            .finish_authenticated(plan, context, map)?;
    }
    #[cfg(target_os = "linux")]
    if plan.is_v12() {
        facts
            .terrain_v12
            .take()
            .ok_or("product_terrain_coverage")?
            .finish(plan, context)?;
    }
    facts.finish_domain(plan)?;
    #[cfg(target_os = "linux")]
    if let Some(links) = link_facts {
        links.finish(plan)?;
    }
    #[cfg(target_os = "linux")]
    if plan.is_v62() {
        let geometry = compatible_vmaps::verify_schema_bound_geometry(plan, output, Some(context))?;
        if geometry.inventory_sha256 != summary.inventory_sha256 {
            return Err("product_input_changed".into());
        }
    }
    Ok(summary)
}

#[cfg(target_os = "linux")]
fn v26_partial_extents_match(
    payload_sizes: &[u64],
    sections: &[package::PartialEncryptedSection],
) -> bool {
    let mut index = 0usize;
    for payload_size in payload_sizes {
        let mut remaining = *payload_size;
        if remaining == 0 {
            while sections
                .get(index)
                .is_some_and(|section| section.decoded_size == 0)
            {
                index += 1;
            }
        }
        while remaining > 0 {
            let Some(section) = sections.get(index) else {
                return false;
            };
            if section.decoded_size == 0 || section.decoded_size > remaining {
                return false;
            }
            remaining -= section.decoded_size;
            index += 1;
        }
    }
    index == sections.len()
}

#[cfg(target_os = "linux")]
fn verify_v26_partial_declarations(
    structural: &BTreeMap<String, Vec<u64>>,
    global_sections: &[package::PartialEncryptedSection],
    tables: &[package::PartialEncryptedTable],
) -> Result<(), Error> {
    if !global_sections.is_empty() {
        return Err("product_partial_manifest_scope".into());
    }
    let mut declarations = BTreeMap::new();
    for table in tables {
        if !structural.contains_key(&table.path) {
            return Err("product_partial_declared_file_missing".into());
        }
        if declarations.insert(table.path.as_str(), table).is_some() {
            return Err("product_partial_declaration_extra".into());
        }
    }
    for (path, payload_sizes) in structural {
        let declaration = declarations.remove(path.as_str());
        if payload_sizes.is_empty() {
            if declaration.is_some() {
                return Err("product_partial_overdeclared".into());
            }
            continue;
        }
        let table = declaration.ok_or("product_partial_undeclared")?;
        if !v26_partial_extents_match(payload_sizes, &table.sections) {
            return Err("product_partial_section_count".into());
        }
    }
    if !declarations.is_empty() {
        return Err("product_partial_declared_file_missing".into());
    }
    Ok(())
}

#[derive(Default)]
struct Facts {
    #[cfg(target_os = "linux")]
    partial_db2_paths: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    #[cfg(target_os = "linux")]
    terrain_v12: Option<crate::driver::terrain_v12::VerifyFacts>,
    #[cfg(target_os = "linux")]
    terrain_v13: Option<crate::driver::terrain_v13::VerifyFacts>,
    #[cfg(target_os = "linux")]
    terrain_v20: Option<crate::driver::terrain_v20::VerifyFacts>,
    #[cfg(target_os = "linux")]
    authenticated_map: Option<crate::driver::terrain_v20::AuthenticatedMap>,
    #[cfg(target_os = "linux")]
    partial_map_section_sizes: Option<Vec<u64>>,
    #[cfg(target_os = "linux")]
    partial_db2_payload_sizes: BTreeMap<String, Vec<u64>>,
    db2: BTreeSet<String>,
    gt: usize,
    cameras: BTreeSet<u32>,
    camera_source: Option<BTreeSet<u32>>,
    trees: BTreeMap<u32, usize>,
    dtree: bool,
    domain: Option<crate::map_domain::Domain>,
    domain_terrain_maps: Vec<u32>,
    domain_terrain_lists: Vec<u32>,
    domain_collision_maps: Vec<u32>,
    domain_collision_payload_maps: Vec<u32>,
    domain_navigation_globals: Vec<u32>,
}
impl Facts {
    fn finish_domain(&self, plan: &Plan) -> Result<(), Error> {
        if plan.map_domain.is_none() {
            return Ok(());
        }
        let domain = self.domain.as_ref().ok_or("product_map_domain_source")?;
        if Some(domain.requested()) != plan.map_domain {
            return Err("product_map_domain_source".into());
        }
        let mismatch = |code, component| Error {
            code,
            component: Some(component),
        };
        if domain.ids().len() != self.domain_terrain_lists.len()
            || domain
                .ids()
                .iter()
                .any(|id| !self.domain_terrain_lists.contains(id))
            || self
                .domain_terrain_maps
                .iter()
                .any(|&id| !domain.contains(id))
        {
            return Err(mismatch("product_map_domain_terrain", Component::Terrain));
        }
        if self
            .domain_collision_maps
            .iter()
            .any(|&id| !domain.contains(id))
            || self.trees.len() != domain.ids().len()
            || domain.ids().iter().any(|id| !self.trees.contains_key(id))
        {
            return Err(mismatch(
                "product_map_domain_collision",
                Component::Collision,
            ));
        }
        let own_navigation = |id: &u32| {
            self.domain_terrain_maps.contains(id) || self.domain_collision_payload_maps.contains(id)
        };
        let mut expected_globals = domain.ids().iter().filter(|id| own_navigation(id));
        if plan.contains(Component::Navigation)
            && (self.domain_navigation_globals.len() != expected_globals.clone().count()
                || expected_globals.any(|id| !self.domain_navigation_globals.contains(id)))
        {
            return Err(mismatch(
                "product_map_domain_navigation",
                Component::Navigation,
            ));
        }
        Ok(())
    }
    fn inspect(&mut self, plan: &Plan, artifact: &Artifact, bytes: &[u8]) -> Result<(), Error> {
        #[cfg(target_os = "linux")]
        if plan.is_v62() && artifact.component == Component::Collision {
            // Verified as one inventory after this pass; a map without
            // placements has an empty list.
            return Ok(());
        }
        if bytes.is_empty() {
            return Err("product_empty_artifact".into());
        }
        #[cfg(target_os = "linux")]
        if (plan.is_v27() || plan.is_schema_bound_terrain())
            && artifact.component == Component::Terrain
        {
            return self
                .terrain_v20
                .get_or_insert_with(crate::driver::terrain_v20::VerifyFacts::new)
                .inspect(artifact, bytes, plan.build);
        }
        #[cfg(target_os = "linux")]
        if (plan.is_v26() || plan.is_v27() || plan.is_v58() || plan.is_schema_bound())
            && !((plan.is_v60() || plan.is_schema_bound_terrain())
                && artifact.component != Component::Db2)
        {
            if artifact.component != Component::Db2 || bytes.len() > 16 * 1024 * 1024 {
                return Err("product_inventory".into());
            }
            let prefix = format!("dbc/{}/", plan.locale.name());
            let name = artifact
                .path
                .strip_prefix(&prefix)
                .and_then(|value| value.strip_suffix(".db2"))
                .ok_or("product_artifact_name")?;
            if !plan.db2.iter().any(|entry| entry.name == name)
                || artifact.path != format!("{prefix}{name}.db2")
            {
                return Err("product_inventory".into());
            }
            if plan.is_schema_bound() {
                crate::driver::require_schema_bound(bytes, name)?;
            }
            let payload_sizes = if self
                .partial_db2_paths
                .borrow()
                .iter()
                .any(|path| path == &artifact.path)
            {
                if plan.is_schema_bound() {
                    forever_db2::availability::read_structure_schema_bound(
                        &CompleteDb2Source(bytes),
                        name,
                    )
                } else if plan.is_v58() {
                    forever_db2::availability::read_structure_70862_for_table(
                        &CompleteDb2Source(bytes),
                        name,
                    )
                } else {
                    forever_db2::availability::read_structure_70450_for_table(
                        &CompleteDb2Source(bytes),
                        name,
                    )
                }
                .map_err(|error| Error::from(error.code()))?
                .tact_payload_sizes
            } else {
                let metadata = forever_db2::Metadata::read(&mut std::io::Cursor::new(bytes))
                    .map_err(|error| Error::from(error.code()))?;
                if metadata
                    .sections
                    .iter()
                    .any(|section| section.tact_declared)
                {
                    return Err("product_partial_undeclared".into());
                }
                Vec::new()
            };
            if (plan.is_v60() || plan.is_schema_bound_terrain()) && name == "CinematicCamera" {
                self.camera_source = Some(cameras::discover_70862(bytes)?.file_ids().clone());
            }
            if (plan.is_v27() || plan.is_schema_bound_terrain()) && name == "Map" {
                if self.authenticated_map.is_some() {
                    return Err("product_inventory".into());
                }
                self.authenticated_map = Some(crate::driver::terrain_v20::authenticate_map(
                    bytes, plan.build,
                )?);
            }
            if self
                .partial_db2_payload_sizes
                .insert(artifact.path.clone(), payload_sizes)
                .is_some()
            {
                return Err("product_inventory".into());
            }
            self.db2.insert(name.to_owned());
            return Ok(());
        }
        #[cfg(target_os = "linux")]
        if plan.is_v24() || plan.is_v25() {
            match artifact.component {
                Component::Db2 => {
                    let expected = format!("dbc/{}/Map.db2", plan.locale.name());
                    if artifact.path != expected
                        || bytes.len() > 16 * 1024 * 1024
                        || self.authenticated_map.is_some()
                    {
                        return Err("product_inventory".into());
                    }
                    if plan.is_v25() {
                        self.partial_map_section_sizes =
                            Some(crate::driver::validate_partial_map(bytes)?);
                    } else {
                        validate_db2(plan, "Map", bytes)?;
                    }
                    self.authenticated_map = Some(crate::driver::terrain_v20::authenticate_map(
                        bytes, plan.build,
                    )?);
                    self.db2.insert("Map".into());
                    return Ok(());
                }
                Component::Terrain => {
                    return self
                        .terrain_v20
                        .get_or_insert_with(crate::driver::terrain_v20::VerifyFacts::new)
                        .inspect(artifact, bytes, plan.build);
                }
                _ => return Err("product_inventory".into()),
            }
        }
        #[cfg(target_os = "linux")]
        if plan.is_v20() {
            return self
                .terrain_v20
                .get_or_insert_with(crate::driver::terrain_v20::VerifyFacts::new)
                .inspect(artifact, bytes, plan.build);
        }
        #[cfg(target_os = "linux")]
        if plan.is_v13() {
            return self
                .terrain_v13
                .get_or_insert_with(crate::driver::terrain_v13::VerifyFacts::new)
                .inspect(artifact, bytes);
        }
        #[cfg(target_os = "linux")]
        if plan.is_v12() {
            return self
                .terrain_v12
                .get_or_insert_with(crate::driver::terrain_v12::VerifyFacts::new)
                .inspect(artifact, bytes);
        }
        let path = &artifact.path;
        match artifact.component {
            Component::Db2 => {
                let prefix = format!("dbc/{}/", plan.locale.name());
                let name = path
                    .strip_prefix(&prefix)
                    .and_then(|v| v.strip_suffix(".db2"))
                    .ok_or("product_artifact_name")?;
                if !plan.db2.iter().any(|e| e.name == name) || bytes.len() > 16 * 1024 * 1024 {
                    return Err("product_inventory".into());
                }
                validate_db2(plan, name, bytes)?;
                if name == "Map"
                    && let Some(requested) = plan.map_domain
                {
                    self.domain = Some(if plan.is_v21() {
                        crate::map_domain::Domain::derive_70450(
                            bytes,
                            requested,
                            plan.contains(Component::Navigation),
                        )?
                    } else {
                        crate::map_domain::Domain::derive(
                            bytes,
                            requested,
                            plan.contains(Component::Navigation),
                        )?
                    });
                }
                if name == "Map"
                    && plan
                        .offmesh
                        .as_ref()
                        .is_some_and(|connections| !connections.is_empty())
                {
                    let source = if plan.is_v21() {
                        forever_db2::terrain_sources::read_navigation_maps_70450(bytes)
                    } else {
                        forever_db2::terrain_sources::read_navigation_maps(bytes)
                    }
                    .map_err(|error| Error::from(error.code()))?;
                    if source.direct_records().is_empty() {
                        return Err("product_offmesh_empty_map".into());
                    }
                }
                if name == "CinematicCamera" && plan.contains(Component::Cameras) {
                    self.camera_source = Some(
                        if plan.is_v11() {
                            cameras::discover_70374(bytes)?
                        } else if plan.is_v9() {
                            cameras::discover_with_contract(
                                cameras::CameraContract::Build70338V1,
                                bytes,
                            )?
                        } else {
                            cameras::discover(bytes)?
                        }
                        .file_ids()
                        .clone(),
                    );
                }
                self.db2.insert(name.into());
            }
            Component::GameTables => {
                let table = gt::Table::ALL
                    .into_iter()
                    .find(|t| t.relative_path() == path)
                    .ok_or("product_artifact_name")?;
                if bytes.len() > forever_casc::gametables::MAX_FILE_BYTES {
                    return Err("product_file_limit".into());
                }
                if table.value_columns().is_some() {
                    gt::parse_numeric(bytes, table).map_err(|e| Error::from(e.code()))?;
                }
                self.gt += 1;
            }
            Component::Cameras => {
                let value = path
                    .strip_prefix("cameras/FILE")
                    .and_then(|v| v.strip_suffix(".xxx"))
                    .ok_or("product_artifact_name")?;
                let id = u32::from_str_radix(value, 16)
                    .map_err(|_| Error::from("product_artifact_name"))?;
                if cameras::relative_path(id) != *path || bytes.len() > cameras::MAX_FILE_BYTES {
                    return Err("product_artifact_name".into());
                }
                self.cameras.insert(id);
            }
            Component::Terrain => {
                if let Some(map) = path
                    .strip_prefix("maps/")
                    .and_then(|v| v.strip_suffix(".tilelist"))
                {
                    let id = decimal(map)?;
                    if plan.map_domain.is_some() {
                        domain_map(&mut self.domain_terrain_lists, id)?;
                    } else {
                        admit(plan.terrain, id, None, false)?;
                    }
                    if path != &format!("maps/{id:04}.tilelist") {
                        return Err("product_artifact_name".into());
                    }
                    (if plan.build == 70450 {
                        terrain::tilelist::verify_70450(bytes, plan.build)
                    } else {
                        terrain::tilelist::verify(bytes, plan.build)
                    })
                    .map_err(|_| Error::from("product_tilelist"))?;
                } else {
                    let (map, x, y) = terrain_map_name(path)?;
                    if plan.map_domain.is_some() {
                        domain_map(&mut self.domain_terrain_maps, map)?;
                    } else {
                        admit(plan.terrain, map, Some((x, y)), false)?;
                    }
                    (if plan.build == 70450 {
                        forever_terrain::maps::verify_70450(bytes, plan.build, 128 * 1024 * 1024)
                    } else {
                        forever_terrain::maps::verify(bytes, plan.build, 128 * 1024 * 1024)
                    })
                    .map_err(|e| Error::from(e.code()))?;
                }
            }
            Component::Collision => {
                use forever_vmap::{assembly, gameobject_models, vmo};
                if path == "vmaps/GameObjectModels.dtree" {
                    gameobject_models::Dtree::parse(bytes, Default::default())
                        .map_err(|e| Error::from(e.code()))?;
                    self.dtree = true;
                } else if path.ends_with(".vmo") && path[6..].split('/').count() == 1 {
                    vmo::View::parse(bytes, Default::default())
                        .map_err(|e| Error::from(e.code()))?;
                } else {
                    let (folder, file) = path
                        .strip_prefix("vmaps/")
                        .and_then(|v| v.split_once('/'))
                        .ok_or("product_artifact_name")?;
                    let map = decimal(folder)?;
                    if plan.map_domain.is_some() {
                        domain_map(&mut self.domain_collision_maps, map)?;
                    }
                    if folder != format!("{map:04}") {
                        return Err("product_artifact_name".into());
                    }
                    if file == format!("{map:04}.vmtree") {
                        let tree = assembly::Tree::parse_intrinsic(bytes, Default::default())
                            .map_err(|e| Error::from(e.code()))?;
                        self.trees.insert(map, tree.bih().stats().primitive_count);
                    } else {
                        let count = self.trees.get(&map).copied().ok_or("product_vmap_tree")?;
                        collision_tile_name(file, map)?;
                        if file.ends_with(".vmtileidx") {
                            assembly::IndexView::parse(bytes, count, Default::default())
                                .map_err(|e| Error::from(e.code()))?;
                        } else {
                            assembly::TileView::parse(bytes, Default::default())
                                .map_err(|e| Error::from(e.code()))?;
                            if plan.map_domain.is_some() {
                                domain_map(&mut self.domain_collision_payload_maps, map)?;
                            }
                        }
                    }
                }
            }
            Component::Navigation => {
                use forever_navigation::mmap;
                let name = path.strip_prefix("mmaps/").ok_or("product_artifact_name")?;
                if let Some(map) = name.strip_suffix(".mmap") {
                    let id = decimal(map)?;
                    if plan.map_domain.is_none() {
                        admit(plan.navigation, id, None, true)?;
                    }
                    if plan.map_domain.is_some() {
                        domain_map(&mut self.domain_navigation_globals, id)?;
                    }
                    if path != &mmap::global_path(id) {
                        return Err("product_artifact_name".into());
                    }
                    let global = mmap::GlobalView::parse(bytes, id, Default::default())
                        .map_err(|e| Error::from(e.code()))?;
                    verify_offmesh_sources(plan, id, &global)?;
                } else {
                    let parts: Vec<_> = name
                        .strip_suffix(".mmtile")
                        .ok_or("product_artifact_name")?
                        .split('_')
                        .collect();
                    if parts.len() != 3 {
                        return Err("product_artifact_name".into());
                    }
                    let map = decimal(parts[0])?;
                    let row = decimal(parts[1])?;
                    let col = decimal(parts[2])?;
                    if plan.map_domain.is_none() {
                        admit(plan.navigation, map, Some((col, row)), true)?;
                    }
                    if row >= 64
                        || col >= 64
                        || mmap::tile_path(map, row as u8, col as u8)
                            .map_err(|e| Error::from(e.code()))?
                            != *path
                    {
                        return Err("product_artifact_name".into());
                    }
                    mmap::TileView::parse(bytes, Default::default())
                        .map_err(|e| Error::from(e.code()))?;
                }
            }
        }
        Ok(())
    }
}
// Five sorted vectors each retain at most1024u32s; one old/new growth
// overlap adds at most another4096bytes. These facts reserve24KiB separately
// from the compact source domain's64KiB, not allocator/RSS accounting.
fn domain_map(maps: &mut Vec<u32>, id: u32) -> Result<(), Error> {
    match maps.binary_search(&id) {
        Ok(_) => Ok(()),
        Err(at) => {
            if maps.len() >= 1024 {
                return Err("product_map_domain_limit".into());
            }
            maps.try_reserve_exact(1)
                .map_err(|_| Error::from("product_allocation"))?;
            if maps.capacity() > 1024 {
                return Err("product_map_domain_limit".into());
            }
            maps.insert(at, id);
            Ok(())
        }
    }
}
fn verify_offmesh_sources(
    plan: &Plan,
    map: u32,
    global: &forever_navigation::mmap::GlobalView<'_>,
) -> Result<(), Error> {
    match &plan.offmesh {
        None if global.sources().len() != 0 => Err("product_offmesh_unsupported".into()),
        None => Ok(()),
        Some(connections) => {
            let expected = connections
                .iter()
                .filter(|connection| connection.map_id == map)
                .copied()
                .map(Ok);
            if global
                .sources()
                .map(OffMeshConnection::from_source)
                .eq(expected)
            {
                Ok(())
            } else {
                Err("product_offmesh_mismatch".into())
            }
        }
    }
}

#[cfg(test)]
mod offmesh_tests;
fn decimal(value: &str) -> Result<u32, Error> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err("product_artifact_name".into());
    }
    value.parse().map_err(|_| "product_artifact_name".into())
}
fn collision_tile_name(file: &str, map: u32) -> Result<(), Error> {
    let (body, suffix) = if let Some(v) = file.strip_suffix(".vmtileidx") {
        (v, "vmtileidx")
    } else {
        (
            file.strip_suffix(".vmtile")
                .ok_or("product_artifact_name")?,
            "vmtile",
        )
    };
    let parts: Vec<_> = body.split('_').collect();
    if parts.len() != 3 {
        return Err("product_artifact_name".into());
    }
    let x = decimal(parts[1])?;
    let y = decimal(parts[2])?;
    if x > 32767 || y > 255 || file != format!("{map:04}_{x:02}_{y:02}.{suffix}") {
        return Err("product_artifact_name".into());
    }
    Ok(())
}

fn terrain_map_name(path: &str) -> Result<(u32, u32, u32), Error> {
    let parts: Vec<_> = path
        .strip_prefix("maps/")
        .and_then(|v| v.strip_suffix(".map"))
        .ok_or("product_artifact_name")?
        .split('_')
        .collect();
    if parts.len() != 3 {
        return Err("product_artifact_name".into());
    }
    let map = decimal(parts[0])?;
    let y = decimal(parts[1])?;
    let x = decimal(parts[2])?;
    if x >= 64
        || y >= 64
        || terrain::plan::map_relative_path(map, x as u8, y as u8)
            .map_err(|e| Error::from(e.code()))?
            != path
    {
        return Err("product_artifact_name".into());
    }
    Ok((map, x, y))
}

fn admit(
    selection: Selection,
    map: u32,
    tile: Option<(u32, u32)>,
    global: bool,
) -> Result<(), Error> {
    let admitted = match selection {
        Selection::None => false,
        Selection::All => true,
        Selection::Map(id) => id == map,
        Selection::Tile { map: id, x, y } => {
            id == map && tile.map_or(global, |(tx, ty)| tx == u32::from(x) && ty == u32::from(y))
        }
    };
    if admitted {
        Ok(())
    } else {
        Err("product_selection_mismatch".into())
    }
}

#[cfg(test)]
mod domain_tests;

#[cfg(all(test, target_os = "linux"))]
mod v19_preflight_tests {
    use super::*;

    #[test]
    fn v19_uses_the_same_gt_camera_metadata_preflight_as_v11() {
        let v19 = Plan::parse(include_str!(
            "../../../tests/contracts/fixtures/forever-product-v19/disabled.tsv"
        ))
        .unwrap();
        let v11 = Plan::parse(include_str!(
            "../../../tests/contracts/fixtures/forever-product-v11/disabled.tsv"
        ))
        .unwrap();
        let v18 = Plan::parse(include_str!(
            "../../../tests/contracts/fixtures/forever-product-v18/all-available-maps.tsv"
        ))
        .unwrap();

        assert!(uses_target_metadata_preflight(&v19));
        assert!(uses_target_metadata_preflight(&v11));
        assert!(!uses_target_metadata_preflight(&v18));
        assert_eq!(
            v9::admit_metadata(&v19, &[]).unwrap_err().code,
            "product_camera_source"
        );
    }
}

#[cfg(all(test, target_os = "linux"))]
mod v20_preflight_tests {
    use super::*;

    #[test]
    fn v20_selects_available_terrain_metadata_preflight() {
        let v20 = Plan::parse(include_str!(
            "../../../tests/contracts/fixtures/forever-product-v20/map2.tsv"
        ))
        .unwrap();
        assert!(v20.is_v20());
        assert!(v20.is_available_terrain());
        assert!(uses_target_metadata_preflight(&v20));
    }
}
