# Forever product v60: DB2, GameTables and cameras for later `wowf` builds

Product v60 (`SchemaBoundDb2GtCamerasV1`) adds the 20 fixed GameTables and the
cinematic cameras to [v59](forever-product-v59.md). It uses the same rule: any
installed `wowf` 1.60.x build later than 70862, exactly as named by the plan,
when every selected DB2 table still has its build-70862 schema. The contract is
[`forever-product-contract-v60.json`](../contracts/forever-product-contract-v60.json).

To use it, take a v59 plan and set `forever-product 60` and
`components db2,gt,cameras` (tab-separated). The table list must include
`CinematicCamera`.

- **GameTables:** all 20 must be present, and the numeric ones must parse.
- **Cameras:** the exact files named by the direct rows of the sealed
  `CinematicCamera` table. Their bytes are kept opaque.
- **Encrypted data:** DB2 sections are declared and zero-filled as in v59. An
  encrypted `CinematicCamera`, GameTable or camera stops the run.

The GameTable file IDs come from the 3.4.3 reference catalogue. They resolve and
parse in this build, but no build-specific source confirms them.

## Real run: build 71619, 2026-12-26

Local `wowf` 1.60.1.71619, esES, offline, no keys, run `v60-db2-gt-cameras-71619-20261226T064151Z`:
1,191 files / 57,607,719 bytes, made of 1,161 DB2 tables
(57,442,886 bytes), 20 GameTables (138,537) and 10 cameras (26,296). The DB2
files are byte-identical to the v59 run of the same build.

| Step | Exit | Report SHA-256 |
| --- | ---: | --- |
| `inspect` | 0 | `f1a1fda1de0cc4eb81d294ae10b09076ed5630000566c7851d31581c1008aa59` |
| `extract` | 0 | `f615110c68c81b2c88a2f0716250e04324273f36fc217e71374d4791005c45c8` |
| `verify` | 0 | `32d944d60c9da839c9fd615b705a37fee21a88c19a0f5d6b112eb173003f3ea9` |
| `verify-links` | 0 | `fc0eb9e50a23deb257389cf6e7d0664b1f916152ac28e5ac4025c14fe709ad80` |

Plan SHA-256 `9dd023168cce1729dd07b6a0b1aaf29ba5c803a5953fd895af3f50040c02d3f9`, producer
`e1387158f8ac7c8f9ff55cd679bf036143e6077804f8b6a4436ae940e1961dc6`, inventory
`87857617ae62b3cfdde32113278619b07d719e9286b9b41cc672413af8ed2f48`. `.build.info` was unchanged.

## Boundary

Linux only; [v61](forever-product-v61.md) adds terrain. Collision and navigation
have no revision for 70862 or later. There is no decryption, native comparison, RustyCore runtime or release
acceptance.
