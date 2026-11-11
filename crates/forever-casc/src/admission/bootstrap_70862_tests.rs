// SPDX-License-Identifier: GPL-3.0-or-later
// Pure synthetic metadata and bootstrap controls for the explicit Linux70862 selector.
use super::*;
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

const GOOD: &str = "Product!STRING:0|Active!DEC:1|Version!STRING:0|Build Key!HEX:16|CDN Key!HEX:16|Tags!STRING:0\n\
    wowf|1|1.60.1.70862|00000000000000000000000000000000|11111111111111111111111111111111|enUS\n";

struct Scratch(PathBuf);
impl Scratch {
    fn new(info: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "forever-admission-70862-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        fs::write(path.join(".build.info"), info).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn options() -> crate::local_store::OpenOptions {
    crate::local_store::OpenOptions {
        locale: crate::Locale::EnUs,
        index_layouts: [crate::local_index::Layout::Contiguous; 16],
        root_layout: crate::root::Layout::Header50893V2,
        limits: crate::local_store::Limits::default(),
    }
}

#[test]
fn explicit70862_admission_selects_exact_typed_version_without_changing_other_lists() {
    assert_eq!(DB2_70862_CLIENTS, &[("1.60.1.70862", 70862)]);
    assert_eq!(
        parse_supported_for(GOOD, PRODUCT_70862, DB2_70862_CLIENTS),
        Ok(70862)
    );
    assert_eq!(native_shape_for(GOOD, PRODUCT_70862), Ok(()));
    assert_eq!(parse(GOOD), Err(Error::UnsupportedClient));
    assert_eq!(
        parse_supported(GOOD, DB2_70450_CLIENTS),
        Err(Error::UnsupportedClient)
    );
    assert_eq!(
        SUPPORTED_CLIENTS,
        &[
            ("1.60.1.70170", 70170),
            ("1.60.1.70205", 70205),
            ("1.60.1.70338", 70338)
        ]
    );
}

#[test]
fn explicit70862_rejects_neighboring_versions_and_malformed_selectors() {
    for version in [
        "1.60.1.70450",
        "1.60.1.70861",
        "1.60.1.70863",
        "1.60.1.70888",
        "1.60.2.70862",
        "1.60.1.070862",
    ] {
        let text = GOOD.replace("1.60.1.70862", version);
        assert_eq!(
            parse_supported_for(&text, PRODUCT_70862, DB2_70862_CLIENTS),
            Err(Error::UnsupportedClient)
        );
    }
    for text in [
        GOOD.replace("wowf", "wow_classic_beta"),
        GOOD.replace("|1|", "|0|"),
        GOOD.replace("Version!STRING:0", "Version!STRING:0|Version!STRING:0"),
    ] {
        assert_ne!(
            parse_supported_for(&text, PRODUCT_70862, DB2_70862_CLIENTS),
            Ok(70862)
        );
    }
    let invalid_type = GOOD.replace("Build Key!HEX:16", "Build Key!STRING:0");
    assert_eq!(
        parse_supported_for(&invalid_type, PRODUCT_70862, DB2_70862_CLIENTS),
        Ok(70862)
    );
    assert_eq!(
        native_shape_for(&invalid_type, PRODUCT_70862),
        Err(Error::Metadata)
    );
}

#[test]
fn explicit70862_open_admits_before_config_io_and_keeps_older_selectors_closed() {
    let admitted = Scratch::new(GOOD);
    assert_eq!(admit_db2_70862(&admitted.0), Ok(70862));
    // The target parser selected build70862 and then failed on the deliberately
    // absent synthetic config; a selector mismatch would fail earlier instead.
    assert_eq!(
        crate::local_store::LocalStore::open_db2_70862(&admitted.0, options()).err(),
        Some(crate::local_store::Error::Input)
    );

    let old = Scratch::new(&GOOD.replace("1.60.1.70862", "1.60.1.70450"));
    assert_eq!(admit_db2_70862(&old.0), Err(Error::UnsupportedClient));
    assert_eq!(
        crate::local_store::LocalStore::open_db2_70862(&old.0, options()).err(),
        Some(crate::local_store::Error::UnsupportedClient)
    );
}

#[test]
fn explicit70862_product_code_is_selected_only_by_its_own_admission() {
    assert_eq!(PRODUCT_70862, "wowf");
    assert_eq!(PRODUCT, "wow_classic_beta");
    // The older product row carrying the new version is not this target.
    let renamed = GOOD.replace("wowf", "wow_classic_beta");
    let renamed_client = Scratch::new(&renamed);
    assert_eq!(
        admit_db2_70862(&renamed_client.0),
        Err(Error::UnsupportedClient)
    );
    assert_eq!(
        crate::local_store::LocalStore::open_db2_70862(&renamed_client.0, options()).err(),
        Some(crate::local_store::Error::UnsupportedClient)
    );
    // A `wowf` row carrying an older version is invisible to older selectors.
    let older = Scratch::new(&GOOD.replace("1.60.1.70862", "1.60.1.70450"));
    assert_eq!(admit_db2_70450(&older.0), Err(Error::UnsupportedClient));
    assert_eq!(
        crate::local_store::LocalStore::open_db2_70450(&older.0, options()).err(),
        Some(crate::local_store::Error::UnsupportedClient)
    );
    // Other installed products beside the active target do not interfere, while
    // two active target rows stay ambiguous.
    let beside = format!(
        "{GOOD}wow_classic_era|1|1.15.9.70576|00000000000000000000000000000000|11111111111111111111111111111111|enUS\n"
    );
    let beside_client = Scratch::new(&beside);
    assert_eq!(admit_db2_70862(&beside_client.0), Ok(70862));
    let twice = format!("{GOOD}{}", GOOD.lines().nth(1).unwrap());
    assert_eq!(
        parse_supported_for(&twice, PRODUCT_70862, DB2_70862_CLIENTS),
        Err(Error::AmbiguousClient)
    );
}
