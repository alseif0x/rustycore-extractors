// SPDX-License-Identifier: GPL-3.0-or-later
// Modified by the RustyCore Extractors project, 2026-10-19.
// Authored 2026-10-11: bounded offline acquisition-to-raw collision pipeline.
//! Reads complete local files and converts them now; no files are published.
//! All outputs stay owned until successful finish. Names require the existing
//! explicit LocalStore opt-in, and the legacy acquisition profile is unchanged.
//! Source acquisitions are complete and verified; missing doodads, groups,
//! malformed data, ambiguous basename aliases and budgets fail the collector.
//! Only opt-in WDT and WMO-doodad paths can instead declare a guarded raw ROOT
//! absence. Versioned WMO policies can additionally declare intrinsically empty
//! geometry, valid source geometry skipped by selection, or FDID-backed geometry
//! whose triangles are all filtered. V49 can declare a root-present FDID only after
//! strict complete-span BLTE framing and E-wrapper validation; plaintext remains
//! unavailable and unauthenticated. These declarations are distinct and opt-in.
//! An M2 without collision is retained explicitly but cannot validate a doodad.
//! A WMO without raw geometry requires both sets and valid group references.
//! The caller supplies liquid lookups; this module never loads DB2 implicitly.
//! Lookup transitions retain the same store borrow, cache, counters and failures.
//! GameObject requests classify the first four bytes of the complete verified
//! source. Typed requests retain their existing parser admission rules.
//! Neither placement publication, VMap assembly nor runtime loading occurs here.
pub mod assemble;
#[cfg(target_os = "linux")]
pub mod available_70374;
#[cfg(target_os = "linux")]
pub mod compatible;
pub mod gameobjects;
#[cfg(target_os = "linux")]
pub mod geometry;
#[cfg(target_os = "linux")]
pub mod inventory_spool;
mod names;
#[cfg(target_os = "linux")]
pub mod payload;
pub mod placements;
pub mod plan;
#[cfg(target_os = "linux")]
pub mod resources;
pub mod run;
#[cfg(target_os = "linux")]
pub mod spool;
#[cfg(target_os = "linux")]
mod target;
#[cfg(test)]
mod tests;
pub mod world;

use crate::local_store::{self, LocalStore};
use forever_vmap::{
    M2Collision, RawM2,
    wmo::{self, doodads, liquid::LiquidLookup, raw},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    M2,
    Wmo,
}
#[derive(Clone, Copy)]
pub enum InputRef<'a> {
    FileDataId(u32),
    LogicalName(&'a [u8]),
}
pub(in crate::collision) enum WdtRead {
    Present(Vec<u8>, SourceFacts),
    RootAbsent(u32),
    /// ROOT lists the WDT, but every local copy needs a key this store lacks.
    Encrypted(u32),
}
fn diagnostic_kind_for_input(input: InputRef<'_>) -> local_store::ProductDiagnosticRequestKind {
    match input {
        InputRef::FileDataId(id)
            if id == gameobjects::TABLE_FILE_DATA_ID
                || id == world::MAP_FILE_DATA_ID
                || id == world::MATERIAL_FILE_DATA_ID
                || id == world::TYPE_FILE_DATA_ID =>
        {
            local_store::ProductDiagnosticRequestKind::Db2Table
        }
        _ => local_store::ProductDiagnosticRequestKind::Other,
    }
}
#[derive(Clone, Copy)]
pub enum ModelRequest<'a> {
    M2(InputRef<'a>),
    Wmo(InputRef<'a>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelHandle(usize);
impl ModelHandle {
    /// Stable insertion ordinal within this extraction's model collection.
    pub const fn index(self) -> usize {
        self.0
    }
}
/// Classification of an acquired GameObject source. Missing-root and
/// encrypted-unavailable inputs are reported separately by startup outcomes.
/// Textures create no model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameObjectOutcome {
    Model(ModelHandle),
    Texture,
    EncryptedUnavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Collision,
    NoCollision,
    DoodadOnly,
    Vacated,
}

pub(in crate::collision) struct OmissionOptions<'a> {
    pub missing_model: run::MissingModelPolicy,
    pub missing_wmo: run::MissingWmoPolicy,
    pub missing_m2: &'a mut Vec<u32>,
    pub missing_m2_limit: usize,
    pub missing_wmo_ids: &'a mut Vec<u32>,
    pub missing_wmo_limit: usize,
    pub empty_wmo_ids: &'a mut Vec<u32>,
    pub empty_wmo_limit: usize,
    pub unselected_wmo_ids: &'a mut Vec<u32>,
    pub unselected_wmo_limit: usize,
    pub material_filtered_wmo_ids: &'a mut Vec<u32>,
    pub material_filtered_wmo_limit: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub max_file_bytes: usize,
    pub max_reads: usize,
    pub max_models: usize,
    /// Top-level typed and GameObject calls, including textures and cache hits.
    pub max_requests: usize,
    /// Cumulative MODN/MODI requests, including cache hits; MODI zero is absent.
    pub max_dependency_requests: usize,
    /// Cumulative complete acquired bytes, without refunds when sources drop.
    pub max_source_bytes: usize,
    /// Sum of retained raw lengths; a reused cache entry is counted only once.
    pub max_raw_bytes: usize,
    /// Store resident memory plus all live collector vector capacities and
    /// current acquisition/conversion scratch. Excludes stack/allocator overhead
    /// and the caller-owned lookup, whose lifetime is outside this collection.
    pub max_memory_bytes: usize,
    pub m2: forever_vmap::Limits,
    pub wmo: wmo::Limits,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            max_file_bytes: 64 * 1024 * 1024,
            max_reads: 4096,
            max_models: 4096,
            max_requests: 4096,
            max_dependency_requests: 4096,
            max_source_bytes: 256 * 1024 * 1024,
            max_raw_bytes: 256 * 1024 * 1024,
            max_memory_bytes: 1024 * 1024 * 1024,
            m2: forever_vmap::Limits::default(),
            wmo: wmo::Limits::default(),
        }
    }
}
impl Limits {
    #[cfg(target_os = "linux")]
    fn validate_resources(self, profile: resources::Profile) -> Result<(), Error> {
        let cap = profile.collector_limits();
        if !profile.supported()
            || self.max_reads > cap.max_reads
            || self.max_models > cap.max_models
            || self.max_requests > cap.max_requests
            || self.max_dependency_requests > cap.max_dependency_requests
            || self.max_source_bytes > cap.max_source_bytes
            || self.max_raw_bytes > cap.max_raw_bytes
        {
            return Err(Error::InvalidLimits);
        }
        let d = Self::default();
        let mut bounded = self;
        bounded.max_reads = bounded.max_reads.min(d.max_reads);
        if !profile.model_heavy() {
            bounded.max_models = bounded.max_models.min(d.max_models);
        }
        bounded.max_requests = bounded.max_requests.min(d.max_requests);
        bounded.max_dependency_requests = bounded
            .max_dependency_requests
            .min(d.max_dependency_requests);
        if !profile.model_heavy() {
            bounded.max_source_bytes = bounded.max_source_bytes.min(d.max_source_bytes);
        }
        bounded.max_raw_bytes = bounded.max_raw_bytes.min(d.max_raw_bytes);
        if profile.model_heavy() {
            bounded.validate_with_limits(cap.max_models, cap.max_source_bytes)
        } else {
            bounded.validate()
        }
    }
    fn validate(self) -> Result<(), Error> {
        self.validate_with_limits(Self::default().max_models, Self::default().max_source_bytes)
    }
    fn validate_with_limits(self, max_models: usize, max_source_bytes: usize) -> Result<(), Error> {
        let d = Self::default();
        if self.max_file_bytes > d.max_file_bytes
            || self.max_reads > d.max_reads
            || self.max_models > max_models
            || self.max_requests > d.max_requests
            || self.max_dependency_requests > d.max_dependency_requests
            || self.max_source_bytes > max_source_bytes
            || self.max_raw_bytes > d.max_raw_bytes
            || self.max_memory_bytes > d.max_memory_bytes
            || self.m2.max_input_bytes > d.m2.max_input_bytes
            || self.m2.max_vertices > d.m2.max_vertices
            || self.m2.max_indices > d.m2.max_indices
            || self.wmo.max_input_bytes > d.wmo.max_input_bytes
            || self.wmo.max_vertices > d.wmo.max_vertices
            || self.wmo.max_indices > d.wmo.max_indices
            || self.wmo.max_chunks > d.wmo.max_chunks
            || self.wmo.max_groups > d.wmo.max_groups
            || self.wmo.max_metadata_records > d.wmo.max_metadata_records
            || self.wmo.max_projection_bytes > d.wmo.max_projection_bytes
        {
            return Err(Error::InvalidLimits);
        }
        Ok(())
    }
}

/// Availability-only failures without another nested LocalStore error payload.
/// Store failures retain the existing `Error::Store` variant and typed details.
#[cfg(target_os = "linux")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvailableError {
    Blte(crate::blte::Error),
    KeysPresent,
    Build,
    AmbiguousEncoding,
    UnsupportedArchive,
}
#[cfg(target_os = "linux")]
impl AvailableError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Blte(e) => e.code(),
            Self::KeysPresent => "available_source_keys_not_admitted",
            Self::Build => "available_source_build_not_admitted",
            Self::AmbiguousEncoding => "available_source_ambiguous_encoding",
            Self::UnsupportedArchive => "available_source_archive_not_admitted",
        }
    }
}
#[cfg(target_os = "linux")]
impl std::fmt::Display for AvailableError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}
#[cfg(target_os = "linux")]
impl std::error::Error for AvailableError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidLimits,
    Limit,
    Allocation,
    Name,
    GroupName,
    Alias,
    Cycle,
    NoCollision,
    GameObjectMagic,
    State,
    Aborted,
    Store(local_store::Error),
    #[cfg(target_os = "linux")]
    Available(AvailableError),
    M2(forever_vmap::Error),
    Wmo(wmo::Error),
}
impl Error {
    /// Flatten existing store failures; no allocation or loss of candidate facts.
    #[cfg(target_os = "linux")]
    pub const fn from_available(error: local_store::availability::Error) -> Self {
        use local_store::availability::Error as SourceError;
        match error {
            SourceError::Store(e) => Self::Store(e),
            SourceError::Blte(e) => Self::Available(AvailableError::Blte(e)),
            SourceError::KeysPresent => Self::Available(AvailableError::KeysPresent),
            SourceError::Build => Self::Available(AvailableError::Build),
            SourceError::AmbiguousEncoding => Self::Available(AvailableError::AmbiguousEncoding),
            SourceError::UnsupportedArchive => Self::Available(AvailableError::UnsupportedArchive),
        }
    }
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidLimits => "collision_invalid_limits",
            Self::Limit => "collision_policy_limit",
            Self::Allocation => "collision_allocation",
            Self::Name => "collision_invalid_name",
            Self::GroupName => "collision_group_name",
            Self::Alias => "collision_output_alias",
            Self::Cycle => "collision_cycle",
            Self::NoCollision => "collision_no_valid_collision",
            Self::GameObjectMagic => "collision_gameobject_magic",
            Self::State => "collision_invalid_state",
            Self::Aborted => "collision_external_run_failure",
            Self::Store(e) => e.code(),
            #[cfg(target_os = "linux")]
            Self::Available(e) => e.code(),
            Self::M2(e) => e.code(),
            Self::Wmo(e) => e.code(),
        }
    }
}
#[cfg(target_os = "linux")]
impl From<local_store::availability::Error> for Error {
    fn from(error: local_store::availability::Error) -> Self {
        Self::from_available(error)
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}
impl std::error::Error for Error {}

enum Origin {
    Id(u32),
    Name(Vec<u8>),
}
pub struct SourceFacts {
    id: u32,
    key: [u8; 16],
    bytes: usize,
    first_magic: Option<[u8; 4]>,
}
impl SourceFacts {
    pub const fn file_data_id(&self) -> u32 {
        self.id
    }
    pub const fn content_key(&self) -> [u8; 16] {
        self.key
    }
    pub const fn byte_count(&self) -> usize {
        self.bytes
    }
    /// First four source bytes, including dependency reads; never a later chunk.
    pub const fn first_magic(&self) -> Option<[u8; 4]> {
        self.first_magic
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NameBinding {
    pub name_index: u32,
    pub model: ModelHandle,
}
type WmoGeometry = (doodads::Selection, Option<Vec<u8>>, bool, bool, bool);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::collision) enum GeometryInspection {
    None,
    Unselected,
    MaterialFiltered,
}

pub struct WmoMetadata {
    root_bytes: Vec<u8>,
    bindings: Vec<NameBinding>,
    selection: doodads::Selection,
    groups: Vec<SourceFacts>,
    limits: wmo::Limits,
}
impl WmoMetadata {
    /// Immutable complete source retains MODS names/padding, MODD bits and the
    /// original MODN offsets/MODI ordinals, without self-referential borrows.
    pub fn root(&self) -> Result<wmo::Root<'_>, wmo::Error> {
        wmo::Root::parse(&self.root_bytes, self.limits)
    }
    pub fn bindings(&self) -> &[NameBinding] {
        &self.bindings
    }
    pub const fn selection(&self) -> &doodads::Selection {
        &self.selection
    }
    pub fn group_sources(&self) -> &[SourceFacts] {
        &self.groups
    }
}
pub struct Model {
    class: Class,
    name: Vec<u8>,
    origin: Origin,
    pending: bool,
    status: Status,
    raw: Option<Vec<u8>>,
    source: Option<SourceFacts>,
    wmo: Option<WmoMetadata>,
}
impl Model {
    pub const fn class(&self) -> Class {
        self.class
    }
    pub fn output_basename(&self) -> &[u8] {
        &self.name
    }
    pub const fn status(&self) -> Status {
        self.status
    }
    pub fn raw(&self) -> Option<&[u8]> {
        self.raw.as_deref()
    }
    pub fn source(&self) -> Option<&SourceFacts> {
        self.source.as_ref()
    }
    pub fn wmo_metadata(&self) -> Option<&WmoMetadata> {
        self.wmo.as_ref()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    pub build: u32,
    pub reads: usize,
    pub dependency_requests: usize,
    pub source_bytes: usize,
    pub raw_bytes: usize,
    pub models: usize,
}
pub struct Extraction {
    models: Vec<Model>,
    requests: Vec<ModelHandle>,
    facts: Facts,
    resident_bytes: usize,
    store_resident_bytes: usize,
}
#[derive(Clone, Copy)]
pub(crate) struct ExtractionView<'a> {
    models: &'a [Model],
    requests: &'a [ModelHandle],
}
impl<'a> ExtractionView<'a> {
    fn model(self, handle: ModelHandle) -> Option<&'a Model> {
        self.models.get(handle.0)
    }
}
impl Extraction {
    fn view(&self) -> ExtractionView<'_> {
        ExtractionView {
            models: &self.models,
            requests: &self.requests,
        }
    }
    pub fn model(&self, handle: ModelHandle) -> Option<&Model> {
        self.models.get(handle.0)
    }
    pub fn models(&self) -> &[Model] {
        &self.models
    }
    /// Successful model requests in call order. Texture calls have no handle
    /// and are absent; the live collector counts them in `request_calls()`.
    pub fn requests(&self) -> &[ModelHandle] {
        &self.requests
    }
    pub const fn facts(&self) -> Facts {
        self.facts
    }
    /// Final owned Vec capacities after all external/source transfers. This
    /// includes models, metadata, RAW and request handles, not LocalStore,
    /// caller-owned startup/world data, stack or allocator overhead.
    pub const fn resident_bytes(&self) -> usize {
        self.resident_bytes
    }
    /// Snapshot of the separately owned LocalStore's resident capacities at
    /// finish. Charge it while that store remains alive; it is not owned here.
    pub const fn store_resident_bytes(&self) -> usize {
        self.store_resident_bytes
    }
}

pub struct Extractor<'s, 'l, L: LiquidLookup + ?Sized> {
    store: &'s mut LocalStore,
    lookup: &'l L,
    limits: Limits,
    #[cfg(target_os = "linux")]
    resource_profile: resources::Profile,
    models: Vec<Model>,
    requests: Vec<ModelHandle>,
    live: usize,
    external: usize,
    external_sources: usize,
    request_calls: usize,
    shared_started: bool,
    reads: usize,
    dependency_requests: usize,
    source_bytes: usize,
    raw_bytes: usize,
    failed: Option<Error>,
    diagnostic_resource_recorded: bool,
    #[cfg(target_os = "linux")]
    payloads: Option<payload::Repository>,
    // Compatible cache lives in its separate owner but participates in this
    // exact descriptor partition and external residency ledger.
    #[cfg(target_os = "linux")]
    compatible_descriptors: usize,
}
impl<'s, 'l, L: LiquidLookup + ?Sized> Extractor<'s, 'l, L> {
    pub fn new(store: &'s mut LocalStore, lookup: &'l L, limits: Limits) -> Result<Self, Error> {
        limits.validate()?;
        #[cfg(target_os = "linux")]
        {
            Self::new_validated(store, lookup, limits, resources::Profile::BoundedV1)
        }
        #[cfg(not(target_os = "linux"))]
        {
            Self::new_validated(store, lookup, limits)
        }
    }
    #[cfg(target_os = "linux")]
    pub fn new_with_resources(
        store: &'s mut LocalStore,
        lookup: &'l L,
        limits: Limits,
        profile: resources::Profile,
    ) -> Result<Self, Error> {
        if !matches!(
            profile,
            resources::Profile::BoundedV1
                | resources::Profile::RequestHeavyV1
                | resources::Profile::DependencyHeavyV1
                | resources::Profile::SourceHeavyV1
                | resources::Profile::ReadHeavyV1
                | resources::Profile::ModelHeavyV1
                | resources::Profile::SourceExpandedV1
                | resources::Profile::ModelOutputExpandedV1
                | resources::Profile::ModelBytesExpandedV1
                | resources::Profile::SourceExpandedV2
                | resources::Profile::PlacementExpandedV1
                | resources::Profile::AssemblyExpandedV1
                | resources::Profile::GameObjectExpandedV1
                | resources::Profile::GameObjectMissingRootExpandedV1
                | resources::Profile::GameObjectRootAndEncryptedUnavailableExpandedV1
        ) {
            return Err(Error::InvalidLimits);
        }
        limits.validate_resources(profile)?;
        Self::new_validated(store, lookup, limits, profile)
    }
    #[cfg(target_os = "linux")]
    fn new_validated(
        store: &'s mut LocalStore,
        lookup: &'l L,
        limits: Limits,
        resource_profile: resources::Profile,
    ) -> Result<Self, Error> {
        Self::new_validated_inner(store, lookup, limits, resource_profile)
    }
    #[cfg(not(target_os = "linux"))]
    fn new_validated(
        store: &'s mut LocalStore,
        lookup: &'l L,
        limits: Limits,
    ) -> Result<Self, Error> {
        Self::new_validated_inner(store, lookup, limits)
    }
    fn new_validated_inner(
        store: &'s mut LocalStore,
        lookup: &'l L,
        limits: Limits,
        #[cfg(target_os = "linux")] resource_profile: resources::Profile,
    ) -> Result<Self, Error> {
        if store.stats().resident_bytes > limits.max_memory_bytes {
            return Err(Error::Limit);
        }
        store.verify_unchanged().map_err(Error::Store)?;
        Ok(Self {
            store,
            lookup,
            limits,
            #[cfg(target_os = "linux")]
            resource_profile,
            models: Vec::new(),
            requests: Vec::new(),
            live: 0,
            external: 0,
            external_sources: 0,
            request_calls: 0,
            shared_started: false,
            reads: 0,
            dependency_requests: 0,
            source_bytes: 0,
            raw_bytes: 0,
            failed: None,
            diagnostic_resource_recorded: false,
            #[cfg(target_os = "linux")]
            payloads: None,
            #[cfg(target_os = "linux")]
            compatible_descriptors: 0,
        })
    }
    /// Acquire and convert now, retaining everything internally. After any
    /// error, subsequent calls return that same error without further reads.
    pub fn extract(&mut self, request: ModelRequest<'_>) -> Result<ModelHandle, Error> {
        let diagnostic_kind = match request {
            ModelRequest::M2(input) | ModelRequest::Wmo(input) => diagnostic_kind_for_input(input),
        };
        self.extract_with_request_kind(request, diagnostic_kind)
    }
    pub(in crate::collision) fn extract_placement(
        &mut self,
        request: ModelRequest<'_>,
    ) -> Result<ModelHandle, Error> {
        let diagnostic_kind = match request {
            ModelRequest::M2(_) => local_store::ProductDiagnosticRequestKind::RootM2,
            ModelRequest::Wmo(_) => local_store::ProductDiagnosticRequestKind::WmoRoot,
        };
        self.extract_with_request_kind(request, diagnostic_kind)
    }
    pub(in crate::collision) fn extract_placement_with_omissions(
        &mut self,
        request: ModelRequest<'_>,
        omissions: &mut OmissionOptions<'_>,
    ) -> Result<ModelHandle, Error> {
        let diagnostic_kind = match request {
            ModelRequest::M2(_) => local_store::ProductDiagnosticRequestKind::RootM2,
            ModelRequest::Wmo(_) => local_store::ProductDiagnosticRequestKind::WmoRoot,
        };
        let result = (|| {
            self.begin_request()?;
            let (class, input) = match request {
                ModelRequest::M2(r) => (Class::M2, r),
                ModelRequest::Wmo(r) => (Class::Wmo, r),
            };
            let handle = self.obtain_with_omissions(class, input, diagnostic_kind, omissions)?;
            self.record_request(handle)?;
            Ok(handle)
        })();
        self.remember(result)
    }
    pub(in crate::collision) fn declare_root_absent_wmo_doodad_m2(
        &mut self,
        id: u32,
    ) -> Result<bool, Error> {
        let result = (|| {
            self.ready()?;
            names::Prepared::new(InputRef::FileDataId(id), Class::M2)?;
            let diagnostic_request = self.store.begin_product_diagnostic_request(
                local_store::ProductDiagnosticRequestKind::Child,
                Some(id),
            );
            let absent = match self.store.root_has_no_rows(id) {
                Ok(absent) => absent,
                Err(error) => {
                    self.store.record_product_diagnostic_failure(
                        diagnostic_request,
                        error,
                        matches!(error, local_store::Error::InputChanged),
                    );
                    return Err(Error::Store(error));
                }
            };
            if absent {
                self.store
                    .record_product_diagnostic_absence(diagnostic_request);
            }
            Ok(absent)
        })();
        self.remember(result)
    }
    fn extract_with_request_kind(
        &mut self,
        request: ModelRequest<'_>,
        diagnostic_kind: local_store::ProductDiagnosticRequestKind,
    ) -> Result<ModelHandle, Error> {
        let result = (|| {
            self.begin_request()?;
            let (class, input) = match request {
                ModelRequest::M2(r) => (Class::M2, r),
                ModelRequest::Wmo(r) => (Class::Wmo, r),
            };
            let handle = self.obtain(class, input, diagnostic_kind)?;
            self.record_request(handle)?;
            Ok(handle)
        })();
        self.remember(result)
    }
    /// Classify and convert the same complete, verified FDID source. REVM is
    /// WMO, MD20/MD21 are M2, and BLP2 is an explicit texture omission. Unknown
    /// or short sources poison the collector. Cache hits classify the stored
    /// source magic and enforce the same immutable origin and model class.
    /// Textures have no model/cache entry and repeated requests may reread them.
    pub fn extract_gameobject_fdid(&mut self, id: u32) -> Result<GameObjectOutcome, Error> {
        let result = (|| {
            self.begin_request()?;
            let outcome = self
                .obtain_gameobject(id, false, false)?
                .ok_or(Error::State)?;
            if let GameObjectOutcome::Model(handle) = outcome {
                self.record_request(handle)?;
            }
            Ok(outcome)
        })();
        self.remember(result)
    }
    pub(in crate::collision) fn extract_gameobject_fdid_with_root_absence(
        &mut self,
        id: u32,
    ) -> Result<Option<GameObjectOutcome>, Error> {
        let result = (|| {
            self.begin_request()?;
            let outcome = self.obtain_gameobject(id, true, false)?;
            if let Some(GameObjectOutcome::Model(handle)) = outcome {
                self.record_request(handle)?;
            }
            Ok(outcome)
        })();
        self.remember(result)
    }
    #[cfg(target_os = "linux")]
    pub(in crate::collision) fn extract_gameobject_fdid_with_root_or_encrypted_unavailable(
        &mut self,
        id: u32,
    ) -> Result<Option<GameObjectOutcome>, Error> {
        let result = (|| {
            self.begin_request()?;
            let outcome = self.obtain_gameobject(id, true, true)?;
            if let Some(GameObjectOutcome::Model(handle)) = outcome {
                self.record_request(handle)?;
            }
            Ok(outcome)
        })();
        self.remember(result)
    }
    /// Top-level calls charged to `max_requests`, including texture omissions.
    /// Dependency requests have their own counter and do not consume this cap.
    pub const fn request_calls(&self) -> usize {
        self.request_calls
    }
    pub(crate) const fn model_limit(&self) -> usize {
        self.limits.max_models
    }
    #[cfg(target_os = "linux")]
    pub(crate) const fn resources(&self) -> resources::Profile {
        self.resource_profile
    }
    #[cfg(target_os = "linux")]
    pub(in crate::collision) fn set_product_diagnostic_phase(
        &mut self,
        phase: local_store::ProductDiagnosticPhase,
    ) {
        self.store.set_product_diagnostic_phase(phase);
    }
    fn begin_request(&mut self) -> Result<(), Error> {
        self.ready()?;
        if self.request_calls >= self.limits.max_requests {
            return Err(Error::Limit);
        }
        self.request_calls += 1;
        Ok(())
    }
    fn record_request(&mut self, handle: ModelHandle) -> Result<(), Error> {
        let cap = self.vector_reservation_cap(&self.requests, 1, true)?;
        reserve(&mut self.requests, 1, &mut self.live, cap)?;
        self.requests.push(handle);
        #[cfg(target_os = "linux")]
        if self.payloads.is_some() {
            let compact = self.compact_descriptors()?;
            self.payloads
                .as_mut()
                .ok_or(Error::State)?
                .admit_descriptors(compact)
                .map_err(|_| Error::Aborted)?;
        }
        Ok(())
    }
    fn ready(&self) -> Result<(), Error> {
        self.failed.map_or(Ok(()), Err)
    }
    fn remember<T>(&mut self, result: Result<T, Error>) -> Result<T, Error> {
        if let Err(error) = result
            && self.failed.is_none()
        {
            self.record_product_diagnostic_resource();
            self.failed = Some(error);
        }
        result
    }
    pub(in crate::collision) fn record_product_diagnostic_resource(&mut self) {
        if self.diagnostic_resource_recorded {
            return;
        }
        self.diagnostic_resource_recorded = true;
        self.store
            .record_product_diagnostic_resource(local_store::ProductDiagnosticResource {
                request_calls: self.request_calls,
                reads: self.reads,
                dependency_requests: self.dependency_requests,
                source_bytes: self.source_bytes,
                raw_bytes: self.raw_bytes,
                models: self.models.len(),
                resident_bytes: self.live,
                external_bytes: self.external,
                external_source_bytes: self.external_sources,
                store_resident_bytes: self.store.stats().resident_bytes,
                memory_limit: self.limits.max_memory_bytes,
            });
    }
    /// Change only the lookup borrowed for future uncached conversions. The
    /// store borrow, existing raw bytes, handles, budgets and reservations move
    /// unchanged; previously converted WMO liquids are never recomputed.
    pub fn with_lookup<'next, N: LiquidLookup + ?Sized>(
        mut self,
        lookup: &'next N,
    ) -> Result<Extractor<'s, 'next, N>, Error> {
        self.verify()?;
        Ok(Extractor {
            store: self.store,
            lookup,
            limits: self.limits,
            #[cfg(target_os = "linux")]
            resource_profile: self.resource_profile,
            models: self.models,
            requests: self.requests,
            live: self.live,
            external: self.external,
            external_sources: self.external_sources,
            request_calls: self.request_calls,
            shared_started: self.shared_started,
            reads: self.reads,
            dependency_requests: self.dependency_requests,
            source_bytes: self.source_bytes,
            raw_bytes: self.raw_bytes,
            failed: self.failed,
            diagnostic_resource_recorded: self.diagnostic_resource_recorded,
            #[cfg(target_os = "linux")]
            payloads: self.payloads,
            #[cfg(target_os = "linux")]
            compatible_descriptors: self.compatible_descriptors,
        })
    }
    /// Recheck the store snapshot and transfer all retained results together.
    /// A failed collector never exposes earlier successful conversions. Startup
    /// callers must transfer/release their separately owned reservations first.
    pub fn finish(mut self) -> Result<Extraction, Error> {
        self.verify()?;
        if self.external != 0 || self.external_sources != 0 {
            return Err(Error::State);
        }
        let facts = self.facts();
        Ok(Extraction {
            models: self.models,
            requests: self.requests,
            facts,
            resident_bytes: self.live,
            store_resident_bytes: self.store.stats().resident_bytes,
        })
    }
    /// Abort an enclosing operation without replacing an earlier read failure.
    pub(crate) fn abort(&mut self) -> Error {
        self.record_product_diagnostic_resource();
        *self.failed.get_or_insert(Error::Aborted)
    }
    pub(crate) fn begin_shared_run(&mut self) -> Result<(), Error> {
        let result = (|| {
            self.verify()?;
            if self.shared_started {
                return Err(Error::State);
            }
            self.shared_started = true;
            Ok(())
        })();
        self.remember(result)
    }
    pub(crate) fn request_len(&self) -> usize {
        self.requests.len()
    }
    pub(crate) fn models(&self) -> &[Model] {
        &self.models
    }
    pub(crate) fn request_view(
        &self,
        start: usize,
        end: usize,
    ) -> Result<ExtractionView<'_>, Error> {
        self.ready()?;
        let requests = self.requests.get(start..end).ok_or(Error::State)?;
        Ok(ExtractionView {
            models: &self.models,
            requests,
        })
    }
    pub(crate) fn model(&self, handle: ModelHandle) -> Option<&Model> {
        self.models.get(handle.0)
    }
    pub(crate) fn facts(&self) -> Facts {
        Facts {
            build: self.store.build().build,
            reads: self.reads,
            dependency_requests: self.dependency_requests,
            source_bytes: self.source_bytes,
            raw_bytes: self.raw_bytes,
            models: self.models.len(),
        }
    }
    pub(crate) fn verify(&mut self) -> Result<(), Error> {
        let result = self
            .ready()
            .and_then(|()| self.store.verify_unchanged().map_err(Error::Store));
        self.remember(result)
    }
    /// Partition the existing collector budget before an enclosing phase starts.
    /// Only a downward change is legal. Existing store/owned/external capacities
    /// must fit before the new ceiling is installed; failure is terminal.
    pub(crate) fn constrain_memory(&mut self, max_memory_bytes: usize) -> Result<(), Error> {
        let result = (|| {
            self.verify()?;
            if max_memory_bytes > self.limits.max_memory_bytes {
                return Err(Error::InvalidLimits);
            }
            if add(self.live, self.store.stats().resident_bytes)? > max_memory_bytes {
                return Err(Error::Limit);
            }
            self.limits.max_memory_bytes = max_memory_bytes;
            Ok(())
        })();
        self.remember(result)
    }
    pub(crate) const fn memory_limit(&self) -> usize {
        self.limits.max_memory_bytes
    }
    /// Collector vector capacities plus explicit startup reservations; excludes
    /// the store, which is additionally charged by `free_bytes` and every read.
    pub(crate) const fn retained_bytes(&self) -> usize {
        self.live
    }
    pub(crate) fn free_bytes(&self) -> Result<usize, Error> {
        self.ready()?;
        self.free()
    }
    /// Charge caller-owned startup buffers, preserving the charge on transition.
    pub(crate) fn reserve_external(&mut self, bytes: usize) -> Result<(), Error> {
        let result = (|| {
            self.ready()?;
            let external = add(self.external, bytes)?;
            self.charge(bytes)?;
            self.external = external;
            Ok(())
        })();
        self.remember(result)
    }
    pub(crate) fn release_external(&mut self, bytes: usize) -> Result<(), Error> {
        let result = (|| {
            self.ready()?;
            self.external = self.external.checked_sub(bytes).ok_or(Error::State)?;
            self.release(bytes);
            Ok(())
        })();
        self.remember(result)
    }
    /// Complete startup input read through the same budgeted store and guards.
    /// Its capacity stays charged until `release_source`, independently of
    /// external reservations. `cap` can only reduce the normal per-read limit.
    pub(crate) fn read_source(
        &mut self,
        id: u32,
        cap: usize,
    ) -> Result<(Vec<u8>, SourceFacts), Error> {
        self.read_source_ref(InputRef::FileDataId(id), cap)
    }
    /// Complete source acquisition without model-name normalization. Named
    /// WDT/ADT inputs use only LocalStore's explicit enabled name route.
    pub(crate) fn read_source_ref(
        &mut self,
        input: InputRef<'_>,
        cap: usize,
    ) -> Result<(Vec<u8>, SourceFacts), Error> {
        self.read_source_ref_with_diagnostic(input, cap, diagnostic_kind_for_input(input))
    }
    pub(in crate::collision) fn read_source_ref_with_diagnostic(
        &mut self,
        input: InputRef<'_>,
        cap: usize,
        diagnostic_kind: local_store::ProductDiagnosticRequestKind,
    ) -> Result<(Vec<u8>, SourceFacts), Error> {
        let result = (|| {
            self.ready()?;
            if let InputRef::FileDataId(id) = input {
                names::Prepared::new(InputRef::FileDataId(id), Class::M2)?;
            }
            let read = self
                .read_capped_policy(input, cap, false, diagnostic_kind)?
                .ok_or(Error::Store(local_store::Error::MissingFile))?;
            self.external_sources = add(self.external_sources, read.0.capacity())?;
            Ok(read)
        })();
        self.remember(result)
    }
    pub(in crate::collision) fn read_wdt_with_root_absence(
        &mut self,
        id: u32,
        cap: usize,
    ) -> Result<WdtRead, Error> {
        let result = (|| {
            self.ready()?;
            // Older builds keep an encrypted WDT fatal.
            let tolerate_encrypted = crate::is_schema_bound_build(self.store.build().build);
            names::Prepared::new(InputRef::FileDataId(id), Class::M2)?;
            let read = self.read_capped_policy_impl(
                InputRef::FileDataId(id),
                cap,
                false,
                local_store::ProductDiagnosticRequestKind::Wdt,
                true,
                tolerate_encrypted,
            )?;
            match read {
                // A tolerated encrypted WDT has no bytes and no source key.
                Some((bytes, facts)) if tolerate_encrypted && facts.id == 0 && bytes.is_empty() => {
                    self.store.verify_unchanged().map_err(Error::Store)?;
                    Ok(WdtRead::Encrypted(id))
                }
                Some((bytes, facts)) => {
                    self.external_sources = add(self.external_sources, bytes.capacity())?;
                    Ok(WdtRead::Present(bytes, facts))
                }
                None => Ok(WdtRead::RootAbsent(id)),
            }
        })();
        self.remember(result)
    }
    /// Explicit disabled-key70374 source read. The declared address space
    /// counts toward the cumulative source ceiling, including encrypted holes;
    /// actual source residency stays charged until release_source. No complete
    /// SourceFacts or VerifiedFile is created for this capability.
    #[cfg(target_os = "linux")]
    pub(crate) fn read_available_source(
        &mut self,
        id: u32,
        requested_cap: usize,
    ) -> Result<local_store::availability::AvailableSource, Error> {
        self.read_available_source_target(id, requested_cap, target::Target::Build70374)
    }
    #[cfg(target_os = "linux")]
    fn read_available_source_target(
        &mut self,
        id: u32,
        requested_cap: usize,
        target: target::Target,
    ) -> Result<local_store::availability::AvailableSource, Error> {
        let result = (|| {
            self.ready()?;
            names::Prepared::new(InputRef::FileDataId(id), Class::M2)?;
            if self.reads >= self.limits.max_reads {
                return Err(Error::Limit);
            }
            let cap = requested_cap.min(self.limits.max_file_bytes).min(
                self.limits
                    .max_source_bytes
                    .checked_sub(self.source_bytes)
                    .ok_or(Error::Limit)?,
            );
            if cap == 0 {
                return Err(Error::Limit);
            }
            let memory_limit = add(self.store.stats().resident_bytes, self.available_total()?)?;
            self.reads += 1;
            let diagnostic_request = self.store.begin_product_diagnostic_request(
                local_store::ProductDiagnosticRequestKind::Db2Table,
                Some(id),
            );
            let result = match target {
                target::Target::Build70374 => {
                    self.store.read_file_data_id_available_with_external_budget(
                        id,
                        cap as u64,
                        self.live,
                        memory_limit,
                    )
                }
                target::Target::Build70425 => self
                    .store
                    .read_file_data_id_available_70425_with_external_budget(
                        id,
                        cap as u64,
                        self.live,
                        memory_limit,
                    ),
                target::Target::Build70450 => self
                    .store
                    .read_file_data_id_available_70450_with_external_budget(
                        id,
                        cap as u64,
                        self.live,
                        memory_limit,
                    ),
                target::Target::SchemaBound(_) => self
                    .store
                    .read_file_data_id_available_schema_bound_with_external_budget(
                        id,
                        cap as u64,
                        self.live,
                        memory_limit,
                    ),
            };
            let file = match result {
                Ok(file) => file,
                Err(error) => {
                    if let local_store::availability::Error::Store(store_error) = error {
                        self.store.record_product_diagnostic_failure(
                            diagnostic_request,
                            store_error,
                            matches!(store_error, local_store::Error::InputChanged),
                        );
                    }
                    return Err(Error::from_available(error));
                }
            };
            let declared = usize::try_from(file.declared_bytes()).map_err(|_| Error::Limit)?;
            if declared > cap {
                return Err(Error::Limit);
            }
            let resident = file.resident_bytes().map_err(Error::from_available)?;
            self.charge(resident)?;
            self.external_sources = add(self.external_sources, resident)?;
            self.source_bytes = add(self.source_bytes, declared)?;
            Ok(file)
        })();
        self.remember(result)
    }
    pub(crate) fn release_source(&mut self, capacity: usize) -> Result<(), Error> {
        let result = (|| {
            self.ready()?;
            self.external_sources = self
                .external_sources
                .checked_sub(capacity)
                .ok_or(Error::State)?;
            self.release(capacity);
            Ok(())
        })();
        self.remember(result)
    }
    fn vector_reservation_cap<T>(
        &self,
        values: &Vec<T>,
        additional: usize,
        compact_vector: bool,
    ) -> Result<usize, Error> {
        let cap = self.available_total()?;
        #[cfg(target_os = "linux")]
        if let Some(repository) = &self.payloads
            && add(values.len(), additional)? > values.capacity()
        {
            let old = capacity(values)?;
            let mut cap = if compact_vector {
                self.limits
                    .max_memory_bytes
                    .checked_sub(self.store.stats().resident_bytes)
                    .and_then(|n| n.checked_sub(repository.resident_bytes()))
                    .ok_or(Error::Limit)?
            } else {
                cap
            };
            cap = cap.checked_sub(old).ok_or(Error::Limit)?;
            if compact_vector {
                let compact = self.compact_descriptors()?;
                let remaining = repository
                    .descriptor_limit()
                    .checked_sub(repository.resident_bytes())
                    .and_then(|n| n.checked_sub(compact))
                    .ok_or(Error::Limit)?;
                cap = cap.min(
                    add(self.live, remaining)?
                        .checked_sub(old)
                        .ok_or(Error::Limit)?,
                );
            }
            return Ok(cap);
        }
        #[cfg(not(target_os = "linux"))]
        let _ = (values, additional, compact_vector);
        Ok(cap)
    }
    #[cfg(target_os = "linux")]
    fn compact_descriptors(&self) -> Result<usize, Error> {
        add(
            payload::compact_bytes(&self.models, &self.requests)?,
            self.compatible_descriptors,
        )
    }
    fn available_total(&self) -> Result<usize, Error> {
        let total = self
            .limits
            .max_memory_bytes
            .checked_sub(self.store.stats().resident_bytes)
            .ok_or(Error::Limit)?;
        #[cfg(target_os = "linux")]
        if let Some(repository) = &self.payloads {
            let compact = self.compact_descriptors()?;
            repository
                .check_descriptors(compact)
                .map_err(|_| Error::Aborted)?;
            return Ok(total
                .checked_sub(repository.resident_bytes())
                .ok_or(Error::Limit)?
                .min(add(compact, repository.active_limit())?));
        }
        Ok(total)
    }
    fn free(&self) -> Result<usize, Error> {
        self.available_total()?
            .checked_sub(self.live)
            .ok_or(Error::Limit)
    }
    fn charge(&mut self, bytes: usize) -> Result<(), Error> {
        self.live = add(self.live, bytes)?;
        if self.live > self.available_total()? {
            return Err(Error::Limit);
        }
        Ok(())
    }
    fn release(&mut self, bytes: usize) {
        self.live -= bytes;
    }
    fn obtain(
        &mut self,
        class: Class,
        input: InputRef<'_>,
        diagnostic_kind: local_store::ProductDiagnosticRequestKind,
    ) -> Result<ModelHandle, Error> {
        self.obtain_with_omissions(
            class,
            input,
            diagnostic_kind,
            &mut OmissionOptions {
                missing_model: run::MissingModelPolicy::Reject,
                missing_wmo: run::MissingWmoPolicy::Reject,
                missing_m2: &mut Vec::new(),
                missing_m2_limit: 0,
                missing_wmo_ids: &mut Vec::new(),
                missing_wmo_limit: 0,
                empty_wmo_ids: &mut Vec::new(),
                empty_wmo_limit: 0,
                unselected_wmo_ids: &mut Vec::new(),
                unselected_wmo_limit: 0,
                material_filtered_wmo_ids: &mut Vec::new(),
                material_filtered_wmo_limit: 0,
            },
        )
    }
    fn obtain_with_omissions(
        &mut self,
        class: Class,
        input: InputRef<'_>,
        diagnostic_kind: local_store::ProductDiagnosticRequestKind,
        omissions: &mut OmissionOptions<'_>,
    ) -> Result<ModelHandle, Error> {
        let prepared = names::Prepared::new(input, class)?;
        self.store.verify_unchanged().map_err(Error::Store)?;
        if let Some((index, model)) = self
            .models
            .iter()
            .enumerate()
            .find(|(_, m)| m.name == prepared.name())
        {
            let same = match (&model.origin, prepared.id) {
                (Origin::Id(a), Some(b)) => *a == b,
                (Origin::Name(a), None) => a == prepared.canonical(),
                _ => false,
            };
            if model.pending {
                return Err(Error::Cycle);
            }
            if model.class != class || !same {
                return Err(Error::Alias);
            }
            return Ok(ModelHandle(index));
        }
        let handle = self.insert_model(class, &prepared)?;
        let route = prepared.id.map_or(
            InputRef::LogicalName(prepared.source()),
            InputRef::FileDataId,
        );
        let (bytes, facts) = self.read_with_diagnostic(route, diagnostic_kind)?;
        self.complete_model_with_omissions(handle, bytes, facts, omissions)?;
        Ok(handle)
    }
    fn insert_model(
        &mut self,
        class: Class,
        prepared: &names::Prepared,
    ) -> Result<ModelHandle, Error> {
        if self.models.len() >= self.limits.max_models {
            return Err(Error::Limit);
        }
        let cap = self.available_total()?;
        #[cfg(target_os = "linux")]
        let cap = if let Some(repository) = &self.payloads {
            let compact = self.compact_descriptors()?;
            let remaining = repository
                .descriptor_limit()
                .checked_sub(repository.resident_bytes())
                .and_then(|n| n.checked_sub(compact))
                .ok_or(Error::Limit)?;
            let global = self
                .limits
                .max_memory_bytes
                .checked_sub(self.store.stats().resident_bytes)
                .and_then(|n| n.checked_sub(repository.resident_bytes()))
                .ok_or(Error::Limit)?;
            global.min(add(self.live, remaining)?)
        } else {
            cap
        };
        let name = copy(prepared.name(), &mut self.live, cap)?;
        let origin = match prepared.id {
            Some(id) => Origin::Id(id),
            None => Origin::Name(copy(prepared.canonical(), &mut self.live, cap)?),
        };
        #[cfg(target_os = "linux")]
        let cap = if self.payloads.is_some() && self.models.len() == self.models.capacity() {
            // Admit full new Model allocation while old allocation and the
            // just-created name/origin vectors are still resident.
            cap.checked_sub(capacity(&self.models)?)
                .ok_or(Error::Limit)?
        } else {
            cap
        };
        reserve(&mut self.models, 1, &mut self.live, cap)?;
        let handle = ModelHandle(self.models.len());
        self.models.push(Model {
            class,
            name,
            origin,
            pending: true,
            status: Status::NoCollision,
            raw: None,
            source: None,
            wmo: None,
        });
        #[cfg(target_os = "linux")]
        if self.payloads.is_some() {
            let compact = self.compact_descriptors()?;
            let repository_bytes = self.payloads.as_ref().ok_or(Error::State)?.resident_bytes();
            let budget = self
                .limits
                .max_memory_bytes
                .checked_sub(self.store.stats().resident_bytes)
                .and_then(|n| n.checked_sub(self.live))
                .and_then(|n| n.checked_sub(repository_bytes))
                .ok_or(Error::Limit)?;
            self.payloads
                .as_mut()
                .ok_or(Error::State)?
                .prepare(self.models.len(), compact, budget)
                .map_err(|_| Error::Aborted)?;
            self.available_total()?;
        }
        Ok(handle)
    }
    fn discard_provisional_model(&mut self, handle: ModelHandle) -> Result<(), Error> {
        if handle.index() + 1 != self.models.len() {
            return Err(Error::State);
        }
        let model = self.models.pop().ok_or(Error::State)?;
        self.release(model.name.capacity());
        if let Origin::Name(name) = model.origin {
            self.release(name.capacity());
        }
        Ok(())
    }
    fn complete_model(
        &mut self,
        handle: ModelHandle,
        bytes: Vec<u8>,
        facts: SourceFacts,
    ) -> Result<(), Error> {
        self.complete_model_with_omissions(
            handle,
            bytes,
            facts,
            &mut OmissionOptions {
                missing_model: run::MissingModelPolicy::Reject,
                missing_wmo: run::MissingWmoPolicy::Reject,
                missing_m2: &mut Vec::new(),
                missing_m2_limit: 0,
                missing_wmo_ids: &mut Vec::new(),
                missing_wmo_limit: 0,
                empty_wmo_ids: &mut Vec::new(),
                empty_wmo_limit: 0,
                unselected_wmo_ids: &mut Vec::new(),
                unselected_wmo_limit: 0,
                material_filtered_wmo_ids: &mut Vec::new(),
                material_filtered_wmo_limit: 0,
            },
        )
    }
    fn complete_model_with_omissions(
        &mut self,
        handle: ModelHandle,
        bytes: Vec<u8>,
        facts: SourceFacts,
        omissions: &mut OmissionOptions<'_>,
    ) -> Result<(), Error> {
        self.models[handle.0].source = Some(facts);
        match self.models[handle.0].class {
            Class::M2 => self.convert_m2(handle, bytes)?,
            Class::Wmo => self.convert_wmo(handle, bytes, omissions)?,
        }
        self.models[handle.0].pending = false;
        #[cfg(target_os = "linux")]
        if self.payloads.is_some() {
            let compact = self.compact_descriptors()?;
            let repository = self.payloads.as_mut().ok_or(Error::State)?;
            // Persist each completed child/model at its conversion boundary.
            // No successful RAW/root/selection accumulates behind the wrapper.
            let released = repository
                .store(handle, &mut self.models[handle.0], compact, self.live)
                .map_err(|_| Error::Aborted)?;
            self.release(released);
            self.available_total()?;
        }
        Ok(())
    }
    fn obtain_gameobject(
        &mut self,
        id: u32,
        prove_root_absent: bool,
        tolerate_encrypted_unavailable: bool,
    ) -> Result<Option<GameObjectOutcome>, Error> {
        // FDID names are class-independent; this also applies the existing
        // zero/MAX policy without inventing a logical-name fallback.
        let prepared = names::Prepared::new(InputRef::FileDataId(id), Class::M2)?;
        self.store.verify_unchanged().map_err(Error::Store)?;
        if let Some((index, model)) = self
            .models
            .iter()
            .enumerate()
            .find(|(_, m)| m.name == prepared.name())
        {
            if model.pending {
                return Err(Error::Cycle);
            }
            if !matches!(model.origin, Origin::Id(original) if original == id) {
                return Err(Error::Alias);
            }
            let kind = classify(model.source.as_ref().ok_or(Error::State)?.first_magic)?;
            return Ok(Some(match kind {
                None => GameObjectOutcome::Texture,
                Some(class) if class == model.class => GameObjectOutcome::Model(ModelHandle(index)),
                Some(_) => return Err(Error::Alias),
            }));
        }
        #[cfg(target_os = "linux")]
        let provisional = if self.payloads.is_some() {
            Some(self.insert_model(Class::M2, &prepared)?)
        } else {
            None
        };
        #[cfg(not(target_os = "linux"))]
        let provisional: Option<ModelHandle> = None;
        let acquired = if prove_root_absent {
            self.read_capped_policy_impl(
                InputRef::FileDataId(id),
                self.limits.max_file_bytes,
                false,
                local_store::ProductDiagnosticRequestKind::GameObjectModel,
                true,
                tolerate_encrypted_unavailable,
            )?
        } else {
            Some(self.read(InputRef::FileDataId(id))?)
        };
        let Some((bytes, facts)) = acquired else {
            if let Some(handle) = provisional {
                self.discard_provisional_model(handle)?;
            }
            return Ok(None);
        };
        if tolerate_encrypted_unavailable && facts.id == 0 {
            if let Some(handle) = provisional {
                self.discard_provisional_model(handle)?;
            }
            return Ok(Some(GameObjectOutcome::EncryptedUnavailable));
        }
        let Some(class) = classify(facts.first_magic)? else {
            self.release(bytes.capacity());
            if let Some(handle) = provisional {
                self.discard_provisional_model(handle)?;
                // Slot capacities remain reserved. Read/request/source work is
                // never refunded; a texture does not create a model handle.
            }
            return Ok(Some(GameObjectOutcome::Texture));
        };
        let handle = if let Some(handle) = provisional {
            self.models[handle.index()].class = class;
            handle
        } else {
            self.insert_model(class, &prepared)?
        };
        self.complete_model(handle, bytes, facts)?;
        Ok(Some(GameObjectOutcome::Model(handle)))
    }
    fn read(&mut self, input: InputRef<'_>) -> Result<(Vec<u8>, SourceFacts), Error> {
        self.read_capped(input, self.limits.max_file_bytes)
    }
    fn read_with_diagnostic(
        &mut self,
        input: InputRef<'_>,
        diagnostic_kind: local_store::ProductDiagnosticRequestKind,
    ) -> Result<(Vec<u8>, SourceFacts), Error> {
        self.read_capped_policy(input, self.limits.max_file_bytes, false, diagnostic_kind)?
            .ok_or(Error::Store(local_store::Error::MissingFile))
    }
    fn read_capped(
        &mut self,
        input: InputRef<'_>,
        requested_cap: usize,
    ) -> Result<(Vec<u8>, SourceFacts), Error> {
        self.read_capped_policy(
            input,
            requested_cap,
            false,
            diagnostic_kind_for_input(input),
        )?
        .ok_or(Error::Store(local_store::Error::MissingFile))
    }
    // Only compatible model requests and its closed WDT/own-ADT world seam
    // select allow_missing; required sources retain the strict sticky adapter.
    // The separate WDT opt-in tolerates absence only after a raw ROOT proof.
    fn read_capped_policy(
        &mut self,
        input: InputRef<'_>,
        requested_cap: usize,
        allow_missing: bool,
        diagnostic_kind: local_store::ProductDiagnosticRequestKind,
    ) -> Result<Option<(Vec<u8>, SourceFacts)>, Error> {
        self.read_capped_policy_impl(
            input,
            requested_cap,
            allow_missing,
            diagnostic_kind,
            false,
            false,
        )
    }
    fn read_capped_policy_impl(
        &mut self,
        input: InputRef<'_>,
        requested_cap: usize,
        allow_missing: bool,
        diagnostic_kind: local_store::ProductDiagnosticRequestKind,
        prove_root_absent: bool,
        tolerate_encrypted_unavailable: bool,
    ) -> Result<Option<(Vec<u8>, SourceFacts)>, Error> {
        if self.reads >= self.limits.max_reads {
            return Err(Error::Limit);
        }
        let cap = requested_cap.min(self.limits.max_file_bytes).min(
            self.limits
                .max_source_bytes
                .checked_sub(self.source_bytes)
                .ok_or(Error::Limit)?,
        );
        if cap == 0 {
            return Err(Error::Limit);
        }
        self.reads += 1;
        // Identical to the resident ceiling on the original route; the explicit
        // spool route additionally partitions current scratch from descriptors.
        let memory_limit = add(self.store.stats().resident_bytes, self.available_total()?)?;
        let diagnostic_request = self.store.begin_product_diagnostic_request(
            diagnostic_kind,
            match input {
                InputRef::FileDataId(id) => Some(id),
                InputRef::LogicalName(_) => None,
            },
        );
        let file = match input {
            InputRef::FileDataId(id) => self.store.read_file_data_id_with_external_budget_policy(
                id,
                cap as u64,
                self.live,
                memory_limit,
                tolerate_encrypted_unavailable,
            ),
            InputRef::LogicalName(name) => {
                self.store
                    .read_name_with_external_budget(name, cap as u64, self.live, memory_limit)
            }
        };
        let file = match file {
            Err(local_store::Error::MissingFile) if allow_missing => {
                if let Err(error) = self.store.verify_unchanged() {
                    self.store
                        .record_product_diagnostic_failure(diagnostic_request, error, true);
                    return Err(Error::Store(error));
                }
                self.store
                    .record_product_diagnostic_absence(diagnostic_request);
                return Ok(None);
            }
            Err(local_store::Error::MissingFile) if prove_root_absent => {
                let proof = match input {
                    InputRef::FileDataId(id) => self.store.root_has_no_rows(id),
                    InputRef::LogicalName(_) => Ok(false),
                };
                match proof {
                    Ok(true) => {
                        self.store
                            .record_product_diagnostic_absence(diagnostic_request);
                        return Ok(None);
                    }
                    Ok(false) => {
                        self.store.record_product_diagnostic_failure(
                            diagnostic_request,
                            local_store::Error::MissingFile,
                            false,
                        );
                        return Err(Error::Store(local_store::Error::MissingFile));
                    }
                    Err(error) => {
                        self.store.record_product_diagnostic_failure(
                            diagnostic_request,
                            error,
                            matches!(error, local_store::Error::InputChanged),
                        );
                        return Err(Error::Store(error));
                    }
                }
            }
            #[cfg(target_os = "linux")]
            Err(local_store::Error::NoLocalEncoding(failures))
                if tolerate_encrypted_unavailable && only_encrypted_failures(failures) =>
            {
                let proof = match input {
                    InputRef::FileDataId(id) => self.store.root_has_no_rows(id),
                    InputRef::LogicalName(_) => Ok(false),
                };
                match proof {
                    Ok(true) => {
                        self.store
                            .record_product_diagnostic_absence(diagnostic_request);
                        return Ok(None);
                    }
                    Ok(false) => {
                        return Ok(Some((
                            Vec::new(),
                            SourceFacts {
                                id: 0,
                                key: [0; 16],
                                bytes: 0,
                                first_magic: None,
                            },
                        )));
                    }
                    Err(error) => {
                        self.store.record_product_diagnostic_failure(
                            diagnostic_request,
                            error,
                            matches!(error, local_store::Error::InputChanged),
                        );
                        return Err(Error::Store(error));
                    }
                }
            }
            #[cfg(not(target_os = "linux"))]
            Err(local_store::Error::NoLocalEncoding(_)) if tolerate_encrypted_unavailable => {
                let error = local_store::Error::Integrity;
                self.store
                    .record_product_diagnostic_failure(diagnostic_request, error, false);
                return Err(Error::Store(error));
            }
            Err(error) => {
                self.store.record_product_diagnostic_failure(
                    diagnostic_request,
                    error,
                    matches!(error, local_store::Error::InputChanged),
                );
                return Err(Error::Store(error));
            }
            Ok(file) => file,
        };
        if file.bytes.len() > cap {
            return Err(Error::Limit);
        }
        self.charge(file.bytes.capacity())?;
        self.source_bytes = add(self.source_bytes, file.bytes.len())?;
        let facts = SourceFacts {
            id: file.file_data_id,
            key: file.content_key,
            bytes: file.bytes.len(),
            first_magic: file.bytes.get(..4).and_then(|b| b.try_into().ok()),
        };
        Ok(Some((file.bytes, facts)))
    }
    fn convert_m2(&mut self, handle: ModelHandle, bytes: Vec<u8>) -> Result<(), Error> {
        if let Some(output) = self.convert_m2_bytes(&bytes)? {
            self.models[handle.0].status = Status::Collision;
            self.models[handle.0].raw = Some(output);
        }
        self.release(bytes.capacity());
        Ok(())
    }
    fn convert_m2_bytes(&mut self, bytes: &[u8]) -> Result<Option<Vec<u8>>, Error> {
        if let Some(parsed) = M2Collision::parse(bytes, self.limits.m2).map_err(Error::M2)? {
            let cap = self.free()?.min(forever_vmap::MAX_RAW_BYTES).min(
                self.limits
                    .max_raw_bytes
                    .checked_sub(self.raw_bytes)
                    .ok_or(Error::Limit)?,
            );
            let output = parsed.write_raw(cap).map_err(Error::M2)?;
            self.charge(output.capacity())?;
            RawM2::parse(&output, forever_vmap::Limits::default()).map_err(Error::M2)?;
            self.raw_bytes = add(self.raw_bytes, output.len())?;
            Ok(Some(output))
        } else {
            Ok(None)
        }
    }
    fn convert_wmo(
        &mut self,
        handle: ModelHandle,
        bytes: Vec<u8>,
        omissions: &mut OmissionOptions<'_>,
    ) -> Result<(), Error> {
        let root = wmo::Root::parse(&bytes, self.limits.wmo).map_err(Error::Wmo)?;
        let mut bindings = Vec::new();
        let mut valid = Vec::new();
        let mut local_missing_m2 = 0usize;
        let mut local_missing_names = Vec::new();
        for request in doodads::requests(&root) {
            if self.dependency_requests >= self.limits.max_dependency_requests {
                return Err(Error::Limit);
            }
            self.dependency_requests += 1;
            let input = match request.target {
                doodads::Target::FileDataId(id) => InputRef::FileDataId(id),
                doodads::Target::Name(name) => InputRef::LogicalName(name),
            };
            let child = match (omissions.missing_model, request.target) {
                (
                    run::MissingModelPolicy::DeclareRootAbsentWmoDoodadM2,
                    doodads::Target::FileDataId(id),
                ) => {
                    if self.declare_root_absent_wmo_doodad_m2(id)? {
                        if !omissions.missing_m2.contains(&id) {
                            if omissions.missing_m2.len()
                                >= omissions.missing_m2_limit.min(self.limits.max_models)
                            {
                                return Err(Error::Limit);
                            }
                            omissions.missing_m2.push(id);
                        }
                        let cap = self.available_total()?;
                        let reservation =
                            cap.min(self.vector_reservation_cap(&local_missing_names, 1, false)?);
                        reserve(&mut local_missing_names, 1, &mut self.live, reservation)?;
                        local_missing_names.push(request.name_index);
                        local_missing_m2 = local_missing_m2.checked_add(1).ok_or(Error::Limit)?;
                        continue;
                    }
                    self.obtain(
                        Class::M2,
                        input,
                        local_store::ProductDiagnosticRequestKind::Child,
                    )?
                }
                _ => self.obtain(
                    Class::M2,
                    input,
                    local_store::ProductDiagnosticRequestKind::Child,
                )?,
            };
            let cap = self.available_total()?;
            let reservation = cap.min(self.vector_reservation_cap(&bindings, 1, false)?);
            reserve(&mut bindings, 1, &mut self.live, reservation)?;
            bindings.push(NameBinding {
                name_index: request.name_index,
                model: child,
            });
            if self.models[child.0].status == Status::Collision {
                let reservation = cap.min(self.vector_reservation_cap(&valid, 1, false)?);
                reserve(&mut valid, 1, &mut self.live, reservation)?;
                valid.push(request.name_index);
            }
        }
        let mut group_bytes = Vec::new();
        let mut group_facts = Vec::new();
        for id in root.detailed_group_ids() {
            let (source, facts) = self.read_with_diagnostic(
                InputRef::FileDataId(id),
                local_store::ProductDiagnosticRequestKind::WmoGroup,
            )?;
            let cap = self.available_total()?;
            let reservation = cap.min(self.vector_reservation_cap(&group_bytes, 1, false)?);
            reserve(&mut group_bytes, 1, &mut self.live, reservation)?;
            group_bytes.push(source);
            let reservation = cap.min(self.vector_reservation_cap(&group_facts, 1, false)?);
            reserve(&mut group_facts, 1, &mut self.live, reservation)?;
            group_facts.push(facts);
        }
        local_missing_names.sort_unstable();
        local_missing_names.dedup();
        let geometry_inspection = match omissions.missing_wmo {
            run::MissingWmoPolicy::DeclareVacatedAfterRootAbsentM2OrEmptyOrUnselected => {
                GeometryInspection::Unselected
            }
            run::MissingWmoPolicy::DeclareVacatedAfterRootAbsentM2OrEmptyOrUnselectedOrMaterialFiltered => {
                GeometryInspection::MaterialFiltered
            }
            _ => GeometryInspection::None,
        };
        let (
            selection,
            output,
            omitted_usable,
            skipped_source_geometry,
            material_filtered_geometry,
        ) = self.convert_wmo_geometry(
            &root,
            &group_bytes,
            &group_facts,
            &valid,
            &local_missing_names,
            geometry_inspection,
        )?;
        self.release(capacity(&local_missing_names)?);
        drop(local_missing_names);
        let intrinsic_source = group_bytes.iter().all(|source| {
            wmo::Group::parse(source, self.limits.wmo).is_ok_and(|group| {
                group.triangle_count() == 0
                    && group.index_count() == 0
                    && group.vertex_count() == 0
                    && group.batch_count() == 0
                    && group.liquid().is_none()
            })
        });
        let intrinsically_empty = local_missing_m2 == 0
            && !omitted_usable
            && intrinsic_source
            && output.is_none()
            && bindings.is_empty()
            && selection.set_count() != 0
            && selection.references().is_empty();
        let material_filtered = local_missing_m2 == 0
            && !omitted_usable
            && matches!(self.models[handle.0].origin, Origin::Id(_))
            && omissions.missing_wmo
                == run::MissingWmoPolicy::DeclareVacatedAfterRootAbsentM2OrEmptyOrUnselectedOrMaterialFiltered
            && material_filtered_geometry
            && output.is_none()
            && bindings.is_empty()
            && selection.set_count() != 0
            && selection.references().is_empty();
        let unselected_geometry = local_missing_m2 == 0
            && !omitted_usable
            && skipped_source_geometry
            && output.is_none()
            && bindings.is_empty()
            && selection.set_count() != 0
            && selection.references().is_empty();
        let omission_vacated = local_missing_m2 != 0
            && omitted_usable
            && output.is_none()
            && bindings.is_empty()
            && selection.set_count() != 0
            && selection.references().is_empty();
        let status = match selection.outcome(output.is_some()) {
            doodads::Outcome::Ok => Status::Collision,
            doodads::Outcome::OkNoCollision => Status::DoodadOnly,
            doodads::Outcome::FailedNoCollision
                if matches!(self.models[handle.0].origin, Origin::Id(_))
                    && omissions.missing_wmo
                        == run::MissingWmoPolicy::DeclareVacatedAfterRootAbsentM2
                    && omission_vacated =>
            {
                let id = match self.models[handle.0].origin {
                    Origin::Id(id) => id,
                    Origin::Name(_) => return Err(Error::State),
                };
                if !omissions.missing_wmo_ids.contains(&id) {
                    if omissions.missing_wmo_ids.len()
                        >= omissions.missing_wmo_limit.min(self.limits.max_models)
                        || omissions.missing_wmo_ids.len() == omissions.missing_wmo_ids.capacity()
                    {
                        return Err(Error::Limit);
                    }
                    omissions.missing_wmo_ids.push(id);
                }
                Status::Vacated
            }
            doodads::Outcome::FailedNoCollision
                if matches!(self.models[handle.0].origin, Origin::Id(_))
                    && omissions.missing_wmo
                        == run::MissingWmoPolicy::DeclareVacatedAfterRootAbsentM2OrEmpty
                    && (omission_vacated || intrinsically_empty) =>
            {
                let id = match self.models[handle.0].origin {
                    Origin::Id(id) => id,
                    Origin::Name(_) => return Err(Error::State),
                };
                if omission_vacated {
                    if omissions.missing_wmo_ids.contains(&id)
                        || omissions.empty_wmo_ids.contains(&id)
                        || omissions.missing_wmo_ids.len()
                            >= omissions.missing_wmo_limit.min(self.limits.max_models)
                        || omissions.missing_wmo_ids.len() == omissions.missing_wmo_ids.capacity()
                    {
                        return Err(Error::Limit);
                    }
                    omissions.missing_wmo_ids.push(id);
                } else {
                    if omissions.missing_wmo_ids.contains(&id)
                        || omissions.empty_wmo_ids.contains(&id)
                        || omissions.empty_wmo_ids.len()
                            >= omissions.empty_wmo_limit.min(self.limits.max_models)
                        || omissions.empty_wmo_ids.len() == omissions.empty_wmo_ids.capacity()
                    {
                        return Err(Error::Limit);
                    }
                    omissions.empty_wmo_ids.push(id);
                }
                Status::Vacated
            }
            doodads::Outcome::FailedNoCollision
                if matches!(self.models[handle.0].origin, Origin::Id(_))
                    && omissions.missing_wmo
                        == run::MissingWmoPolicy::DeclareVacatedAfterRootAbsentM2OrEmptyOrUnselected
                    && (omission_vacated || intrinsically_empty || unselected_geometry) =>
            {
                let id = match self.models[handle.0].origin {
                    Origin::Id(id) => id,
                    Origin::Name(_) => return Err(Error::State),
                };
                if omission_vacated {
                    if omissions.missing_wmo_ids.contains(&id)
                        || omissions.empty_wmo_ids.contains(&id)
                        || omissions.unselected_wmo_ids.contains(&id)
                        || omissions.missing_wmo_ids.len()
                            >= omissions.missing_wmo_limit.min(self.limits.max_models)
                        || omissions.missing_wmo_ids.len() == omissions.missing_wmo_ids.capacity()
                    {
                        return Err(Error::Limit);
                    }
                    omissions.missing_wmo_ids.push(id);
                } else if intrinsically_empty {
                    if omissions.missing_wmo_ids.contains(&id)
                        || omissions.empty_wmo_ids.contains(&id)
                        || omissions.unselected_wmo_ids.contains(&id)
                        || omissions.empty_wmo_ids.len()
                            >= omissions.empty_wmo_limit.min(self.limits.max_models)
                        || omissions.empty_wmo_ids.len() == omissions.empty_wmo_ids.capacity()
                    {
                        return Err(Error::Limit);
                    }
                    omissions.empty_wmo_ids.push(id);
                } else {
                    if omissions.missing_wmo_ids.contains(&id)
                        || omissions.empty_wmo_ids.contains(&id)
                        || omissions.unselected_wmo_ids.contains(&id)
                        || omissions.unselected_wmo_ids.len()
                            >= omissions.unselected_wmo_limit.min(self.limits.max_models)
                        || omissions.unselected_wmo_ids.len()
                            == omissions.unselected_wmo_ids.capacity()
                    {
                        return Err(Error::Limit);
                    }
                    omissions.unselected_wmo_ids.push(id);
                }
                Status::Vacated
            }
            doodads::Outcome::FailedNoCollision
                if matches!(self.models[handle.0].origin, Origin::Id(_))
                    && omissions.missing_wmo
                        == run::MissingWmoPolicy::DeclareVacatedAfterRootAbsentM2OrEmptyOrUnselectedOrMaterialFiltered
                    && (omission_vacated
                        || intrinsically_empty
                        || unselected_geometry
                        || material_filtered) =>
            {
                let id = match self.models[handle.0].origin {
                    Origin::Id(id) => id,
                    Origin::Name(_) => return Err(Error::State),
                };
                if omission_vacated {
                    if omissions.missing_wmo_ids.contains(&id)
                        || omissions.empty_wmo_ids.contains(&id)
                        || omissions.unselected_wmo_ids.contains(&id)
                        || omissions.material_filtered_wmo_ids.contains(&id)
                        || omissions.missing_wmo_ids.len()
                            >= omissions.missing_wmo_limit.min(self.limits.max_models)
                        || omissions.missing_wmo_ids.len() == omissions.missing_wmo_ids.capacity()
                    {
                        return Err(Error::Limit);
                    }
                    omissions.missing_wmo_ids.push(id);
                } else if intrinsically_empty {
                    if omissions.missing_wmo_ids.contains(&id)
                        || omissions.empty_wmo_ids.contains(&id)
                        || omissions.unselected_wmo_ids.contains(&id)
                        || omissions.material_filtered_wmo_ids.contains(&id)
                        || omissions.empty_wmo_ids.len()
                            >= omissions.empty_wmo_limit.min(self.limits.max_models)
                        || omissions.empty_wmo_ids.len() == omissions.empty_wmo_ids.capacity()
                    {
                        return Err(Error::Limit);
                    }
                    omissions.empty_wmo_ids.push(id);
                } else if unselected_geometry {
                    if omissions.missing_wmo_ids.contains(&id)
                        || omissions.empty_wmo_ids.contains(&id)
                        || omissions.unselected_wmo_ids.contains(&id)
                        || omissions.material_filtered_wmo_ids.contains(&id)
                        || omissions.unselected_wmo_ids.len()
                            >= omissions.unselected_wmo_limit.min(self.limits.max_models)
                        || omissions.unselected_wmo_ids.len()
                            == omissions.unselected_wmo_ids.capacity()
                    {
                        return Err(Error::Limit);
                    }
                    omissions.unselected_wmo_ids.push(id);
                } else {
                    if omissions.missing_wmo_ids.contains(&id)
                        || omissions.empty_wmo_ids.contains(&id)
                        || omissions.unselected_wmo_ids.contains(&id)
                        || omissions.material_filtered_wmo_ids.contains(&id)
                        || omissions.material_filtered_wmo_ids.len()
                            >= omissions
                                .material_filtered_wmo_limit
                                .min(self.limits.max_models)
                        || omissions.material_filtered_wmo_ids.len()
                            == omissions.material_filtered_wmo_ids.capacity()
                    {
                        return Err(Error::Limit);
                    }
                    omissions.material_filtered_wmo_ids.push(id);
                }
                Status::Vacated
            }
            doodads::Outcome::FailedNoCollision => return Err(Error::NoCollision),
        };
        self.models[handle.0].raw = output;
        for source in &group_bytes {
            self.release(source.capacity());
        }
        self.release(capacity(&group_bytes)?);
        drop(group_bytes);
        self.release(capacity(&valid)?);
        self.models[handle.0].status = status;
        self.models[handle.0].wmo = Some(WmoMetadata {
            root_bytes: bytes,
            bindings,
            selection,
            groups: group_facts,
            limits: self.limits.wmo,
        });
        Ok(())
    }
    // Shared parser/selection/RAW kernel. Compatible acquisition must supply
    // every required group before entering this function.
    fn convert_wmo_geometry(
        &mut self,
        root: &wmo::Root<'_>,
        group_bytes: &[Vec<u8>],
        group_facts: &[SourceFacts],
        valid: &[u32],
        omitted: &[u32],
        geometry_inspection: GeometryInspection,
    ) -> Result<WmoGeometry, Error> {
        let mut groups = Vec::new();
        let mut inputs = Vec::new();
        let cap = self.available_total()?;
        let reservation =
            cap.min(self.vector_reservation_cap(&groups, group_bytes.len(), false)?);
        reserve(&mut groups, group_bytes.len(), &mut self.live, reservation)?;
        for source in group_bytes {
            groups.push(wmo::Group::parse(source, self.limits.wmo).map_err(Error::Wmo)?);
        }
        let reservation = cap.min(self.vector_reservation_cap(&inputs, groups.len(), false)?);
        reserve(&mut inputs, groups.len(), &mut self.live, reservation)?;
        for (source, group) in group_facts.iter().zip(&groups) {
            inputs.push(wmo::GroupInput {
                file_data_id: source.id,
                group,
            });
        }
        let selection = doodads::resolve(
            root,
            &inputs,
            valid,
            wmo::Limits {
                max_projection_bytes: self.limits.wmo.max_projection_bytes.min(self.free()?),
                ..self.limits.wmo
            },
        )
        .map_err(Error::Wmo)?;
        self.charge(selection.resident_bytes())?;
        // Missing dependencies are never supplied as successful valid M2s to
        // resolve(). Inspect only actual non-skipped group references to tell
        // omission-derived emptiness from an intrinsically empty model. This
        // makes no claim about geometry in an unavailable dependency.
        let inspect_unselected_geometry = matches!(
            geometry_inspection,
            GeometryInspection::Unselected | GeometryInspection::MaterialFiltered
        );
        let inspect_material_filtered_geometry =
            geometry_inspection == GeometryInspection::MaterialFiltered;
        let inspect_contexts =
            inspect_unselected_geometry || (!omitted.is_empty() && root.doodad_set_count() != 0);
        let contexts = if inspect_contexts {
            Some(
                wmo::resolve_contexts(
                    root,
                    &inputs,
                    wmo::Limits {
                        max_projection_bytes: self
                            .limits
                            .wmo
                            .max_projection_bytes
                            .min(self.free()?),
                        ..self.limits.wmo
                    },
                )
                .map_err(Error::Wmo)?,
            )
        } else {
            None
        };
        let context_bytes = contexts.as_ref().map(capacity).transpose()?.unwrap_or(0);
        self.charge(context_bytes)?;
        let omitted_usable = contexts.as_ref().is_some_and(|contexts| {
            !omitted.is_empty()
                && root.doodad_set_count() != 0
                && contexts
                    .iter()
                    .filter(|context| context.skip_reason().is_none())
                    .any(|context| {
                        let group = context.group();
                        (0..group.doodad_reference_count()).any(|i| {
                            group
                                .doodad_reference(i)
                                .and_then(|r| root.doodad_spawn(usize::from(r)))
                                .is_some_and(|spawn| {
                                    omitted.binary_search(&spawn.name_index).is_ok()
                                })
                        })
                    })
        });
        let source_geometry = |context: &&wmo::GroupContext<'_, '_>| {
            let group = context.group();
            group.triangle_count() != 0 && group.index_count() != 0 && group.vertex_count() != 0
        };
        let skipped_source_geometry = inspect_unselected_geometry
            && contexts.as_ref().is_some_and(|contexts| {
                let skipped = contexts
                    .iter()
                    .filter(source_geometry)
                    .any(|context| context.skip_reason().is_some());
                let selected = contexts
                    .iter()
                    .filter(source_geometry)
                    .any(|context| context.skip_reason().is_none());
                skipped && !selected
            });
        let material_filtered_geometry = inspect_material_filtered_geometry
            && contexts.as_ref().is_some_and(|contexts| {
                let mut has_selected_source_geometry = false;
                let mut skipped_source_geometry = false;
                let mut no_liquid = true;
                let mut all_triangles_filtered = true;
                for context in contexts {
                    let group = context.group();
                    if group.liquid().is_some() {
                        no_liquid = false;
                    }
                    if !source_geometry(&context) {
                        continue;
                    }
                    if context.skip_reason().is_some() {
                        skipped_source_geometry = true;
                        continue;
                    }
                    has_selected_source_geometry = true;
                    for index in 0..group.triangle_count() {
                        let Some(material) = group.triangle_material(index) else {
                            all_triangles_filtered = false;
                            break;
                        };
                        if !material_filtered(material.flags) {
                            all_triangles_filtered = false;
                            break;
                        }
                    }
                }
                has_selected_source_geometry
                    && !skipped_source_geometry
                    && no_liquid
                    && all_triangles_filtered
            });
        drop(contexts);
        self.release(context_bytes);
        let converted = raw::convert(
            root,
            &inputs,
            self.lookup,
            raw::ConversionLimits {
                source: self.limits.wmo,
                max_raw_bytes: raw::MAX_RAW_BYTES.min(
                    self.limits
                        .max_raw_bytes
                        .checked_sub(self.raw_bytes)
                        .ok_or(Error::Limit)?,
                ),
                max_memory_bytes: raw::MAX_MEMORY_BYTES.min(self.free()?),
            },
        )
        .map_err(Error::Wmo)?;
        let output = converted.map(|v| v.into_bytes());
        if let Some(output) = &output {
            self.charge(output.capacity())?;
            self.raw_bytes = add(self.raw_bytes, output.len())?;
        }
        self.release(capacity(&inputs)?);
        drop(inputs);
        self.release(capacity(&groups)?);
        drop(groups);
        Ok((
            selection,
            output,
            omitted_usable,
            skipped_source_geometry,
            material_filtered_geometry,
        ))
    }
}

#[cfg(target_os = "linux")]
fn only_encrypted_failures(failures: local_store::CandidateFailures) -> bool {
    failures.encrypted > 0
        && failures.missing == 0
        && failures.incomplete == 0
        && failures.corrupt == 0
        && failures.unsupported == 0
}

fn material_filtered(flags: u16) -> bool {
    flags & 0x08 == 0 && (flags & 0x20 == 0 || flags & 0x04 != 0)
}

fn classify(magic: Option<[u8; 4]>) -> Result<Option<Class>, Error> {
    match magic.as_ref() {
        Some(b"REVM") => Ok(Some(Class::Wmo)),
        Some(b"MD20" | b"MD21") => Ok(Some(Class::M2)),
        Some(b"BLP2") => Ok(None),
        _ => Err(Error::GameObjectMagic),
    }
}

fn add(a: usize, b: usize) -> Result<usize, Error> {
    a.checked_add(b).ok_or(Error::Limit)
}
fn capacity<T>(v: &Vec<T>) -> Result<usize, Error> {
    v.capacity().checked_mul(size_of::<T>()).ok_or(Error::Limit)
}
fn reserve<T>(
    v: &mut Vec<T>,
    additional: usize,
    live: &mut usize,
    cap: usize,
) -> Result<(), Error> {
    let required = add(v.len(), additional)?;
    if required <= v.capacity() {
        return Ok(());
    }
    let old = capacity(v)?;
    let requested = required.checked_mul(size_of::<T>()).ok_or(Error::Limit)?;
    if add(*live, requested - old)? > cap {
        return Err(Error::Limit);
    }
    v.try_reserve_exact(additional)
        .map_err(|_| Error::Allocation)?;
    *live = add(*live, capacity(v)? - old)?;
    if *live > cap {
        return Err(Error::Limit);
    }
    Ok(())
}
fn copy(bytes: &[u8], live: &mut usize, cap: usize) -> Result<Vec<u8>, Error> {
    let mut v = Vec::new();
    reserve(&mut v, bytes.len(), live, cap)?;
    v.extend_from_slice(bytes);
    Ok(v)
}
