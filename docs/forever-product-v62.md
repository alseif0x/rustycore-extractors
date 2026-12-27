# Forever product v62: collision geometry for later `wowf` builds

Product v62 (`SchemaBoundDb2GtCamerasTerrainVmapV1`) adds collision geometry
(VMaps) to [v61](forever-product-v61.md), so one plan extracts DB2, GameTables,
cameras, maps and VMaps. It admits the same builds: any installed `wowf` 1.60.x
build later than 70862, named exactly by the plan, whose tables keep their
build-70862 schema. The contract is
[`forever-product-contract-v62.json`](../contracts/forever-product-contract-v62.json).

To use it, start from the
[plan fixture](../tests/contracts/fixtures/forever-product-v62/available.tsv), set the
build and locale, and add the wanted `db2` lines. The plan must keep
`CinematicCamera`, `GameObjectDisplayInfo`, `LiquidMaterial`, `LiquidType` and
`Map`. `extract` also needs `--scratch`, an existing private directory outside the
client and the output.

- **Geometry** follows the build-70450 route of [v51](forever-product-v51.md) for
  every map in the available `Map` sections, plus the GameObject models.
- **Maps without geometry:** a map whose WDT is missing or encrypted is recorded
  with that reason. Older builds still stop on an encrypted WDT.
- **Models:** three cases are recorded by FileDataID and skipped: a missing M2 inside
  a WMO, a missing GameObject model, and a GameObject model encrypted in every local
  copy. Any other read failure stops the run.
- **Verification** rebuilds the coverage from the sealed tables and artifacts. Which
  WDTs or models were missing or encrypted is the producer's word: it cannot be
  checked again without the client.

The WDT, ADT, M2, WMO and VMAP_4.B layouts are assumed equal to build 70374. The
readers check each file's structure, but this is not format parity or a server test.

## Real run: build 71619, 2026-12-26

Local `wowf` 1.60.1.71619, esES, offline, no keys, run `v62-all-71619-20261226T201759Z`:
16,644 files / 766,215,589 bytes in 706 s. Apart from the terrain coverage file, which
names its plan and producer, the 4,586 DB2, GameTable, camera and terrain files are
byte-identical to the v61 run.

| Collision | Count |
| --- | ---: |
| Maps selected | 73 |
| Maps with a tree | 69 |
| Maps whose WDT is encrypted, recorded and skipped | 2 |
| Maps whose WDT is missing | 2 |
| Tiles (`vmtile`) | 2,188 |
| Tile indexes (`vmtileidx`) | 3,919 |
| Models (`vmo`) | 5,810 |
| Missing M2 inside a WMO | 10 |
| GameObject rows | 3,251 |
| GameObject models missing | 30 |
| GameObject models encrypted | 1 |

| Step | Exit | Report SHA-256 |
| --- | ---: | --- |
| `inspect` | 0 | `218841d643b41459f96c7eea247a7ebf9dd1e4e27814121b4b867686db6cb712` |
| `extract` | 0 | `5bf1881720eda612985053d1be15fc272969a2edd7cda2b1f2e63740d690fa52` |
| `verify` | 0 | `9f17c8eab2169c28e06d43b1738b63167988a4535bd5ca3e2e096f0a0db1600a` |
| `verify-links` | 0 | `0a78d30345370ace23f99fc4d7e18991b6fd4c1a1bc7753630b51a94424a5a82` |

Plan SHA-256 `538b4a9462bde330dfe90a1a9316aff8018815c78925908a73e9abc060890e63`, producer
`90453467e5c188c72772a84f270724f944f9f0ae74f2803feb5ebb30a9dbcb85`, inventory
`e3d6904b9e4eb87389cc38c99680e3c6af9f3313d205f3f1b11b7debcf0a4576`. `.build.info` was unchanged.

Two earlier runs were stopped by hand before collision and are kept. A synthetic test had
shown that the first producer rejected its own terrain coverage and that the second
producer's `verify` refused the empty placement list of a map without placements.

## Boundary

Linux only. Maps in encrypted `Map` sections are unknown and are not extracted.
`LiquidObject` is not used for collision. [v63](forever-product-v63.md) builds
navigation from this package. There is no decryption, native comparison, RustyCore runtime or release
acceptance.
