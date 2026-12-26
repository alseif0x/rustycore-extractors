// SPDX-License-Identifier: GPL-3.0-or-later
// Authored 2026-10-11: original source-backed terrain orchestration contracts.
//! Terrain planning and complete offline LocalStore-to-MAPS execution.
//! The runner loads complete startup DB2s and WDT/root ADTs, converts tiles and
//! emits whole-map tile lists to a provisional sink. Publication/manifest and
//! full real-client/runtime acceptance remain the caller's separate boundary.

pub mod plan;
pub mod run;
pub mod tilelist;

/// Separate Linux70374 available-Map, complete-selected-tile capability.
#[cfg(target_os = "linux")]
pub mod available_70374;

/// Separate Linux70450 available-Map capability. The shared implementation
/// routes through exact build and catalog gates; this module exposes its own
/// target-bound entry points and profile tokens.
#[cfg(target_os = "linux")]
pub mod available_70450;
#[cfg(target_os = "linux")]
pub mod available_schema_bound;
