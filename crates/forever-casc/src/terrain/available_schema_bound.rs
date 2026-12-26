// SPDX-License-Identifier: GPL-3.0-or-later
//! Linux available-Map terrain for `wowf` builds after 70862 whose Map and
//! liquid tables carry the pinned 70862 schema. ADT and MAPS use the assumption
//! recorded in `forever_terrain::maps::SCHEMA_BOUND_FORMAT_ASSUMPTION`.

use super::{available_70374 as shared, plan};
use crate::local_store::LocalStore;

pub use shared::{CompletedCompatibleFullMaps, Error, Failure, FullMapLimits, Sink};

pub const COMPATIBLE_FULL_MAP_PROFILE: &str = shared::COMPATIBLE_FULL_MAP_PROFILE_SCHEMA_BOUND;

/// Whole-map traversal of the store's own build; only an explicit missing WDT
/// or root ADT is omitted. Callbacks are provisional until completion.
pub fn run_compatible_full_maps(
    store: &mut LocalStore,
    selection: plan::Selection<'_>,
    pack: bool,
    limits: FullMapLimits,
    sink: &mut impl Sink,
) -> Result<CompletedCompatibleFullMaps, Failure> {
    let target = shared::Target::SchemaBound(store.build().build);
    shared::run_compatible_full_maps_for(target, store, selection, pack, limits, sink)
}
