# SPDX-License-Identifier: GPL-3.0-or-later
"""Schema-bound DB2, GameTables, camera, terrain and collision contract; synthetic inputs only."""
import json
from pathlib import Path
import unittest


ROOT = Path(__file__).resolve().parents[2]


class ProductV62Contract(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.contract = json.loads(
            (ROOT / "contracts/forever-product-contract-v62.json").read_bytes()
        )

    def test_identity_and_scope(self):
        contract = self.contract
        self.assertEqual(
            (contract["contract"], contract["version"], contract["publication_profile"]),
            ("forever-product-v62", 62, "SchemaBoundDb2GtCamerasTerrainVmapV1"),
        )
        self.assertEqual(contract["plan"]["component_mask"], 31)
        self.assertEqual(contract["builds"]["minimum_exclusive"], 70862)
        text = (
            ROOT / "tests/contracts/fixtures/forever-product-v62/available.tsv"
        ).read_text()
        self.assertIn("forever-product\t62\nbuild\t71619\n", text)
        self.assertIn("components\tdb2,gt,cameras,maps,vmaps\n", text)
        keys = [line.split("\t")[0] for line in text.splitlines()]
        self.assertEqual(
            [key for key in dict.fromkeys(keys) if key != "db2"],
            contract["plan"]["ordered_keys"],
        )

    def test_schema_rule_is_the_v59_rule(self):
        v59 = json.loads((ROOT / "contracts/forever-product-contract-v59.json").read_bytes())
        self.assertEqual(self.contract["schema_identity"], v59["schema_identity"])

    def test_terrain_profile_matches_the_source(self):
        terrain = self.contract["package"]["terrain"]
        runner = ROOT / "crates/forever-casc/src/terrain/available_70374.rs"
        self.assertIn(terrain["coverage_profile"], runner.read_text())
        maps = ROOT / "crates/forever-terrain/src/maps.rs"
        self.assertIn(terrain["format_assumption"], maps.read_text())

    def test_collision_labels_match_the_source(self):
        collision = self.contract["package"]["collision"]
        producer = ROOT / "crates/forever-casc/src/collision/available_70374.rs"
        self.assertIn(collision["source_profile"], producer.read_text())
        driver = ROOT / "crates/forever-extractor/src/driver/collision_geometry_v22.rs"
        self.assertIn(collision["coverage"], driver.read_text())

    def test_non_claims(self):
        self.assertFalse(any(self.contract["boundary"].values()))
        self.assertFalse(self.contract["full_extractor_complete"])
        self.assertTrue((ROOT / "docs/forever-product-v62.md").is_file())


if __name__ == "__main__":
    unittest.main()
