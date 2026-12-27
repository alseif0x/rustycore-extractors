# Forever product v63: navigation for later `wowf` builds

Product v63 (`SchemaBoundAvailableNavigationV1`) builds the navigation meshes
(MMaps) from a finished [v62](forever-product-v62.md) package. It does not read the
client. The contract is
[`forever-product-contract-v63.json`](../contracts/forever-product-contract-v63.json).

Take the [plan fixture](../tests/contracts/fixtures/forever-product-v63/all.tsv) and
set the build and locale of the v62 package. `--terrain-package` names that package
and `--terrain-plan` its plan:

```
forever-extractor extract --plan v63.tsv --output NEW_OUTPUT \
  --terrain-package V62_OUTPUT --terrain-plan v62.tsv
forever-extractor verify --plan v63.tsv --output OUTPUT
forever-extractor verify-links --plan v63.tsv --output OUTPUT \
  --terrain-package V62_OUTPUT --terrain-plan v62.tsv
```

- **Generation** is the build-70450 route of [v57](forever-product-v57.md): the same
  mesh options, limits, order and vertical-bounds correction.
- **Source:** the whole v62 package is verified first, and the run fails if it
  changes. A package or plan for another build is rejected.
- **Maps without navigation:** the coverage file lists every v62 map and says why it
  has none: `empty`, `root-absent` or `wdt-encrypted`.
- **Verification:** `verify` checks the package alone. `verify-links` also verifies
  the v62 package and derives the list of maps and tiles again.

## Real run: build 71619, 2026-12-26

Offline, from the sealed v62 run `v62-all-71619-20261226T201759Z` (esES), run `v63-navigation-71619-20261226T212124Z`:
3,137 files / 1,589,932,221 bytes in 10,623 s.

| Navigation | Count |
| --- | ---: |
| Maps listed | 73 |
| Maps with a mesh (`mmap`) | 69 |
| Maps whose WDT is encrypted, recorded and skipped | 2 |
| Maps whose WDT is missing | 2 |
| Candidate tiles | 3,722 |
| Tiles written (`mmtile`) | 3,067 |
| Tiles empty | 655 |
| Partial triangulations | 21 |
| Unset height samples | 4 |

| Step | Exit | Report SHA-256 |
| --- | ---: | --- |
| `inspect` | 0 | `7c45bd7e96f58770a44a772a7a08793d99fd0e538622fa339289a140e0b42018` |
| `extract` | 0 | `398ab67183681339a64872460032f5a7f6bb18d501c2460e7e943d0c08d25480` |
| `verify` | 0 | `398ab67183681339a64872460032f5a7f6bb18d501c2460e7e943d0c08d25480` |
| `verify-links` | 0 | `398ab67183681339a64872460032f5a7f6bb18d501c2460e7e943d0c08d25480` |

The library reader `package_v57::verify` also accepts the output, including the
vertical bounds of every written tile, which the `verify` command does not check.

- Plan: `23806aa804889da03c1bb5153d5d68d2f3545d32d9827ea7565f404f71a996a5`
- Producer: `63a99fe5d9a7f10c009ad9bfe881d791b700e18e5c1b3cf45ab053dd19818c91`
- Output inventory: `f2a0f32353cccff81b075a53b283e316ad92ce01720324cc0d1523ed6dddf1e2`

## Boundary

Linux only. There are no off-mesh connections. No query has been run on these meshes,
and nothing here claims native parity, RustyCore runtime or gameplay acceptance.
