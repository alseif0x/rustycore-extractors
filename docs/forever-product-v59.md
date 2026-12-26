# Forever product v59: later `wowf` builds with an unchanged DB2 schema

Product v59 (`SchemaBoundDb2PartialV1`) extracts DB2 tables from any installed
`wowf` 1.60.x build later than 70862, as long as every selected table still has
its build-70862 schema. It replaces one revision per build with one rule. v58
remains the exact gate for build 70862. The contract is
[`forever-product-contract-v59.json`](../contracts/forever-product-contract-v59.json).

## Using it with a new build

Take a v58 or v59 plan and set two lines: `forever-product 59` and
`build <installed build>` (tab-separated). The catalog stays
`wowdbdefs-70862-v1`. The plan always names one exact build; a different
installed build fails with `product_build_mismatch`.

## What is checked

Every selected table, complete or partial, must match the pinned catalog's table
hash, layout hash and field counts. Any difference fails the whole run with
`product_db2_schema_mismatch`; nothing is skipped. Offline `verify` repeats the
check. When a schema does change, a new pinned catalog and revision are needed.

The hashes identify a structure. A field whose meaning changed while its table
kept the same hashes and counts cannot be detected this way.

Row and section counts change between builds, so v58's exact per-table shapes
are replaced by shared ceilings: 64 sections and 4,000,000 declared values for a
partial table. The 16 MiB file, 100,000-row, copy, encrypted-ID and declaration
limits are unchanged. Encrypted sections are zero-filled and declared as in v58.

## Real run: build 71542, 2026-12-26

Local `wowf` 1.60.1.71542, esES, offline, no keys, run
`v59-db2-71542-20261226T054958Z`:

| Step | Exit | Result | Report SHA-256 |
| --- | ---: | --- | --- |
| `inspect --client` | 0 | `admitted` | `8165b0ac6481bdd9ef1e2ca2f831bf6e472b1c367d82d1c42956665e35fed641` |
| `extract` | 0 | 1,161 files / 57,360,162 bytes in 28 s | `70fce55329687cfcf164d9a9c438a7087d930d279bff0ef31c21fb2d398d8820` |
| `verify` | 0 | `verified` | `6eeff8acbc8e73c3771d8d55a6b15393003401a0cf479061846c0c5eff0ff1fb` |
| `verify-links` | 0 | `verified` | `070d3751977d894d58a881a2a9ce08df435e7de6041595434caf2ee8ea92905b` |
| `inspect`, plan for 71619 | 9 | `product_build_mismatch` | `1b6aa6edea49ea03a1f4d73a7da1570b64254643affeb62bc7c43e24ba5a4b55` |

Plan SHA-256 `c5579b4e69921ae53b48c5fb61433f9d0c9bb24c4aca5727bedc2018ea6b4bec`,
producer `8c5b867635769c68f486e8d2a57d96ba918b384ef556ecd9968c5b5b3cf86081`,
inventory `4f9fb9627e2f6114d21769bfb9d89bf2de223ea76d1b679ed74fad3a4df3e419`.
`.build.info` was unchanged.

## Real run: build 71619, 2026-12-26

The same source, without code changes, passed on the live build as soon as the
client was updated. Run `v59-db2-71619-20261226T063954Z`: 1,161 files /
57,442,886 bytes in 28 s.

| Step | Exit | Report SHA-256 |
| --- | ---: | --- |
| `inspect` | 0 | `e59ffe46fbab2d08cebc10914b8b41d0b5cb0b3b5826377e494a04a21f38037a` |
| `extract` | 0 | `5476834f81a3463d5d7fdb8f236b3958b1c76383413d6c82be1c2dd64489f22c` |
| `verify` | 0 | `a1c36e8b6cd147c5559f3e505661d797b0ac2c6d71a183e6e8984c7aa389fa9d` |
| `verify-links` | 0 | `e05a40fff3f0a605c82c52c2353560e9d884fb146be290dddc7911496dc79149` |

Plan SHA-256 `c22d623eb6cd2ae44cb0554a2a8cc894c5a41606fd7e92d080566a2a87f5ec1b`, producer
`8c5b867635769c68f486e8d2a57d96ba918b384ef556ecd9968c5b5b3cf86081`, inventory
`c0d641d00995d0bc743f218938a5caf2be5ffb5d59a33fe3dcd96e793ebb6697`. `.build.info` was unchanged.

## Boundary

Linux and DB2 only; [v60](forever-product-v60.md) adds GameTables and cameras.
Terrain, collision and navigation have no revision for 70862 or later. There is
no decryption, native comparison, RustyCore runtime or release acceptance.
