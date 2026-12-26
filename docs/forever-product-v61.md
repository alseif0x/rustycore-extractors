# Forever product v61: terrain for later `wowf` builds

Product v61 (`SchemaBoundDb2GtCamerasTerrainV1`) adds the terrain maps to
[v60](forever-product-v60.md), so one plan extracts DB2, GameTables, cameras and
maps. It admits the same builds: any installed `wowf` 1.60.x build later than
70862, named exactly by the plan, whose tables keep their build-70862 schema. The
contract is
[`forever-product-contract-v61.json`](../contracts/forever-product-contract-v61.json).

To use it, take a v60 plan, set `forever-product 61`,
`components db2,gt,cameras,maps` and `terrain all-available-maps` (or `map:<id>`),
all tab-separated, and include the `Map` table.

- **Terrain** follows the build-70450 route of
  [v27](forever-product-v27.md): a missing WDT or root ADT is omitted, each map has
  a tilelist, and the coverage file is checked against the sealed `Map` table.
- **Encrypted maps:** when the WDT itself is encrypted, the map is skipped with an
  empty tilelist and marked `encrypted` in the coverage file. Any other read
  failure, including an encrypted ADT, stops the run.
- **Liquids:** `LiquidMaterial`, `LiquidObject` and `LiquidType` must be complete.
- **Build tag:** each map file carries the exact client build.

The ADT and MAPS v10 layouts are assumed equal to build 70374. The converter
checks the ADT grammar, but this is not format parity or a server test.

## Real run: build 71619, 2026-12-26

Local `wowf` 1.60.1.71619, esES, offline, no keys, run `v61-all-71619-20261226T065703Z`:
4,587 files / 273,275,748 bytes in 132 s.

| Terrain | Count |
| --- | ---: |
| Maps selected | 73 |
| Maps with a readable WDT | 69 |
| Maps whose WDT is encrypted, recorded and skipped | 2 |
| Maps whose WDT is missing | 2 |
| MAPS tiles written | 3,322 |
| Tiles whose root ADT is missing | 0 |

| Step | Exit | Report SHA-256 |
| --- | ---: | --- |
| `inspect` | 0 | `cfb7bf2b739904a3c3317de9d1557ebf2765f4fc39d165172f6326fce844f27c` |
| `extract` | 0 | `09a59db160486986d2adf8614f7846aa5c4a7e1be085adcef3bf841c783e5ffd` |
| `verify` | 0 | `0efd8fddb9d5e1412f996326478db403ed7713d3f38498393ddd6aaa56c2f03f` |
| `verify-links` | 0 | `678713181d771eae29c2e1fc4b7d61210992d612f58e8eebff8c104ca96b2c0e` |

Plan SHA-256 `ace3b8961041ba8ed975b37e541cbaf727c4ddd2e1f4bd0cd741dc093556ea52`, producer
`7509b613cb22e30207546789f48911a18a665989bc9a35a69941b8bf5926735b`, inventory
`e45effac1e643d6bb2676e024ab97390ebd97d56178c984ada1daa017820320f`. `.build.info` was unchanged.

Two earlier attempts failed and are kept. A single-map run stopped with
`unsupported_table_schema` because the build-70862 `LiquidObject` reader was not
connected. The first complete run stopped with `local_store_no_verified_encoding`
at map 2981, whose WDT is encrypted; map 3052 is the other one.

## Boundary

Linux only. Maps in encrypted `Map` sections are unknown and are not extracted.
[v62](forever-product-v62.md) adds collision; navigation has no revision for
70862 or later. There is no decryption, native comparison, RustyCore runtime or release acceptance.
