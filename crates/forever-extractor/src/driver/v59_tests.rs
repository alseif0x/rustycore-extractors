// SPDX-License-Identifier: GPL-3.0-or-later
//! Synthetic schema-bound driver and offline verification; no client inputs.
use super::*;
use crate::{plan::Plan, verify::verify};
use forever_casc::blte::available::{CoverageRange, PartialSection, RangeState};
use forever_db2::availability::{
    SCHEMA_BOUND_MAX_SECTIONS, SCHEMA_BOUND_MAX_VALUES, read_structure_schema_bound,
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

const PARTIAL: &str = "AccountStoreCategory";
const TABLE_HASH: usize = 152;
const LAYOUT_HASH: usize = 156;

struct Lab(PathBuf);
impl Lab {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "rce-v59-synthetic-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
    fn output(&self) -> PathBuf {
        self.0.join("package")
    }
}
impl Drop for Lab {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn plan() -> Plan {
    Plan::parse(include_str!(
        "../../../../tests/contracts/fixtures/forever-product-v59/multiple.tsv"
    ))
    .unwrap()
}

fn put32(bytes: &mut [u8], at: usize, value: usize) {
    bytes[at..at + 4].copy_from_slice(&(value as u32).to_le_bytes());
}

/// WDC5 with one-byte records carrying the pinned 70862 identity of `name`.
fn db2(name: &str, records: usize, tact: &[bool]) -> (Vec<u8>, Vec<u64>) {
    let metadata =
        forever_db2::catalog::resolve_for(forever_db2::catalog::WOWDBDEFS_70862_CATALOG_ID, name)
            .unwrap()
            .unwrap()
            .metadata();
    let fields = metadata.file_field_count;
    let mut out = vec![0; HEADER_SIZE + 40 * tact.len() + fields * 4];
    out[..4].copy_from_slice(b"WDC5");
    for (at, value) in [
        (4, 5),
        (136, records * tact.len()),
        (140, fields),
        (144, 1),
        (TABLE_HASH, metadata.table_hash.unwrap_or(0) as usize),
        (LAYOUT_HASH, metadata.layout_hash as usize),
        (176, fields),
        (200, tact.len()),
    ] {
        put32(&mut out, at, value);
    }
    let encrypted = tact.iter().filter(|value| **value).count();
    out.resize(out.len() + encrypted * 4, 0); // zero encrypted-ID counts
    let mut holes = Vec::new();
    for (index, tact) in tact.iter().enumerate() {
        let section = HEADER_SIZE + index * 40;
        let start = out.len();
        out[section] = u8::from(*tact);
        put32(&mut out, section + 8, start);
        put32(&mut out, section + 12, records);
        out.resize(start + records, if *tact { 0 } else { 0xA5 });
        if *tact {
            holes.push(start as u64);
        }
    }
    (out, holes)
}

fn context(plan: &Plan) -> Context {
    Context {
        build: plan.build,
        locale: plan.locale,
        components: plan.components,
        source_sha256: [1; 32],
        plan_sha256: integrity::digest(plan.render().as_bytes()),
        producer_sha256: [2; 32],
    }
}

fn hole(offset: u64) -> (Vec<CoverageRange>, Vec<PartialSection>) {
    (
        vec![CoverageRange {
            offset,
            bytes: 5,
            state: RangeState::EncryptedUnavailable,
        }],
        vec![PartialSection {
            lookup_hex: "0123456789abcdef".into(),
            frame_ordinal: 0,
            decoded_size: 5,
        }],
    )
}

#[test]
fn v59_publishes_and_verifies_matching_partial_and_complete_tables() {
    let (lab, plan) = (Lab::new(), plan());
    let mut run = Run::create(&lab.output(), context(&plan), &[], Default::default()).unwrap();
    let mut total = 0;
    let (partial, holes) = db2(PARTIAL, 5, &[false, true]);
    let (coverage, frames) = hole(holes[0]);
    publish_v26_db2_table(
        &plan,
        &plan.db2[0],
        &partial,
        &coverage,
        frames,
        &mut run,
        &mut total,
    )
    .unwrap();
    let (complete, _) = db2(&plan.db2[1].name, 5, &[false]);
    publish_v26_db2_table(
        &plan,
        &plan.db2[1],
        &complete,
        &[],
        Vec::new(),
        &mut run,
        &mut total,
    )
    .unwrap();
    run.finish_component(Component::Db2).unwrap();
    run.finish().unwrap();
    assert_eq!(total, 1);
    let summary = verify(&plan, &lab.output(), Some(context(&plan))).unwrap();
    assert_eq!(summary.files, 2);
}

#[test]
fn v59_rejects_a_changed_schema_when_publishing_and_verifying() {
    let plan = plan();
    // Table hash, layout, physical fields and total fields are all bound.
    for at in [TABLE_HASH, LAYOUT_HASH, 140, 176] {
        for index in [0, 1] {
            let entry = &plan.db2[index];
            let (mut changed, _) = db2(&entry.name, 5, &[false]);
            changed[at] ^= 1;
            let lab = Lab::new();
            let mut run =
                Run::create(&lab.output(), context(&plan), &[], Default::default()).unwrap();
            let error =
                publish_v26_db2_table(&plan, entry, &changed, &[], Vec::new(), &mut run, &mut 0)
                    .unwrap_err();
            assert_eq!(error.code, "product_db2_schema_mismatch", "{at}/{index}");

            // A package assembled around the driver fails offline as well.
            for other in &plan.db2 {
                let bytes = if other.name == entry.name {
                    changed.clone()
                } else {
                    db2(&other.name, 5, &[false]).0
                };
                let path = format!("dbc/{}/{}.db2", plan.locale.name(), other.name);
                run.put(Component::Db2, &path, &bytes).unwrap();
            }
            run.finish_component(Component::Db2).unwrap();
            run.finish().unwrap();
            let error = verify(&plan, &lab.output(), None).unwrap_err();
            assert_eq!(error.code, "product_db2_schema_mismatch", "{at}/{index}");
        }
    }
    let error = require_schema_bound(b"WDC5", PARTIAL).unwrap_err();
    assert_eq!(error.code, "product_db2_schema_mismatch");
}

#[test]
fn v59_uses_shared_ceilings_instead_of_build_specific_shapes() {
    let read = |name: &str, bytes: &[u8]| {
        read_structure_schema_bound(&CompleteDb2Source(bytes), name)
            .map(|facts| facts.sections.len())
    };
    // The exact shapes demonstrated for build 71542 exceed the v58 policy.
    let sections = |count| {
        let mut tact = vec![true; count];
        tact[0] = false;
        db2("Item", 1, &tact).0
    };
    assert_eq!(read("Item", &sections(18)), Ok(18));
    assert_eq!(
        read("Item", &sections(SCHEMA_BOUND_MAX_SECTIONS)),
        Ok(SCHEMA_BOUND_MAX_SECTIONS)
    );
    assert_eq!(
        read("Item", &sections(SCHEMA_BOUND_MAX_SECTIONS + 1)),
        Err(RecordError::Limit)
    );
    // ItemSparse reaches the value ceiling; the narrower SpellEffect reaches the
    // reader's unchanged 100,000-row limit first.
    for (name, real, last) in [
        ("ItemSparse", 19_414, SCHEMA_BOUND_MAX_VALUES / 68),
        ("SpellEffect", 44_519, 100_000),
    ] {
        for (records, expected) in [
            (real, Ok(1)),
            (last, Ok(1)),
            (last + 1, Err(RecordError::Limit)),
        ] {
            assert_eq!(
                read(name, &db2(name, records, &[false]).0),
                expected,
                "{name}"
            );
        }
    }
}

#[test]
fn v59_requires_the_installed_client_to_be_the_exact_planned_build() {
    let lab = Lab::new();
    let info = |version: &str| {
        format!(
            "Product!STRING:0|Active!DEC:1|Version!STRING:0|Build Key!HEX:16|CDN Key!HEX:16|Tags!STRING:0\n\
             wowf|1|{version}|{}|{}|enUS\n",
            "0".repeat(32),
            "1".repeat(32)
        )
    };
    for (version, code) in [
        ("1.60.1.71619", "product_build_mismatch"),
        ("1.60.1.70862", "unsupported_client"),
        ("1.61.0.71542", "unsupported_client"),
    ] {
        fs::write(lab.0.join(".build.info"), info(version)).unwrap();
        let error = inspect(&plan(), &lab.0, [2; 32], None).unwrap_err();
        assert_eq!(error.code, code, "{version}");
    }
}
