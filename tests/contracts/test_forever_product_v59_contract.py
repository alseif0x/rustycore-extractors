# SPDX-License-Identifier: GPL-3.0-or-later
"""Schema-bound later-build DB2 plan and contract; synthetic inputs only."""
import json
from pathlib import Path
import unittest


ROOT = Path(__file__).resolve().parents[2]
CONTRACT = ROOT / "contracts/forever-product-contract-v59.json"
FIXTURES = ROOT / "tests/contracts/fixtures"


class ProductV59Contract(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.contract = json.loads(CONTRACT.read_bytes())

    def test_identity_and_build_rule(self):
        contract = self.contract
        self.assertEqual(
            (contract["contract"], contract["version"], contract["publication_profile"]),
            ("forever-product-v59", 59, "SchemaBoundDb2PartialV1"),
        )
        self.assertEqual(contract["builds"]["minimum_exclusive"], 70862)
        self.assertTrue(contract["builds"]["plan_names_one_exact_build"])
        self.assertEqual(contract["plan"]["schema_catalog"], "wowdbdefs-70862-v1")
        self.assertEqual(contract["plan"]["component_mask"], 1)
        admission = (ROOT / "crates/forever-casc/src/admission.rs").read_text()
        self.assertIn("build > 70862", admission)

    def test_fixtures_differ_from_v58_only_in_version_and_build(self):
        for name in ("single.tsv", "multiple.tsv"):
            old = (FIXTURES / "forever-product-v58" / name).read_text()
            new = (FIXTURES / "forever-product-v59" / name).read_text()
            expected = old.replace("forever-product\t58\n", "forever-product\t59\n")
            expected = expected.replace("build\t70862\n", "build\t71542\n")
            self.assertEqual(new, expected)

    def test_schema_identity_and_ceilings_match_the_source(self):
        identity = self.contract["schema_identity"]
        self.assertIn("product_db2_schema_mismatch", identity["mismatch"])
        source = (ROOT / "crates/forever-db2/src/availability.rs").read_text()
        self.assertIn("SCHEMA_BOUND_MAX_SECTIONS: usize = 64;", source)
        self.assertIn("SCHEMA_BOUND_MAX_VALUES: usize = 4_000_000;", source)
        self.assertIn("64 total", self.contract["limits"]["db2_sections"])
        self.assertIn("4,000,000", self.contract["limits"]["db2_structural_values"])
        for name in ("driver.rs", "verify.rs"):
            text = (ROOT / "crates/forever-extractor/src" / name).read_text()
            self.assertIn("require_schema_bound(bytes", text)

    def test_non_claims(self):
        self.assertFalse(any(self.contract["boundary"].values()))
        self.assertFalse(self.contract["full_extractor_complete"])
        self.assertFalse(
            self.contract["legacy_preservation"]["v58_acceptance_transferred_to_v59"]
        )
        cases = {row["case"]: row["expect"] for row in self.contract["acceptance_matrix"]}
        self.assertIn("with unchanged source", cases["real-build-71619"])
        self.assertTrue((ROOT / "docs/forever-product-v59.md").is_file())


if __name__ == "__main__":
    unittest.main()
