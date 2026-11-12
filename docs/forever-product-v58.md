# Forever product v58: build-70862 (`wowf`) DB2-only with declared partial encrypted sections

Product v58 is the first product revision reachable from a plan for the
installed client `wowf` `1.60.1.70862`. It selects the Linux DB2-only profile
`Build70862Db2PartialV1`, bound to `wowdbdefs-70862-v1`, component mask `1`,
resident storage and disabled decryption. It accepts one through 1,161 exact
catalog table/FileDataID pairs. Terrain, navigation, map-domain selection and
off-mesh are absent; packing is enabled and the option flags/slopes are fixed.
The machine-readable contract is
[`forever-product-contract-v58.json`](../contracts/forever-product-contract-v58.json).

It mirrors the shape of [v26](forever-product-v26.md) but is a separate gate
built on the [70862 foundation](forever-70862.md): its own plan version, catalog
binding, `wowf` admission, store bootstrap, available-source read, structural
policy and package context. No v26 or other build-70450 acceptance transfers,
and v26 is unchanged.

## Reference

The schema source is the public `wowdev/WoWDBDefs` pin
`fb58b5b8ea8ce82945194cc9c4e760fd12ddd85c` (CC-BY-SA-4.0), generated as
`wowdbdefs-70862-v1`. No native reference is pinned for build 70862 and no
comparison was performed.

## Driver and offline verification

The plan grammar is v26's with `forever-product 58`, `build 70862` and
`schema-catalog wowdbdefs-70862-v1`. A v26 plan relabelled 58, a v58 plan
naming build 70450 or the 70450 catalog, and a v26 plan naming build 70862 or
the 70862 catalog all reject.

The driver admits the client through `admit_db2_70862` (product row `wowf`),
opens it with `LocalStore::open_db2_70862`, and reads every selected entry
through the build-70862 disabled-key available-source route. Unavailable
encrypted frames are zero-filled. A table with partial frames requires bounded
`read_structure_70862_for_table` WDC5 validation and gets deterministic
redacted declarations under its `dbc/<locale>/<table-name>.db2` path; a complete
table has no declaration. The package context admits build 70862 only with the
DB2-only mask, and per-table declarations for build 70862 only with that mask.

The build-70862 structural policy admits 16 total WDC5 sections and 1,000,000
declared values per table, with three exact exceptions demonstrated by the real
attempt below: `Item` admits 17 total sections; `ItemSparse` admits its exact
19,330-record * 68-field shape (1,314,440 values); `SpellEffect` admits its
exact 44,371-record * 29-field shape (1,286,759 values). One additional record
or section rejects. These are this build's own shapes, not the 70450 values.

Offline `verify` checks WDC5 framing and zero-fill for each selected artifact
and matches declarations to the exact table path and ordered TACT extents, as
in v26. `verify-links` is unchanged.

## Synthetic checks

Plan tests cover the canonical profile and roundtrip, the mandatory
`partial_encrypted_sections` field, scope/decryption rejection across all
component masks, build/catalog binding, the 1,161-entry catalog limit and the
v26/v58 separation. Driver and verification tests cover a two-table package
(one partial, one complete), multi-frame coverage and the negative declaration
cases. Structural tests cover the three exact exceptions and their one-over
rejections; a package test closes the 70862 context to mask 1. None uses client
data.

## Real acceptance — 2026-11-12

Local client `wowf` `1.60.1.70862`, esES, offline, disabled decryption, full
1,161-table plan (plan SHA-256
`1dcd1e7cab463eb68d503ed151c09c2b5b38f0d1a19c684a1e5169fc18508695`), release
producer `e7e547e3d5a85e8d91a13d58e073ae0770ba118770ef8c2462a85b88b54f159e`.
`.build.info` was unchanged across the runs.

Retained first attempt, run `v58-db2-20261112T0005Z`: under the generic
structural policy, extraction failed with `record_policy_limit` at `Item` after
475 published tables. A temporary local diagnostic build (not committed; its
binary was deleted) reported only the header counts of the three tables that
exceed the generic bounds; those counts are the exact exceptions above.

Accepted attempt, run `v58-db2-20261112T0015Z`:

| Step | Exit | Result | Redacted report SHA-256 |
| --- | ---: | --- | --- |
| `inspect --client` | 0 | `admitted`, build 70862, mask 1 | `778ea4cfb12e6299c51b3e6c3bbf5caffea2b52098976e63326cc3e761c245e1` |
| `extract` | 0 | `selected_producers_complete`; 1,161 files / 56,711,747 bytes | `a784f18eb9799cf9dd1bcf7ea94bc095930cb251a51d0eac15675854810156fc` |
| `verify` | 0 | `verified`, same context and inventory | `bea6e5cb30cb6be77e3a86ac08dcbed203ce276b6178235b25483276e49d1ddc` |
| `verify --expect-context` | 0 | `verified`, byte-identical report | `bea6e5cb30cb6be77e3a86ac08dcbed203ce276b6178235b25483276e49d1ddc` |
| `verify-links` | 0 | `verified` | `6862b3a4ec1da05737daee94df4a251a93392f042d5c49b19001febdb54bab94` |
| v26 (70450) plan `inspect --client` | 9 | `unsupported_client` | `5db08e0c791c5303cb928c49210182d6b49c587a0370d7556d627a31bdf12c0f` |

Inventory SHA-256 is
`727d3d42bdf0a0d59727278061f944eb78b52ee1990781d58dbb0f01b962b633`. The package
holds 1,054 complete and 107 declared partial tables with 488 zero-filled
frames / 353,424 decoded bytes (`Item` 16, `ItemSparse` 31, `SpellEffect` 14
frames). The first-attempt failure report SHA-256 is
`9b602054579eb480a693de62a4a251ed940fa6f8130ada71292839b6f8771f56`.

## Boundary

This is DB2 artifact acceptance for build 70862 only. Encrypted sections are
declared and zero-filled, not decoded; no key is discovered or used. GameTables,
cameras, terrain, collision and navigation have no build-70862 product revision.
`inspect-db2` and `census-db2` remain build-70450 tools. No RustyCore runtime,
format-parity, distribution, Windows or release acceptance follows, and the
ADT/WDT/M2/WMO wire-format assumption stays unproven for 70862.

The next concrete blocker is a build-70862 revision for the next component
(GameTables and cameras, the v19 shape), with its own real acceptance.
