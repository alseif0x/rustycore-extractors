# Explicit Linux 70862 foundation

The installed Forever client now declares product `wowf`, version
`1.60.1.70862`. Earlier admitted builds declared `wow_classic_beta`. This
increment adds an explicit foundation for that build. It does not add a product
or component profile, and no acceptance from 70374, 70425 or 70450 transfers.
Linux remains the delivery priority; Windows work is deferred.

## API and catalog

- `forever_casc::PRODUCT_70862` is `wowf`. Only the 70862 selectors read that
  product row; every older selector keeps `PRODUCT` (`wow_classic_beta`) and
  continues to refuse this client with `unsupported_client`.
- `forever_casc::admit_db2_70862` selects exact active, typed metadata for
  `1.60.1.70862`.
- `LocalStore::open_db2_70862` opens the existing guarded local backend with
  supplied keys disabled. There is no implicit network request.
- `LocalStore::read_file_data_id_available_70862_with_limit` is the separately
  gated disabled-key available-source read.
- `wowdbdefs-70862-v1` registers 1,161 public table declarations with distinct
  catalog handles and provenance.
- `forever_db2::availability::{read_map_70862, read_vmap_maps_70862,
  read_gameobject_display_info_70862}` and
  `terrain_sources::{read_liquid_types_70862, read_liquid_materials_70862}`
  bind the existing decoders to that catalog.
- `forever-source-probe --build 70862` exercises those sites.

Registration does not extend raw-text, sparse-parent or high-volume reader
allowlists, the navigation or LiquidObject readers, structural readers, or any
terrain, collision, navigation or product profile. Build 70862 is not reachable
from any extractor plan yet.

Public WoWDBDefs source is pinned to commit
`fb58b5b8ea8ce82945194cc9c4e760fd12ddd85c` (`Merge 1.60.1.70862`), manifest
blob `f95528066d44e1b70ea6cd124a35a5a63685d384`, manifest SHA-256
`f7b752a991d6a0321d07ecb7f06e62cd94694c1594d2fe5ce0cb7b243c71559a` and
generated JSON facts SHA-256
`632cb38f8a62bcac4057ddf8dd7cc1b117137b8878875432eed294c340e8d72d`.
The manifest is byte-identical to the 70450 pin. Against the 70450 catalog,
exactly one table differs: `SpellDuration` moves from layout `A931BD2B` with
three fields to layout `4FDF0951` with four. Map, GameObjectDisplayInfo,
LiquidType and LiquidMaterial are unchanged.

## Evidence — 2026-11-11

Synthetic: 13 focused tests pass (four CASC admission/bootstrap controls
including the product-code controls, nine DB2 catalog/reader controls). The
generator passes both generation and `--check` at 1,161 tables.

Bounded real attempt, run `foundation-70862-20261111T102427Z`, esES, offline,
debug `forever-source-probe`
(`e3f96a7c550c5a4a95a53b3390fcd1f865ff990367039b92b4790fcd1b686872`), with
`.build.info` unchanged across the run:

| Selector | Exit | Result | Redacted report SHA-256 |
| --- | ---: | --- | --- |
| `--build 70450` | 3 | `unsupported_client`, no source read | `edb58ab017bac59b203e5536cff4893fd3361a346965b89cb10ed9a91bc5c457` |
| `--build 70862` | 0 | admitted; GameObjectDisplayInfo, Map, LiquidMaterial and LiquidType read and decoded | `b5593ea18470408e2ab1a6576cdfc66eb97490f382599bdd28f0efdf08db15a7` |
| `--build 70862 --map 0` | 0 | as above, plus map 0 WDT and four tiles read | `d19dd36fa68d1e2ea827fc32ae524d79b0c7b54e1580987c8e4f11c90ebf923f` |

Both available sources report `encoded_key_authenticated` true and
`full_ckey_verified` false, as on earlier builds.

This is foundation evidence only. It establishes no DB2 package, terrain,
collision, navigation, product, runtime or distribution acceptance for 70862,
and the unchanged ADT/WDT/M2/WMO wire-format assumption is unproven for it.

## Remaining work

[Product v58](forever-product-v58.md) builds on this foundation and has real
DB2 package acceptance for build 70862. The next increment is a 70862 revision
for GameTables and cameras, then terrain, collision and navigation, each with
its own real acceptance.
