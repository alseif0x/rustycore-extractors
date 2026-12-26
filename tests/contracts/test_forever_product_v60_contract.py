# SPDX-License-Identifier: GPL-3.0-or-later
"""Schema-bound DB2, GameTables and camera contract; synthetic inputs only."""
import json
from pathlib import Path
import unittest


ROOT = Path(__file__).resolve().parents[2]


class ProductV60Contract(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.contract = json.loads(
            (ROOT / "contracts/forever-product-contract-v60.json").read_bytes()
        )

    def test_identity_and_scope(self):
        contract = self.contract
        self.assertEqual(
            (contract["contract"], contract["version"], contract["publication_profile"]),
            ("forever-product-v60", 60, "SchemaBoundDb2GtCamerasV1"),
        )
        self.assertEqual(contract["plan"]["component_mask"], 7)
        self.assertEqual(contract["plan"]["components"], ["db2", "gt", "cameras"])
        self.assertEqual(contract["builds"]["minimum_exclusive"], 70862)
        fixture = ROOT / "tests/contracts/fixtures/forever-product-v60/selected.tsv"
        text = fixture.read_text()
        self.assertIn("forever-product\t60\nbuild\t71619\n", text)
        self.assertIn("components\tdb2,gt,cameras\n", text)
        self.assertIn("db2\tCinematicCamera\t1294214\n", text)

    def test_schema_rule_is_the_v59_rule(self):
        v59 = json.loads((ROOT / "contracts/forever-product-contract-v59.json").read_bytes())
        self.assertEqual(self.contract["schema_identity"], v59["schema_identity"])
        self.assertEqual(self.contract["limits"], v59["limits"])
        self.assertEqual(v59["plan"]["component_mask"], 1)

    def test_non_claims(self):
        self.assertFalse(any(self.contract["boundary"].values()))
        self.assertFalse(self.contract["full_extractor_complete"])
        self.assertTrue((ROOT / "docs/forever-product-v60.md").is_file())


if __name__ == "__main__":
    unittest.main()
