# SPDX-License-Identifier: GPL-3.0-or-later
"""Build-70862 DB2-only partial-section plan and contract; synthetic inputs only."""
import json
from pathlib import Path
import unittest


ROOT = Path(__file__).resolve().parents[2]
CONTRACT = ROOT / "contracts/forever-product-contract-v58.json"
FIXTURES = ROOT / "tests/contracts/fixtures/forever-product-v58"


class ProductV58Contract(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.contract = json.loads(CONTRACT.read_bytes())

    def test_identity_admission_and_canonical_plan_scope(self):
        contract = self.contract
        self.assertEqual(
            (contract["contract"], contract["version"], contract["publication_profile"]),
            ("forever-product-v58", 58, "Build70862Db2PartialV1"),
        )
        self.assertEqual(contract["builds"], [70862])
        self.assertEqual((contract["platform"], contract["backend"], contract["offline"]), ("linux", "rust-local", True))
        self.assertEqual(
            contract["commands"], ["inspect", "extract", "resume", "verify", "verify-links"]
        )
        plan = contract["plan"]
        self.assertEqual(plan["schema_catalog"], "wowdbdefs-70862-v1")
        self.assertEqual((plan["components"], plan["component_mask"]), (["db2"], 1))
        self.assertEqual(plan["decryption"], "disabled")
        self.assertEqual(plan["keys"], "refused")
        self.assertEqual(plan["partial_encrypted_sections"], "declared-skip, required")
        self.assertIn("1161", plan["db2_entries"])
        self.assertEqual(plan["storage"], "resident")
        self.assertEqual(plan["terrain"], ["none"])
        self.assertEqual(plan["navigation"], ["none"])
        self.assertEqual(plan["map_domain"], "absent")
        self.assertEqual(plan["offmesh"], "absent")
        self.assertEqual(contract["admission"]["slopes"], [55, 55])
        self.assertTrue(contract["admission"]["pack"])
        self.assertFalse(contract["admission"]["big_base_unit"])
        self.assertFalse(contract["admission"]["skip_liquids"])

    def test_plan_fixtures_are_canonical_one_or_multiple_entry_db2_plans(self):
        expected = {
            "single.tsv": [["db2", "AccountStoreCategory", "6220124"]],
            "multiple.tsv": [
                ["db2", "AccountStoreCategory", "6220124"],
                ["db2", "AnimationData", "1375431"],
            ],
        }
        for filename, entries in expected.items():
            raw = (FIXTURES / filename).read_bytes()
            self.assertTrue(raw.endswith(b"\n"))
            self.assertNotIn(b"\r", raw)
            rows = [line.split("\t") for line in raw.decode("ascii").splitlines()]
            fields = {row[0]: row[1] for row in rows if row[0] != "db2"}
            self.assertEqual(fields["forever-product"], "58")
            self.assertEqual(fields["build"], "70862")
            self.assertEqual(fields["schema-catalog"], "wowdbdefs-70862-v1")
            self.assertEqual(fields["decryption"], "disabled")
            self.assertEqual(fields["partial_encrypted_sections"], "declared-skip")
            self.assertEqual(fields["components"], "db2")
            self.assertEqual(fields["terrain"], "none")
            self.assertEqual([row for row in rows if row[0] == "db2"], entries)

    def test_structural_policy_uses_build_70862_shapes_and_real_evidence(self):
        contract = self.contract
        limits = contract["limits"]
        self.assertEqual(limits["max_db2_entries"], 1161)
        self.assertEqual(limits["db2_file_bytes"], 16 * 1024 * 1024)
        self.assertIn("Item with 17 total WDC5 sections", limits["db2_sections"])
        self.assertIn("ItemSparse at 1,314,440", limits["db2_structural_values"])
        self.assertIn("19,330 records * 68 fields", limits["db2_structural_values"])
        self.assertIn("SpellEffect at 1,286,759", limits["db2_structural_values"])
        self.assertIn("44,371 records * 29 fields", limits["db2_structural_values"])
        self.assertNotIn("1,309,884", limits["db2_structural_values"])
        self.assertNotIn("1,276,783", limits["db2_structural_values"])
        self.assertFalse(limits["client_bytes_in_reports_or_repository"])
        cases = {item["case"]: item["expect"] for item in contract["acceptance_matrix"]}
        self.assertIn("record_policy_limit at Item", cases["first-real-attempt-blocker"])
        self.assertIn("all 1,161 selected esES DB2 artifacts", cases["full-catalog-artifact-acceptance"])
        self.assertIn("1,054 complete and 107 declared partial", cases["full-catalog-artifact-acceptance"])
        self.assertIn("488 zero-filled frames / 353,424 decoded bytes", cases["full-catalog-artifact-acceptance"])
        self.assertIn("unsupported_client", cases["build-separation"])
        source = (ROOT / "crates/forever-db2/src/availability.rs").read_text()
        policy = source[source.index("pub fn read_structure_70862_for_table"):]
        policy = policy[: policy.index("#[cfg(test)]")]
        for line in ('"Item" => (17, 1_000_000)', '"ItemSparse" => (16, 1_314_440)',
                     '"SpellEffect" => (16, 1_286_759)', "_ => (16, 1_000_000)", "Target::Build70862"):
            self.assertIn(line, policy)
        self.assertNotIn("70450", policy)

    def test_build_separation_and_non_claim_boundary(self):
        contract = self.contract
        self.assertEqual(contract["reference"]["product"], "wowf")
        self.assertFalse(contract["reference"]["comparison_performed"])
        legacy = contract["legacy_preservation"]
        self.assertTrue(legacy["v26_plan_grammar_unchanged"])
        self.assertFalse(legacy["v26_acceptance_transferred_to_v58"])
        for name in (
            "decryption",
            "key_discovery_or_use",
            "complete_db2_or_client_coverage",
            "runtime_acceptance",
            "format_parity",
            "full_extractor_complete",
            "windows",
            "release_acceptance",
            "gt_cameras_terrain_collision_navigation_for_70862",
            "inspect_db2_and_census_for_70862",
        ):
            self.assertFalse(contract["boundary"][name])
        self.assertFalse(contract["verification"]["full_extractor_complete"])
        self.assertFalse(contract["full_extractor_complete"])
        plan = (ROOT / "crates/forever-extractor/src/plan.rs").read_text()
        self.assertIn('"58" => 58,', plan)
        self.assertIn('"wowdbdefs-70862-v1" => SchemaCatalog::WowDbDefs70862V1', plan)
        self.assertIn('return "forever-product-v58";', plan)
        driver = (ROOT / "crates/forever-extractor/src/driver.rs").read_text()
        self.assertIn("forever_casc::admit_db2_70862(client)", driver)
        self.assertIn("LocalStore::open_db2_70862(client, options)", driver)
        self.assertIn("read_file_data_id_available_70862_with_limit(entry.id, cap)", driver)
        self.assertTrue((ROOT / "docs/forever-product-v58.md").is_file())


if __name__ == "__main__":
    unittest.main()
