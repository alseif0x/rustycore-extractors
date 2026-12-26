// SPDX-License-Identifier: GPL-3.0-or-later
// Pure synthetic metadata controls for the schema-bound later-build selector.
use super::*;

#[test]
fn schema_bound_versions_are_canonical_later_1_60_builds() {
    for (version, build) in [
        ("1.60.1.70863", 70863),
        ("1.60.1.71542", 71542),
        ("1.60.2.71619", 71619),
    ] {
        assert_eq!(schema_bound_build(version), Some(build));
    }
    for version in [
        "",
        "1.60.1",
        "1.60.1.70450",
        "1.60.1.70862",
        "1.60.1.071542",
        "1.60.1.+71542",
        "1.60.01.71542",
        "1.60..71542",
        "1.60.1.71542.0",
        "1.60.1.71542 ",
        "1.61.1.71542",
        "2.60.1.71542",
        "1.60.1.4294967296",
    ] {
        assert_eq!(schema_bound_build(version), None, "{version}");
    }
}

#[test]
fn schema_bound_selection_reads_only_the_active_wowf_row() {
    let info = "Product|Active|Version\nwow_classic_beta|1|1.60.2.71567\nwowf|1|1.60.1.71542\n";
    assert_eq!(
        selected_version(info, PRODUCT_70862),
        Ok(Some("1.60.1.71542"))
    );
    assert_eq!(
        selected_version(&info.replace("wowf|1", "wowf|0"), PRODUCT_70862),
        Ok(None)
    );
    assert_eq!(
        selected_version(&format!("{info}wowf|1|1.60.1.71619\n"), PRODUCT_70862),
        Err(Error::AmbiguousClient)
    );
    // The exact older gates do not widen.
    assert_eq!(
        parse_supported_for(info, PRODUCT_70862, DB2_70862_CLIENTS),
        Err(Error::UnsupportedClient)
    );
}
