# SPDX-License-Identifier: GPL-3.0-or-later
"""Navigation contract for later wowf builds; synthetic inputs only."""
import json
from pathlib import Path
import unittest


ROOT = Path(__file__).resolve().parents[2]


class ProductV63Contract(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.contract = json.loads(
            (ROOT / "contracts/forever-product-contract-v63.json").read_bytes()
        )

    def test_identity_and_scope(self):
        contract = self.contract
        self.assertEqual(
            (contract["contract"], contract["version"], contract["components"]),
            ("forever-product-v63", 63, 32),
        )
        self.assertEqual(contract["builds"]["minimum_exclusive"], 70862)
        self.assertEqual(contract["source"]["contract"], "forever-product-v62")
        self.assertEqual(contract["source"]["components"], 31)
        self.assertFalse(contract["source"]["client_reads"])

    def test_plan_is_the_v57_plan_for_a_later_build(self):
        fixtures = ROOT / "tests/contracts/fixtures"
        old = (fixtures / "forever-product-v57/all.tsv").read_text()
        new = (fixtures / "forever-product-v63/all.tsv").read_text()
        for before, after in (
            ("forever-product\t57\n", "forever-product\t63\n"),
            ("build\t70450\n", "build\t71619\n"),
            ("locale\tenUS\n", "locale\tesES\n"),
            ("wowdbdefs-70450-v1", "wowdbdefs-70862-v1"),
        ):
            self.assertIn(before, old)
            old = old.replace(before, after)
        self.assertEqual(old, new)

    def test_coverage_labels_match_the_source(self):
        schema = (ROOT / "crates/forever-navigation/src/package_v57/schema.rs").read_text()
        output = self.contract["output"]
        self.assertIn(output["coverage_path"], schema)
        self.assertIn(output["identity_domain"], schema)
        for state in ("root-absent", "wdt-encrypted"):
            self.assertIn(state, output["map_states"])
            self.assertIn(f'"{state}"', schema)

    def test_non_claims(self):
        claims = dict(self.contract["claims"])
        claims.pop("real_acceptance")
        self.assertFalse(any(claims.values()))
        self.assertFalse(self.contract["real_acceptance"]["native_queries"])
        self.assertTrue((ROOT / "docs/forever-product-v63.md").is_file())


if __name__ == "__main__":
    unittest.main()
