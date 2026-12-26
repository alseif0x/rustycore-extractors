// SPDX-License-Identifier: GPL-3.0-or-later
// Authored 2026-10-16: closed build admission, independent of omission policy.
use super::{Error, LocalStore};

/// The spooled route has no constructor for a later build; this label can never
/// be published by an admitted run.
pub(super) const UNSUPPORTED_SPOOL_PROFILE: &str = "schema-bound-spool-unsupported";

/// Target admission is independent of the omission policy and DB2 coverage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    Build70374,
    Build70425,
    Build70450,
    /// A build after 70862 whose tables carry the pinned 70862 schema.
    SchemaBound(u32),
}
impl Target {
    pub(super) fn check(self, store: &LocalStore) -> Result<(), Error> {
        match self {
            Self::Build70374 => store.check_available_70374(),
            Self::Build70425 => store.check_available_70425(),
            Self::Build70450 => store.check_available_70450(),
            Self::SchemaBound(build) => store.check_available_schema_bound(build),
        }
        .map_err(Error::from_available)
    }
}
