# SPDX-License-Identifier: GPL-3.0-or-later
"""Schema-bound DB2, GameTables, camera and terrain contract; synthetic inputs only."""
import json
from pathlib import Path
import unittest


ROOT = Path(__file__).resolve().parents[2]


class ProductV61Contract(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.contract = json.loads(
            (ROOT / "contracts/forever-product-contract-v61.json").read_bytes()
        )

    def test_identity_and_scope(self):
        contract = self.contract
        self.assertEqual(
            (contract["contract"], contract["version"], contract["publication_profile"]),
            ("forever-product-v61", 61, "SchemaBoundDb2GtCamerasTerrainV1"),
        )
        self.assertEqual(contract["plan"]["component_mask"], 15)
        self.assertEqual(contract["builds"]["minimum_exclusive"], 70862)
        for name, terrain in (("map2", "map:2"), ("available", "all-available-maps")):
            text = (
                ROOT / f"tests/contracts/fixtures/forever-product-v61/{name}.tsv"
            ).read_text()
            self.assertIn("forever-product\t61\nbuild\t71619\n", text)
            self.assertIn("components\tdb2,gt,cameras,maps\n", text)
            self.assertIn(f"terrain\t{terrain}\n", text)

    def test_schema_rule_is_the_v59_rule(self):
        v59 = json.loads((ROOT / "contracts/forever-product-contract-v59.json").read_bytes())
        self.assertEqual(self.contract["schema_identity"], v59["schema_identity"])

    def test_terrain_profile_matches_the_source(self):
        terrain = self.contract["package"]["terrain"]
        runner = ROOT / "crates/forever-casc/src/terrain/available_70374.rs"
        self.assertIn(terrain["coverage_profile"], runner.read_text())
        maps = ROOT / "crates/forever-terrain/src/maps.rs"
        self.assertIn(terrain["format_assumption"], maps.read_text())

    def test_non_claims(self):
        self.assertFalse(any(self.contract["boundary"].values()))
        self.assertFalse(self.contract["full_extractor_complete"])
        self.assertTrue((ROOT / "docs/forever-product-v61.md").is_file())


if __name__ == "__main__":
    unittest.main()
