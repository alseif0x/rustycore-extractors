# Forever progress and evidence log

Dated checkpoints moved verbatim from `AGENTS.md` on 2026-10-17 to keep the
always-loaded agent instructions small. Original order is preserved: part 1
held the newest entries near the top of the project section; part 2 followed
the OpenCode section. Add new dated entries here.

## Part 1 — project-section checkpoints

### 2026-11-12 — product v58: build-70862 DB2 package accepted on the real client

Product v58 (`Build70862Db2PartialV1`, `wowdbdefs-70862-v1`, mask 1, disabled
decryption) makes build 70862 reachable from a plan. It mirrors v26 as a
separate gate; v26 and every build-70450 revision are unchanged and no
acceptance transfers.

The first real attempt failed `record_policy_limit` at `Item` under the generic
structural policy. The build's own shapes were then admitted exactly: `Item` 17
sections, `ItemSparse` 1,314,440 values, `SpellEffect` 1,286,759 values. The
second attempt passed real `inspect`, `extract`, `verify` and `verify-links`
for all 1,161 esES tables: 56,711,747 bytes, 1,054 complete and 107 declared
partial tables, 488 zero-filled frames / 353,424 decoded bytes. A v26 plan
against the same client fails `unsupported_client`. Hashes are in
[the v58 document](forever-product-v58.md).
Final closeout exits 0: 4,903 passed, zero failed, 31 ignored; 620 contract
tests pass.

Encrypted sections are declared, not decoded. GameTables, cameras, terrain,
collision, navigation, runtime and distribution remain open for 70862; the next
blocker is a 70862 GameTables/cameras revision.

### 2026-11-11 — explicit build-70862 foundation for product `wowf`

The installed client now declares product `wowf`, version `1.60.1.70862`;
every existing selector refuses it with `unsupported_client` because both the
product code and the build changed. Build 70862 gains its own catalog
`wowdbdefs-70862-v1` from public pin `fb58b5b8` (1,161 tables; only
`SpellDuration` differs from 70450), its own `wowf` admission, store bootstrap,
available-source read, Map/GameObjectDisplayInfo/liquid readers and source-probe
target. Older selectors and product revisions are unchanged.

Thirteen focused synthetic tests pass. The bounded real esES probe
`foundation-70862-20261111T102427Z` ran offline with `.build.info` unchanged:
`--build 70450` exits 3 with `unsupported_client`; `--build 70862` exits 0 with
all four mandatory sources read and decoded; `--map 0` also reads the WDT and
four tiles. Report SHA-256 values are in
[the 70862 foundation document](forever-70862.md).

No product, component, runtime or distribution acceptance follows, and no
70450 acceptance transfers. Build 70862 is not reachable from an extractor plan;
a 70862 product revision with its own real acceptance is the next blocker.

### 2026-11-01 — Trinity-compatible available-map verification accepted

`verify-trinity-compat` now certifies the existing v51/v57 omission behavior
without reextraction or output changes. Complete source verification and exact
omission-set comparison pass for 71 maps: 69 planned and two ROOT-absent. Both
omissions have 4,096 absent coordinates and no present coordinate, no global,
no tile and zero fallback counters. Real acceptance finished in 567.564 seconds
with no network. Report SHA-256 is
`d3e013f2d14e77e05d61a1ab0decdb2eb87ffe6f2d433aa4a91709cdb5ff6c20`.
A timed-out debug attempt and an initial source-PLAN argument error were
retained and corrected before acceptance. The final closeout passes 101 suites,
4,870 tests, zero failures, 31 ignores and 616 contracts; log SHA-256 is
`763c55a9b037f01ce729496efa320a101899049cc45a2eda8995402a4aeb33e3`.
This is `compatible-partial`, not full-world, runtime or complete-extractor
acceptance. No publication is authorized.

### 2026-10-31 — v57 all-map queries, navigation loader and reproducible v15

All 69 planned maps now complete one real native Detour query with clean unload:
66 internal-tile cases and four-tile cross-boundary cases in maps 25, 29 and 42,
78 loaded/unloaded tiles total and no network. World report SHA-256 is
`5ec61a01e6ee951d9035cfa6b50c5941a304f446a128c06ec7b3cce6322c15af`.
The world-server navigation loader accepts the real v57 package in 215.13
seconds; this is not a listener/full-bootstrap or gameplay result. Runtime
report SHA-256 is `12db752453b8d9dbfd745066a28456e02039ccf743fb70209d7a9b748b01d6ee`.
A separate full-bootstrap attempt exposed and corrected the Rust
`ChrSpecialization` physical ParentLookupCount gate from zero to one, matching
the acquired header and pinned C++ parent field. The focused regression passes;
its file hash and correction are recorded in RustyCore's Forever operations
guide. Temporary diagnostics were removed and the local database was stopped.

Distribution v15 has two identical fresh archives and binaries and an identical
moved offline rebuild. Archive SHA-256 is
`4c88833ddef4f31671794cbc4d90e5d8d7a2fb7319ca06ef4c6ee83f271bb931`;
binary SHA-256 is `ebcca9b454f3953154b8827b3172e5e39bfe37b7be6983aad3bc74cd0a3b2db4`.
The rebuilt binary passes real v57 `inspect`, `verify` and `verify-links` in
473.805 seconds with no network. Distribution discovery passes 171 tests with
one skip. The final integrated closeout passes 101 suites, 4,867 tests, zero
failures, 31 ignores and 613 contracts; log SHA-256 is
`f3fcbb882c50523507b8d6aeb9509fd87cc5cd2b6421235d43f00cd029756bad`.
Receipt SHA-256 is
`a3d93f1ffed6a1ea7ea27aa3be2e17c465b807a94272d900dbc2704e1ef12a60`.
This accepts the reproducible scoped candidate, not per-tile pathfinding, full
server bootstrap, gameplay or full-world. `full_extractor_complete=false` and no
publication is authorized.

### 2026-10-31 — v57 available-world extraction and real worker query

Run `v57-available-navigation-esES-20261031T123222Z` completed offline from
sealed v51. `verify`, `verify-links` and an independent rehash pass for 3,137
artifacts / 1,589,926,833 bytes, with 69 planned maps, two ROOT-absent maps and
3,067 written tiles. Every tile passes the independent vertical-bounds audit
with zero invalid tiles. Extraction report SHA-256 is
`ca188d075f56157ee1281c027f14b615fe5bcab6a8b9ef1674016f1708466cfe`.
The real RustyCore worker admits the package, resolves a two-polygon Detour
corridor and unloads cleanly; report SHA-256 is
`32e39189ac30225ff033f7ac1ab076bb32894abd3c5e5b7d0487fac45492ce6d`.
The first 300-second verification-wrapper timeout and an external auditor's
SHA-name defect were retained and corrected without changing producer or
package bytes. An all-planned-map native query campaign is active. Actual
server-resource admission, available-world pathfinding, gameplay and v57
distribution remain open; `full_world_complete=false` and
`full_extractor_complete=false`.

### 2026-10-31 — real Detour queries and v57 vertical-bounds correction

The real RustyCore worker now completes a map-0 ground query with Detour
success, a two-polygon corridor and clean unload, with no network attempt. A
separate water tile exposed a v56 limit: all 677 vertices were outside its
zero vertical header. The map-0 audit found 270 invalid tiles among 736, so
available-world pathfinding and gameplay remain unaccepted. The amended
runtime report SHA-256 is
`80222c7f93177610b51d9f4d341772767dd2bace32ccbb961bc7f77269db65e0`.

V57 adds an explicit generated-detail vertical-bounds option, leaving v56 and
its package unchanged. The corrected real tile has zero vertical outliers,
identical vertex bytes and a successful two-polygon native water query. An
independent audit found 1,309 invalid tiles among 3,067 in the v56 package.
Focused helper, driver, six package and eight CLI tests pass; the CLI campaign
finished in 370.38 seconds. Report SHA-256 is
`1db450c2a469d29acd9919f4892d78551b86e8ecb1b55e17765c2f697b23d253`.
The synthetic RustyCore worker suite passes 11/11 and runtime admission 2/2;
the real v57 package is not yet admitted. Run
`v57-available-navigation-esES-20261031T123222Z` is active offline with its own
output directory. Final closeout exits 0: 101 suites, 4,867 passed, zero
failures, 31 ignores and 613 contracts; log SHA-256 is
`6e1b1dc743420d694ffb2d055cfdd1faa4c60e441151464de24e7b9dcafcfe01`.
Full v57 extraction, real runtime integration and reproducible distribution
remain open. See
[v57 scope and evidence](forever-product-v57.md).

### 2026-10-31 — Forever server navigation resource admission accepted

`forever-world-server` now admits an explicit v56 package and PLAN into its
`Runtime`, keeping the native worker alive without enabling gameplay. The
synthetic PLAN-binding test and real package admission pass; the real call
finished in 207.86 seconds. Compiling SFMT.c into its consumer's static library
resolved the retained native-link failure. The broader suite passed 98 tests,
with one pre-existing NaN comparison failure in `spells/tests/dependencies.rs`
and one explicit ignore. Report SHA-256 is
`80222c7f93177610b51d9f4d341772767dd2bace32ccbb961bc7f77269db65e0`.
This accepts verified server-resource startup only, not gameplay or complete
world/runtime. See [consumer evidence](forever-rustycore-navigation-consumer.md).

### 2026-10-31 — all-available-map native lifecycle accepted

Four nonoverlapping release shards completed all 69 planned v56 maps with one
real native tile load and clean unload per map. Every map returned exit0 and no
network was attempted. This accepts the available-world native resource scope;
two ROOT-absent maps and all prior source/geometry omissions remain explicit,
so `full_world_complete=false` and server/gameplay acceptance remain open.
Report SHA-256 is
`1af43203b63dc710b62fc2dfe6243c9f7b3324305ea7e22f666e8e457d254c24`.
The initial serial attempt was stopped before results and retained; the final
campaign used four independent shards and binary SHA-256
`8fe3fc893a3844a94c35f4ba1ce19a1150cf4f5c0aa0c1784438530d6178f232`.

### 2026-10-31 — reproducible v14 Linux distribution and packaged real CLI

The v14 source profile packages the complete v56 producer/consumer closure and
redacted evidence. Two fresh candidates have identical source, binary and
archive bytes; the verified extracted archive also rebuilds offline to the same
binary. Archive SHA-256 is
`bf7b861bf3a779fd574aa7772e5a909e625760e9e07ac8a8d2da170c6dd8169a`;
binary SHA-256 is
`360c541c6c8d9882917475e40230b1718e23127263efd93ffa5cb0adaeac042d`.
The packaged executable passes real v56 `inspect`, `verify` and `verify-links`
with output identical to the original acceptance and no network attempt.
Distribution tests pass 90/90. Final closeout exited0: 100 suites, 4,849
passed, zero failed, 28 explicit ignores and 610 contracts; log SHA-256 is
`575b6c09de063392ab1216c12ce75fd7f9fd96900d3949fae0dc12bb505e69d0`.
Receipt SHA-256 is
`489fd682b911a16e0f2b3676a8793cc355e63c056e085fd93bbf4b64aa176b1b`.
The archive retains earlier pending-status prose. This closes the scoped
reproducible Linux candidate gate, not server/gameplay, full-world or release
authorization. See [distribution evidence](forever-distribution.md).

### 2026-10-31 — bounded RustyCore v56 native-worker acceptance

The shared v56 codec and complete-package reader now feed an explicit v56
backend in the existing RustyCore owner/worker, preserving v23 behavior and
checked native ingress. Public worker tests pass 10/10 and the navigation
library passes 368 tests with 20 explicit ignores. The real worker verified
the unchanged v56 package, loaded one map-0 tile of 102,364 bytes and unloaded
it with zero final tiles or queries. Report SHA-256 is
`79853abdfa0411870d24534fa46fe06aafa581da3f6af77a4d7e4f1ae19159d7`.
This accepts only bounded native-worker lifecycle. Server activation,
gameplay, full-world, complete runtime and reproducible distribution remain
open. See [consumer evidence](forever-rustycore-navigation-consumer.md).

### 2026-10-31 — v56 available-navigation real acceptance

V56 preserves native `RC_UNSET_HEIGHT` returns and has completed the real esES
all-available-map run from sealed v51 in 2h46m8s with exit0. `verify`,
`verify-links` and the independent full-artifact rehash pass with no client
reacquisition or network attempt. The package contains 3,137 files /
1,589,926,833 bytes and covers 71 maps: 69 planned, two ROOT-absent, 3,722
candidate tiles and 3,067 written tiles. Coverage records 21 partial
triangulations in seven maps, four unset-height samples in one map and zero
center fallbacks. Report SHA-256 is
`8599ae7572cf3ce9b60e105bb0c3f82fd61429b53a0541d85d8f324d57ed229d`;
audit SHA-256 is
`89b6da7870314dad612430f0a60bc986d7d72e17b3b6782afd24a7ba14ec0d78`.

The retained verification history includes one 300-second caller timeout after
`verify` passed, followed by successful `verify-links` with a larger caller
limit. Two external-auditor-only defects were corrected: reversed map-order
comparison and hyphen/underscore state indexing. Producer and package bytes were
not changed. Final software closeout exited0: 100 suites, 4,845 passed, zero
failed, 28 explicit ignores and 610 contracts, with formatting, Clippy,
diff-check and locked release passing. Log SHA-256 is
`5741e2548c66e652864c47589e79d699e13043fa207b5b465f3293e812d87c79`.
This is scoped available-navigation acceptance only; no accepted prefix,
complete extractor, full-world, RustyCore runtime or reproducible Linux
distribution is claimed. See [v56 scope and evidence](forever-product-v56.md).

### 2026-10-30 — v55 retains DetailHeight; map-509 sampling diagnosed

V55 implements and counts the native last-visited-node fallback for exhausted
polygon-center walks. Focused validation and regression passed. Final software
closeout passed 99 suites, 4,834 tests with zero failures and 27 explicit
ignores, plus 607 contracts and the locked release build; log SHA-256 is
`e397b4dcc632590d3ef47b6c9c6cc9902eb3d47e84cc259558dd4f71ab447841`.

The real esES run again closed 39 maps with 2,320 provisional tiles before
exiting 9 at map 509, subtile 179, `DetailHeight`, after 7,603 seconds. No final
coverage, verifier, counter total or prefix was accepted. Report SHA-256 is
`3c7846fcd4b0730200f8f404a5b2107734b960cd31b60beb8c8d22d04edb4f44`.
A bounded map-509 diagnostic distinguishes the seed stage from detail sampling;
native `getHeight` may also return `RC_UNSET_HEIGHT`. No later behavior change
is justified until the actual stage is recorded. Full-world, runtime and
distribution acceptance remain open. See
[v55 scope and retained failure](forever-product-v55.md).

### 2026-10-30 — v54 closes 39 maps, then reaches DetailHeight

V54 raises only the model/compact vertex budget to 1,000,000 with 48 MiB mesh
heaps. Focused validation and regression passed. Final software closeout passed
98 suites, 4,822 tests with zero failures and 26 explicit ignores, plus 604
contracts and the locked release build; log SHA-256 is
`a26a24913afb140ae0eaec92f36dd6f566eb094b48ea4079ff37848e9260a888`.

The real esES run crossed v53's vertex failure and closed 39 maps with 2,320
provisional tiles, then exited 9 after 7,447 seconds at map 509, subtile 179,
`DetailHeight`. No final coverage, verifier or prefix was accepted. Report
SHA-256 is `fd5e735c7d4e40d32b37f35f347f335ff54cb318e70907664e2538ef9dd7acdc`.
Native Recast warns and uses the last visited node when the polygon-center walk
is exhausted; the existing disconnected-center fixture confirms that strict
v54 rejects instead. A later profile may enable and count only that fallback.
Full-world, runtime and distribution acceptance remain open. See
[v54 scope and retained failure](forever-product-v54.md).

### 2026-10-30 — v53 crosses triangulation, then identifies the vertex ceiling

V53 preserves native partial triangulation, records per-map counters and closes
legacy client-entry APIs for the sealed-source profile. Focused CLI regression,
formatting and Clippy passed. Final software closeout passed 97 suites, 4,811
tests with zero failures and 26 explicit ignores, plus 601 contracts and the
locked release build; log SHA-256 is
`410b0a1b4e62e217ea6743143270f33f473181fbcbed0588b9ec0b1941294fba`.

The real esES run crossed v52's triangulation failure, then exited 9 at map 0
with `navigation_policy_limit` / `Models(Geometry(Limit))` after 1,895 seconds.
One global and 473 tiles remain incomplete and unaccepted. Report SHA-256 is
`9038b1424d80594340651ac78feafde4d75275d2f3ba6b1eda13d0ab76446a70`.
An unchanged-binary diagnostic reproduced the failure with 437,718 solid and
66,564 liquid vertices (504,282 total), exceeding only the 500,000 vertex
ceiling by 4,282; triangles total 278,495. Diagnostic report SHA-256 is
`3ff709885e9e9cbc12fe43de5965c760868ab07cde6807de29141da160324294`.
No final coverage, partial total, verifier result, full-world or runtime
acceptance exists. See [v53 scope and retained failure](forever-product-v53.md).

### 2026-10-30 — v52 retained triangulation failure and software closeout

V52 introduced all-available-map MMaps from the sealed v51 package with strict
triangulation. Its software closeout passed 96 suites, 4,799 tests, 598
contracts, formatting, Clippy and the locked release build; log SHA-256 is
`03d1c0767215412e33ef9888e0a888a2f60d7563102bfc8ce4cf2a7b8407c05b`.
The real esES run then failed at map 0, subtile 24, with
`Builder(Subtile { index: 24, source: Triangulation })` after 948 seconds. Its
406 incomplete files were not promoted; verify and verify-links did not run.
The retained report is
`reports/acceptance/v52-available-navigation-esES-vertices-20261030T041000Z-acceptance.json`,
SHA-256 `46d57717d8c1bd8979967581664fa83e0a58149303e0330afef73d421515df2c`.
This is software qualification and a retained real failure, not extraction,
full-world or runtime acceptance.

### 2026-10-30 — v51 final scoped real acceptance and software closeout recorded

Run `v51-db2-terrain-liquid-vmap-20261029T220401Z` passed with
`target_status=accepted`, `real_gate=true`, all stage exits0 in 1,190 seconds,
`red=false`, unchanged client metadata/inputs, no accepted prefix, and fresh
output equal to the promoted audit. The combined mask25 package contains five
DB2 artifacts and 15,448 files / 708,743,828 bytes overall. Terrain records
71 available maps, 69 loaded WDTs, two unavailable WDTs, 3,322 tiles and
71 tilelists. Complete LiquidObject source facts are 57 direct rows, 1,213
ordered copies and 1,270 materialized rows; LiquidMaterial and LiquidType are
also complete. Shared payload parity with v25/v50 matched. V49 GODI outcomes
and omissions are retained without changing identities or resource limits.

Report SHA-256 `058a607138d0f12bb1115f55045acbf3aeae58b9dc286b12ef61e55da4f13e1e`;
audit SHA-256 `16e71e43c46c47928596bddbbc817ec4f46f68176d4b9fbed6e7cf3576c6f35b`;
binary SHA-256 `3ac80914a56388d74d2d90f717c277b8a446f1142b513843d0d31af48bb3d700`.
The external auditor authenticates both historical and candidate terrain
coverage against their manifests before excluding context from fact comparison;
its synthetic regression rejects altered historical coverage with the original
manifest preserved.

The first closeout failed because the package-context test listed eight masks
and omitted25. The correction was test-only: nine masks, exact six-field wire,
roundtrip25 and unchanged Linux/rejection checks. Production stayed unchanged,
and the release executable remained byte-identical with the same SHA-256 before
final closeout; no repeat real attempt was needed for that test-only change.
Final closeout passed with exit0: 95 suites, 4,788 passed, 0 failed, 26 ignored,
595 contracts, formatting/Clippy/release passed. Log:
`/home/joe/projects/dream/wow/rustycore-extractor-work/reports/kimi/checks/closeout-20261029T223522Z-2741011.log`,
SHA-256 `11322eae6c14fdb1df1d87e55b776103a64a9bb914e9cd9b15dadafe6d65c916`.
Final independent Astra review passed. The earlier failure remains historical
evidence, not the basis of final software qualification.

`real_target_attempted=true` and `real_extraction_accepted=true` accept only this
combined available-domain scope. `accepted_prefix=false`,
`full_real_target_acceptance=false` and `full_extractor_complete=false` remain.
No full-world, complete VMap, MMaps, RustyCore runtime, distribution or
publication acceptance is claimed. See [v51 scope](forever-product-v51.md) and
its [contract](../contracts/forever-product-contract-v51.json).

### 2026-10-29 — v51 combined package, synthetic-only checkpoint (historical)

V51 combines five DB2 sources (GODI, Map, LiquidObject, LiquidMaterial,
LiquidType), v25 all-available terrain and v50 available geometry under the
stable component mask 25. The previous partial implementation's 21-to-25 alias
was removed without changing older product masks. Terrain coverage remains v3;
geometry keeps RCVGEO1 layout 22 with distinct v51 identities. RCLIQ01 remains a
separate 112-byte source-evidence artifact. Geometry budgets are unchanged;
common package limits include terrain, DB2 and liquid evidence.

Focused synthetic validation passed: v51 unit tests **6/6**, v51 CLI **8/8**
(three product scenarios), v50 CLI **8/8**, v25 CLI **8/8**, v49 CLI **10/10**,
v26 driver regression **4/4**, package context **2/2**, partial manifests **9/9**,
and the v51 Python contract **3/3**. CLI evidence includes interrupted-component
resume, both offline verifiers, determinism, v25/v50 shared-payload parity and
bidirectional profile rejection, exact ten resource numbers, fatal partial
liquid sources, redacted failure diagnostics, forbidden sealed partial
liquid declarations and payload tampering. The combined verifier recomputes
LiquidMaterial/LiquidType facts against geometry coverage and independently
checks the terrain Map projection and LiquidObject evidence.

`tools/checks fmt-check`, `tools/checks clippy` (workspace/all targets,
`-D warnings`) and the offline locked release build passed. Final focused logs:
`test-20261029T213436Z-2698741.log` (units),
`test-20261029T213438Z-2699065.log` (v50/v51 CLI), and
`clippy-20261029T213527Z-2700086.log`, retained under the external
`rustycore-extractor-work/reports/kimi/checks/` directory. Earlier synthetic
failures (locale mismatch in the parity fixture and an incorrect expectation
that successful runs emit failure diagnostics) were corrected; their logs
remain retained.

At this historical checkpoint, no real acceptance, full extraction, closeout,
commit or push had run for v51. No navigation, runtime, full-world completeness,
Windows, distribution or publication claim followed. Independent final review
and a bounded real attempt were subsequent gates; their final scoped results
are recorded in the newer entry above, not inferred from this synthetic evidence.
See [v51 scope](forever-product-v51.md) and its
[contract](../contracts/forever-product-contract-v51.json).

### 2026-10-29 — v50 final scoped real acceptance and software closeout

The final v50 run `v50-liquid-object-complete-source-20261029T135738Z` is
accepted only for complete LiquidObject source facts and the retained v49
available-map geometry scope. Inspect, extract, probe, verify and verify-links
all exited 0 in 1,088 seconds; `red=false`, `real_gate=true`, no network attempt,
client metadata and inputs unchanged, `accepted_prefix=false`, and fresh output
matched the promoted audit. The package records 12,052 files / 493,068,435 bytes,
71 active maps (69 present, two ROOT-absent), and complete LiquidObject source
facts: 57 direct rows, 1,213 ordered copies and 1,270 materialized rows, without
partial declarations. V49's producer-reported GODI dispositions remain 20
missing-ROOT rows and one encrypted-unavailable row (FDID 7385605); the complete
missing-ROOT list remains in the v49 contract. No geometry or limits were added.

The acceptance report is
`/home/joe/projects/dream/wow/rustycore-extractor-work/reports/acceptance/v50-liquid-object-complete-source-20261029T135738Z-acceptance.json`
(SHA-256 `f368b1e715f86502c85d80675668cce3fbcf680336a752f1259990de13f38bde`);
audit SHA-256 `9286430073704beef9a7b1c272f6dc79baf3d697b94e5fc94aced00ff822d8c6`,
binary SHA-256 `295e780066351503f4321334cb17c3550d5979d254058367f8b9d3c6bade77d9`.
The separate software closeout passed: 94 suites, 4,774 passed, 0 failed,
26 ignored, 592 contracts, formatting/Clippy/release passed. Log
`/home/joe/projects/dream/wow/rustycore-extractor-work/reports/kimi/checks/closeout-20261029T143338Z-2456466.log`,
SHA-256 `c7b3518c16fefe0f230e12e811c72c996f787f727df57b8eefc6a89d23dcc884`,
exit 0. The final independent review was apta and source/snapshot hashes were
verified. Earlier failed audit/closeout attempts remain distinct historical
failures and are not substituted for this accepted run or passing closeout.
`real_target_attempted=true` and `real_extraction_accepted=true` are scoped;
`full_real_target_acceptance=false`, `full_extractor_complete=false`, and no
accepted prefix, full-world coverage, complete VMap component, MMaps, RustyCore
runtime or distribution acceptance is claimed. See [v50 scope and evidence](forever-product-v50.md)
and the [v50 contract](../contracts/forever-product-contract-v50.json).

### 2026-10-29 — v50 synthetic LiquidObject source capability (earlier checkpoint)

This earlier checkpoint preceded the accepted real run and final software closeout.
Its “not attempted” fields below describe that checkpoint only; the final status
is recorded immediately above and in the machine-readable contract.

Build-70450 v50 adds a complete physical LiquidObject source declaration and
sealed source facts, retaining the v49 available-map geometry base and its
geometry resource limits. The v50 CLI suite passed **8/8 harness tests** across
three product scenarios; PLAN admission passed **4/4**, the v49 CLI regression
passed **10/10**, and the v50 Python contract checks passed **3/3**. Coverage is
RCVGEO1 layout 22 with a v50 identity; v49/v50 profiles remain isolated, and
shared synthetic geometry bytes match apart from versioned coverage and the
v50-only DB2/evidence artifacts. Source tests cover ordered direct records and
copy replay, signed-16 bit preservation, exact reported limits, and fatal
missing/partial/trailing-source cases. Only the source facts are added: there is
no LiquidObject geometry or consumer output. The profile remains
`real_target_attempted=false`, `real_extraction_accepted=false`,
`full_real_target_acceptance=false` and `full_extractor_complete=false`.
Focused rustfmt and global `tools/checks fmt-check` passed. Global Clippy passed
after removing the unused `package_limits_v28` wrapper and routing v28 callers
to the shared extra-files helper with zero extra files; the package byte/file
limits are unchanged. The shared fixture now groups optional LiquidObject data
in a typed struct, clearing strict Clippy without lint suppressions. Final focused
CLI runs passed v50 **8/8** and v49 **10/10**; `tools/checks clippy` passed and
the release build succeeded. Release executable SHA-256:
`538c7ab0ae72c5b25688a914eb3e78c3944b4a79e5c7d54ec4c03efd374c61c9`.
No live acceptance, real extraction or closeout is part of this synthetic checkpoint. See [v50 scope and checks](forever-product-v50.md)
and the [v50 contract](../contracts/forever-product-contract-v50.json).

### 2026-10-29 — v49 scoped real acceptance and closeout

The previously synthetic-qualified Build-70450 v49 profile received its own real
acceptance: `v49-gameobject-root-encrypted-wmo-20261029T033410Z`. Inspect, extract,
missing-M2 probe, verify and verify-links all exited 0 in 1,112 seconds; network was
not attempted, inputs and client metadata were unchanged, and fresh output matched
the promoted audit. Report:
`/home/joe/projects/dream/wow/rustycore-extractor-work/reports/acceptance/v49-gameobject-root-encrypted-wmo-20261029T033410Z-acceptance.json`,
SHA-256 `04e63482a957c5361c3fa966d4b4efa3d296ed53b4d490bf48b9f9ea30449045`;
audit SHA-256 `c3c9e2a81fe5048e369f5c66726cf27b73f46a8a59a1d27e61f16194844bb4a2`.
This accepts only available-map v49 GameObject ROOT-absent/encrypted-unavailable
material-filtered-WMO geometry. The output has 12,050 files (2 DB2, 12,048 VMap),
493,057,703 bytes, 71 active maps (69 present and two ROOT-absent), and 73
materialized direct rows from 81 declared. It has 1,158,879 placements (90,392,562
bytes) and 5,801 placement-model artifacts. The sealed Map contains 10,006 available
bytes out of 10,581 declared across two partial frames (575 bytes); its encoded key
is authenticated but its full CKey is not verified. GODI dispositions remain
producer-reported: 20 missing-root rows and one encrypted-unavailable row (FDID
7385605); the missing-root IDs and output hashes are in the v49 contract. No
accepted prefix, complete VMap, full-world, runtime, or full-extractor claim follows.

The final `forever-extractor --all-targets` run records **1,310/1,310** tests over
49 targets. The separate closeout
`/home/joe/projects/dream/wow/rustycore-extractor-work/reports/kimi/checks/closeout-20261029T035441Z-2130343.log`
(SHA-256 `16dfdee0ec3d2fb3a15c9d1b14d018b82f000afe5246b7d3ebf770b616c8887f`)
records 93 suites, 4,759 passed, 0 failed and 26 ignored; it started 1,892
`forever-casc` tests and completed 589 repository contracts. That software
qualification must not be conflated with extraction acceptance. The v49 contract
and product page record both evidence scopes while retaining v22,
the 4,096 ceilings, `full_real_target_acceptance=false` and
`full_extractor_complete=false`.

### 2026-10-28 — v49 synthetic integration and v47/v48 CLI regressions

Build-70450 v49 adds a disjoint producer-reported `EncryptedUnavailable`
GameObject outcome for direct GODI FDIDs found in raw ROOT but unavailable only
because local BLTE acquisition encountered encrypted frames. This remains distinct
from producer-reported ROOT absence. V49 retains the v48 resource ceilings,
versions coverage as RCVGEO1 v22, bounds each sorted/unique/nonzero outcome list
at 4,096, and requires the lists to be disjoint. Offline verification authenticates
sealed GODI rows and enforces outcome/list consistency, canonicality and missing
artifact/placement rejection; it does not independently re-derive raw ROOT absence
or encrypted-frame diagnosis.

Synthetic checks passed: PLAN admission **5/5**, v49 CLI **10/10**, v48 CLI **11/11**,
v47 CLI **7/7**, and v49 contract tests **3/3**. The v49 CLI covers inspect,
extract, verify, verify-links, resume, deterministic package bytes, bidirectional
v47/v48 rejection, simultaneous ROOT-absent and ROOT-present encrypted-unavailable
rows, absent model artifacts for both outcomes, and resealed crossed/noncanonical
outcome-list attacks. The v48 regression initially exposed a missing synthetic
fixture helper; adding the version-aware counter/list replacement restored its two
resealed count/limit attack cases. No production v48 behavior changed. At that
checkpoint the offline locked `forever-extractor --all-targets` suite passed
**1,307/1,307** tests across 49 targets; this is retained as prior evidence and was
later superseded by the 1,310-test run. No real extraction had yet been performed
for v49 at that checkpoint. See [v49 scope and evidence](forever-product-v49.md)
and the [v49 contract](../contracts/forever-product-contract-v49.json).

### 2026-10-29 — second v48 real attempt also failed; both failures retained

Build-70450 v48 remains the distinct RCVGEO1 v21 product with unchanged resource
ceilings. Its 4,096 ceiling applies to direct nonzero GODI candidate rows and
separately to unique missing-ROOT FDIDs in the canonical list. Repeated rows may
share an FDID: the row counter counts every MissingRoot outcome, while the list
deduplicates IDs. Replay rejects more than 4,096 candidate rows even when a
resealed package lists one repeated FDID.

The v48 integration adds the common-driver DB2-available startup path, authenticated
partial GODI manifest/publication and opt-in failure diagnostics. The synthetic
CLI target passed 11/11, including an authenticated synthetic BLTE with a TACT
GODI section: the package publishes the partial `GameObjectDisplayInfo.db2`, then
continues geometry extraction and publishes `GameObjectModels.dtree`; resume also
reconstructs partial GODI and continues geometry. The DB2 startup failure now emits
one redacted `phase=db2`, `request_kind=db2_table` diagnostic and attributes the
CLI error to `component=db2`; the ROOT-present/missing-body case retains its
`phase=startup`, `request_kind=gameobject_model`, FDID 60000 diagnostic and
`component=vmaps`. The v47 CLI regression passed 7/7 after the shared fixture
changes. PLAN admission remains 4/4. The offline locked workspace suite passed
4,735 tests, 0 failed, and 26 ignored across 92 test targets; Clippy, release build,
scoped formatting and repository contract tests passed. These software checks do
not alter either real attempt.

Two separate real attempts are retained, and both failed without acceptance:

- `v48-gameobject-missing-root-wmo-20261028T153819Z`: extract exited 9 in `db2`
  with `local_store_no_verified_encoding`; no source diagnostic, accepted prefix
  or package. Report SHA-256
  `a1f87dfc7f123c87427ce496fd32da94336f7879d0f7de86c3b98d238575e5df` at
  `/home/joe/projects/dream/wow/rustycore-extractor-work/reports/acceptance/v48-gameobject-missing-root-wmo-20261028T153819Z-acceptance.json`.
- `v48-gameobject-missing-root-wmo-20261028T180420Z`: extract exited 9 in `vmaps`
  with `local_store_no_verified_encoding`; redacted startup diagnostic reports
  FDID 7385605, ordinal 3765, `blte_encrypted_unsupported`, one encrypted
  candidate failure and `NoLocalEncoding`. Inspect/preflight/baseline/scratch
  passed; probe, verify and verify-links did not run; no accepted prefix or package.
  Report SHA-256
  `8af85a9fbfd22be59763852b2160056eb8ce2c418f6b85ce1e434ae44b6742bc` at
  `/home/joe/projects/dream/wow/rustycore-extractor-work/reports/acceptance/v48-gameobject-missing-root-wmo-20261028T180420Z-acceptance.json`.

Keep `real_target_attempted=true`, `real_extraction_accepted=false`,
`full_real_target_acceptance=false`, and `full_extractor_complete=false` for v48.
Neither failure is superseded by the later v49 scoped acceptance. Runtime acceptance
and publication are not claimed. See [v48 scope and evidence](forever-product-v48.md)
and the [v48 contract](../contracts/forever-product-contract-v48.json).

### 2026-10-28 — v47 synthetic lifecycle and verifier qualification

Build-70450 v47 `GameObjectExpandedV1` now passes its synthetic CLI suite (7/7),
PLAN admission (4/4), forever-extractor library (824/824), v46 CLI regression
(16/16), and v47 contract tests (3/3). The CLI covers extract, verify,
verify-links, resume, deterministic package bytes, bidirectional v46/v47 package
rejection, missing GODI VMO failure, four ordered Dtree rows (including a repeated
FDID) with all referenced VMOs parsed, reconstructed temporary-tree/Dtree hashes,
and independent placement accounting. Resealed v19 and each altered v47 identity are rejected by both
verifiers; all ten pairwise omission overlaps are rejected; each of the five
omission lists accepts 4,096 IDs and rejects 4,097 with verify and verify-links;
ten emitted numeric resource limits are checked for exact value, type and
presence. Verification independently derives GODI physical row order, display
IDs and FDIDs from sealed DB2; row dispositions remain producer-reported and are
checked only for consistency with those source rows. Dtree bounds and transformed
raw geometry remain producer-reported. The fixture exercises four Dtree rows,
including a repeated FDID, and publishes three unique referenced VMOs. No native
producer behavior was changed.

This checkpoint records synthetic software qualification only; its no-attempt
status was current at that time and was superseded by a later real attempt. Run
`v47-gameobject-expanded-wmo-20261028T032635Z` failed at extract (exit 9) with
`file_unavailable` in `vmaps`; inspect passed, the redacted diagnostic identifies
phase `db2` and FDID 2198569, and probe/verify/verify-links did not run. No prefix
was accepted. The report SHA-256 is
`d8d1f10bc62d38363d4e277c83c06b4de037d3d08111ff22b1fe50c093b6fc95`.
Current status is `attempted-failed-unaccepted`, `real_target_attempted=true`,
`real_extraction_accepted=false`, and `full_extractor_complete=false`. This
establishes neither full-world/complete VMap coverage, runtime acceptance nor
release authorization. See [v47 scope and evidence](forever-product-v47.md) and
the [v47 contract](../contracts/forever-product-contract-v47.json).

The separate software-only qualification snapshot records 91 workspace suites
(4,712 passed, 0 failed, 26 ignored), 824/824 forever-extractor library tests,
7/7 v47 CLI, 4/4 PLAN admission, 43/43 CASC available, 81/81 compatible_vmaps
replay, and 582/582 repository contracts; formatting, Clippy, diff-check, Windows
GNU and release build passed. The release executable and reported inspect result,
plus each gate-log SHA-256, are recorded in the v47 contract. This is evidence
received for the record, not an independent re-read of the external binary or logs.
Inspect checked ten numeric limits and the v47 resource/source/coverage/scope
identities; checking those values did not modify any identity or limit. That
software-only snapshot predates the failed real attempt described above; its
`target-not-run` and `real_target_attempted=false` fields describe only its own
historical point in time, not v47's current status.

### 2026-10-27 — v46 scoped real acceptance and separate software qualification

Build-70450 v46 is the separately versioned `AssemblyExpandedV1` material-filtered
WMO geometry profile, with RCVGEO1 v19 and a configured 256 MiB assembled-domain
limit. The software-only release qualification remains separately recorded:
97 workspace suites (4,689 passed, 0 failed, 26 ignored), forever-extractor
library 811/811, v46 CLI 16/16, PLAN admission 4/4, CASC resource identity 1/1,
and 579 repository contracts. Formatting, Clippy, diff-check, Windows GNU, and
release-build checks passed. Its release executable SHA-256 is
`54fb39d2452dde9fd2637e731fa8df2c794bebb477ae34e1d2c392e4bd1c17dc`; its offline
inspect checked the v46 status, limits, resource/source/coverage identities, and
reported `full_extractor_complete=false`. Retained logs are under
`/home/joe/projects/dream/wow/rustycore-extractor-work/reports/acceptance/v46-software-20261027T140834Z`;
per-gate hashes are in the
[`v46 contract`](../contracts/forever-product-contract-v46.json).

The later real run `v46-assembly-expanded-wmo-20261027T180034Z` passed in 1,107
seconds: inspect, extract, missing-M2 probe, verify, and verify-links all exited 0.
It is accepted only for available assembly-expanded material-filtered-WMO
geometry (`target_status=accepted`, `real_target_attempted=true`,
`real_extraction_accepted=true`). The fresh extraction matches the promoted audit;
network was not attempted and client metadata/inputs were unchanged. No prefix was
accepted, and `full_extractor_complete=false`. Four earlier verification, service-timeout,
audit-gate, and missing-`resource_profile` reports remain retained as failed,
unaccepted attempts; the verifier correction was checked against the retained
package, while this acceptance comes from the fresh run. Their report hashes are
listed in the structured contract. The package has 11,237 files /
473,186,807 bytes; 71 active maps (69 present, two root-absent), 1,158,879
placements / 90,392,562 bytes, and 4,990 model artifacts. Exact omissions and
report/audit/source/software/binary and inventory/manifest/coverage/plan hashes
are retained in the structured contract.

This run does not test the real 256 MiB assembled-domain boundary or establish
source/model/placement/domain capacity sufficiency. GODI/global GameObjects,
LiquidObject, full-world coverage, complete VMap component, MMaps, RustyCore
runtime, distribution and release publication remain open/false; the v45 failure
cause remains unconfirmed. See [v46 scope and evidence](forever-product-v46.md).

### 2026-10-27 — v44 synthetic integration and real failure; v45 synthetic integration and real attempt failed without acceptance

V44 defines Linux build-70450 `SourceExpandedV2` material-filtered-WMO geometry
under `forever-product-v44`. Only `max_source_bytes` is proposed to increase from
1073741824 to 2147483648; models=65536, model-output/staging=536870912,
reads=1000000, requests/dependency requests=16000000/16000000, raw=268435456,
and other limits stay unchanged. RCVGEO1 v17 keeps the v16 field layout and five
ordered, pairwise-disjoint omission lists capped at 4096. The canonical synthetic
v44 PLAN fixture `tests/contracts/fixtures/forever-product-v44/all.tsv` is used
by PLAN admission; separately, the CLI derives its temporary v44 PLAN in memory
from the v43 fixture. The integrated synthetic suites passed: v43 CLI **13/13**, v44 CLI **15/15**,
PLAN admission **5/5**, and the complete forever-extractor library **794/794**;
Clippy also passed for all forever-extractor targets.
The CLI covers lifecycle/resume/determinism, both v43↔v44 package crossing
directions, resealed version/profile attacks, all ten omission overlaps, each
list's 4096/4097 boundary with both verifiers, and reduced-plan resource metadata.
Coverage v17's no-omission golden is 1,022 bytes, SHA-256
`6ca62a384a97721adfaba63477df1b95921832d72571bbdc9298ccadbc60b418`. Normalizing
to v16 matches the static v16 golden (1,033 bytes, SHA-256
`3b05c44c5226eee5c163e3af878f32c61e0eb49fb5aa069b75b3e480def70e8a`); both
empty and populated omission samples also match dynamically encoded equivalent
v16 bytes after version and profile identities are substituted.

A real v44 attempt `v44-source-expanded-v2-wmo-20261027T092051Z` failed after
426 seconds. Report:
`/home/joe/projects/dream/wow/rustycore-extractor-work/reports/acceptance/v44-source-expanded-v2-wmo-20261027T092051Z-acceptance.json`, SHA-256
`2a29530f77a5f6f72415288f6c6c266d8697fc424d95b6e0c7db8e7891a1966d`; software
SHA-256 `312a01d66144e8fbb6ab76b54871c2eb030bd67c43ba9c2762d47b30a865c3ad`, and
binary SHA-256 `622b3c88d9c24c30109a90a8f3e09d7f1bfb9fb689ea6e5b0f9ddb74442b65e3`.
The qualified software evidence is 88 suites, 4634 passed, 0 failed, 26 ignored,
and 569 contracts. Inspect exited 0; extract exited 9 with
`product_selected_geometry_limit`; probe, verify, and verify-links did not run
(exit -1). Network was not attempted, and inputs and client metadata were
unchanged. No accepted prefix, audit artifact digest (`audit_sha256`), or geometry
was produced; source diagnostic and final counters are unavailable. The cause is
unconfirmed. The effective staged-placement cap is 128 MiB versus the existing
256 MiB PLAN budget; this is a candidate to investigate, not a confirmed cause.

V45 `PlacementExpandedV1` has a synthetic CLI integration and PLAN admission. It
raises staged placements to the existing 256 MiB PLAN cap, retains 64 MiB per map
and the other SourceExpandedV2 limits, versions coverage v18, and treats total
placements, per-map placements, and placement domain as independent optional
diagnostics. The canonical synthetic PLAN fixture
`tests/contracts/fixtures/forever-product-v45/all.tsv` is used by PLAN admission;
the CLI independently derives its temporary PLAN in memory from the v44 fixture.
The synthetic results are CLI binary **16/16 Rust tests** (covering six CLI
scenarios plus JSON/oracle validation), forever-extractor library **803/803**, and
repository contract suite **574/574**. CLI coverage includes
inspect/extract/resume/verify/verify-links, determinism, both v44↔v45 crossing
directions, resealed version/profile attacks, ten omission overlaps, 4096/4097
list boundaries with both verifiers, and reduced-plan metadata.

A real v45 attempt `v45-placement-expanded-wmo-20261027T120702Z` ran for 441
seconds. Report:
`/home/joe/projects/dream/wow/rustycore-extractor-work/reports/acceptance/v45-placement-expanded-wmo-20261027T120702Z-acceptance.json`, SHA-256
`482bca44af93d72cba8ea3b7a8f28b048fe63592296563070e98469b907c4f08`; software
SHA-256 `1a28e98bdf582f1f3bab5a18d16390e4ae5c5ab50e9a1057d05bf5541afe63d7`, source
SHA-256 `8e126c04ec1716e9fd15d0236416fda00d168173c18b4cb2e66085e718b74c68`, and
binary SHA-256 `aec16378970121c8d521cf4e58671e9bcd4cf4fc0ae9b6136401b02f2ab9f690`.
The qualified software record is 96 suites, 4663 passed, 0 failed, 26 ignored,
and 574 contracts; fmt, Clippy, diff, release, and Windows GNU checks passed.
Inspect exited 0; extract exited 9 with `product_selected_geometry_limit` in
`vmaps`; probe, verify, and verify-links did not run (exit -1). Network was not
attempted; inputs and client metadata were unchanged. No prefix was accepted and
`audit_sha256` is null. The incomplete package contained 125548426 bytes and had
published geometry. The error
is generic and does not confirm the cause. `MAX_ASSEMBLED_DOMAIN_BYTES` is 128 MiB
versus a 256 MiB PLAN map limit; this is only a candidate for a separately
versioned follow-up, not a diagnosis or a retrospective v45 limit change. V45
acceptance remains **target-not-run**; `real_target_attempted=true`,
`real_extraction_accepted=false`, and `full_extractor_complete=false`. No real
256 MiB placement-boundary or capacity-sufficiency claim is made. GODI/global
GameObjects, LiquidObject, full-world geometry, MMaps, RustyCore runtime and
distribution remain open.

The earlier draft result of 11 passed and 5 failed was an incomplete integration
checkpoint: inspect then lacked resource limits, synthetic extracts returned
`unsupported_client`, and verifier match arms were unfinished. It is **superseded**
by the passing synthetic integration counts above, not evidence of product
acceptance. The v44 attempt remains separately failed and unaccepted; no real 2 GiB
boundary or successful v44 extraction acceptance is claimed.

Historical v43 evidence is kept separate: report SHA-256
`69c44bfae09f60200640758c741d2f0607dd893fa5bbede96fae3bfed96e1a81`; the bounded
offline probe observed 314478 decoded bytes against 311233 remaining, an excess
of 3245 bytes without independently declared catalogue length. This establishes
neither that v44's 2 GiB cap suffices nor any WMO admission. See [product v44](forever-product-v44.md)
and its [machine-readable contract](../contracts/forever-product-contract-v44.json).

### 2026-10-27 — v43 synthetic integration passed; real attempt failed; v44 design-only

The v43 ModelBytesExpandedV1 product integration is present in the concurrent
extractor and verifier changes. Synthetic validation run against this integrated
tree passed: v43 CLI **13/13**, v42 CLI regression **12/12**, forever-extractor
library **788/788**, v43 PLAN admission **5/5**, and Python v43 contract tests
**6/6**. The CLI exercises inspect/extract/resume/verify/verify-links, deterministic
package outputs, two-way v42↔v43 rejection, resealed coverage identity attacks,
all ten omission overlaps, each of five omission lists at 4096/4097 with both
verifiers, and reduced-plan metadata. This is synthetic evidence only. The RCVGEO1
v16 golden is 1,033 bytes with SHA-256
`3b05c44c5226eee5c163e3af878f32c61e0eb49fb5aa069b75b3e480def70e8a`; normalizing
the version and v43 profile identities to v15 produces byte-for-byte identical v15
encoding. This is synthetic codec evidence, not real-target acceptance.

The v43 PLAN admission suite contains four functional tests plus a separate
canonical-fixture check, hence 5 passing tests. Keep this count distinct from the
six Python contract tests. The v43 PLAN fixture
`tests/contracts/fixtures/forever-product-v43/all.tsv` is used by PLAN admission;
the CLI independently derives its test PLAN by transforming the v42 fixture in a
private temporary directory. Both inputs are synthetic and contain no client data.

A real Linux build-70450 v43 attempt, run
`v43-model-bytes-expanded-wmo-20261027T070025Z`, failed after 220 seconds:
inspect=0; extract=9 with `local_store_policy_limit` in `vmaps`; probe, verify and
verify-links=-1. No network was attempted, inputs and client metadata were
unchanged, and there was no accepted prefix, audit, or geometry. The acceptance
report at
`/home/joe/projects/dream/wow/rustycore-extractor-work/reports/acceptance/v43-model-bytes-expanded-wmo-20261027T070025Z-acceptance.json`
has SHA-256
`69c44bfae09f60200640758c741d2f0607dd893fa5bbede96fae3bfed96e1a81`. Local
`software.json` and the report's `software_sha256`/`software_json_sha256` both
record SHA-256
`be1ea515cbe30f3989ceeefcac56378385dd3cd24a0ec37fbd7cfb59e71eeac6`; it is not
the prior v42 software hash `4cb7b734d0f92a1a99566f959a5f44ad6ac8ce8ef71fdd73eb0cbb7de09a9c54`.
The diagnostic is `diagnostic.jsonl`, SHA-256
`cc44adc0b1d2648ecb8fac9d9d9d5fa4485a61d292c8ee5722775a6a518ad0d7`, not
`diagnostic.json` and not the software JSON hash.

The diagnostic identifies phase `models`, request `wmo_group`, FDID 248722,
ordinal 1034, typed cause `Limit`, and false guards. Source bytes at failure were
1073430591 of the configured 1073741824, leaving 311233. Other counters:
raw=174255498, models=7432, reads=16805, requests=638555,
dependency_requests=52704, resident=520358907, external=294467663,
external_source=11866356, store_resident=306605630, memory_limit=1073741824;
tolerated absences were 2 WDT and 10 child. These are failure counters only; no
omission lists, WMO admission, or completeness inference follows.

The bounded offline source-limit probe's redacted report
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/v43-source-limit-probe-20261027T070617Z/report.redacted.json`
has SHA-256
`aad35ce11039b604a01e2d8a1bc4b220147c6dd735d06ee70d07506d882f586d`; the original
probe output SHA-256 is
`7585ab52cdc9151f402ac97c8ccb9438e0148c9bbf8e0f175ed8cf707466e25b`. For the
same build/FDID/ordinal, strict read failed with `local_store_policy_limit`, while
an authenticated complete diagnostic read and group parse succeeded. Decoded
source bytes were 314478 versus 311233 remaining, a 3245-byte excess and
hypothetical total 1073745069. LocalStore exposes no independent catalogue-declared
length, so the excess uses decoded length only. The parsed group had MOGP payload
314458 bytes, 2 outer chunks, 12 group chunks, 6777 triangles, 20331 indices,
5863 vertices, 12 batches and no liquid. This bounded single-file probe is not
extraction acceptance or proof that a higher cap suffices.

The proposed v44 follow-up is design-only: a separately versioned
`SourceExpandedV2`, raising only `max_source_bytes` from 1 GiB to 2 GiB; preserve
all other acquisition and model-output limits, plan coverage layout v17, and keep
the disk-world profile explicit. V44 has not been implemented or run. Source
capacity sufficiency, model-output sufficiency, WMO 462695 admission, full-world
coverage and runtime acceptance remain unproven. See [product v43](forever-product-v43.md)
and its [machine-readable contract](../contracts/forever-product-contract-v43.json).

The requested `ModelBytesExpandedV1` limits raise `MAX_STAGED_MODEL_BYTES` from
402653184 (384 MiB) to 536870912 (512 MiB), and separately raise PLAN
`collision-vmo-bytes` from 268435456 (256 MiB) to 536870912 (512 MiB). The
configured effective budget is `min(536870912, 536870912) = 536870912` (512 MiB).
Preserve source=1073741824, models=65536, reads=1000000, requests/dependency
requests=16000000/16000000, raw=268435456, memory, and all other limits. RCVGEO1
v16 retains the v15 field sequence and five ordered, disjoint omission lists
bounded to 4096. These configured ceilings are not proven sufficient in real use.

The v42 predecessor failed with `product_selected_geometry_model_bytes_limit`;
report SHA-256 is
`347548262472d679b08efa89b4a988dfa3e05c9cb5307ff4586fe5af24ccc651`. Final
source/model/read counters remain unknown. The error establishes only that the
failing model passed v42's configured model-count check (maximum 65536) before
the byte-budget check; it does not establish a final model count or that more than
4096 models were present. V42 PLAN and staging limits were separately 256 MiB
and 384 MiB, yielding an effective 256 MiB budget. No acceptance, source/model
sufficiency, WMO admission, full-world, or runtime claim transfers to v43.

### 2026-10-27 — v42 ModelOutputExpandedV1 synthetic integration and failed real attempt; v43 proposed

V42 has a **partial synthetic implementation** for Linux build 70450; its real
target was attempted and **failed** at the converted model-output byte limit.
PLAN, extract, resume, verify and verify-links are integrated. The canonical synthetic PLAN fixture is
`tests/contracts/fixtures/forever-product-v42/all.tsv`, used by PLAN admission
and CLI tests; it contains no client data and is not real extraction evidence.
Reported results are v42 CLI **12/12**, v41 CLI regression **11/11**,
forever-extractor library **782/782**, PLAN **6/6**, current contract **6/6**,
and auditor **50 cases / 142 reports**. These synthetic/coordinator-reported
results are separate from the real v42 attempt below. The documentation update
itself reruns only the v42 contract tests, JSON parse, report hash and diff checks.

The profile keeps SourceExpanded acquisition limits: source=1073741824 bytes,
models=65536, reads=1000000, requests/dependency requests=16000000/16000000,
raw=268435456. The plan collision-vmo-bytes budget is 268435456; staging allows
up to 402653184 converted model-output bytes. Model-output identity capacity is configured coherently at
65536; separate WDT/cache entries, callbacks, memory, storage, parser, geometry
and other limits remain unchanged. No nominal 65536 identity boundary has been
established. RCVGEO1 v15 preserves the v14 field layout and five pairwise-disjoint
omission lists bounded to 4096. The exact v15 golden SHA-256 is
`433d78046326fdc9a2c40eee6b55c139e86ea844695bda1201546fadbba01b41`.

Distinct count and converted-output-byte codes are integrated:
`product_selected_geometry_model_count_limit` and
`product_selected_geometry_model_bytes_limit`. Count/byte diagnostics are direct
Sink unit tests in `collision_geometry_v22/tests.rs`, not CLI diagnostic tests.
The sink performs default VMO conversion before checking the accumulated converted
model-output byte budget; the byte-limit diagnostic is validated after conversion.
A direct `stage_model` test accepts 4097 identities in v42 and rejects 4097 in
v41. This is not a CLI extraction or 4097-artifact package test. The auditor
passed 50 cases / 142 reports. Real inspect compatibility passed with six
inspect mutations: missing and wrong values for each of `source_bytes_max`,
`models_max` and `reads_max`; this covers inspect only. `model_output_inventory_max`
is independent metadata and is not required in stdout. These checks do not establish extraction
acceptance, real capacity sufficiency, or the nominal 65536 boundary. Coverage
omission-list 4096/4097 tests remain separate from model-output staging limits.

Real run `v42-model-output-expanded-wmo-20261027T044414Z` failed after 169 seconds:
inspect=0; extract=9 with `product_selected_geometry_model_bytes_limit`;
probe/verify/verify-links=-1. Network was false, inputs and client metadata were
unchanged, `accepted_prefix=false`, audit/geometry were null, and no diagnostic
or final CASC counters exist. Source/model/read counts at failure remain unknown.
The byte-limit code establishes that the failing model passed v42's configured
model-count check (maximum 65536) before the converted-byte budget check. It does
not establish the total model count or that more than 4096 models were present.

PLAN `collision-vmo-bytes` was capped at 268435456 (256 MiB), while
`MAX_STAGED_MODEL_BYTES` was 402653184 (384 MiB). The effective model-output byte
budget is the minimum of those separate limits:
`min(268435456, 402653184) = 268435456` (256 MiB). This is the effective budget,
not the staging ceiling; there is no evidence that the 384 MiB staging ceiling
was reached.

Report
`/home/joe/projects/dream/wow/rustycore-extractor-work/reports/acceptance/v42-model-output-expanded-wmo-20261027T044414Z-acceptance.json`
SHA-256 `347548262472d679b08efa89b4a988dfa3e05c9cb5307ff4586fe5af24ccc651`;
software SHA-256 `4cb7b734d0f92a1a99566f959a5f44ad6ac8ce8ef71fdd73eb0cbb7de09a9c54`;
binary SHA-256 `c5eebbeec9e2e4fbd556c0b35f8cead8389465dc1f558047e8b29078a8ff8f7e`.
Software qualification recorded 86 suites, 4589 passed, 26 ignored and 558
contracts. No extraction prefix was accepted; no sufficiency, WMO 462695
admission, full-world coverage or runtime acceptance follows from this failed run.

Prior real run `v41-source-expanded-wmo-20261027T020021Z` failed with inspect=0,
extract=9, generic `product_selected_geometry_limit`, and probes/verifiers=-1.
Its report SHA-256 is
`d3c2bef14736c0d7523ccf3e7469a2db9c18b92665283a2b9db9e93d753cad72`. The report
has no diagnostic or final CASC counters, so source/model/read values and the
count-versus-byte cause are unknown. The driver guard
`self.models.len() >= 4096` is a possible inventory blocker only; its activation
in the run is unproven. No v41 acceptance or capacity sufficiency transfers to
v42. V42 source sufficiency, WMO 462695 admission, full-world coverage and
runtime acceptance remain unproven. See [product v42](forever-product-v42.md)
and its [machine-readable contract](../contracts/forever-product-contract-v42.json).

### 2026-10-27 — v41 real extraction failed; v42 ModelOutputExpandedV1 proposal at that time

V41 uses the canonical synthetic PLAN fixture
`tests/contracts/fixtures/forever-product-v41/all.tsv`, shared by plan-admission
and CLI tests. It contains no client data and is not real extraction evidence. The
v41 profile raises only `max_source_bytes` versus v40: 536870912 to 1073741824;
models remain 65536, reads 1000000, requests/dependency requests 16M/16M, raw
bytes 268435456 and other profile limits remain unchanged. RCVGEO1 v14 retains
the v13 field layout and five pairwise-disjoint omission lists bounded to 4096.

Synthetic evidence remains: CLI **11/11** including resume plus verify and
verify-links, plan admission **7/7**, codec v14 **2/2**, forever-extractor library
**766/766**, and contract tests **5/5**. These synthetic passes do not imply real
acceptance or a real 1 GiB boundary.

Real run `v41-source-expanded-wmo-20261027T020021Z` **failed** after 115 seconds:
inspect exit 0; extract exit 9 in `vmaps` with `product_selected_geometry_limit`;
probe, verify and verify-links exit -1. `accepted_prefix=false`; network was not
attempted; inputs and client metadata were unchanged; audit and geometry are null.
The external report
`/home/joe/projects/dream/wow/rustycore-extractor-work/reports/acceptance/v41-source-expanded-wmo-20261027T020021Z-acceptance.json`
has SHA-256 `d3c2bef14736c0d7523ccf3e7469a2db9c18b92665283a2b9db9e93d753cad72`.
Software SHA-256 is `4ca63bee25f512c13452d129b5bb3fa209170380d98a186c7793b1b43e42497d`;
reported binary SHA-256 is `18219365db26c56466deaa0257687228475bf7ebc25fd7377a345a464d2700d9`.
Qualification recorded 85 suites, 4558 passed, 26 ignored and 552 contracts.
`diagnostic.jsonl` is absent and the report has no final CASC counters; no source,
model or read count at failure is known.

Driver review found `collision_geometry_v22.rs:2555` guards the model output
inventory at `self.models.len() >= 4096`, below the profile's `models_max=65536`.
This is a potential direct inventory blocker, but the generic error and missing
diagnostic do not prove it triggered in this run or whether count or bytes caused
the failure.

At the time of this v41 failure checkpoint, follow-up v42 `ModelOutputExpandedV1`
was **design-only; target-not-run**. That historical proposal was later integrated
synthetically; current validation results and remaining real-target boundaries
are recorded in the current v42 checkpoint above. V42 does not select
DiskWorldV1 or establish sufficiency, WMO 462695 admission, full-world coverage
or runtime acceptance.
See [product v41](forever-product-v41.md) and
[its contract](../contracts/forever-product-contract-v41.json).

### 2026-10-27 — v40 ModelHeavyV1 real extraction failed; v41 proposed

Earlier synthetic v40 evidence remains: CLI 12/12, library tests 757/757, and a
synthetic CLI-plus-auditor pass covering 46 cases / 125 reports. The synthetic
esES PLAN fixture contains no client data. Those results do not override the
subsequent failed real extraction. The configured `geometry_limits` values are
ModelHeavy 65,536 and ReadHeavy 4,096, not a structural 65,536/65,537 boundary;
WDT/cache inventory and callbacks remain 4,096, and the reduced placement test
was exact/excess 4,100/4,101.

Real run `v40-model-heavy-wmo-20261027T000044Z` failed after 72 seconds:
inspect exited 0; extract exited 9 with `local_store_policy_limit`; probe, verify
and verify-links did not run (exit -1). Network was false, inputs and client were
unchanged, `accepted_prefix=false`, and audit/geometry are null. External report
`/home/joe/projects/dream/wow/rustycore-extractor-work/reports/acceptance/v40-model-heavy-wmo-20261027T000044Z-acceptance.json`
has SHA-256 `f1851ba06cf85679f4f83d5c080352c81dff533c655843f78232f2b67b3cc0c9`.
The diagnostic SHA-256 is
`bcebb01353a9908a19fe2e9c94c4ee8482609fb438cccbc63f5ec08dbecba10b`; software
and binary SHA-256 are `f7776c05e70428a3a0477ee5d84f11ab836b0f66f0f4da163f143dfe27fe5bac`
and `ba3f30864d4066c3f7963fa38463452bb65511169df27c5df2ae951e867e80b6`.
Software validation was 84 suites, 4,534 passed, 26 ignored and 547 contracts.

The diagnostic reports a typed Limit in phase `models`, stage `wmo_group`,
FDID 7957271, ordinal 174, guards false: source=536853486 / 536870912 with
17,426 remaining; raw=80938708; models=4450; reads=7885 / 1000000;
requests=150556; dependency requests=30466; resident=391147989;
external=280577537; external source=11840280; store=306605630; memory limit
1073741824; tolerated WDT/child 2/2. This identifies the source-byte limit as
failure frontier, not the model/read limit.

The bounded probe report at
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/v40-source-limit-probe-20261027T000438Z/report.redacted.json`
has SHA-256 `93cbe5e506bd21d0f8799001b148c83168001fb718ce5e676ce1f1a5b9d29051`; original
evidence SHA-256 `9c68fc294b28bc0628b7ca7baf85e7b8ec6abfac1f109a66ad9155bd4b184784`.
It records decoded=22224, excess=4798, successful parse, 313 triangles, 939
indices, 502 vertices, 13 batches, 2 outer chunks, 14 group chunks and no liquid.
This supports the source-byte frontier rather than parser failure, memory
exhaustion, model-capacity exhaustion or read-cap exhaustion; it does not prove
WMO admission. No target omission lists were observed, and no full-world or
runtime acceptance is established.

Follow-up v41 `SourceExpandedV1` is **design-only; target-not-run**: raise only
`max_source_bytes` from 536870912 to 1073741824; preserve models=65536,
reads=1000000, requests/dependency requests=16M/16M, raw=268435456 and all other
limits; planned coverage layout v14. This does not imply DiskWorldV1 or capacity
sufficiency. See [product v40](forever-product-v40.md) and
[machine-readable contract](../contracts/forever-product-contract-v40.json).

### 2026-10-26 — v39 ReadHeavyV1 real extraction failed at model limit

V39 defines a separate build-70450 Linux product with ReadHeavyV1 and RCVGEO1
v12; versus v38 SourceHeavyV1 it raises only `max_reads` to 1,000,000 while
retaining requests/dependency requests at 16M/16M, source at 536870912 bytes,
raw at 268435456 bytes, other limits and all five disjoint WMO predicates.

Real run `v39-read-heavy-wmo-20261026T181306Z` **failed** after 64 seconds:
inspect exited 0; extract exited 9 with `collision_policy_limit`, cause
`max_models`; probe, verify and verify-links did not run (exit -1). Network was
false, client metadata and inputs were unchanged, `accepted_prefix=false`, and
audit/geometry are null. The report is external to this checkout at
`/home/joe/projects/dream/wow/rustycore-extractor-work/reports/acceptance/v39-read-heavy-wmo-20261026T181306Z-acceptance.json`
(SHA-256 `443644827f14008e4b04ae9bcea53b965114d92614010c38f6a767e4be99e128`);
it is not copied into the repository. Local diagnostic
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/v39-read-heavy-wmo-20261026T181306Z/diagnostic.jsonl`,
SHA-256 `03819305bb2c919d5b36287cc81158e80ba560c1689ffafadb4a2aec361bd701`.
Software and binary SHA-256 are `aa2fa1e905b27c0c8766f28d275d84d178b8f6e228473592a7b3f2af80ee8c53`
and `86cdfd8bee9a29e377e68bc407459313ef338246253508e10a3096010b046992`.

At failure, counters were request_calls=128773, reads=7218 (<1M),
dependency_requests=29131, source_bytes=507339175 (<536870912),
raw_bytes=77203828, models=4096 (exact cap), resident=376113281,
external=279511403, external_source=11870712, store=306605630,
memory_limit=1073741824, tolerated WDT/child=2/2, guards=false. The model cap
was the frontier for this run only. Model identity limits span collector/startup,
spool identity records, placements, model staging and package inventory; the
WDT/cache inventory entry and per-map/tile callback limits use separate units.
Raising only the collector model cap is not presumed sufficient. Software
validation was 83 suites, 4504 passed, 26 ignored and 542 contracts.

No target omission lists were observed; WMO 462695 admission, capacity
sufficiency, full-world coverage and runtime remain unproven. A v40
`ModelHeavyV1` with coherent 65536 model-identity caps and coverage v13 is a
design-only follow-up, **target-not-run**. WDT/cache inventory remains 4096 entries
and stage callbacks remain 4096 per map/tile, distinct from model identities;
preserve ReadHeavy request/read/source/raw, memory, storage and other limits, and
do not imply DiskWorld or sufficiency. No v40 is implemented. Synthetic validations
remain contract 5/5, CLI 16/16,
plan 6/6, codec 2/2 and collision_geometry_v22 38/38 after the v38 oracle fix.
See [product v39](forever-product-v39.md).

### 2026-10-26 — v37 dependency-heavy material-filtered WMO real run failed

Product v37 is a distinct build-70450 Linux profile bound to
`DependencyHeavyV1`, RCVGEO1 v10, five disjoint producer-reported omission lists,
and the synthetic esES plan fixture. Its resource policy retains
`max_requests=16000000` and sets `max_dependency_requests=16000000` in the
collector and startup limits; compared with RequestHeavyV1, only the dependency
request ceiling changes. DiskWorldV1 remains opt-in and is not implied.

The real run `v37-dependency-heavy-wmo-20261026T120824Z` **failed**: inspect
exited 0; extract exited 9 with `local_store_policy_limit`; probe and verify did
not run (exit -1); elapsed time was 25 seconds. Network access was false; client
and input were unchanged; `accepted_prefix=false`, with audit and geometry null.
The report is
`reports/acceptance/v37-dependency-heavy-wmo-20261026T120824Z-acceptance.json`,
SHA-256 `e86bf2370e84897b74b6df7ac3c6fb42fa508fccd67d763b6c72181804a1e552`.

Its diagnostic records `stage=models`, `resource=wmo_group`,
`file_data_id=7964744`, `ordinal=7029`, `result=typed Limit`,
`guards_triggered=false`, `tolerated_wdt=2` and `tolerated_child=1`. Follow-up
report `reports/acceptance/v37-source-limit-diagnostic-20261026T130445Z-evidence.json`
(SHA-256 `a5ae7cf86a3613359bdf67c956377b26d5b0367a1707397e032cb2b4600c55a5`)
confirms `max_source_bytes` for this failure. Instrumentation in
`driver/disk/compatible.rs` emits cause and snapshot together on one line without
duplicate diagnostic lines; it records `source_bytes=268259239`, cap
`268435456`, remaining `176217`, declared `407338`, excess `231121`,
`resident_bytes=341795444`, `store_bytes=306605630`, `memory_limit_bytes=1073741824`,
`request_calls=32842`, `reads=3878`, `dependency_requests=11286` and `models=2362`.
The isolated group parsed correctly (prior report SHA-256
`74058259c6aeba9b72594a37ad39449569800246bb974ceca2537d2a4a9ed838`), ruling out
memory exhaustion and parser failure for this failure only. WMO 462695 admission
remains unproven.

The follow-up design is `SourceHeavyV1`: raise only `max_source_bytes` to
`536870912`, retain `max_requests=16000000` and
`max_dependency_requests=16000000`, and leave all other limits unchanged from
v37 `DependencyHeavyV1`. Coverage layout v11 is `target-not-run`; this design
proves neither total extraction sufficiency nor admission of WMO 462695.

Associated software qualification: 81 suites, 4,444 passed, 26 ignored and 525
contracts. Binary SHA-256
`de894778f770fbb091331677dcb8d5592a5f5882091cac5e4bcd20d40e5881b0`, source
SHA-256 `06a58e70b99225dfb80bfa840432709705b27941799f8f9442730f108bcc4bc7`, and
software SHA-256 `44ddc1ecc3847cd591673b26254cb1cbbd7edfadd3f77ccb106f30852ff7c4cc`.
The intended lists remain a target only, not observed or accepted output. Earlier
v36 failure evidence remains separate and is not transferred to v37. Full-world
coverage and runtime acceptance remain open. See
[product v37](forever-product-v37.md).

### 2026-10-26 — v38 source-heavy material-filtered WMO real run failed at read limit

Product v38 binds `SourceHeavyV1`, RCVGEO1 v11, the build-70450 Linux
`db2,vmaps` plan and five disjoint producer-reported omission lists. Relative to
v37 `DependencyHeavyV1`, it raises only nominal `max_source_bytes` from 256 MiB
to 512 MiB; request ceilings remain 16,000,000 and `max_raw_bytes` remains
256 MiB. `max_reads` remains 4,096. The seven canonical PLAN storage budgets
stay synthetic downward-only 1 MiB; `geometry_limits` caps both source and raw
bytes by the PLAN `raw_bytes` budget, so those tests do not exercise the nominal
profile ceilings.

The valid run `v38-source-heavy-wmo-20261026T163808Z` **failed**: inspect exited
0; extract exited 9 with `collision_policy_limit`; probe, verify and verify-links
did not run (exit -1); elapsed time was 25 seconds. Network access was false;
client metadata and inputs were unchanged; `accepted_prefix=false`, with audit
and geometry null. Its external report
`/home/joe/projects/dream/wow/rustycore-extractor-work/reports/acceptance/v38-source-heavy-wmo-20261026T163808Z-acceptance.json`
has SHA-256 `67a07b1b6fcbe87eb89eba504541252b26ada1295d899dd4ef5c9a3e93b4d54d`;
`diagnostic.jsonl` has SHA-256
`caf57ba9f6687544fd16d237517dae87de9fd04cb24946d57dbb2c8a86acb2ee`.

The diagnostic is `kind=resource_limit`, `guards_triggered=false`, with
`cause=max_reads` at `reads=4096`. Snapshot values are
`request_calls=34486`, `dependency_requests=11497`,
`source_bytes=305392091`, `raw_bytes=43744216`, `models=2424`,
`resident_bytes=330762107`, `external_bytes=270738115`,
`external_source_bytes=11875616`, `store_resident_bytes=306605630`,
`memory_limit_bytes=1073741824`, `tolerated_wdt=2`, and `tolerated_child=1`.
For this run, source512MiB, raw256MiB, memory, models and request ceilings were
not the cause; the evidence identifies the 4,096-read cap as the new frontier
for this failed run only, not the sufficiency of any proposed increase.

Software qualification recorded 82 suites, 4,479 passed, 26 ignored and 535
contracts. Software SHA-256 `e82599a49f1a393023eb782956946deb4af117bef33cd82cb5cf44a4728b0314`;
binary SHA-256 `1e49c7cba7c725fb0c666c5da7a19199213dec4bfec0f2e2351db19f825195c1`.
The five intended lists, including `material_filtered_wmo=[462695]`, were not
observed output; WMO 462695 is not admitted. Full-world coverage and runtime
acceptance remain false.

A separate earlier setup attempt, `v38-source-heavy-wmo-20261026T150518Z`,
has report SHA-256 `d180720a5800c2531bb76a45dc43ee86c005dad97749d95dd8e627e769f4df31`.
It used the wrong old binary `f9ebb...`; inspect exited 2 with
`product_plan_version`, extract did not run (exit -1). This is not a product
failure or capacity evidence and is not the valid run above.

A follow-up v39 `ReadHeavyV1` is recorded only as **design-only; target-not-run**:
raise only `max_reads` from 4,096 to 1,000,000; retain requests 16M/16M,
source 512 MiB, raw 256 MiB and all other SourceHeavyV1 limits; proposed
coverage layout v12. No sufficiency or WMO admission claim is made, and no v39
implementation or acceptance is included. See [product v38](forever-product-v38.md)
and its [machine-readable contract](../contracts/forever-product-contract-v38.json).

### Linux build-70450 v35 bounded real acceptance failure — 2026-10-26.

Real run `v35-unselected-wmo-20261026T040320Z` was performed under the v35
profile and failed during the `vmaps` component. `inspect` exited 0; `extract`
exited 9 with `collision_no_valid_collision`; probe, verify and verify-links
did not run (exit -1). The 12-second run attempted no network access and
reported unchanged client metadata and inputs. No accepted prefix, audit or
geometry result exists. The cause is recorded in the external diagnostic; this
entry does not infer a `skip_reason` or promote v36.

The redacted acceptance report
`reports/acceptance/v35-unselected-wmo-20261026T040320Z-acceptance.json` has
SHA-256 `dc088ff8159a276b2004586b86437bd86cb2c3c23abf37f3ec102c214b6a237a`.
Software qualification separately recorded 79 Rust suites (4,376 passed, 26
ignored, zero failed) and 513 contract tests. The binary, source and software
SHA-256 values are respectively
`82c6f97ea009bfebfae92a03b9549a5cd5609493cb078b4876eca9f72f8195a6`,
`66375ae9280743b196e73b5a5b81bd2965dc776f0d2eae19825815a0776c0013` and
`3f90d258d30578b073fa956355948e8cb590ada6e0aad9fdc72054087cfc4b1d`. These
software results do not turn the failed real run into acceptance.

The required target lists remain
`missing_m2=[970793]`, `missing_wmo=[]`, `empty_wmo=[]` and
`unselected_wmo=[462695]`; none is reported as an accepted real result. V34's
failed acceptance and diagnostic remain preserved as separate prior evidence,
and acceptance is not transferred across profiles. Full-world resources,
complete VMap geometry, runtime and distribution remain open.

A separate redacted selection probe for WMO FDID 462695/group 463228 has report
SHA-256 `9779537a4dccccfeac45f4b30eab90a4f03c7536b0ed0806d5685bdbbb013425`,
canonical evidence SHA-256
`1d0d798af16e711e10c5ce1f6b16bfdc12f1cc3f33d801b0df01a5cce0ebcf3d`, and tool
SHA-256 `df3d88bc4b8809f5f1a20321d49408ea2b41e0770d026691487b6fec547f1212`.
It records `skip_reason=null`, 368 source triangles / 1,104 indices / 591
vertices / one batch, no skipped source geometry, an unskipped group, no liquid,
and zero projected collision triangles, indices and vertices. MOPY flags 38
(`0x26`) ×60 and 102 (`0x66`) ×308 are all rejected by
`flags&0x08!=0 || (flags&0x20!=0 && flags&0x04==0)`. This explains the
material-filtering branch of the real failure and why v35's skipped-source
`unselected_wmo` predicate does not apply; it is not a complete RAW/doodad audit
or acceptance, and no `skip_reason` is inferred for the failed extraction.
V35 remains `failed`, `accepted=false`, `audit=null`, `geometry=null`.

A possible v36 `material_filtered_wmo` category, RCVGEO1 v9, and unchanged limits
are recorded only as design: the full proposed predicate requires WMO FileDataId
origin, `local_missing_m2=0`, `omitted_usable=false`, RAW output `None`, empty
bindings/references, present nonempty selection sets, at least one unskipped
source group, no skipped groups, all source triangles material-filtered, and no
liquid. The probe proves only the group/material subpredicate, not all RAW,
doodad or category conditions. V36 remains `target-not-run`, unimplemented and
unaccepted; no v36 contract is created. See [product v35](forever-product-v35.md).

### Linux build-70450 v33 synthetic vacated-WMO profile — 2026-10-25

V33 adds a separate `Build70450AvailableVacatedWmoGeometryV1` profile for a
narrow producer-declared WMO omission after a local ROOT-absent doodad M2. It
retains v32 RequestHeavyV1 and raises no additional resource ceilings; coverage
is versioned as RCVGEO1 v6. Synthetic checks passed: 13/13 CLI integration
cases, 9/9 linked plan tests and 4/4 contract tests. No real v33 extraction was
performed: its acceptance status remains `target-not-run`.

The real v32 attempt remains **failed** with `collision_no_valid_collision`
for WMO FDID 462695; extraction produced no accepted package or prefix and
verification did not run. Its report SHA-256 is
`6dd3118c6df2878b5b1b03c18c199fdc1c979e008bc266d6046ffd88c294eccf`; the
redacted diagnostic SHA-256 is
`304ed0879e6a5553e5e2a1461d518c14bf986681ef330ea913b9d657522d0c3f`. This is
historical v32 failure evidence, not v33 acceptance. Full-world resources,
complete geometry/component, runtime and distribution remain open. See
[product v33](forever-product-v33.md).

### Linux build-70450 v29 missing-WDT diagnosis — 2026-10-24

The follow-up v29 producer is
`99ee9df05eeffea1553e7a57d8bc70871b298eac01f0b07e58b1a9b1d87a7952`,
bound to worktree diff
`c56e22863e9b54f8f75453288cde8c33691f0b368a2f2b391c1ddca99ebe2320`.
Software qualification passed 4,117 Rust tests with 26 explicit ignores and 479
contract tests. The second real attempt again failed with `file_unavailable`
after 37 seconds. Its opt-in redacted observer identified a WDT read in
`placements`, FDID 857697, with `MissingFile`; no network or input change was
observed and no package prefix was accepted. The failed report has SHA-256
`597ad8e3e276f087d2bf8fdc273d0ca6f71c6c3338b10bb2fa59185ac4f867aa`.

An offline census using the existing Rust Map/ROOT readers found 73
materialized rows, 71 active maps and two WDT-zero rows. Sixty-nine active maps
have ROOT routes; maps 13 and 3109 have no ROOT row for WDT FDIDs 857697 and
7937200 respectively. No root-present/encoding-absent case exists and no
content was decrypted. Both missing maps are roots without children. The census
summary SHA-256 is
`5a376d5853f42ee505eebc7df5eee6cf53aaabce16caa781d55a1a0abda6df0f`; its
redacted acceptance report has SHA-256
`2a8483ddce57924f157be0c04d855a228df7665a869b2e900aba14e92144a48d`.
The diagnostic helper source SHA-256 is
`0d7ac763c113df909134f399d20a41a620c85301e199d2a414daabd7adace14e`.

The pinned C++ `getWDT` skips a WDT it cannot open and uses no fallback when the
parent cannot be opened. Strict v29 intentionally rejects that source instead;
it cannot complete against this local collection and remains unaccepted. A
separate profile must record root-only omissions rather than inventing trees or
changing v29. Full-world, runtime and `full_extractor_complete` remain false.

### Linux build-70450 v29 all-available geometry initial failure — 2026-10-24

V29 introduces `MapSelection::All`, RCVGEO1 v2 and independently derived active
Map/VMap coverage over the sealed available Map, with one partial Map and
per-table declarations. The initial software qualification passed 4,108 Rust
tests with 26 explicit ignores and 479 contract tests. Its producer SHA-256 is
`d293e71913f0d901704d1853d33d0ca81fddc6f762f9d57815ae12677a986336`; the
pre-attempt worktree diff SHA-256 is
`fc580ab08cc460e9e3151182a7677c90997b3e1d2a6f941f07d59b731328f913`, with 25
new source files bound individually in the retained source record.

The first real esES run `v29-available-geometry-20261024T144152Z` failed during
VMap acquisition after 38 seconds with `file_unavailable`. It used fresh output
and scratch, disabled decryption and network denial, and retained stable
client metadata, plan and producer. DB2 sealed, but no final manifest or VMap
coverage exists; verify and verify-links did not run and no prefix is accepted.
The redacted failed report
`v29-available-geometry-20261024T144152Z-acceptance.json` has SHA-256
`20b0735f0fc85808b502451c7a642109bfa441f37ec57cba20aa6a6d294043a9`.

Follow-up source changes reject foreign recovered declarations, cap the complete
package at 65,536 files and reject inherited payloads from inactive or
unselected parents. Valid shared-parent inheritance has a positive control.
Offline verification now explicitly documents that it does not independently
prove WDT/ADT presence or readability for empty outputs. Focused package,
producer, resume and 34 verifier tests pass; a redacted phase/FDID diagnostic is
being added before a new real attempt. Those changes have no new full-suite or
real acceptance claim yet. Full-world, complete acquisition, runtime and
`full_extractor_complete` remain open.

### Linux build-70450 v28 authenticated selected-geometry acceptance — 2026-10-24

V28 adds a sealed partial `Map.db2` to selected VMap geometry and independently
re-derives Map sections, VMap direct/copy/materialized facts and the active
ancestor graph from that artifact. v22 retains mask 16 and producer-reported
coverage; v28 uses mask 17 and exclusively per-table declarations. Producer
SHA-256 is
`795a065776ffa24ca81b47ac52366f0c54a032bd352df921e5b203610e6e7430`.
The source binds HEAD `365221fe6f22c66c95d47cfa4c67b876cd719648`,
pre-documentation worktree diff SHA-256
`8db7cdf176969e895ba3600c514eecdea1b302b4122dd71d75f30fc26637deee` and every
new source file by hash. Software qualification passed 4,072 workspace tests
with 26 explicit ignores, 471 contract tests, Clippy and formatting. Rust log
SHA-256 is `80c61fde53d9c793c15cef328e4bd12f8a3a4087cfa2efc5636c90fac4a136e3`.

The real esES run `v28-authenticated-geometry-map48-20261024T125226Z-2022337`
passed inspect, extract, offline verify and verify-links in 44 seconds with a
fresh private scratch. It published 67 artifacts / 2,090,335 bytes: one partial
Map and 66 VMap artifacts including coverage. Inventory SHA-256 is
`e848ec9121147667461918c9d38edbb5f88f0c679b7bbf92fe9a79f9a7514833`.
The Map payload matches v26 and all 65 non-coverage geometry payloads match the
retained v22 run. Coverage and manifest identities differ because the plan,
profile and producer context changed. The Map has three per-table frames / 575
zero-filled bytes and no global declaration. No network attempt was recorded;
client metadata, producer and plan remained stable. The persistent run used
900-second, 3-GiB, one-CPU and 64-task limits.

The redacted report
`v28-authenticated-geometry-map48-acceptance-20261024T125226Z-2022337.json` has
SHA-256
`0e9a83c3b56416fc31eeb4a93b89b062c37e5181dc5fda2561671cd138df8165`.
Synthetic lifecycle checks also cover resume with DB2 sealed, Collision sealed
without a final manifest, and Collision incomplete, plus parent, WDT, depth,
`is_parent`, section and materialized-row tampering. The complete graph, not
only the published closure, determines `is_parent`; VMap retains WDT-zero rows.

This accepts selected-map and active-ancestor geometry only. GODI/global
GameObjects, LiquidObject, all-available geometry, full-world, runtime, a new
distribution and release remain open. Acquisition CKey/EKey flags remain
producer-reported; no encrypted content was decoded.

### Linux build-70450 v27 selected-catalog and available-terrain acceptance — 2026-10-24

V27 combines the selected v26 DB2 catalog with authenticated v25 terrain and
uses exclusively per-table declarations, including `Map`; v25 global
manifest declarations are not admitted. The matching producer SHA-256 is
`7045052db299b8d7dbf7b43673f6edfb9ca549fa8ee8012dd6452702dba0d6b8`,
with HEAD `365221fe6f22c66c95d47cfa4c67b876cd719648` and pre-documentation
worktree diff SHA-256
`513b42c06d94709daf34c194348cf4b6a7bdfe44bb998264bcc43a8f1bb8f791`.
The source record also binds every newly added source file by hash. Software
qualification passed 4,044 workspace tests with 26 explicit ignores, 464
contract tests, Clippy and formatting. Rust log SHA-256 is
`9a5acfb158b89292a5a678c1435da678f91823c9fef89e19926121e8e0553940`.

The bounded `v27-catalog-map48-20261024T111647Z-1965505` run passed `extract`,
offline `verify` and `verify-links` in 104 seconds. It published 1,163 artifacts
/ 55,737,931 bytes, with every DB2 payload matching v26 and the non-coverage
terrain payload matching v25. It has one tilelist and one coverage file, but
zero converted MAPS tiles, so it is not nonempty-terrain evidence. Inventory
SHA-256 is
`b90ca193ae7b3b909a27d99094e5ce4602d75a27c5c2ed988992bc87b5b7bee9`.
Its redacted report has SHA-256
`bfd0db301e521dd330a1110094b4c319639b184fe44822b7616bb84788c15ace`.

The expanded `v27-catalog-all-available-20261024T113558Z-1989523` run passed all
three operations in 445 seconds. It published 4,555 artifacts / 271,392,871
bytes: 1,161 DB2 artifacts, 3,322 MAPS tiles, 71 tilelists and one coverage-v3
file. All 1,161 DB2 payloads match v26 and all 3,393 non-coverage terrain
payloads match v25. Every artifact hash was independently rechecked. Inventory
SHA-256 is
`8ba5d6866ce779a97b410c82283e1c89d213a5e414d75b78d508b3ee4ffe6157`.
Its redacted report has SHA-256
`de15dce370d7b9526f66e7a11c3f84dcff077726763a816a81480c66499eb3b7`.
The reports are `v27-catalog-map48-acceptance-20261024T111647Z-1965505.json` and
`v27-catalog-all-available-acceptance-20261024T113558Z-1989523.json` in the
external acceptance directory.

Both plans have 1,055 complete and 106 declared-partial tables, with 478
zero-filled frames / 350,009 bytes. `Map` has three frames / 575 bytes solely in
its per-table declaration, and no global declaration. No network attempt was
recorded, and client metadata, producer and plans were stable. Both runs used
900-second, 3-GiB, one-CPU and 64-task limits.

This accepts the selected DB2 artifact catalog and available terrain, not
complete decoded content, whole-client coverage, complete geometry/full-world,
navigation, runtime, a new distribution or release. The next VMap gate must
independently authenticate selected-map and active-ancestor coverage from the
sealed Map; it is not established by this DB2+terrain result.

### Linux build-70450 v25 real partial-Map and available-terrain acceptance — 2026-10-24

Two fresh esES v25 runs passed `extract`, offline `verify` and `verify-links`
with producer SHA-256
`3c214d49f33bc703460b55ef56a4b77787cc074cf556cca35f3b504d950f1767` and
pre-documentation worktree diff SHA-256
`6b4f08c410bd1a74e84e0897484375c4e8a5483af1beb9f90fcb0c1f444f18cd`.
The software qualification for that source passed 4,023 workspace tests with 26
explicit ignores, 456 contract tests, Clippy and formatting. No network attempt
was recorded; client metadata, producer and plan were stable. The runs retained
900-second, 3-GiB, one-CPU and 64-task limits.

The bounded run `v25-map48-partial-20261024T103316Z-1943267` published three
artifacts / 15,344 bytes in 33 seconds: one partial `Map` and two terrain
artifacts. Inventory SHA-256 is
`a6dd9dedd49ca945d456c3f474145b3cb9e8da2b7dc575d4c0648f0d69f7566d`.
Its redacted report `v25-map48-partial-acceptance-20261024T103316Z-1943267.json`
has SHA-256
`52bcb95f42713c21ed740ea778fe50e0659625fcd261863d7c13cfcc3013d9ea`.

The expanded run `v25-all-available-20261024T103622Z-1944471` completed in 357
seconds with 3,395 artifacts / 215,670,284 bytes: one partial `Map`, 3,322 MAPS
tiles, 71 tilelists and one coverage-v3 file. Inventory SHA-256 is
`b36f7e063fc65a32acfdccd6ebfd23e8b8ce8b9efbfd265da0a469c7e0d551c9`.
Every artifact hash was independently rechecked. Its redacted report
`v25-all-available-acceptance-20261024T103622Z-1944471.json` has SHA-256
`240d9e57b318b0448e2c6da1bf42d5504693403cc14fa3b76ac7d3f6a1586a0b`.
The partial `Map` has three declared frames / 575 zero-filled bytes in both
runs. The independently derived coverage-v3 check passed against the sealed
available Map projection.

This accepts the selected partial Map and available terrain, not complete
decoded content, whole-client Map coverage or full-world terrain. No keys were
recovered or used, and no encrypted records were decoded. Geometry, full-world,
runtime, distribution and release remain open; this evidence is not transferred
to the separately gated v27 composition.

### Linux build-70450 v26 selected-catalog DB2 artifact acceptance — 2026-10-24

The full 1,161-entry esES v26 plan passed real `extract`, offline `verify` and
`verify-links` in run `v26-full-after-spelleffect-20261024T102054Z-1936654`.
The package has 1,161 artifacts / 55,733,168 bytes: 1,055 complete tables and
106 explicitly partial tables with 478 zero-filled declared frames / 350,009
bytes. Inventory SHA-256 is
`9c001a3ab0047482cce5ccc889e7af0794499a650a76b55e9a33d6d9adce26a8`; an
independent rehash matched every artifact and expected plan path. All three
operations exited zero, with no network attempt and unchanged client metadata,
producer and plan. The persistent run completed in 102 seconds under 900-second,
3-GiB, one-CPU and 64-task limits.

Producer SHA-256 is
`3c214d49f33bc703460b55ef56a4b77787cc074cf556cca35f3b504d950f1767`; plan
SHA-256 is
`8ba2aed1f9f7e701d6b9ddd6a7f72bc8438b00eeff040e694b2535ac2a71a1e6`.
The pre-documentation worktree diff SHA-256 is
`4a0b218a3c8923888f00d410cc2c49189a6d2a7ea11b6d66be9ae4665de82ff2`.
Software qualification passed 4,023 workspace tests with 26 explicit ignores,
456 contract tests, workspace all-target Clippy and formatting. Rust log SHA-256
is `83d9c9390dd2e4ff44ec05ded29529a836d01e41ddd53247428cfaf603efe4c7`;
Clippy log SHA-256 is
`99f71393b9903dca098310bb446022a4bdee195ea9996f351a787195555210a6`.
The redacted report
`v26-full-db2-catalog-acceptance-20261024T102054Z-1936654.json` has SHA-256
`a1b84ce4c1e19de2c76f0f3d0419e66ea438b3d43661c5d0751a1298aa271f74`.

The source corrections retain the default 16-section / 1,000,000-value budget
except for the observed exact table shapes. `Item` admits one additional
ordinary section (17 total), `ItemSparse` admits 1,309,884 values and exact
multi-frame TACT coverage, and `SpellEffect` admits 1,276,783 values. Synthetic
boundary tests reject one extra record or section. Each table passed a separate
real extract/verify/verify-links run before the complete selection. The earlier
failed full attempts at `Item` (475 files), `ItemSparse` (547 files) and
`SpellEffect` (905 files) remain retained and are not accepted prefixes.

This qualifies selected catalog artifact coverage only. The 106 partial tables
still have explicitly zero-filled unavailable encrypted frames; no encrypted
records were decoded or keys recovered. Complete decoded content, other
components, complete geometry/full-world, RustyCore runtime, a new Linux
distribution and release acceptance remain open.

### Linux build-70450 v26 bounded real DB2 partial acceptance — 2026-10-24

V26 adds the separate Linux `Build70450Db2PartialV1` profile: DB2 only, build
70450, disabled decryption and mandatory per-table declarations for zero-filled
TACT-encrypted sections. It neither decrypts those sections nor transfers v16
or v25 acceptance. The current source is HEAD
`365221fe6f22c66c95d47cfa4c67b876cd719648` with pre-documentation worktree
diff SHA-256 `663b1d93edda98d96a459efb1e8cc251fea0821f20e4381e2d18895b1fd97ec1`.
Workspace all-target tests pass 4,004 with 26 explicit ignores; all 456
contract tests, workspace all-target Clippy and formatting also pass. Rust log
SHA-256 is `c056ad50bdecbb4feeb906eb0e23ae0d4d7bf7e0987913a2b9eb31fbdbc89d82`;
Clippy log SHA-256 is
`9a1833ae59ad889d8dea9db3e93cf5ba9d48c9b671a47745fe3a34c2068e6491`.

The retained real esES run
`v26-five-tables-verified-20261023T022644Z-35eff781` selected five tables.
Extraction exited zero with `selected_producers_complete`; separate offline
verification exited zero with a verified five-file / 49,533-byte package and
inventory SHA-256
`9bd9f8c799f361a58a388a356a95398f3e8d38fc9d5cb5dfe5d69778e9089e0e`.
`Achievement.db2` has the sole partial-section declaration; the other four
selected tables are complete. No network attempt was recorded and client
metadata remained unchanged. Plan SHA-256 is
`e34c66a671bc5217f4b6cd0a62f66a30b73bd0e909e118af74c830d993ce320d`.

The current debug producer SHA-256
`2a349ad61751c42ef417f4e4272021bea09ce254c370d9495c2f384d635e34ff` exactly
matches that real run. A separate offline closeout therefore reused the
retained package rather than repeating extraction: plan-only `inspect` and
`verify-links` both exited zero under run
`v26-current-binding-20261023T230433Z-1634544`, preserving the same verified
inventory. The final five-table and ActionBarGroup-only attempts remain failed
at offline verification with `record_data_bounds`; an earlier five-table verify
exit 9 is also retained. None is an accepted prefix.

Redacted addendum
`v26-db2-current-binding-20261023T230433Z-1634544.json` has SHA-256
`37d55b708115e31fc06de182bdf189d21f8ca86de1645ea49623bf868acf4351` and binds
the source, plan, producer, real run, offline closeout and retained failures.
It is retained in the external acceptance-report directory. This is bounded
five-table evidence only: full 1,161-entry DB2 coverage, complete decoded
content, full-world resources, runtime/parity, a new distribution, Windows and
release acceptance remain open.

### Linux build-70450 v25 declared-partial Map profile — 2026-10-22

V25 adds a separate synthetic/software-only plan for authenticated build-70450
Map acquisition with `partial_encrypted_sections=declared-skip`. Its explicit
zero-fill route is intended to mirror TrinityCore's encrypted-section skip
handling: only checksum-verified E wrappers with cipher S may be represented,
and the wrapper count must equal the Map's `tact_declared` section count. The
manifest declaration is limited to redacted lookup hex, frame ordinal and
decoded size. The plan keeps v24's mask 9, one Map output, v20 terrain coverage
v3 and package limits; no key or decryption is added. Synthetic verification,
real extraction, whole-client/full-world, runtime, parity, Windows and release
gates remain separate and unqualified. The v25 contract and source checks are
tracked in `contracts/forever-product-contract-v25.json` and
`docs/forever-product-v25.md`; no real client was read for this checkpoint.

### Linux build-70450 v24 software scope and first real attempt — 2026-10-22

V24 software qualification remains synthetic-only: the plan combines the sealed
Map DB2 output with v20 terrain, and offline verification independently derives
Map identity/order/count facts from the artifact and checks alignment with
coverage v3. This is not real-client acceptance, and prior v20/v23 acceptance
does not transfer to v24 or real data.

A real build-70450 esES plan selected component mask 9, terrain map 48, and one
sealed Map DB2 entry. `inspect` exited 0 and reported contract
`forever-product-v24`; `verification_coverage_authentication=independently_derived`
was a plan/report field, not extraction acceptance. `extract` exited 9 before
producing a package and reported
`{"contract":"forever-product-v24","status":"failed","code":"local_store_no_verified_encoding","component":"db2",...}`.
The failure is consistent with the previously known encrypted/partial esES Map
DB2 condition and does not show that a key exists or was recovered. No real
package, verification, full-world, format-parity, runtime, or release acceptance
was produced.

### Linux build-70450 bounded native selected-tile probe — 2026-10-19

A single private, bounded run passed one real selected MMap tile through the
existing RustyCore native Detour SDK. Producer source was `e93dc7b`; the
consumer-facing extractor was frozen at `1b9376d`, and the RustyCore SDK
integration source was at `5447213`. The relevant SDK source, workspace, and
status fingerprints were stable before and after, preserving existing
integration work.

The run used the original 40-byte global (SHA-256
`3564d4da656c6f7fc8dd53604fdac41e60e59e8b91f850b7c71816d9b31ebc12`) and
367,280-byte tile (SHA-256
`28ca4e65a9bfbdcaa42847e1d85ebf8a1904ed87271dc50225763f56a75872bb`); both
input hashes were unchanged afterward. Strict Forever v16 framing succeeded.
The legacy v15 container parser returned its expected v16 rejection, after
which an adapter used the validated original v16 header and exact unchanged
Detour v7 payload through the public typed tile API. Native mesh initialization,
tile load, and tile removal succeeded. Sixteen bounded interior candidates
produced 16 successful nearest queries and 16 distinct native polygon refs; the
first of at most 120 route attempts returned a complete two-polygon path with
distinct endpoints.

The receipt SHA-256 is
`01b5f123d64cf2d8fa045e7b8bddf499b86e11da78c0704d9ab0dcf78e670d53`; the
binary SHA-256 is
`99af787d31db48bf4d61afcc735b0a7b0ff30807b27ac0d51a2d753ad89fc741`. Source,
workspace, harness, toolchain, input and binary guards all passed, and the 27
registry lock identities matched RustyCore's lock. Timings were 19.041 seconds
for the locked offline build, 65 ms for native invocation (58 ms inside the
probe), and 19.852 seconds total.

This is only a Forever16 typed-payload adapter/native SDK probe. It does not
establish legacy-v15 container or `MMapManager` acceptance, filename or
cross-tile behavior, off-mesh/full-world coverage, Trinity parity, a v23 CLI,
complete RustyCore runtime/server acceptance, Windows support, or release
authorization. Map owner-encoded source authentication was verified, but full
Map CKey verification was not; complete `LiquidType` CKey verification remains
at its existing scope. Extractor commit `1b9376d` passed all four CI jobs in
run `39308922919`: Linux debug and release, Windows read guards, and resident
recovery. The focused cfg/test correction was merged and its branch deleted
locally and remotely; the earlier Windows failure record remains preserved as
historical evidence.

This adds bounded native-SDK query evidence beyond the generation/framing
result recorded below. Complete consumer integration remains open, and the
producer checkpoint below remains preserved as a historical record. See
[`forever-navigation.md`](forever-navigation.md#2026-10-19-bounded-native-sdk-probe-for-one-selected-tile).

### Linux build-70450 selected-tile MMap update — 2026-10-19

A bounded Linux harness at frozen source `e93dc7b` processed one real selected
tile and emitted a
367,280-byte `.mmtile` plus a 40-byte MMap global. Save/reread was byte-exact,
and framing parsers passed. Tile SHA-256:
`28ca4e65a9bfbdcaa42847e1d85ebf8a1904ed87271dc50225763f56a75872bb`;
global SHA-256:
`3564d4da656c6f7fc8dd53604fdac41e60e59e8b91f850b7c71816d9b31ebc12`;
receipt SHA-256:
`cf779020b3e44fbeb11f89a7d1faa5ac7252ed147d469b9e250340a725ab6847`.
Pipeline time was 34.799 seconds, total harness time 64.715 seconds, and
orchestration time 65.616 seconds. Source, package, harness and binary guards
remained stable.

The Map snapshot used the partial available-Map owner. Its encoded source bytes
were authenticated, but full Map CKey verification was not established. The
complete build-70450 `LiquidType` read did verify its CKey. This is evidence for
one selected-tile save/reread and framing path only; it does not establish
native query/runtime behavior, off-mesh coverage, full-world coverage, a v23 CLI
profile, Windows acceptance or release readiness. Linux e93 debug and release
CI passed. Windows CI reported a cfg-lint failure; its correction remains
unvalidated by a new Windows CI run. Next steps are native consumer integration,
a product CLI profile, and reproducible packaging. This update supersedes the
historical “no real MMap result” status recorded in the checkpoint immediately
below; that checkpoint is preserved as written.

### Linux build-70450 selected navigation library — 2026-10-19

`forever_db2::availability::read_navigation_maps_70450`,
`inventory::AvailableSelectedPlan::from_available_70450`, and
`pipeline::run_available_selected` now provide the explicitly partial-capable
library path documented in `docs/forever-navigation.md` and
`contracts/forever-selected-navigation-contract-v1.json`. The reader retains
section coverage, direct-row order, and copy metadata; the selected owner uses
direct rows and keeps the active-parent closure attached to a single-map
output. The pipeline reuses the established single-tile execution path.

Synthetic/software validation closes at DB2 458 passed / 0 failed / 1 ignored
(serial-03, DB2 portion), navigation 329 passed / 0 failed / 20 ignored
(navigation-serial-03), all-target Clippy with `-D warnings` for both crates,
scoped formatting, diff checks, and 430/430 repository contracts. The Windows
navigation source guard still reconstructs its historical inventory baseline
byte-for-byte by inverting the separately recorded, exact Linux-only source
delta; existing Windows pins and deferred Windows acceptance remain unchanged.

Initial failures and their corrections remain recorded: a missing test import,
a synthetic fixture expectation, selecting the legacy assembler instead of
`assemble_70450` (corrected without retagging), a verification-count expectation
aligned to the existing four-check flow, Clippy style findings, and the
historical Windows inventory hash check closed by the reversible delta above.
This closes the selected navigation library's current synthetic/software
checkpoint only. There is no real MMap result or v23 CLI profile yet; complete
world coverage, native parity, RustyCore runtime acceptance, Windows support,
and release gates remain open.


### GNU15 complete no-collision WMO correction — 2026-10-17

Only the explicit GNU15-v2 collector emits `Omission::CompleteNoCollision` for
a complete root/required-group WMO without usable collision. It retains negative
identity and committed child models while omitting the parent handle, RAW,
payload and placement ID; the same session continues to later models. Missing
or unreferenced children are not declared complete. The existing
`NoUsableCollisionAfterOmission` reason keeps precedence, and strict/compatible-v1
intrinsic-empty behavior remains fatal. Owned temporaries drop before refunds
and caching the omission.

Six scoped software commands pass: eleven new methods per focused profile,
1,621 complete CASC library tests / five historical ignores per debug/release
profile, all-target package Clippy and exact three-file formatting. All eleven
methods execute in both full profiles. Receipt is
`7cb3595b71f7f21362ef1e86c376f4978c68c36f20c48a65dccac22f776b56fe`.
The first compile failure and narrow formatter-validator failure remain preserved;
only test API usage changed after the compile failure. The preceding joined
comparison remains failed at Rust N05, with fifteen children and no accepted
prefix; native N05 did not execute. Independent failure-preservation QA passes
126,036 checks, without transferring parity or extraction acceptance. Fresh
whole-source and joined comparison, final VMaps, real resources, product/runtime
and full Linux delivery remain open. See `docs/forever-collision.md`.

Subsequent immutable functional `6912551` qualification passes all eight software
commands: 3,490 tests / 26 historical ignores / 52 targets per debug/release
profile, all 76 new methods per profile, both product builds, 424 contracts /
two skips, 165 distribution checks / one skip, Clippy and format. Independent
terminal QA passes 174,712 checks without findings
(`afdeeff6f31cd216b40a9121505c116bd5c58cb9c126889916cb325ad6716cf0`).
The first actual terminal auditor rejection stays recorded; a distinct corrected
metadata review passes without repeating software commands or querying the
stopped service. This closes current whole-source software qualification only.
The joined comparison and all extraction/product/runtime gates remain open.
This documentation update is not rebuilt into the qualified binaries.

The updated external comparison caller on the same functional `6912551` base
subsequently passes all seven software commands: 42 and 94 Python methods,
eight Rust methods per debug/release profile without ignores, release build,
example Clippy and formatting. Independent terminal QA passes 265,421 checks
without findings (`689418d114c092607745c5f425ea36382b1093e2fb05e6531878cf6f5ba151c1`).
Original 6,592 software guards, 969 directories and 48 aliases close unchanged.
The rejected low-space preparation remains failed; its separate corrected
preparation uses another local volume with the same 16 GiB reserve. This is
caller software evidence only; the subsequent static checkpoint follows.

Separate current-caller ELF inspection passes seven objects / twenty dependency
edges with independent terminal QA, 93,091 checks and no findings
(`ef30ba3ca21a5686bd88d1dda4948650947951acb2ae8ade8fbdcfa47cfbe23b`).
Three authenticated original guard roles and a disjoint delta retain all 9,175
file guards, 1,014 directories and 48 aliases without a flattened global table
or original-fact rebasing. Per-role document and entry limits remain explicit;
the aggregate is not claimed to fit the previous 8,192-entry representation.
One pure parser child exits zero with an empty strict trace. Two numeric parent
observations and the empty initial group precede one successful stop; parent
and pre-execution networking remain unobserved. The earlier wrapper argument
rejection occurred before observer invocation and remains preserved.
Source review additionally identifies fixed comparison paths. Fresh campaign
directories require a typed path bridge and new caller qualification before the
complete joined comparison. Final VMaps, real resources, product/runtime and
Linux delivery remain open. This documentation is not rebuilt into the binaries.

### Compatible world traversal library — 2026-10-17

The consuming compatible world inventory path now traverses authentic startup
or fresh preparation on one collector/cache/payload owner and serial placement
session. Only typed missing-file results omit WDT work or permit immediate-parent
own-cell replay; successful empty own tiles block inheritance and replay never
becomes own cache. Available Map/complete liquid facts and topology survive in
genuine compatible `Completed`, with provisional sink output. Debug/release each
pass 67 compatible methods / 24 new traversal controls; full CASC library
regression passes 1,610 methods / five historical ignores per profile, including
all 24 new methods. A source-review finding preserves observed InputChanged
priority over outer inventory mutation; its dual-mutation control passes both
profiles. All-target package Clippy and scoped formatting pass in corrected
six-command qualification `e3edd8b60252597279f3ef9eee8cc1aedfd6d744f22d4a70b6800ea4d5e8b21d`;
the first attempt's test-initializer Clippy failure remains preserved. No new
client/native execution or joined world comparison follows.
Authentic staging, VMO selection, final VMaps, real resources, product/navigation/
runtime and Linux delivery remain open. See `docs/forever-collision.md`.

### Compatible world preparation library — 2026-10-17

Separate `collision::compatible::world` preparation now acquires available
70374/70425 Map rows and complete liquids on authentic compatible startup,
retaining one collector/cache/payload owner, handles, target/order and ledger.
Guarded callbacks retain topology/lookups; uninvoked captures and sink drop
before final error guards. Finishing yields genuine completed startup and
topology, not a completed world. Focused debug/release each pass 43 compatible
methods, including all 24 new controls; package all-target Clippy and focused
formatting pass. Full CASC library regression passes 1,586 methods / five
historical ignores per profile, including all 24 new methods. Initial
22-pass/two-failure fixture checks remain failed;
test-only corrections preserve production classification and typed cache policy.
No new client/native execution follows. Traversal, parent own-cache replay,
empty barriers, final VMaps, product/navigation/runtime and Linux delivery remain
open. This later source is outside frozen C11 and its comparison caller.

The updated GNU15 comparison harness separately passes seven software commands:
42 comparator, 94 constructor/admission and eight Rust methods per profile,
release build, Clippy and formatting. Independent terminal QA passes 201,600
checks without findings (`6b34054339bd4dda52f075ae59f775d1321f3da64c50a92b3a37c69041ef633c`).
The preceding formatting failure retains no accepted prefix. Fresh combined
static inspection subsequently passes seven ELF objects / twenty dependency
edges, with 99,997 independent checks and no findings
(`ed51ee08b67d586a5c468269c7993d9d87cca2064937fce5cb8cd45d58cb5f25`).
No target or loader executes; two terminal observations and an empty initial
group precede one stop. The complete joined comparison remains pending. See
`docs/forever-collision.md`; no real acquisition/product/runtime acceptance follows.

### Explicit70425 complete liquid reader library — 2026-10-17

Fixed `read_liquid_materials_70425` and `read_liquid_types_70425` APIs select
the existing `wowdbdefs-70425-v1` catalog and reuse complete-source decoding
and copy semantics. Generic selectors and resource limits retain their behavior.
Seventeen new synthetic methods pass in each debug/release profile; each full
DB2 library run passes 441 tests / one historical ignore. Package all-target
Clippy and formatting of the three changed Rust files pass. The initial focused
run's incorrect parent-count error expectation remains a failed invocation;
the corrected test matches existing parser precedence without changing production.
This is library software evidence only, separate from frozen C11 and the updated
comparison caller. Real liquid acquisition, compatible world integration, final
VMaps, product/runtime and complete Linux delivery remain open. See
`docs/forever-70425.md`.

### GNU15-compatible placement software — 2026-10-17

Issue #92's separately selected GNU15-compatible v2 path passes all eight C11
software commands. Functional `dce471c9314fda3a38a0fbad3dfacc5cdbb0e9b6` matches
all 781 selected Git files in frozen C11 (822 files / 211 directories, including
41 unchanged offline inputs). Its snapshot-time uncommitted claim remains
historical. Debug/release each pass 3,414 tests / 26 historical ignores /
52 targets, all 26 GNU15 checks and retained 31 placement, 39 compatible collision,
49 explicit70425, 38 disk, eleven mount and four helper methods. Both product
builds, Clippy/format, 424 source contracts / two skips and 165 distribution
checks / one skip pass. Independent terminal software QA passes 155,908 checks
without findings; receipt:
`37d950a3b65fff28de966df71d9ea202d7dbb9501a3ec3698806de9c1fd0facc`.
Original software/source guards close; two matching terminal observations and
the initial group empty precede one stop, with root progress queries separate.
Strict/v1 APIs, payload format gates, product defaults and resource caps remain
unchanged. C10 remains failed at Clippy with formatting unexecuted. The first
N03 joined comparison remains failed with no accepted prefix; fresh joined C++
comparison is pending. World traversal, parent replay, the owned empty-cache
barrier, final compatible VMaps, real resources, product/navigation/runtime and
stable Linux delivery remain open; Windows is deferred. This documentation delta
is not rebuilt into qualified binaries. See `docs/forever-collision.md` and
`docs/forever-completion.md`.

### Compatible serial placement software — 2026-10-17

Issue #92 adds separately selected Linux compatible placement sessions over one
collector, ID allocator and provisional sink. Physical occurrences determine
acquisition and serial IDs; omissions and no-collision outcomes consume no IDs,
and doodad-only WMOs emit surviving children without a parent ID. Existing strict
APIs, product profiles and resource ceilings remain scoped. Functional
`c5267371f827e42bd94ff3824f6d97336ca821c0` binds all 778 selected Git files to
frozen C9. Eight software commands pass, including 3,388 workspace tests and all
31 new placement methods per debug/release profile. The separate comparison
harness passes seven commands (42/73 Python methods and eight Rust methods per
profile). The native harness subsequently passes 71 compilation/link commands;
static inspection accepts seven ELF objects / twenty loader edges. The first
joined campaign stops after ten successful child exits at `70374/N03`, whose WMO
child-to-ID order differs. No prefix is accepted. Source diagnosis identifies
GNU libstdc++ 15 unordered-set traversal versus sorted Rust references. The later
separately selected GNU15-v2 mode passes C11 software qualification above;
native comparison remains pending. Native placement compatibility, world
traversal, parent replay, the owned empty-cache barrier and final compatible
VMaps remain unaccepted. This later
documentation annex is not rebuilt into the qualified binaries. See
`docs/forever-collision.md` and `docs/forever-completion.md`; full Linux extraction
remains the goal.

### Linux compatible spooled collision startup — 2026-10-16

Issue #90 adds separately selected compatible spooled startup/model owners for
builds 70374 and 70425 with supplied keys disabled. Required GODI acquisition
remains fatal; available TableFacts stay distinct from complete SourceFacts.
The same collector, cache, model handles and cumulative counters survive startup,
lookup transitions, explicit later requests and finish. Indexed enumeration also
retains committed child models when their parent is omitted, without requiring a
later request for those children. Existing strict/product profiles remain scoped.

Functional `bb60e2b418d24c32a7a5c9b71874f28eec61c011` matches the qualified C8
implementation. Its eight software commands pass: 3,357 tests / 26 historical
ignores / 52 targets per debug/release profile, all 39 compatible methods and
49 explicit70425 methods in each profile, 424 source contracts / two skips,
165 distribution checks / one skip, both product builds, Clippy and format.
The separate `629cd27f1a5476d8c74c5d4f46e3734313718992` adds a Linux-only
constructor gate; it does not establish Windows delivery. The README refresh
`d0f4735998e6b0135dd9aa320f84c6d8727606ef` is documentation only.

Independent acceptance closes a 47-child finite synthetic campaign: fourteen
full Rust calls, fourteen original-native calls, two Rust-only orphan cases,
sixteen independent identity-constructor calls and one generator. Full comparisons
match 88 files / 9,608 bytes; the two orphan cases additionally retain four child
files / 592 bytes. Three separate Rust-only controls reject with
`qa_envelope_tail`, `qa_fixture_unlisted_route` and `qa_output_exists`, each exit4,
without native calls. Public aggregate QA receipts are recorded in
`docs/forever-collision.md`; finite acceptance does not transfer to real inputs.

The single subsequent real70425 startup attempt fails: controller numeric1/4,
target exit4, `local_store_policy_limit`, outside its original two-code admission.
Startup completion remains unknown; no prefix or output directory is accepted.
The separate failed-run preservation observer completes once with no findings: it
retains controller1/4 and target4, observes the initial group empty before one
cleanup stop, and performs zero extra client metadata or identity closing
accesses. Independent failed-terminal QA passes preservation only; public aggregate
SHA-256 is
`799c57e3264f7966cbe0461e7b8cdb0a68b7b3fd150c647213250cb767c9369c`.
This closes preservation of a failed observation; real startup/acquisition stays
unaccepted.
There is no retry or retrospective allowlist change. The code identifies a
LocalStore policy failure but not its particular limit; `DiskWorldV1` does not
change LocalStore limits. Closed phase/usage diagnostics and coherent caller
reservation accounting are the next software work. Existing strict world and
placement APIs retain their recorded scopes. Integration of this compatible path
with world/placements and final VMap, complete real navigation, product/runtime
and Linux delivery remain open; Windows is
deferred. See `docs/forever-collision.md` and `docs/forever-completion.md`.

### Explicit Linux70425 bootstrap and catalog — 2026-10-16

Issue #86 adds `admit_db2_70425`, disabled-key `LocalStore::open_db2_70425`
and the separate 1,161-table `wowdbdefs-70425-v1` catalog. Public WoWDBDefs
commit `996e53f029c0213b223aecb94d754f6b4b9efb49` pins its source; independent
artifact validation checks every generated declaration. Generic/older selectors,
reviewed schemas, hash gates and component/product profiles stay unchanged.
Functional `7c744d5` matches all 769 selected Git sources in the immutable
810-file candidate; 41 additional inputs are the retained offline build closure.
The corrected whole software run passes all eight commands, including 3,290
tests / 26 historical ignores per debug/release profile, all 21 new methods in
each, 424 source contracts / two skips, 165 distribution tests / one skip,
product builds, Clippy and formatting. Independent terminal closing passes
without findings (`b7279b991d2f4543d6ffb37648a3bcac6f1719958b36ed2fa4afd031748d8587`).
Earlier failed test/observer/metadata-guard attempts remain failed, with no prefix
acceptance. This is bootstrap/catalog software evidence, not real70425 acquisition,
available-section readers, terrain/collision/navigation/product or runtime support.
See `docs/forever-70425.md`; full Linux extraction remains the goal.

### Explicit Linux70425 available source and readers — 2026-10-16

Issue #88 adds separately selected available-source methods for build 70425 with keys disabled
and terrain Map, VMap Map and GODI readers pinned to `wowdbdefs-70425-v1`.
The 70374/generic/older selectors and component/product profiles retain their
existing gates. Functional `157a32e5d23b1afcd24624a609b8eb0b724c666a` matches all
771 selected Git inputs in frozen C3 (812 files / 208 directories, 41 offline inputs).
Eight software commands pass, including 3,318 tests / 26 historical ignores /
52 targets per debug/release profile, all 49 explicit 70425 methods (21 earlier,
12 new CASC, 16 new DB2), both product builds, 424 contracts / two skips,
165 distribution tests / one skip, Clippy and format. Software QA is
`491d55811a9be92088a93ff39b8eb9f4c531d052aa576ebe936883e2c2552892`.

The external-only C4 caller passes five qualification commands (eight authored
unit methods per profile, release build, example Clippy/format); static review
covers four ELF objects/eight edges. The actual two-request/three-view Rust
probe and post-metadata closing pass independent final QA
`2de2624726ab2b8212303f68e00ffdcc82a21fba312b09e68030698e9a8d14d2`,
without findings or extra client reads/stat. Both parents/children exit zero,
strict traces are empty, and numeric terminal/UUID/empty-group evidence precedes
unit stop. Original Rust/metadata guards (4,010/6,830), 48 aliases per role and
319 input directories close unchanged; installed-software roles remain separate.
Observed Map aggregates: 73 direct records, zero copies, 71 terrain-materialized
and 73 VMap-materialized records; one admitted and three omitted sections.
GODI has 3,223 direct records and 20 unreplayed copies, with one admitted and
two omitted sections. Omitted sections stay unknown; encoded EKey proof
does not become full plaintext CKey verification.

Accepted-scope metadata controls have four fresh pre-probe content reads and
two closing reads. A preceding four-read invocation remains failed because
missing Python `-S` caused two AF_UNIX socket/two nscd ENOENT connect calls,
with no INET calls. Its distinct corrected `-I -S -B` version closes with an
empty trace; no automatic retry or policy waiver applies. Campaign content reads
total ten, including those four unaccepted reads. No model/placement/collision,
navigation/package/runtime acceptance follows. Issue #86 remains historical;
full Linux extraction remains the goal. See `docs/forever-70425.md`.

### Linux70374 available collision checkpoint — 2026-10-16

Issue #82 adds separate available GameObjectDisplayInfo/Map startup, world and
resident assembly owners. Available TableFacts remain distinct from complete
SourceFacts; model, liquid, WDT and object dependencies stay strict. No product
profile, omission policy or resource-cap increase is introduced. The immutable
V5 candidate passes eight software commands, including 3,220 workspace tests /
26 historical ignores per debug/release profile. A separate joined comparison
passes all 173 processes: 56 complete original/Rust cases, three partial-section
twins and four expected Rust failures. Independent QA closes 8,860 checks.
The private startup observer additionally passes its 15-process authored matrix
(one preparation, 12 release calls, two debug calls) and 2,114 independent checks;
that matrix does not execute its sixteen authored Rust unit methods.

The current client still declares 70374/esES, but its logical collection identity
differs from the previously accepted collection. The old admission rejects;
historical real DB2/terrain/model/runtime acceptance is not transferred. A new,
separate metadata admission has two stable observations and an independent
configuration-MD5/identity check. Its single actual startup observation rejects
with file_unavailable: identity matches, names activate and the store remains
unchanged, but startup does not complete and no prefix is accepted. Only a
private aggregate report is emitted. Root closing passes; independent real
closing review and final source qualification remain pending at this checkpoint.
The missing source/dependency still needs typed diagnosis. Disk startup/world
integration, complete real outputs, navigation, runtime and Linux distribution
remain goal gates. See docs/forever-collision.md and docs/forever-completion.md.

Subsequent issue #82 closing binds functional commit
`fc7ad770b2a103f8964205569e86ccd5c5bca599` to all 758 selected Git sources
and two documentation annexes. Fresh V6 qualification passes all eight commands;
independent final QA is
`9eda7513779ef440ca83412128b77889bb0e88c46d2c42b2e09a54d8d455e71e`.
Independent review closes the actual startup as an expected negative. A separate
two-request diagnostic reads both current Map and GODI successfully (71 and
3,195 direct rows; zero and twenty copy pairs). It does not acquire models or
accept collision ancestry/runtime. The unavailable dependency remains unidentified.
This closing paragraph is a later metadata-only addition, not a rebuilt source.

### Linux70374 available leased-disk collision — 2026-10-16

Issue #84 adds available startup and consuming world owners under
`collision::available_70374::spooled`. They retain one leased payload repository,
collector, cache, model handles and cumulative ledger through startup, liquid
lookup changes and world processing. Available DB2 TableFacts remain distinct
from complete SourceFacts. Model, liquid, WDT and object dependencies stay strict;
existing resident APIs, product profiles and resource ceilings are unchanged.
Functional commit `ab5e7966c1e7c827d5710b236c1b1467a2bcf397` matches the frozen
806-file V7 source, including all 765 selected Git files. Focused startup/world
acceptance passes 38 methods per profile; the eleven new mount-query methods
pass in both whole-workspace profiles. Whole qualification passes eight
commands, including 3,269 workspace tests /
26 historical ignores per debug/release profile, Clippy/format, 424 source
contracts / two skips and 165 distribution checks / one skip. The Linux GNU
x86_64 LP64 optimization queries a held descriptor's conventional mount ID
through statx, retaining the proc-fdinfo fallback and existing guard cadence.

The private disk-world caller completes 56 authored world comparisons against
retained original C++ output and two exact Rust rejection cases. Root closing
checks 396 complete files / 41,863 bytes, three complete/available twins, all
58 empty child network traces and absent child groups. No new native or client
execution occurs. Independent terminal QA passes with no findings:
`ff7d1abf2a8c50f6693b4f231cb764e5e7b9abbc1a5219a7bbca1f2cb421173b`.
The current release separately passes both authored repeated-model scale cases:
4,097 rows in 30.787 seconds and 71,428 rows in 473.487 seconds, each under the
unchanged 660-second limit. All ten files / 7,251,040 bytes and scalar results
match the authored expectations. Independent scale QA is
`f7285ccde98a308b9e5cb6bcd651aafb906ffd69e6b744f384c7045839bd6cd2`.
The earlier caller's failed 660-second campaign remains historical; no partial
acceptance or isolated timing attribution is inferred. This is startup/world
library evidence;
final disk VMap assembly, compatible missing-dependency policy, current-client
acquisition, product integration, navigation, runtime and Linux distribution
remain goal gates. See docs/forever-collision.md and docs/forever-completion.md.
This documentation delta is not rebuilt into the qualified binaries.

### Current Linux product scope — 2026-10-14

Issue #70 separately exercises the three liquid startup sources on real
70374/esES inputs through the shipped v10 disabled-key producer. Extraction,
verify and verify-links pass for three files / 26,063 bytes. Current immutable
packaged source is built offline in debug/release; both diagnostics and Python
match the original C++ getters, copy accessors and all three ReadLiquid*
consumers: 118 direct records, 1,214 copies and 1,332 materialized entries.
The twelve runtime children close successfully with empty network traces;
the original native source/runtime qualification is static, with no original
TU rebuild. Independent terminal QA passes
(`cd9dc3727ddc15afc8e1fe62ad361c2633695f91002c6c3ac23c76d57a27b4b8`).
This is selected source-reader evidence, not native CASC routing,
complete terrain, full catalog or runtime acceptance. Map remains required and
unavailable. See docs/forever-product.md; Windows remains deferred.

Issue #68 separately derives named Linux prerequisites from 43 public sources
and projects only metadata: 80 bootstrap DB2 names yield 49 complete source
reads / 31 blocked; the deduplicated terrain/collision/bootstrap union has
83 names, 51 complete reads / 735,963 bytes and 32 blocked. Map blocks terrain;
Map/GameObjectDisplayInfo block collision. Six GT prerequisites are separate
and untested by this DB2 projection. Historical 70170 reader/prefix gates do
not admit 70374 loaders; full catalog, world resources and runtime remain open.
Independent terminal QA passes only this metadata projection
(`7a0397d3e1c1b50a50e17ee6f84fdcb787953719e2ae9fc24f3df2bba20c9754`).
There are no new client/key/asset reads, CASC reopens or production changes in
this metadata-only phase. See docs/forever-product.md; Windows remains deferred.

Issue #60 separately adds explicit Linux v11 for build 70374, DB2/GT/raw cameras
(mask 7), the 1,161-schema `wowdbdefs-70374-v1` catalog and sealed-source camera
proof. The 56-outcome synthetic campaign and fresh native whole-selection
comparison pass independent QA. The real26 lifecycle is independently accepted
within its bounded scope, with six complete 31-file / 165,507-byte views. Full
catalog, Map/GameObject, real geometry/world resources and runtime remain
unaccepted. Issue #62 separately closes current local Linux packaging
reproducibility from merged `fdba4b2`: 717 selected committed files / 18,639,856
bytes, six packaging operations / three offline Cargo builds, identical archives
and binaries and an exact moved-source rebuild. Independent packaging QA passes
(`593c72617dab08c60540b10d5d36bb70670154aff5d0cceb6c84a00d57ac02cf`).
Current packaged v11 lifecycle acceptance now independently passes 56 synthetic
outcomes and 26 real disabled-key 70374/esES outcomes, with six complete views of
31 files / 165,507 bytes. Synthetic QA is `81b274b4bac481ff4451e321b23ed5d8c00a7dc50534d19b009a50e48aaacc23`;
real QA is `5b2ba77568e420b7ae3645928504ba601cac4d8a298a293720a3df0764f6af72`.
Retained packaged regressions also close all 260 methods / eighteen stages /
892 measured consumer calls, zero skips, with independent terminal QA passing
(`819efeff700a5e03f361e52b75f7ee490b891d6305f9eae2dad1d87f1411280e`).
This accepts the bounded current local Linux package; full extractor/release
gates remain open. No historical producer acceptance is transferred. See
`docs/forever-distribution.md`; no release/publication or Windows delivery follows.

Issue #66 subsequently runs one diagnostic-only 70374/esES availability census
using one Rust-local store and the exact 1,161-entry catalog. All entries are
visited: 1,078 complete CKey-checked BLTE outputs / 29,213,195 bytes, discarded
after counting; 83 unavailable entries each have one encrypted candidate and
zero other candidate failure categories. Only a private 231,269-byte JSON
report is written. No DB2 schema/row, plaintext artifact, product/prefix or full
extraction acceptance follows; historical 70338 evidence does not transfer.
The minimal external caller preserves the library caps, adds an explicit
16 GiB decoded-success ledger and passes seven qualification commands with
15 authored tests per profile, Clippy/format and independent source/build QA.
The initial private-module import compile failure remains failed; revision2
uses the public catalog reexport and records its reused target cache. The sole
persistent-service run closes guards/group/empty trace and unchanged bounded
metadata. Independent actual terminal review passes without findings
(`5711dbe25026f984dcc6883a78f3493e6f336ba74770c79f435faf3e0fad64b1`).
Full extraction and runtime remain open, with Windows deferred. The next
source-only plan derives explicit operation/server prerequisite sets before
private census intersection and any newly needed causal read. No minimum
1,161-table server requirement or 70374 runtime compatibility is inferred; the
failed whole-product plan remains failed. See `docs/forever-product.md`.

Issue #64's first complete 1,161-table 70374/esES disabled-key v10 attempt
fails at Achievement acquisition (`local_store_no_verified_encoding`). Both
offline verifiers reject the incomplete output: two provisional files / 512
bytes, no DB2 seal or manifest, no accepted prefix or retry. Independent negative
terminal QA passes (`e30de1a7399629055316b0e1d95ea9e545d750cb29da61e4fa221556fff03d17`).
Public plan order/metadata identifies the input; the generic product error alone
does not establish encryption. A subsequent source-bound singleton native read
reports error 1005 and one causal last missing name, with zero complete files.
Seven qualification commands/29 controls and independent source/build QA pass.
The initial root handoff fails before launch; corrected immutable-source binding
preserves that failure. Matching-only coverage then finds no match for the
observed name in the retained 116 local/19,685 public entries, with 116
identical pairs collapsed and zero exports; 28 authored controls pass. No
supplied-key/full-catalog retry follows. The native built-in-key baseline does
not establish product/category parity or all-frame coverage. A bounded
diagnostic-only catalog availability census is the next proposed readiness step,
subject to source/resource review. Full catalog and the extractor goal stay open.
See `docs/forever-product.md`; Windows remains deferred.

Issue #56 adds explicit Linux product v10 for build 70374, Rust-local DB2-only
resident publication and the separately pinned 1,161-schema `wowdbdefs-70374-v1`
catalog. Debug/release each pass 2,951 tests; 82 authored CLI outcomes include
four cuts. Real esES acceptance has four clean/resumed TACT views, each with
two files / 4,292 bytes, and 266 exact Rust/Python rows per profile. Independent real QA
passes that bounded selection and the separate negative startup diagnostic:
GameObjectDisplayInfo fails first; Map is not reached. Full catalog, geometry,
runtime and a new v10 bundle remain gates. Legacy admissions and dated 70338
evidence retain their scope; Windows and draft PR #27 remain deferred. See
`docs/forever-product.md` and `docs/forever-completion.md`.

Issue #58 closes a bounded negative 70374 key diagnostic: four independent
Rust requests yield three encrypted and one missing result, with zero bytes.
The corrected native observer records three causal error 1005 observations /
two unique missing names and one error 1007 size failure, with zero complete
files; this is not error-category parity. Fresh TACT/public/cache coverage
matches zero of the two needed names and exports nothing. Prior failed native
and unexecuted coverage evidence remain preserved. Official client refresh is
ongoing; no supplied-key retry, new product binary/bundle or full acceptance
follows. Details and receipt identities are in `docs/forever-product.md`.

Explicit Linux product v9 admits DB2/GT/raw cameras on build 70338, including
an explicit nonempty target-catalog selection containing CinematicCamera.
The current local v10-recipe bundle passes fresh reproducible packaging and
260 shipped/moved-rebuilt synthetic methods. Its subsequent real campaign
closed with six complete views of 31 files / 165,507 bytes and disabled keys;
final independent REAL QA is `passed`.
V5 remains DB2-only; earlier dated statements retain their historical scopes.
Full catalog, real geometry/world resources, runtime and Windows delivery
remain gates; no distribution is released or published. See
`docs/forever-distribution.md` and `docs/forever-completion.md`.

### Forever branch scope

The operator made this repository public, renamed `main` to `3.4.3`, and selected
`forever` as default on 2026-10-03. Forever's development target is modern WoW
`1.60.1` Beta x64. The operator additionally authorized build 70205 alongside
70170 for the bounded CASC read prototype. The complete extraction suite remains
the C++ 3.4.3 implementation. The Forever development branch also contains a
Rust WDC5 inspector, an optional Rust/CascLib local-read prototype, and a bounded
Rust DB2 decoder with 56 reviewed schemas (2026-10-11), an explicit batch CLI
and a v2 output verifier. Empty tables and supported unencrypted single-section
records have separate synthetic/local evidence in `docs/forever-rust-foundation.md`.
This is not full extraction: neither the full Rust-native replacement nor full
build-70170/70205 extraction compatibility is established.
The 2026-10-13 product v5 separately pins build 70338 to the 1,161-schema
`wowdbdefs-70338-v1` catalog from WoWDBDefs commit
`d6f50d4f351193e84226aa62a36faa0f58528afa`. V5 admits DB2 only and does not
transfer older-build acceptance for other components. Local esES evidence
extracts/verifies `TactKey` and `TactKeyLookup` (69 direct keys, 197 lookups);
the client-derived/public supplemental key set has 116 names. `Map` remains
`local_store_no_verified_encoding` with that set (one encrypted candidate for
file data ID 1349477 remains unverified). See `docs/forever-product.md`
and `docs/forever-completion.md`; full build-70338 extraction is not established.
The all-table 70338/esES survey acquired 1,078 of 1,161 files (29,213,383
bytes); strict row decoding yields 1,074 tables / 1,160,115 rows, and the
raw-text validator plus the exact three-table sparse-parent validator bring
product DB2 validation to all 1,078 acquired files. `SpellMissileMotion` and
the sparse-parent tables passed real v5 extraction, separate verification and
exact source-byte comparisons; strict row decoding still rejects the former,
and neither the sparse records nor parent associations are projected. The
zero-row appended-parent case also accepts `ExteriorComponentGroup` (216 bytes)
through separate v5 extraction and verification. Eighty-three files remain
encrypted candidates, so the full catalog plan remains incomplete. The latest
Battle.net Play click did not produce a `WowB.exe` process at the check.
The 2026-10-11 build-70205/esES acceptance validated 54 available tables against
the Python oracle/output verifier (141,594 decoded rows), four tables through
RustyCore's typed names loader, seven through its typed appearance loader, and
three through its item specialization loader. Eight tables are empty in that
client, including `ItemSpec` and `GemProperties`; their populated coverage is synthetic.
The five Birth schemas have synthetic coverage, including the complete typed
loader. Only four have complete local artifacts: `SkillLineAbility` fails with
`local_file_incomplete`. Its incomplete batch is rejected by the verifier;
the real Birth probe stops before invoking the typed loader. Full real Birth
acceptance remains blocked, and no available-prefix fallback is admitted.
All seven initialization schemas also have synthetic complete-loader evidence.
`PowerType` and `Movie` are complete local inputs; `Map` is
`local_file_incomplete` and blocks real typed initialization. Both incomplete
batches fail output verification; neither real typed loader executes during
the failing probes. An independent strict enUS attempt recovered neither file.
Four scalar spell dependency tables additionally match every ID and numeric
field through RustyCore's generic `Wdc4Reader` (270 rows, including 19 copies).
That four-table comparison does not invoke the 49-table `SpellRecords::load`
API. Synthetic comparisons
retain the generic reader's differences for copy chains, overwrites, source
zero and packed offsets; do not infer general copy/compression compatibility.
Typed `Cfg_Categories` acceptance is limited to ID/creation charset. Typed
acceptance covers `load` projections, without `finish` or SQL/hotfix overlays.
Parent lookup is optional for schemas with a parent; zero-section record
decoding requires complete primitive field metadata. See the recorded limits;
do not infer complete initialization, build-70170 or runtime compatibility.
The fixed target and issue #13 below describe the legacy suite/programme, not
an authorization to relabel its formats, metadata or acceptance as Forever.
Target-specific changes need versioned evidence and reader/output acceptance.

The explicit pinned metadata API now describes all 1,126 DB2 metadata
declarations, with synthetic value-shape coverage while preserving the 56
reviewed schemas and their hash gates. A separate diagnostic run and then an
explicit production v3 catalog batch accepted 21 additional local files /
5,302 rows against the Python oracle; the v3 schema/output verifier passes.
They did not run complete typed loaders or alter older manifests. The
78-file runtime preflight retains 30 `local_file_incomplete` results.
The six-file GT extraction/v1 verifier has real build-70205/esES evidence;
the subsequent v2 catalog run accepts all 20 source files (138,537 bytes),
22,082 exact f32 comparisons in 14 numeric tables, six raw-only files, and
both complete public RustyCore GT loaders for their six-file subset.
Default/all remains the six-file v1 plan. The camera component has complete
local evidence for ten raw camera files plus their source DB2 (26,962 bytes),
with independent discovery, exact pinned C++ bytes and v1 verification;
it does not parse M2 or establish waypoint/playback compatibility.
The pure Rust local-store API integrates explicit v7 indexes, authenticated
config/ENCODING/ROOT and bounded N/Z decoding. Its 59-request acceptance
matches 57 complete files / 528,633 bytes against pinned C++ artifacts and
rejects the two known incomplete inputs. Production Rust-local CLI acceptance
now passes five overlapping DB2/GT/camera plans and 61 artifact comparisons,
with DB2 v4, GT v3 and camera v2 profiles and offline verification. Native
remains default; unavailable native rejects before I/O, and Rust-local requires
explicit layouts and only permits downward file-budget overrides. The bounded sparse decoder accepts `ConversationLine` with
558 exact Rust/Python rows; no RustyCore sparse-loader acceptance is claimed.
The WDT/ADT, height/liquid projection and MHGT/MLIQ/MAPS foundation has 154
synthetic tests. Independent pinned C++ kernels match 47 height/area/hole
projections, 126 MHGT sections, 99 liquid projections and 311 MLIQ sections.
The typed MAPS assembler matches 380 synthetic complete files against an
independent layout and those C++ section kernels; all pass strict verification
and 54,340 height queries through RustyCore's unchanged GridMap API. This does
not execute the complete C++ ADT extractor or higher-level tile selection,
area/liquid/flight queries. Closed terrain DB2 source readers separately pass
89 positive and 36 negative synthetic cases and local LiquidType/LiquidMaterial
comparisons. Map remains incomplete; its selected null string pointers reject
explicitly instead of relying on the C++ consumer's undefined behavior.
The complete 1,126-table local survey decoded 1,023 artifacts and 719,466
rows against the Python oracle; 103 inputs remain explicit failures. Its frozen
binaries predate the separate sparse/text-budget changes, and failed batches
remain failed. The pure `conversion::convert_adt` API now composes a complete
supplied ADT with bounded context, liquid lookups, MFBO and one shared packing
option; its 20 additional synthetic tests pass. That integrated path now matches
248 complete synthetic outputs across two runs against the original pinned
C++ parser and ConvertADT, with strict verification and 35,464 exact GridMap
height queries; the dense run reaches the exact 202,112-byte MAPS maximum.
Twenty-two malformed/policy cases reject only through the Rust caller; no
native malformed-input safety or rejection parity is inferred. Real terrain
acquisition and full runtime acceptance remain separate gates. Follow the full component
gates and retained reports in `docs/forever-completion.md`; none of these
additions establishes full extraction, geometry or runtime compatibility.

Terrain dependency planning now has 22 passing synthetic tests for full-map,
all-map and explicit tile selections followed by sequential WDT expansion;
the planner itself performs no acquisition. A separate local terrain runner now
loads Map/LiquidMaterial/LiquidObject/LiquidType, then complete WDT/root ADTs,
converts MAPS and sends provisional tile/list outputs to a caller-owned sink.
Any present-tile failure rejects the whole selection. Tile subsets never emit
whole-map tile lists. The Linux QA example creates a new private output only
after successful conversion; it has no product manifest or resume policy.
Debug/release each pass 20 synthetic CLI cases, 20 existing-output guards and
three boundary/source guards. Each matches 48 MAPS and 24 tile lists with C++,
plus 6,864 exact queries through the actual RustyCore GridMap source. Native
CASC/DB2/WDT orchestration is not executed by that comparison. Workspace tests
pass 1,584 library tests and four example tests, with all-target Clippy; 46
terrain tests include the 22 preceding planner cases. One explicit corpus test
is ignored normally and executed separately in both profiles. The bounded real
two-tile attempt fails at the first Map read (`local_store_no_verified_encoding`),
with zero converted tiles, no output directory and no network attempts.
Complete real terrain, product publication and runtime acceptance remain gates;
details and retained reports are in docs/forever-terrain.md.
The pure `forever-vmap`
M2 collision parser/raw writer/verifier has 33 passing tests and 53 exact
synthetic outputs against original C++ coordinate conversion and writing.
That initial comparison did not execute `Model::open`. A subsequent complete
synthetic-input comparison executes 55 original `Model::open` calls through a
memory adapter, matching 53 raw files and two no-collision outcomes. It does
not execute the original assembler reader, placements, BIH or RustyCore
collision runtime. Raw INDX's
declared-u16/physical-u32 length discrepancy is preserved deliberately; do not
apply the M2-specific raw header rules to WMO. See `docs/forever-collision.md`.

Optional LocalStore name activation now exposes the separate conservative
`linux-ascii-stable-root-names-v1` capability. Thirty-two pure and fourteen
store tests pass; 135 synthetic cases / 3,468 queries match the original
C++ FileTree and name hash for the admitted profile. Real build-70205/esES
activation succeeds, but all 52 explicit candidate queries are absent in both
backends: this is negative evidence, not positive real named-file acquisition.
Session, native product bridge, CLI and manifest profiles remain FDID-only.
WMO borrowed root/group parsing and small-mode geometry projection have 27
tests, with strict framing/GFID order and checked offsets. Liquid mapping and
complete supplied-WMO raw conversion/verification add 13 and 19 tests. Native
comparison accepts 155 exact synthetic raw outputs and five matching
no-collision outcomes against original C++ parsing/writing. The raw reader
preserves WMO triangle counts and u32 indices; emitted liquid grids require
nonzero tiles and the assembler's matching height product. Pure WMO doodad
selection adds 19 tests; the bounded offline M2/WMO collector adds 33 tests,
including 796 native normalization vectors. It preserves owned source/doodad
metadata, rejects ambiguous output aliases and exposes no partial collection
after errors. Typed FDID/name routing is explicit; it does not reproduce the
original pseudo-name fallback or complete exporter startup sequence. Separate
placement and supplied-input VMap assembly APIs are described below; complete
real WMO/runtime acceptance remains pending.
Bounded build-70205/esES M2 acceptance matches 31 complete acquired files /
15,277,222 bytes with strict native CASC and 28 raw outputs / 27,100 bytes
plus three no-collision outcomes with original Model::open/writing. The
integrated collector reproduces all 31. Its 32-request plan rejects one
file_unavailable before output creation; no available-prefix fallback or
full-model-discovery claim is admitted. Private correlation fields, content
MD5s and exact output inventory are checked locally. This does not exercise
real WMO, placements, the original full exporter or collision runtime.
Pure direct MDDF/MODF placement projection and strict dir_bin encoding/reading
add 29 tests. Their 205 synthetic outputs / 15,710 bytes match original M2/WMO
projectors, independent wire calculations and original ModelSpawn read/write
roundtrips. IDs are caller-supplied; the original global allocator is not run.
This does not establish placement discovery, WMO doodad transforms, parent
traversal, spatial assembly or runtime compatibility.
The later object/ID/doodad increment adds 59 pure tests: complete ADT/WDT object
chunk readers, bounded serial ID allocation and one-doodad quaternion projection.
In both dev and release profiles, 573 synthetic doodad outputs / 31,894 bytes
match original ExtractSet and ModelSpawn read/write; 96,576 serial ID requests
match original GenerateUniqueObjectId. Native threaded/unordered order and
portable libm equality are not established. The Rust allocator additionally
rejects numeric collisions, wrap and excessive probes. Native QA retains two
original G3D implementation units externally with their notices, never in Git.
A pure collision placement bridge validates exact completed-model identities,
expands sorted references and returns all-or-error dir_bin batches. Its 29 tests
include four complete synthetic LocalStore-to-placement paths. It reserves the
ID memory ceiling conservatively and performs no parent-cache replay or I/O.
Real object/WMO discovery, parent traversal, BIH, assembled VMap and runtime
acceptance remain pending; these are not full extraction claims.
The later VMap Map projection retains WDT-zero rows and signed effective parents;
105 positive and 13 negative synthetic cases match Python. The graph/WDT planner
rejects duplicate/cyclic/missing/copy-only parent relationships and selects Obj0ADT
in explicit serial order. A persistent placement Session spans calls. Parent cache
replay matches original initFromCache on 124 synthetic cases / 11,144 records.
The local runner now joins WDT acquisition, global placements, own Obj0ADTs,
conversion and immediate-parent cache replay through a staging Sink; 20 synthetic
LocalStore integration tests pass. Requested read failures are fatal, empty own
ADTs block fallback, globals are not inherited and inherited tiles never populate
the child's cache. Cross-batch alias/deduplication and publication belong to the
caller. This does not execute the complete original exporter or accept real object
placements. Real Map remains incomplete; assembled VMap and runtime gates remain.
The pure BIH builder/codec/strict reader adds 27 tests. Both dev and release
comparisons match 420 synthetic outputs / 245,480 primitives / 5,545,784 bytes
against original construction and read/write roundtrips, including real depth65,
BVH2 and both absent-child forms. Empty qNaN bounds and dead infinity-marked
offsets are deliberate. The reader validates structure, not containment of
unseen geometry. That construction/storage comparison did not exercise query
traversal, VMap assembly or runtime loading; later increments below are separate.
Original G3D AABox/Vector3/g3dmath implementation units and all notices remain
external; sources and complete network traces are guarded in the retained reports.
The pure raw-to-VMO converter and geometry-aware reader add 22 tests. Both dev
and release match 251 complete synthetic `.vmo` outputs / 3,738,601 bytes
against original TileAssembler::convertRawFile and WorldModel read/write,
covering 823 groups, 205,233 vertices, 67,877 triangles and 114 liquids.
The reader binds mesh BIHs to triangles and group BIHs to declared group bounds;
it does not require group bounds to enclose vertices or canonical tree bytes.
Strict raw admission is retained; empty models and vertices-without-triangles
have separate reader-only evidence. This is supplied-model assembly, not map
assembly or real-model/runtime acceptance. Original sources, Boost archive,
synthetic provenance, binaries and complete network traces are guarded.
Transformed placement bounds and fresh single-map assembly add 16 and 21 tests.
Both dev and release match 274 bounds cases and 136 complete synthetic maps
against original calculateTransformedBound/readMapSpawns/convertMap, producing
62,006 exact map/tile/index files / 21,800,784 bytes per profile. Existing bounds
skip raw reads; missing bounds use raw group zero. First-ID-wins selection sorts
unsigned IDs, and tile indexes refer to that sequence rather than BIH permutation
positions. Own records precede parent records; parent-only tiles omit payloads.
Tile coordinates use f32 multiplication and truncation toward zero, within the
reviewed X0..32767/Y0..255 domain. No 0..63 clipping is added. Strict readers and
supplied-proof association checks do not authenticate the proof or execute
ancestor resolution, native MapTree runtime or RustyCore collision queries.
Forty-nine Rust-only negatives and two native existing-stage checks pass.
Full real acquisition and product integration remain pending. Native QA retains
complete byte/identity/inventory checks without
claiming crash durability for temporary outputs. Original source, build, binary,
corpus and network guards pass. That map increment passed 1258 library tests
(533 CASC, 274 DB2, 154 terrain, 297 VMap), two example tests and Clippy.
The pure GameObject list builder and complete borrowed codecs add 23 tests.
Both dev and release match 276 synthetic cases / 536 rows / 24,895 dtree bytes
against original public exportGameobjectModels, scanning 410,587 vertices and
6,709,056 cumulative raw bytes per profile. Bounds include every vertex in every
raw group, independent of declared bounds, triangles and liquids; complete raw
metadata validation still applies. Equal extrema retain the newest vertex bits.
Models resolve per row; the caller must enforce immutable same-name class/content
binding for a file inventory. Missing, malformed or vertex-empty models fail the
whole Rust build. Limits include 64 MiB per list/raw, existing stricter raw-reader
caps, 256 MiB cumulative raw visits and heap, and 128 million projection vertex
visits. Names are ASCII 1..499 without NUL in the codec; the Rust file QA caller
uses printable basenames up to 255 bytes. Exact-zero bounds serialize but native
GameObjectModel::initialize rejects them; no consumer, initialization or query
acceptance is established. That codec increment passed 1281
library tests (533 CASC, 274 DB2, 154 terrain, 320 VMap), two example tests and
Clippy. Source/build/binary/corpus/archive/network guards and 27 Rust-only
negatives pass; this does not establish complete extraction or runtime support.
The separate GameObjectDisplayInfo source adapter adds 19 tests and matches
50 synthetic files / 1,164 direct rows / 10 unreplayed copy pairs against original
DB2FileLoader in both dev and release. Physical field 1 is signed32 and cast to
u32 without changing bits (native lookup slot 7 includes ID plus six GeoBox
scalars). All nine fields/fourteen scalars validate; ignored GeoBox float bits
have no finiteness gate. Direct order, duplicate IDs/FDIDs, repaired IDs and zero
FDIDs remain in the snapshot; copies validate without a materialize operation.
QA-only filtering/naming yields 1,120 nonzero candidates; it performs no model
acquisition. The existing regular/minimal-empty profile, strict EOF and resource
caps remain. The 71,428-row scalar boundary and 100k-copy cases are Rust unit
evidence, not native boundary comparisons. That workspace passed 1300
library tests (533 CASC, 293 DB2, 154 terrain, 320 VMap), two examples and Clippy.
No original GameObject producer, CASC or runtime is executed by the DB2 comparison.
The subsequent bounded GameObject startup now connects complete DB2 reading,
first-four-byte classification and model conversion to both complete lists.
It uses explicit FDIDs, empty liquid lookups and the same verified source buffer;
cached typed models retain their original magic for later classification.
Zero FDIDs, textures, M2 NoCollision and WMO DoodadOnly are normal omissions.
Direct order and duplicates survive, copies are never replayed, and malformed or
incomplete dependencies are terminal. Context.with_lookup preserves the same
collector/cache/handles/counters; previous WMO raw is not reconverted.
Limits include 16 MiB DB2, 71,428 rows and 4,096 nonzero candidate requests,
including duplicates. Actual source and retained vector capacities are charged;
the decoder's 2 MiB + 32 * input-length reservation is a conservative admission
allowance, not an exact portable heap or RSS bound.
Dev/release each match 36 synthetic startup cases: 469 direct rows produce 127
listed rows, 46 raw files / 6,855 bytes and 9,720 bytes across both lists.
Original ExtractGameobjectModels, DB2 getters, cache, M2/WMO converters and dtree
export run over an authored memory inventory. Rust reads complete synthetic CASC
using explicit FDIDs/enUS/Contiguous/Header50893V2; native CASC routing equivalence
is not established. Seven Rust negatives and two exclusive-output guards pass
per profile, with unchanged inputs/sources/binaries and no network attempt.
The startup increment added 40 CASC tests and one DB2 test: its workspace passed
1,341 library tests (573 CASC, 294 DB2, 154 terrain, 320 VMap), two examples,
165 focused collision tests and all-target Clippy. That startup-only step's
native later-liquid check and Rust unit coverage did not by themselves establish
joint later-phase byte parity.
The QA example writes private outputs only after finish; it is not a product CLI
or atomic publication protocol. The older `collision::run::extract` API retains
its fresh collector per batch. The new consuming `collision::world::extract`
connects startup to authenticated Map, LiquidMaterial and LiquidType reads and
`run::extract_shared` on the same collector. Cached WMO raw, handles and all
cumulative counters survive lookup changes; one shared run is admitted per
collector and any failure poisons it. Map strings/rows, liquid vectors and graph
capacities remain charged until dropped before final finish. Text-bearing DB2s
reserve an additional 64 MiB cumulative-text allowance; this remains conservative
admission accounting, not exact allocator/RSS measurement. The shared QA example
stages bounded per-map `dir_bin` bytes and creates private output only after
whole success. The shared-world dev/release comparisons each pass 49 complete
synthetic cases: 43 listed rows, 82 RAW files / 13,537 bytes, 3,880 bytes across
both lists, and 79 per-map dir_bin files / 11,688 bytes / 176 placements. Fifteen
Rust negatives and two exclusivity guards pass per profile. Original startup,
Map/liquid loaders, ParsMapFiles, projectors, cache and dtree export execute with
Threads=1 against a memory inventory; Rust uses complete toy CASC. This closes
the synthetic joint later-phase byte comparison, not native CASC routing,
parallel/unordered scheduling or real-client acceptance. All source/build/binary/
input/Boost guards pass; each profile records 115 empty network traces,
98 exit-0 and 17 expected exit-4 processes. The workspace adds 37 CASC tests
(20 shared-run, two request-window, 15 world) and passes 1,378 library tests
(610 CASC, 294 DB2, 154 terrain, 320 VMap), two example tests, 202 focused
collision tests and all-target Clippy. Incomplete real Map/GameObject sources,
versioned product publication and full extraction/runtime acceptance remain
gates. See `docs/forever-collision.md`.
The subsequent `collision::assemble::extract(Startup, Limits)` consumes the same
world through a private placement stage and returns the complete final package.
Selected VMOs are the union of all pre-deduplication placement names and startup
list names; unused acquired dependencies are excluded. Output preserves nested
`<map>/<map>.vmtree`, `<map>/<map>_<x>_<y>.vmtile` and `.vmtileidx` names, with
VMOs and dtree at the root. Parent-only tiles retain child indexes and bind to
the first present payload in the actual effective-parent chain; a mismatch is
terminal, with no farther fallback. This differs from extractor cache traversal.
Limits only reduce 1 GiB logical memory, a 256 MiB staging reservation, 512 MiB
artifact bytes and 65,536 files, plus cumulative geometry, RAW, BIH, ancestor
and proof-work caps. Final extraction/data/topology capacities and caller-owned
store residency are charged separately without double counting; staging and
allocation overlap remain charged. The counters are not RSS or all CPU work.
The final debug/release profiles each match 53 complete synthetic cases:
650 final files / 56,019 bytes, 87 selected VMOs, 180 unique map spawns and
303 associations, including 27 parent-only tiles and one mixed tile. Original
startup/world processing and convertWorld2 execute against a memory inventory;
Rust reads complete toy CASC. Forty Rust-only negatives include 25 strict parent
association failures; two exclusivity guards pass. All guards pass, with 148
empty network traces per profile (106 exit-0, 42 expected exit-4). The workspace
adds 35 CASC tests and passes 1,413 library tests (645 CASC, 294 DB2, 154 terrain,
320 VMap), two examples, 237 focused collision tests and all-target Clippy.
Final report names/hashes are retained in docs/forever-collision.md; the earlier
1,378-test world evidence remains historical. Native CASC routing, original
parallel/unordered scheduling and runtime consumers are outside this evidence.
The private QA entry point writes final `vmaps/` artifacts only after successful
assembly and complete inventory preflight; it is not product publication.
At that assembly checkpoint RustyCore had only the LOS-provider interface.
The later checked terrain library below connects binary readers/queries;
the server still does not instantiate that capability.
Full real inputs, runtime acceptance, navigation and product publication remain
goal gates; this does not complete the extractor.
The pure VMap library now implements bounded model and instance ray queries:
`query::{Ray, Mode, Limits, Budget}` and
`query::model::{intersect, instance, Instance, Hit}`. Rays are finite, nonzero
and never normalized; maximum distance is a ray parameter and permits positive
infinity. Instance scales may be negative but must be finite, nonzero and have
finite reciprocals. Original cofactor-inverse, candidate-plane AABox, triangle
comparison and single-group bypass operations are preserved. Any-hit follows
traversal order; nearest-hit updates only on a strictly closer positive distance.
A cumulative budget only reduces 16 million node visits and 16 million triangle
tests, with 65 stack entries per nested tree and no query heap allocation.
Invalid transforms, exhausted budgets and executed unsafe infinity-marked tree
edges are errors, not misses. These are Rust work counters, not native counters,
all CPU operations or an RSS bound. The workspace passes 1,467 library tests
(645 CASC, 294 DB2, 154 terrain, 374 VMap), two example tests and all-target Clippy;
54 new VMap tests cover queries. Final debug/release each match 79 synthetic
cases / 14,416 queries against original WorldModel and ModelInstance consumers:
2,950 hits and 11,466 misses, 11,850 direct-model and 2,566 instance queries,
with exact result bits and no exclusions. Each profile also passes 14 Rust-only
negatives and two exclusivity guards, with 174 empty network traces (158 exit-0,
16 expected exit-4). Original WorldModel::readFile executes 79 times and spawn
reading 17 times per profile. Native query counters are not compared. The pinned
closure has 24 original TUs, including 16 G3D, with 124 inventory entries and
117 actual original dependency files plus the wrapper; no Boost is used. Build,
source, binary, input and trace guards pass; report hashes are retained in
`docs/forever-collision.md`. Both profiles use the same cases, with identical
case results/totals. Existing assembled-package and older reports remain
historical. No StaticMapTree/VMapManager package loading, filename/model
binding, RustyCore provider installation, area/liquid query, dynamic GameObject
state, real-client query or full runtime acceptance is implied.

The static package library now owns complete validated map trees, tiles/indexes,
exact-name shared VMOs and cached instance transforms. It provides world/internal
LOS, height and object-hit methods; Linux RootedSource anchors complete reads,
checks identities/EOF and hashes every read. Explicit verify_unchanged is
metadata-only and is not an atomic snapshot. Failed loads retain prior state;
observed input changes permanently invalidate the source/store. Repeated loads
append references; one tile unload releases all repeated references for that
tile. Parent binding always uses the child index and first present payload,
allowing only parent bit2 to differ from a known binding. Missing-model and
atomic-failure policy is stricter than native; failure-admission parity is not
claimed. Queries perform no I/O/reparse/allocation. Store capacities and source
metadata have separate downward-only limits documented in forever-collision.md.
The static-store checkpoint passed 1,558 library tests (645 CASC, 294 DB2, 154 terrain,
465 VMap), two example tests, 66 focused store tests and all-target Clippy.
Debug/release each match 75 synthetic static-manager cases/3,298 operations:
339 loads, 305 unloads and 2,654 world LOS/height/object-hit queries, with exact
state counts/result bits and 38,274 independent field checks. Fifty-eight Rust
negatives, two exclusivity guards and 210 empty traces pass per profile.
Original 25-TU native closure uses PERFORMANCE_PROFILING (logging, metrics and
ordinary Trinity assertions disabled); only reviewed complete positives run
after the identical Rust plan succeeds. Strict Rust failure/rollback behavior
is not native failure-admission parity. No malformed native execution is claimed.
The previous pure-query acceptance is rechecked on the owned-reader adapters;
real inputs, RustyCore provider installation, area/liquid/dynamic queries,
navigation and full product completion remain gates.

RustyCore's unpublished `forever-extractor-static-terrain` branch now composes
the actual GridMap reader and rooted StaticStore under an optional Linux
`forever-terrain` feature. A checked owner and wow-world facade supply static
height/LOS/object-hit and shared physical-tile leases with explicit cleanup.
Complete MAPS, primary/cosmetic topology and phase-resolved map IDs are supplied;
build 70170/70205 is declared, not authenticated. Queries do no I/O and cannot
turn missing coverage or source errors into clear LOS. Twenty-three focused
tests include 1,210 exact original C++ scalar height-selector cases; map/world/
data/database suites and workspace all-target compilation pass. General final
validation still fails inherited RustyCore architecture policy and the unchanged
extractor placement.rs formatting defect. This is source-hash-pinned synthetic
library acceptance, not real geometry, server activation or release dependency
acceptance. The server/managed-map lifecycle remains unwired; creation/world
entry stays paused. See docs/forever-collision.md and the integration runbook.

The pure `forever-navigation` input stage now projects checked MAPS into
solid/liquid geometry, explicit border/neighborhood selections and first-index
vertex compaction. Coordinates use filename row/column order, both 0..63.
NoHeight omits solid terrain; DarkWater and partial liquid repairs preserve the
original consumer behavior. Errors return no partial mesh. Downward ceilings are
five regions, 250,000 vertices, 500,000 triangles and 24 MiB logical capacity.
Debug/release each match 106 complete synthetic cases / 50,763,162 bytes against
original TerrainBuilder region/public-neighbor loading and cleanVertices, with
2,948,213 vertices and 1,246,502 triangles; 107 empty network traces per profile.
Twenty-one focused tests bring workspace library acceptance to 1,605, with four
example tests and all-target Clippy. The two ignored corpus tests have separate
explicit acceptance. No VMap geometry loading, ancestor fallback, real input,
Recast/Detour generation, MMap serialization or pathfinding runtime is established.
See docs/forever-navigation.md for exact scope, limits, reports and open gates.

Navigation now also appends complete supplied VMO/placement geometry to a terrain
prefix using copy-only accessors on the existing checked VMap Instance transform.
The previous constructor/query implementation remains unchanged. M2 winding
reverses; rectangular WMO liquids preserve their original indexing and retain
unknown/DarkWater types as area zero. Model liquids ignore the terrain skip flag,
matching the pinned loadVMapModel consumer. The sorted borrowed LiquidTypes table
must come from direct rows with last-ID-wins, without DB2 copy replay; banks >=31
reject the native signed-shift undefined domain. Off-mesh selection retains exact
target/order/duplicates and permutes endpoints without mirroring. Models/groups
are capped at 4,096/65,536 plus the preceding mesh ceilings; the consumed prefix
and replacement capacity are charged together. Connections have a separate
65,536-record / 2 MiB ceiling. All limits only reduce; caller input residency and
allocator overhead remain outside these logical budgets. Both profiles match
97 synthetic cases / 3,951,732 bytes against original consumers, with 239 model/
placement reads, 336 groups, nine terrain prefixes and 67,552 connections.
Previous terrain case arrays stay identical in both profiles; 410 empty network
traces cover both corpora. Navigation now passes 41 tests; workspace libraries
pass 1,625, four examples and all-target Clippy. Three ignored corpora retain
separate explicit evidence. Actual model-name/placement binding, selected map
inventory, parent/path-only filtering, real acquisition, Recast/Detour generation,
MMap output and runtime routes remain gates. This is not complete navigation.

The initial Rust Recast stage now classifies/rasterizes solids, applies the
three ordered walkability filters, rasterizes liquids and builds compact-cell
connections. Explicit grid/agent inputs do not select original map/subtile
configuration. It preserves 16-bit heights and Forever's merge-before-expansion
area rule; numeric, layer and capacity failures return no partial field.
Debug/release each match 162 synthetic cases / 2,628,564 bytes against original
Recast, including six intermediate fields per case and 37 composed API cases.
The Rust adaptation retains the original Zlib notice and dated modification
headers; unchanged native sources and their notices remain external. No new
Cargo dependency was added. Twenty-three new tests bring navigation to 64 and
workspace libraries to 1,648, with four examples and all-target Clippy. All
326 runtime network traces are empty. Budgets separately cap grid cells at
1,048,576, arena slots at 2,000,000, raster-call vertices/triangles at
2,000,000/1,000,000, heap capacity at 128 MiB and cumulative charged work at
128 million. Caller inputs and allocator overhead are excluded. More than
255 active spans per column, reachable layer >=63 and quantized lower height
65535 reject; native malformed/admission parity is not claimed. That checkpoint
did not include erosion or distance fields; their subsequent evidence follows.

Compact preparation now consumes the field through original-order erosion,
median area filtering and blurred distance generation. Geometry and connections
remain unchanged while areas may become null; distance boundaries use equal
areas, including null equality. Radius 0..127 is admitted; larger values reject
native threshold-byte wrap. The graph retains its inherited capacity/work limits,
charging scratch capacity and cumulative traversal. DistanceField binds the
immutable graph to its distances, exposing the pre-blur maximum separately.
Debug/release each match 164 cases / 65,069,060 bytes, with 634 compact snapshots,
531,071 compact spans and 69 composed calls; radius saturation and distance 512
have native evidence. The 162 earlier heightfield case arrays remain identical
in both profiles. Slopes::default is corrected to the executed native 55/55,
while the prior corpus explicitly selects 70/55. Seventeen new tests bring
navigation to 81 and workspace libraries to 1,665; four examples and Clippy pass.
All 656 runtime network traces are empty. Subsequent watershed evidence follows.

DistanceField::build_regions now implements the original watershed buckets,
staged expansion, flood, border paints, adjacency/floors, component filtering,
merging and ordered remapping. It preserves native empty IDs in the reported
maximum and exposes nonfatal overlap IDs explicitly. The native comparison
verifies public warning counts; overlap-vector IDs have separate synthetic
internal evidence. Both profiles match 191 cases / 13,870,280 bytes, with
162,781 compact spans, 114,038 ordinary-region spans, 18,897 border spans and
two nonzero warnings. Three paired cases exercise threshold-dependent merges.
Region counters reaching the border bit and adjacency walks unfinished at the
native loop guard reject without partial results. Existing capacity/work limits
carry through all buffers and traversals; growth charges old/new capacities.
Thirteen added tests bring navigation to 94 and workspace libraries to 1,678,
with four examples and Clippy. The 164/162 compact/heightfield case arrays remain
identical in both profiles; all 1,040 runtime network traces are empty. Region
adjacency walks are not the later rcBuildContours geometry API; that separate
increment follows. See docs/forever-navigation.md for exact evidence.

Regions::build_contours now traces raw corners, simplifies with native f32
deviation, subdivides explicit wall/area edges and preserves flags, padding and
ordered hole joins. Merged holes retain raw arrays and metadata with empty
simplified arrays. It preserves the pinned hole-ordinal diagonal index only
when the slot is initialized; uninitialized or overflowing scratch, incomplete
walks and unresolved joins reject. Encounter-order sort ties have evidence for
the pinned Linux profile, not general qsort/Windows compatibility. Numeric
admission requires finite error and square, edge length <=46340 and padding
that fits both dimensions. All stages retain the inherited capacity/work caps.
Both profiles match 155 cases / 5,896,408 bytes: 152 complete supplied-span
pipelines plus three explicitly supplied single-region cases joining 2, 3 and
8 holes. The latter establish contour behavior, not watershed generation of
those labels. The corpus includes 633 contour entries, 4,970 simplified and
27,528 raw vertices, with 19 merged hole slots. Fourteen new tests bring
navigation to 108 and workspace libraries to 1,692, plus four examples and
Clippy. The prior 191/164/162 region/compact/heightfield arrays remain identical
in both profiles; all 1,352 runtime network traces are empty. The subsequent
polygon increment follows; the full Rust extractor goal remains open.

ContourSet::build_mesh now implements original ordered ear clipping (including
the loose fallback), two-height-unit vertex welding, convex polygon merges,
border-vertex removal/repair, mixed-region metadata, adjacency and portals.
The explicit polygon width is 3..=6, matching the pinned Detour ceiling; flags
remain zero as in rcBuildPolyMesh. It retains the contour set and graph for
later detail construction. Native total input vertices >=65534 reject; Rust
also rejects polygon/edge indices colliding with portal/null flags, incomplete
triangulation and disconnected removal boundaries. Existing heap/work caps
carry through scratch and result storage. This is supplied-contour component
evidence, not complete TileBuilder or safe routing for arbitrary geometry.
Both profiles match 652 cases / 688,088 bytes, covering 16,258 vertices, 9,952
polygons, 1,442 portal edges, 18,530 linked edges and 79 mixed-region polygons.
Four additional reversed-outline cases return native partial-triangulation
warnings and are rejected by Rust. The prior 155 contour outputs are reused at
four polygon widths; nine additional synthetic shapes cover removal, mixed
regions/areas, welding and malformed contours. Seventeen added tests bring
navigation to 125 and workspace libraries to 1,709, plus four examples and
Clippy. All 155/191/164/162 prior contour/region/compact/heightfield arrays remain
identical in both profiles, with 2,666 empty network traces. Detail construction
and merging are recorded below; Detour/MMap output, complete real inputs and
usable routes remain required.

PolyMesh::build_detail now retains the original polygon mesh and builds native
height patches, edge samples, hull triangulation, jittered interior refinement,
Delaunay rebuilds and boundary flags. World vertices preserve the extra y cell
height. The explicit sample distance must be positive and finite; error must
be nonnegative with a finite square. Original dangling-face recovery uses the
same swap-removal order and exposes its warning count. Missing heights,
unreachable center seeds, invalid numeric domains and capacity exhaustion
reject without partial output. The inherited heap/work caps cover scratch and
results; each detail polygon admits at most 127 vertices and 255 triangles.
Debug/release match 149 cases / 6,477,240 bytes, including 613 submeshes, 6,637
vertices and 6,736 triangles. Eight cases explicitly override region metadata
to exercise center seeding; this does not establish watershed generation of
those labels. One dense case matches all output and six native dangling-face
warnings, without claiming safe routing. Sixteen new tests bring navigation
to 141 and workspace libraries to 1,725, plus four examples and Clippy. All
656/155/191/164/162 preceding case arrays remain unchanged in both profiles;
2,966 runtime network traces are empty. This is synthetic supplied-span
component evidence, not complete TileBuilder, real navmesh or full extractor
acceptance. See docs/forever-navigation.md for exact scope and retained reports.

DetailMesh::into_tile_mesh moves the paired polygon/detail arrays and releases
the compact graph and contours. TileMesh::merge now reproduces original ordered
polygon/detail merging: rounded x/z shifts, two-unit height welding, unchanged
region/area/flag metadata, exterior portals, rebuilt adjacency, descriptor base
offsets and unchanged detail coordinates/indices. Native merged maxpolys,
borderSize and maxEdgeError remain zero; they are not reconstructed metadata.
Inputs must share cell sizes, vertical origin and polygon width. Coordinate
wrap and marker collisions reject. MergeLimits admits at most 4,096 subtiles,
128 MiB of combined input/scratch/result capacities and 128-million merge work
units. Prior stage work and detail recovery counts are retained separately as
provenance; a merge does not inherit one subtile's work allowance for all inputs.
Debug/release match 330 cases / 1,665,448 bytes, including 3,319 supplied meshes,
8,504 welded vertices, 5,635 polygons/submeshes, 43,465 detail vertices and
38,820 triangles. The corpus reuses all 149 prior detail outputs individually
and in translated 2x2 groups. Four authored 625-square grids use target widths
40/80 in both input orders; each yields 676 vertices, 100 exterior portals and
2,400 reciprocal links. These supplied grids do not establish complete native
TileBuilder configuration/rasterization or real source acquisition. Eighteen
new tests bring navigation to 159 and workspace libraries to 1,743 plus four
examples and Clippy. All 149/656/155/191/164/162 earlier case arrays remain
unchanged in both profiles; 3,628 runtime network traces are empty. The later
Detour evidence below does not complete real inputs or full navigation.

The pure detour::build API now emits explicit little-endian Detour 7 tile
payloads for the 64-bit-reference ABI from paired TileMesh geometry. It preserves
polygon/portal encoding, compressed detail arrays, off-mesh classification and
height culling, link capacity and optional detail-based BV trees. Forever flag
projection rejects undefined negative shifts; Preserve mode retains flags.
BV equal-key ordering matches the current Linux native closure, without a
Windows qsort claim. Native u16 detail-cursor wrapping/overwrite and one-based
neighbor marker collisions are preserved and counted explicitly; native loading
of those diagnostic cases does not establish valid routes. Policy ceilings are
65,536 input connections, 64 MiB output, 128 MiB owned heap and 128-million work
units; borrowed source residency is separate. Nineteen new tests bring navigation
to 178 and workspace libraries to 1,762 plus four examples and Clippy.
Debug/release each match 728 exact payloads / 18,533,660 bytes and 40 native
empty-input rejections. All 330 previous merge outputs are reused with BV on/off.
Original Detour loads 728 and queries 149 cases: 147 complete, two expected
partial paths. Eight supplied 625-grid variants produce 49-polygon routes;
directed gap cases preserve one-way/bidirectional reachability. RustyCore's
unchanged public add_tile/remove_tile and nearest/path/straight APIs reproduce
all 728 loads and 149 query projections. The supplied MmapTileBlob truthfully
declares version 16, but add_tile reads only data: this is raw-payload evidence,
not acceptance of its legacy MMap 15 parser or a Forever container. Successful
status detail bits are dropped by that wrapper; returned data and destination
reachability are compared. All 330/149/656/155/191/164/162 prior case arrays remain
identical, with 5,894 empty runtime network traces. See docs/forever-navigation.md.
The later container evidence below is separate from this raw-payload checkpoint.

The mmap module now writes and strictly reads Forever version 16 global files
(40-byte header plus 44-byte OffMeshData records) and tiles (20-byte header plus
unchanged Detour 7 payload). Global output filters on map ID while retaining
input order, duplicates, all raw off-mesh bits and original coordinate axes.
The native maxPolys signed-minimum sentinel is preserved. Headers are explicit
little endian; readers reject wrong versions, missing/trailing bytes, invalid
parameters, wrong-map records, noncanonical tile flags/padding and inconsistent
Detour block lengths. They borrow inputs and establish framing, not topology or
arbitrary-input FFI safety. Off-mesh numeric/coordinate admission remains with
selection/Detour; raw records can contain nonfinite values. File/path helpers
use Forever's mmaps/{map:04}_{row:02}_{column:02}.mmtile separators. Parameters
are explicit; original parent/tile-inventory derivation is not implemented here.
Policy ceilings are 65,536 supplied records and 64 MiB + 20 bytes per file/owned
buffer; borrowed residency and runtime allocation are separate. Sixteen tests
bring navigation to 194 and workspace libraries to 1,778 plus four examples.
Debug/release each match 762 global files / 3,054,248 bytes / 68,722 selected
records and 728 tile files / 18,548,220 bytes against original native structs.
The native wrapper initializes original Detour from every emitted global and
loads/removes all tiles; it does not execute full MapBuilder/MMapManager.
The new strict readers feed unchanged actual RustyCore public Detour APIs:
728 loads/removals and 149 exact query projections, with 147 complete paths and
two expected partial paths. Its legacy parser explicitly still rejects v16;
no relabelling or runtime bootstrap installation occurs. All 768 preceding
Detour case arrays remain identical in both profiles. Clippy and scoped checks
pass, with 3,792 empty runtime network traces for this increment. See
docs/forever-navigation.md. Complete TileBuilder configuration, real source
inventory/acquisition, product orchestration and high-level runtime routing
remain required; the full extractor goal stays active.

The tilebuilder module now derives target configuration, bounds and all 625
ordered padded grids from supplied geometry. It composes every Recast stage,
merging and pristine Detour generation with a whole-operation heap/work budget.
Map 562 changes radius after border calculation; map 48 changes ch after detail
error calculation. Caller-selected complete unique ancestor tile inventories
produce global parameters; parent selection itself remains external. Any failed
subtile aborts the operation; native continue-on-failure partial builds are not
accepted. Debug/release match 107 configurations and 23 full supplied-geometry
builds against original buildMoveMapTile, producing 22 pristine payloads and
one empty result. Actual RustyCore public APIs reproduce 11 complete paths,
one partial path and ten absent-nearest errors; these negatives remain explicit.
Both profiles retain the same case data and source hashes. Fourteen focused tests and workspace Clippy pass (1,792 library tests plus four
examples; navigation 208). The earlier MMap 762-global/728-tile case arrays
remain identical in both profiles; 1,765 runtime network traces are empty.

A new exact-output gate was found by running original saveMoveMapTileToFile:
it calls navMesh.addTile before fwrite. This mutates polygon/link arrays and can
snap off-mesh endpoints; all 22 emitted original files differ from a header plus
the pristine payload. The focused flat-tile probe records 18,047 differing bytes
in a 103,912-byte payload. Do not claim the current mmap::encode_tile output is
the complete original producer file, even when runtime load/query data agrees.
Each ordinary original worker creates a fresh navmesh per tile; this fact is
relevant to deterministic initial salt/index state. The new
Data::prepare_for_save / tilebuilder::Data::into_saved path now ports fresh
index-0/salt-1 addTile state in pure Rust, including free/internal links,
128-candidate nearest projection, detail height/boundary fallback and local
off-mesh start/end connections. mmap::encode_saved_tile accepts its consumed
SavedData type; encode_tile remains the pristine codec. It reuses the byte
allocation with fixed stack scratch and a downward 128-million-work limit.
Builder detail-wrap and neighbor-marker diagnostics reject before mutation.
Debug/release each compare 750 cases: 747 exact saved payloads / 10,916,236
bytes, three diagnostic rejections, and all 22 original TileBuilder final files
exact. Strict MMap 16 readers and unchanged RustyCore public APIs load/remove
747; 171 queries reproduce 158 complete paths, three partial paths and ten
expected absent-nearest errors. Ten new tests bring navigation to 218 and
workspace libraries to 1,802 plus four examples; Clippy passes. This is bounded
supplied-geometry offline producer evidence, not arbitrary-input safety,
multi-tile runtime state, complete product orchestration or real/world acceptance.
See docs/forever-navigation.md for versioned reports. The full goal stays active.

The common Linux `forever_casc::package` stage and `forever-package verify`
implement artifact-integrity v1 with explicit context fingerprints, selected
component seals, receipts, bounded hashes, namespace closure and an incomplete
marker. This is not semantic/client/runtime acceptance. Seal only after the
corresponding producer returns complete. The final manifest stays v1. Newly
initialized internal state v2 permits explicit
same-context `Run::resume` after full preflight, retaining the incomplete marker.
Every retained unsealed artifact must be re-emitted before its component seals;
verified published component seals may skip finished producers. Existing complete
packages remain immutable; incomplete legacy v1 is not migrated. Supply every
client/reference root as a protected input. Three synthetic packages per
debug/release profile preserve 18 previously accepted navigation files /
1,433,160 bytes, and two 1,024-file inventories have identical manifests.
This increment reuses earlier native/reader evidence; it does not execute those
consumers again. State-v2 restart acceptance adds 31 focused recovery tests,
16 inventory and six navigation SIGKILL recoveries, mandatory retained-file
replay coverage and legacy complete-v1 verification. Same-context resume does
not checkpoint unfinished computation or supply a unified product driver.
See `docs/forever-package.md`.

The Linux `forever-extractor` product v1 now connects all six existing Rust
producers through canonical explicit TSV plans and inspect/extract/resume/verify.
It preserves final package v1/internal state v2. Context fingerprints bind the
canonical plan, loaded executable and versioned logical ROOT/ENCODING collection;
the last is not physical archive availability or a full archive snapshot. Every
read remains complete and content-checked. DB2 is catalog-backed complete decoding;
GT retains 14 numeric/six raw-only files; cameras remain opaque raw acquisition.
Navigation requires selected DB2 Map/LiquidType, terrain all and collision; no
external partial inventory or offmesh input is silently used. Complete empty Map
worlds admit the pure empty navigation plan for All only. Verified finished
components skip; unfinished producers rerun and replay retained artifacts.
Product verification adds exact DB2/GT/camera sets, explicit map/tile selections
and bounded intrinsic format checks through a shared-lock rooted callback API,
with final state/namespace revalidation. It does not prove full geometry inventory,
VMap associations, Detour topology or runtime compatibility. Debug/release each
pass 2,030 Rust tests, 72 contract checks and 17 synthetic CLI scenarios, including
six actual SIGKILL recoveries across profiles. One-tile six-component packages
retain 31 files/141,786 bytes/profile. Bounded real build-70205/esES extraction
matches 33 prior accepted DB2/GT/camera artifacts/193,794 bytes; incomplete Map
still rejects with no payloads. No new native/runtime consumer execution,
publication, Windows distribution or full extraction is claimed. See
`docs/forever-product.md` and retained `product-20261011T142606Z` base/supplement
reports. Other component gates remain open.

V1-v3 retain the `pinned-metadata-v1` DB2 schema identity. Product v4 binds
build-70205 plans to the exact `wowdbdefs-70205-v1` catalog and includes that
choice in the canonical plan fingerprint. A real 1,024-table v4 DB2 product
run acquired and separately verified 15,104,473 bytes; all per-file names,
sizes and SHA-256 values match the previous legacy-profile package. Its files
have 542 zero-section and 482 one-section headers, with no multi-section input,
so this does not establish real product routing through the new regular-section
path. The package remains a DB2 acquisition/verification result, not full-client
extraction, typed-loader or runtime acceptance. See the v4 contract and the
private `output-current` package under `accepted1024-v4-20261012`.

The v4 reader also has a separate exact-catalog profile for the three locally
available high-volume tables `ManifestInterfaceData`, `ModelFileData`, and
`WMOMinimapTexture`. Its limits are 160,000 direct records, 100,000 copies,
160,000 schema-declared parent entries, 1,250,000 retained scalar values,
16 MiB per file, and 64 MiB cumulative decoded text; generic reader and v1-v3
limits remain unchanged. A fresh 1,072-table build-70205/esES product batch
passed separate verification at 28,513,222 bytes; all 1,069 prior artifact
hashes match and the only additions are those three tables. Its plan and
inventory hashes and private output path are recorded in
`docs/forever-completion.md`. This remains DB2 product acceptance, not typed
loader, full-client, geometry, runtime, or full-extractor acceptance.

Do not trust an extractor because it builds or finishes. TrinityCoreLegacy output plus
RustyCore reader/runtime acceptance is the compatibility authority.

### Navigation source and inventory acceptance (2026-10-11)

The numeric Map source projection and supplied-descriptor navigation planner now
preserve original direct-record order, last-ID-wins assignment and effective
parent selection (negative ParentMapID uses CosmeticParentMapID); copies are
validated without replay. The planner unions terrain/VMap tiles, retains empty
entries, applies original filters and derives global parameters from the ultimate
ancestor's own inventory. Explicit map selection overrides filters. Complete
source graphs, tile-list framing/builds and ancestor inventories are required;
missing/cyclic topology and nonempty outputs with empty roots reject.
Debug/release each match 82 synthetic packages and 140 global files against the
pinned original DB2 getters and MapBuilder discovery/global construction.
Strict global decoding feeds unchanged RustyCore initialization and 3,500 exact
coordinate queries. Navigation passes 233 tests, with 299 DB2 tests and Clippy.
This is supplied-descriptor planning; it does not discover/authenticate a real
filesystem inventory or load selected source geometry. No real client was read
for this increment. The existing RustyCore 28-byte global parameter parser
accepts a 40-byte MMap 16 header as misplaced parameters; use the strict versioned
reader. The separately checked legacy tile parser rejects version 16.
The checked static store also exposes allocation-free active-model borrows in
original primitive-slot order. Navigation consumes cached transforms/owned VMO
groups, and its tile adapter loads then unloads the requested tile even on
projection failure. Path-only loading is mandatory; other active tiles remain
visible and one unload removes all references to the requested tile. Strict
source failures stay errors. Debug/release each match 154 synthetic packages /
1,507 operations against original VMapManager/TerrainBuilder, including 356
actual loadVMap calls. The older 97-case supplied-model regression is unchanged.
Navigation now passes 239 tests and VMap 467; no real acquisition or runtime
activation is established by this model bridge.
Terrain navigation loading now selects independently for each center/neighbor
through the validated effective-parent chain. Genuine absence permits fallback;
present flat/triangle-empty centers suppress neighbors, while corrupt/read/change
errors reject. The Linux rooted MAPS source hashes complete files, checks root/
file identities and bounds transfer/metadata capacity. Plan retains its build
for strict MAPS verification. Debug/release each match actual public C++ loadMap
for 110 synthetic cases / 217,721,658 bytes, including depth64 and both builds.
Twenty-five new tests include a 1,024-node/5,120-read boundary. Navigation now
passes 264 tests; the 82-case inventory arrays are unchanged. This supplies
terrain selection/loading, without authenticating a complete real inventory or
joining the complete source-to-TileBuilder/product/runtime pipeline.
The next navigation increment joins one selected tile's immutable MAPS/VMap
sources, compaction, explicit offmesh connections, all 625 subtiles, fresh Detour
save mutation and MMap 16 framing. Direct LiquidType reduction keeps the last
direct ID, including zero, and ignores DB2 copies. Inventory retains separate
terrain/collision promises; optional VMap absence never admits present partial
packages. The pipeline requires an exclusive store with the same effective
parent graph and path-only model policy, and releases target instances even on
projection failure. Debug/release each match nine complete synthetic scenarios:
seven final MMap files / 452,012 bytes and two empty outcomes. Original public
buildTile executes behind an explicit fresh-tile selection gate. Current
RustyCore public Detour APIs accept all seven/profile through a strict Forever
adapter: one complete path, five partial paths and one absent-nearest error
match original queries/profile. The legacy MMap parser still rejects version16.
Nineteen added tests bring navigation to 278 and VMap to 472; workspace libraries
pass 1,872 plus four examples and Clippy. Strict store regression retains all
75 case arrays; inventory retains all 82 outputs and semantic/work statistics,
with 1,024 additional heap bytes per discovered map for component bitsets.
This is a supplied single-tile pipeline. Full real acquisition/inventory, original
DB2 startup/full-map orchestration, product manifests/resume/distribution and
world/runtime acceptance remain open; the full extractor is not complete.
Linux navigation package discovery now enumerates canonical four-digit map
names and 0..63 tile names from held maps/vmaps roots. It applies the same source
filters before list reads/child traversal, verifies complete tile lists and
retains their hashes plus observed directory/file identities. Opening proves
inventory/identity admission, not unconsumed model/tile body completeness.
Package.run_tile binds the plan between full inventory verifications and fresh
rooted terrain/store contexts; observed mutation permanently poisons it.
Debug/release each reproduce 82 inventories / 140 globals / 20,244 inventory
bytes and 174 admitted tile-list hashes against original MapBuilder. Nine
package-bound scenarios retain all seven final files / 452,012 bytes, every
pipeline statistic and the existing RustyCore Detour comparisons. Fifteen new
tests bring navigation to 293; workspace libraries pass 1,887 plus four examples,
with Clippy and 200 empty traces. The canonical profile rejects native filename
aliases/malformed packages rather than claiming general filename parity.
Verification observes metadata/absence and is not an atomic snapshot or full
content rehash. Per-tile full-inventory verification has cost proportional to
observed entries; scalable full-map/product orchestration remains separate.
Complete real startup/acquisition, manifests/resume/distribution and world/runtime
acceptance remain open; the Forever Rust extractor is not complete.
See docs/forever-navigation.md for limits, reports and remaining product gates.

The sequential Linux navigation runner now consumes complete Map source records,
rooted inventory and explicit liquid/connection inputs. All/map/tile selections
emit deterministic provisional globals and tile/empty outcomes; only a returned
Completed admits the selection. Two full inventory verifications surround each
batch. Requested artifact/directory identities additionally bind every provider
read to the original sorted enumeration. Fresh contexts bound per-tile residency;
observed mutations permanently poison the package. Both profiles match
12 synthetic packages / 15 global files / 22 selected tiles against original MapBuilder discovery/globals
and original public fresh TileBuilder calls per scheduled tile. They retain
20 final files / 1,176,088 bytes, two empty outcomes, and the unchanged RustyCore
single-tile Detour query adapter. All nine preceding pipeline statistics/final
outputs are identical. Twenty-three focused tests bring navigation to 316;
workspace libraries pass 1,910 plus four examples and Clippy. There are 110
empty runtime network traces. This supplies synthetic sequential full-selection
execution; it does not run original worker threads, establish multi-tile query
linkage, repair real acquisition, or provide product manifests/resume/publication.
Complete real startup, product/distribution and world/runtime gates remain open.

Strict global/tile adapters now load multiple final tiles together through the
original pinned Detour and unchanged public RustyCore APIs. Complete authored
continuous-plane packages generate 14 exact final files / 1,433,000 bytes and
four original global files in debug/release. Both profiles' files pass 33 explicit
world/lifecycle scenarios and 1,248 query records/profile, including 11 required
cross-tile positive scenarios and 187 complete cross-tile paths in the fully
loaded states/profile. Both load orders and parent/child overlays are exercised.
Duplicate coordinates, stale references, removal/reload and empty worlds match;
one synthetic four-position selection exceeds its original three-slot root
capacity and explicitly matches OUT_OF_MEMORY in both engines. No capacity is
silently enlarged. Three focused fixture tests bring navigation to 319 and
workspace libraries to 1,913 plus four examples, with clean Clippy; three separate
standalone adapter tests and Clippy pass. There are 196 empty runtime network
traces. Public successful detail status flags are not exposed by RustyCore and
are not claimed. This is bounded explicit synthetic multi-tile acceptance,
without original MMapManager source/fallback execution, gameplay bootstrap,
real acquisition, product manifests/resume/distribution or full-world evidence.
The full Forever Rust extractor remains incomplete.


### Explicit supplied-key library scope (2026-10-11)

`keys::Keyring`, `blte::decode_with_keys`, `archive_record::decode_span_with_keys`
and `LocalStore::open_with_keys` form a separate bounded Salsa20/128-bit opt-in
API. The default store, acquisition profiles and product-v1 CLI retain N/Z.
Keys are provided directly by the caller: no discovery, downloads, built-in
key table or key logging. Complete CKey checks are mandatory for encrypted
results; resident key capacity and decrypted scratch count against limits.
Forty focused synthetic tests include encrypted ENCODING/ROOT and incomplete
input rejection. Original pinned CascDecrypt additionally supplies 272 synthetic
cases/544 calls, matched by 488 public Rust BLTE objects per debug/release
profile; this is decryption wire evidence, without native CASC routing. No actual client keys are inspected, and no missing real
input recovery or full extraction/runtime compatibility is established.
See `docs/forever-local-casc.md` and its licensing closure.

The separate product-v2 contract admits explicit `--keys` only with canonical
`decryption=provided-salsa20-v1`, ordered immediately after ROOT in its TSV
plan. V1 bytes/defaults and existing component acquisition profiles stay N/Z.
V2 client inspect/extract/resume require a regular bounded key file; plan-only
inspection and output verification require none. Verification forbids the
option. No key/path/count/keyset hash enters plans, contexts or manifests.
The key source is protected from output creation/resume; no discovery,
built-in lookup, download or limit increase is authorized. A different
explicit set may recover the same selected complete CKey on resume without
changing logical source identity; sealed components remain verified/skipped.
This does not establish actual real encrypted acquisition, recover the
known incomplete real inputs, or complete the extractor/runtime gates.
See `contracts/forever-product-contract-v2.json` and `docs/forever-product.md`.
V2 acceptance adds 18 Rust tests and 20 synthetic CLI cases/profile; the
workspace passes 2,088 Rust tests/profile, 76 contracts and Clippy. Sixteen
SIGKILL interruptions yield 14 recoveries and two expected protected-key-source
refusals; both real 33-artifact v1/v2 regressions pass. The real
v2 run supplies only an authored dummy key over already accepted N/Z inputs;
it establishes no real encrypted-data compatibility or missing-input recovery.


## Part 2 — later-section checkpoints


### Windows read foundation and CI source (2026-10-11)

`forever-platform` is original dependency-free code for the separate
`forever-windows-read-ntfs-v1` read-only profile, not an enabled Windows product
backend. Its scoped Win32 FFI borrows std File handles; directory access must
include FILE_LIST_DIRECTORY (attribute-only opens do not fix sharing). Keep
full file snapshots, held ancestor identities and permanent invalidation; do
not replace these with length/mtime checks. Real Windows/NTFS, reparse/junction,
private DACL, publication/durability and executable identity acceptance remain
open. The synthetic CI source now tests the whole workspace on Linux and
Windows, including unsupported-output guards; it has not been run on hosted
CI or published. The Linux bundle's current mandatory source profile is
`forever-seven-crate-windows-navigation-readers-source-v7` inside the v1 envelope; older
bundles retain their own frozen verifier. See the completion
checklist and Windows profile contract for the precise evidence and limits.

The historical Windows-foundation closeout records 2,093 Linux tests/profile and 924
Windows GNU tests/profile under Wine, with 22/2 explicit ignored tests/profile
respectively; five separate metadata CLI cases also pass. Wine is preliminary,
and its opaque/detached trace markers do not prove exit of every descendant.
The seven-crate Linux source package preserves the prior exact product binary,
37 CLI scenarios and 33 real DB2/GT/camera outputs. Source CI remains unexecuted
on GitHub. Preserve these scope limits when integrating the new read leases.

CASC admission/LocalStore and explicit product input reads now consume Windows
leases. This does not include generic component manifest reads, metadata
snapshots or verifiers. DB2/GT/camera output creation and publication explicitly
reject Windows before I/O; the complete product remains disabled there. The
first integrated Wine batch failed with false `InputChanged` during concurrent
sibling changes. Object-only ancestor acquisition now ignores timestamp changes;
full final-file/directory snapshots and permanent poison remain strict. The
case-insensitive index fixture is corrected without weakening duplicate-generation
selection. Failed batches and diagnostics remain retained. The subsequent complete
Wine replay passed its runtime tests, then failed Windows Clippy; two cfg-only
source fixes and the later consumer closeout supersede that source-check failure.

`windows-consumer-closeout-20261011T180333Z.json` is accepted and terminal for
synthetic read-consumer checks, with 910 source files unchanged during the run.
Debug/release each pass 2,093 Linux tests (22 ignored, 40 targets) and 1,885
Windows GNU tests under Wine (18 ignored, 40 executables). All-target workspace
Clippy passes for Linux and Windows; 125 contract and 49 packaging checks pass.
Per Windows profile, 37 exactly SHA256-identical executables reuse validated prior
binary/log/trace evidence and three changed executables run afresh. Windows-side
TMP/TEMP settings are verified with an actual std::env::temp_dir probe.

AF_UNIX-only seccomp is enforced. Filtered network traces describe observed
calls; denied attempts may be absent and must not be reported as never attempted.
Natural exit and absence of foreground-server launchers do not prove individual
exit of every Wine descendant. Actual Windows/NTFS, reparse, private DACL,
publication/durability and executable identity gates remain open. This closeout
adds no real-client acceptance, Linux bundle or hosted CI result; the complete
Windows product and full extractor remain unaccepted.

The corrected Linux consumer v3 bundle separately reproduces the `ca528b69...`
binary across two builds and a moved-source rebuild. Its later bounded-real
supplement `distribution-v3-bounded-real-20261011T180333Z.json` (SHA256
`89a1a05a7acb41043a77875389d7194f1e9a10e293d0e4e1ce67e1854748685b`)
accepts 33 DB2/GT/camera artifacts / 193,794 bytes with that binary. Keep this
evidence tied to v3; no v4 package has been built or accepted by these results.

The separate `forever-windows-producer-seal-v1` API now captures an actual
volatile 64-byte main-module seal and measures its payload start RVA, then
binds protected complete file bytes through an original strict unsigned x64
PE32+ verifier. The offline `tools/seal_forever_windows.py` creates an exclusive
new sealed artifact; supplied tool payload/RVA values establish artifact
integrity only. Neither tool nor helper enables the Windows product. Preserve
the actual measured RVA, complete canonical hash and final identity recheck;
do not substitute disk-derived evidence or a pathname-only identity. Static
loader-metadata checks are not complete loader/startup-behavior validation.
Source profile v4 mandates the API, FFI, verifier, helper example, sealer,
tests, contract and documentation without changing the seven-crate/nine-package
dependency graph. The integrated candidate passes 139 contract and 94 distribution
checks (53 packaging, 41 sealer); these do not build a v4 package or prove actual
Windows/NTFS behavior. See docs/forever-windows-producer.md for exact scope.

The corrected production helper separately has accepted preliminary Wine
execution: 37 Rust tests/profile, 41 Python cases, Windows all-target Clippy and
six sealed/unsealed/tampered helper cases across debug/release. Measured payload
RVAs are 5,009,408/2,412,544. Preserve the final-control-check closeout/report
hashes recorded in the producer doc and distinguish this from actual
Windows/NTFS, an enabled product or a built v4 bundle. Filtered traces describe
observed calls, not all denied attempts or every descendant's individual exit.


The later canonical producer closeout freezes 921 sources and passes 2,130 Linux
and 1,925 Wine tests/profile (22/20 ignored, 41 targets/executables), workspace
Clippy on both targets, 139 contract and 94 distribution checks. Each Wine
profile validates 24 exact executable reuses and 17 fresh executables. The
accepted Linux v4 bundle is `ab2649ea...`, binary `42f1ed4f...`; its later bounded
real supplement accepts 33 DB2/GT/camera records / 193,794 bytes. Exact report
hashes and retained chronology are in docs/forever-completion.md. These supersede
pending-status checkpoints without relabeling older v3 or failed reports.

Source v5 adds mandatory Windows VMap read adapter/EOF source, pure key-free BLTE
framing and fixed metadata-only required-route diagnostics with tests/contracts/
docs. Only the Windows-local forever-vmap -> forever-platform edge is new; keep
seven crates, nine lock packages and the two exact registry archives. The routes
doc is copied byte-identically to docs/forever-required-routes.md; do not admit
generic crate Markdown. VMap's 28 Wine cases/profile are preliminary. The initial
routes handoff is superseded after an archive filename-format defect. Corrected
decimal naming now shares acquisition construction and passes 88 Linux tests per
profile, Linux/Windows Clippy and cross-build; Wine route runtime remains pending. Do not compose a route-byte adapter implicitly, expose
keys/routes/payload bytes or infer plaintext/key-only sufficiency from framing.
The isolated v5 composition is not a built bundle, complete payload diagnostic,
actual Windows/NTFS acceptance, enabled Windows product or publication authorization.


The corrected real route metadata QA is accepted/terminal in
required-route-live-20261011T1901Z-attempt2.json (SHA256
83b4ad2ba3a939207f194dc3b1f287b6307c33cffcb304dc500b9abfd7ad6ec1).
Map, SkillLineAbility and GameObjectDisplayInfo each have one Routed candidate
whose checked span FitsObservedLength. Payload/ciphertext remain NotInspected;
no requested archive-span read, framing, keys or content acceptance occurs.
Do not infer complete bytes or that only a key is missing. The first harness
attempt failed before client execution; preserve it. The route design doc is
retained byte-exact from before this QA; the completion doc records later scope.
The union has 935 sources/518 selected package sources and passes 156 contracts
plus 97 distribution checks; this is not a v5 build or full runtime acceptance.


Source v6 (`forever-seven-crate-windows-vmap-required-framing-source-v6`)
mandates the separate fixed-three-input complete-span key-free framing adapter,
its 23 synthetic cases, contract/static tests and qualified acceptance companion.
Keep the exact seven imported paths, including the byte-exact pre-live
implementation doc; the companion records later accepted Linux observations.
The v5 canonical source merge has 935 sources and is accepted, but neither this
increment nor that merge builds a new bundle. Seven crates, nine packages, two
registry archives and the v5 VMap-to-platform edge remain unchanged. Preserve
historical v4/v5 contract JSON.

Current build 70205/esES key-free acquisition reports encrypted 1 each for Map,
SkillLineAbility and GameObjectDisplayInfo, with missing/incomplete/corrupt/
unsupported 0 and `local_store_no_verified_encoding`; no decoded input succeeds.
The separate complete-span framing run accepts three `Complete(FramedMd5)`
candidates, 15 frames / 6 Z / 9 E / 15 MD5. See
`docs/forever-required-framing-acceptance.md` for full report hashes and limits.
Earlier `local_file_incomplete` outcomes are retained historical attempts, not
the current acquisition category. Typed-loader/full real geometry/runtime
acceptance remains pending; do not relabel failed batches.

The 4096-frame ceiling is per candidate BLTE, with independent 256 KiB total
record and 64/192 candidate ceilings. Preserve complete reads, 30-byte prelude
removal, nine-byte prefix-only scope, all frame MD5 checks and final store/file
guards on success/error. Do not infer full EKey/CKey, Z interior, E inner or
ciphertext interior, plaintext or key-only sufficiency. No keys, raw assets,
repair, network, CLI enablement, actual Windows/NTFS or publication is added.
Filtered runtime trace observations do not prove absence of denied attempts
or individual exit of every descendant.

### Navigation source integration and complete spell-reader QA (2026-10-12)

The current mandatory corresponding-source profile is
`forever-seven-crate-windows-navigation-readers-source-v7`. Its canonical merge
adds ten files and changes seventeen existing files, retaining 952 source files,
the branch/HEAD/index and all 925 unrelated source files. The exact nine-package
graph adds only the Windows-local navigation-to-platform edge relative to v6.
The isolated integrated source passes 2,225 tests across 41 targets per Linux
debug/release profile (22 ignored), Linux/GNU-Windows all-target Clippy and both
GNU-Windows compilation profiles. All 171 Forever source-contract/state and 104
distribution/sealer checks pass. These are source checks, not a new bundle or
actual Windows/NTFS acceptance. The older 112-case Wine semantic result retains
its rejected overall/network evidence, including 40 unknown syscall bodies and
783 denied nonlocal attempts; do not relabel it.

The separate external `rustycore-spell49-reader-check` now calls the unchanged
public `SpellRecords::load` with `Complete` for all 49 tables. Five populated
synthetic worlds per debug/release profile match every one of the 469 public row
fields, including arrays, raw integer/f32 bits and localized/raw text: 784 rows,
45,946 projection bytes and 148,168 input bytes per profile. The authored wire
values independently match Python. Copies, chains, overwrites and zero/missing
copy sources are explicit. Three probe unit tests per profile, tool Clippy and
eight expected negative calls pass; two existing RustyCore dependency warnings
remain. All 23 final traces contain no network calls; five contain only signal
annotations. No integration implementation is changed.
This accepts standard unencrypted regular single-section files with complete
column widths. Earlier zero-column-BitSize fixtures pass extractor decoding but
are rejected by RustyCore at its first inline-ID table; preserve this separate
reader-admission difference and every earlier failed report. Complete real spell
inputs, physical-variant coverage, finish/SQL/hotfix/gameplay and full extraction
remain unproven. Exact reports and limits are in docs/forever-completion.md.

### Private spooled collision source integration (2026-10-12)

The optional Linux collision library now provides immutable disk-backed model
payloads, row-wise GameObject list construction, spooled placement/shared-run
consumers and an authenticated world owner. The same collector, model handles,
cache flags and cumulative counters survive startup and Map/liquid preparation.
The owned Sink is precharged before preparation; failed paths destroy it before
rechecking both source and spool. Completed startup data and validated topology
remain charged through subsequent RAW reloads. The resident product driver,
formats, CLI and v7 corresponding-source profile retain their contracts.

The exact source union passes 2,391 synthetic tests across 41 targets per Linux
debug/release profile (22 ignored), Linux/GNU-Windows all-target Clippy, both
GNU-Windows compilation profiles, 171 source/state contracts and 104
distribution/sealer checks. The scoped world step passes 387 collision tests
per profile, including 19 new tests compared with the resident Rust world.
This adds no new original C++ or real-client acceptance. Separate hosted
Windows debug CI exposed checkout/fixture defects; their corrections retain
the original mutation assertions and require their own executed CI result.

WDT and parent-cache inventories remain resident. The 4,096 cumulative source
read ceiling and current same-mount private-spool policy remain explicit; this
is not scalable whole-world execution. Disk-backed inventories, selected
VMO/map assembly, product publication/resume integration, real mandatory DB2
and complete model inputs, runtime activation and reproducible Linux/Windows
distribution remain completion gates. See
docs/forever-collision-spooled-world.md and docs/forever-completion.md.

### Typed private collision inventory acceptance (2026-10-12)

The optional Linux `collision::inventory_spool` owner stores supplied complete
WDTs and normalized own-tile caches in an empty private Spool. Typed keys bind
map/FDID or map/cell associations; private ordinals never escape. Empty own
caches remain present. Caller-declared acquisition/provenance, the original
planner/cache codecs, downward limits and same-mount policy are preserved.
Protected source directories are object-identity anchors, not authenticated
membership/content snapshots. All observed failures poison the inventory;
callback causes survive independent guard failures.

Attempt 3 passes 25 focused and 412 complete collision tests per Linux profile,
CASC library/test Clippy, three formatting checks, 171 source/state contracts
and 104 distribution/sealer checks. Exact hashes and retained failed fixture
history are in docs/forever-collision-inventory-spool.md. The new owner is not
wired into world extraction; its WDT and cache collections remain resident.
Whole-world budgets, cross-volume support, final assembly, product/runtime and
real mandatory inputs remain completion gates.

Separately, hosted Rust run 38189148916 at 9e97d48 passes Linux debug/release
and Windows debug (2,116 tests, 41 targets, 20 ignored on Windows). This is
synthetic hosted execution of the preceding source, not acceptance of the new
Linux-only owner, actual-client NTFS behavior or Windows product publication.

### Authenticated disk-inventory world (2026-10-12)

The optional Linux `collision::run::inventory` now acquires complete WDT/own
Obj0ADT inputs through the established model collector and stores WDT/cache
bodies in disjoint private typed inventories. Sorted parent-key range lookup
retains x/y order, empty-own barriers and lazy inactive-parent failure without
per-absent-cell repository checks. The consuming `world::inventory` joins the
same closed Map/liquid preparation and validated topology to that runner.

Its explicit downward-only combined logical ceiling is 2 GiB: the established
collector ceiling plus both complete inventory heap ceilings, admitted before
DB2 I/O. Each inventory must fit the existing 256 MiB component cap. Owned
Sink/IDs/source/parser allocations remain in the collector; exact Sink precharge
transfers without a gap or double reservation. Returned cache bytes have a
separate pre-I/O output allowance. Data/topology remain retained through RAW
reloads. These are conservative reservations, not RSS or all CPU operations.
The actual owned Sink drops before all independent final source/model/WDT/cache
guards; typed causes survive observed changes.

The preceding runner passes 26 focused and 438 full collision cases per Linux
profile. Final world source passes 25 complete-world and 26 public-runner cases
per profile, CASC library/test Clippy, four scoped formatting checks, 171
source/state contracts and 104 distribution/sealer checks. Full 438-case scope
belongs to the preceding source; no final whole-workspace result is inferred.
All comparisons here use authored toy CASC against unchanged resident Rust;
no new native or real-client acceptance is added. Exact reports and preserved
interrupted/failed fixture history are in docs/forever-collision-disk-run.md and
docs/forever-collision-disk-world.md.

Resident/spooled v1 APIs and the product driver remain supported. The final
product still uses resident assembly. Scalable read/disk/reload policies,
cross-volume support, selected VMO/map/proof disk staging, product integration,
complete real inputs, runtime activation and distribution remain gates.
Hosted CI 38191467007 separately passes Linux debug/release and Windows debug
at preceding canonical 26f037d (2,116 Windows tests, 41 targets, 20 ignored).
That hosted result predates this source increment.

### Authenticated placement disk stage (2026-10-12)

The optional Linux `collision::assemble::staged` phase consumes the authenticated
startup and disk world through a private borrowed Sink; callers cannot supply
placements or forge a completed stage. Immutable RCEPLC1 envelopes bind map,
original map, global/tile coordinates, replay flag, callback sequence, record
count and complete extent. Empty successful callbacks and every duplicate ID /
pre-deduplication model name survive. Sorted compact descriptors reload exactly
one complete map in global-then-x/y order. Immediate-parent context validation
uses the closed topology; final first-present-ancestor proofs remain separate.

A full stage heap reservation is partitioned from the original combined world
ceiling before acquisition. The collector ceiling only decreases and survives
finish, preventing later RAW reloads from reusing that reservation. Descriptor
replacement overlap, complete map output, largest envelope reload and declared
callback allowance are admitted independently. This remains conservative
logical accounting, not RSS or all CPU work. Callback captures and rejected
values drop before final model/stage guards, preserving typed causes. All
upfront failures also check the actual source and all independent repositories.

Exact final source passes 28 focused and 491 complete collision tests per Linux
debug/release profile, CASC library/test Clippy, four scoped format checks, 171
source/state contracts and 104 distribution/sealer checks, with eight strict
IPC-only traces. Comparisons use authored toy CASC against the unchanged
resident Rust world; no new native or real-client claim is made. Full local
workspace/Wine checks and a new distribution bundle are not claimed here.
Exact hashes and retained fixture/checker failure history are in
`docs/forever-collision-placement-stage.md`.

This is an intermediate library owner, not a final VMap package or product mode.
The product driver remains resident. Selected-model VMO conversion, per-map
final artifacts/ancestor proofs on disk, scalable explicit read/disk/reload
policies, cross-volume support, publication/resume, complete real mandatory
inputs, runtime and reproducible distribution remain completion gates.
Preceding canonical 3629e8d passes hosted Rust/C++ CI independently, including
2,116 Windows debug tests across 41 targets (20 ignored); that result predates
this Linux source increment. The full extractor goal remains active.

### Selected VMO private disk preparation (2026-10-12)

The optional Linux `collision::assemble::staged::models::prepare` consumes the
actual closed placement/world owner and a fresh private Spool. Its exact-name
union includes every placement before ID deduplication plus every successful
startup TempList row; unused acquired dependencies are excluded. All selected
RAW geometry/bounds are scanned before the first conversion/write. Each complete
verified RAW is then converted individually, written under a bound RCEVMO1
envelope and dropped. Reload validates exact source identity/name/class, complete
VMO structure and M2 group bounds. Native VMAP_4.E bytes remain unchanged.

The ledger retains recorded store residency, exact compact/repository/Data and
topology, the full placement reservation, twice the archive descriptor ceiling,
a fixed guard allowance and actual catalog capacity. RAW/conversion/reader and
declared callback overlap are admitted before I/O. New crate-private completed
RAW access subtracts conversion allowance from the existing downward collector
budget without removing Data/topology charges. These remain logical admission
counters, not allocator/RSS or all CPU work. Typed callback causes survive;
uninvoked captures, buffers/readers and rejected successful values drop before
independent RAW, placement and VMO guards. All prior production bodies remain
byte-exact apart from the new module export and added private helper methods.

Final source passes 21 new VMO and 28 affected parent placement tests per Linux
debug/release profile, CASC library/test Clippy, four scoped formatting checks,
171 source/state and 104 distribution/sealer checks, with eight strict IPC-only
traces. The parent 491-case full collision acceptance remains a separate source
checkpoint. No new full-collision/workspace/Wine, original C++ or real-client
result is inferred. Tests use authored toy CASC versus resident Rust assembly;
only their five-repository fixture lifetime is bounded by a test-only mutex.
Exact hashes and retained failed attempts are in docs/forever-collision-vmo-stage.md.

This is selected-model preparation, not a final map/proof package or product
mode. Original same-mount/read/disk/reload v1 limits and the v7 corresponding-source
graph remain unchanged. Final per-map artifacts/first-present-ancestor proof
resolution on disk, scalable explicit policies, cross-volume, product publication /
resume, complete real inputs, runtime and reproducible distribution remain gates.
Preceding canonical 8596820 independently passes hosted Rust/C++ CI, including
2,116 Windows debug tests / 41 targets / 20 ignored, before this increment.
The full extractor goal remains active.


### Closed map/proof disk package (2026-10-12)

The optional Linux `collision::assemble::staged::package` consumes the actual
Prepared world/model owner and creates a complete private artifact inventory.
RCEPKG1 binds map/effective parent, complete tree/ordered proof and sorted tile
payload/index spans. Complete own associations are checked; parent-only tiles
retain child indexes and bind to the first present payload in the actual
effective-parent chain. A present mismatch is terminal. One map build, or one
copied child plus one borrowed ancestor, remains active. Metadata enumeration
performs no body I/O; visitation reads each selected VMO and map once.

The downward 2 GiB logical ledger retains recorded store/compact/Data/topology,
full placement reservation, VMO catalog and actual map/tile capacities, with
source/builder/callback overlap and the smaller package cap constraining older
VMO readers. Validation scans, ancestor and BIH work are explicitly bounded;
these are not RSS or all CPU counters. Typed errors retain independent guards
after callback/value destruction. Finished owners verify private bodies and
recorded client facts, not a live-client atomic snapshot; product integration
must retain and recheck its LocalStore before final Run completion.

Final source passes 39 package and 21 affected VMO cases per Linux debug/release
profile, CASC library/test Clippy, four scoped formatting checks, 171 source/state
and 104 distribution/sealer cases, with eight strict IPC-only traces. The 16-map
logical streaming case and 25 exact Association negatives are separately scoped
from complete toy-CASC versus resident Rust byte comparisons. No new native /
real-client, final full-workspace or full-collision local execution is claimed.
Exact hashes and retained failed attempts are in docs/forever-collision-map-package.md.
Preceding 6f731b4 passes hosted Rust/C++ CI, including Linux 2,516 tests/profile
and Windows debug 2,116 tests across 41 targets; that result predates this step.

The product remains resident. Existing same-mount/source/read/disk/reload v1
ceilings and the v7 corresponding-source profile remain unchanged. Scalable
versioned policies, cross-volume support, publication/resume, mandatory encrypted
real inputs, real geometry/runtime and distribution remain goal gates. No full
extractor completion, server activation, merge or release is claimed.


### Explicit captured-volume collision storage (2026-10-12)

Linux Spool now has an explicit `Profile::CapturedVolumesV2` capability through
`create_with_profile`; original `create` always keeps `SameMountV1`. V2 permits
separately captured source/private-output mounts. Every source/key/output
ancestor retains its own held/named object identity and mount ID; output root /
records remain bound to the captured destination mount. All original path,
private-parent, alias, exclusive-write, metadata/hash/EOF, sticky failure and
independent final guards remain exact. No mounts/copies/relocation occur.
All protected inputs still require explicit caller declaration; directory
identity does not authenticate membership or a live-client atomic snapshot.

All resource ceilings stay downward-only at their original v1 maxima. Final
source passes 40 Spool (nine new) and 39 closed-package tests per Linux profile,
plus an explicitly executed second-filesystem corpus per profile: four complete
toy-CASC packages match resident Rust bytes/inventory/facts and one nearer-parent
Association fails exactly. All six repositories use v2; default v1 rejects before
namespace creation. Clippy, three scoped format checks, 171 source/state and 104
distribution/sealer checks pass with ten strict IPC-only traces. Exact evidence
and the retained initial unused-argument Clippy failure are in
docs/forever-collision-captured-volumes.md.

The preceding 2fe8cfb passes hosted Rust/C++ CI with Linux 2,555 tests/profile and
Windows debug 2,116; observed result-summary counts differ and are recorded in
the companion. No final full-workspace/full-collision local, new native/client,
product activation or release claim is added. Scalable versioned cumulative
limits, product disk/publication/resume integration, mandatory encrypted real
inputs, geometry/runtime and distribution remain gates. The product/default
CLI and v7 corresponding-source profile retain their contracts.


### Explicit collision cumulative resource policies (2026-10-12)

The optional Linux library now carries `resources::Profile::DiskWorldV1` through
all six actual private spool owners. Default `BoundedV1` ceilings remain exact;
64-bit opt-in raises only declared cumulative source/read/request/model, disk /
record/reload, placement/model/package and repeated-row list work capacities.
Mixed policies and upward overrides reject before the relevant acquisition or
output. Per-file/parser/format, complete-input, component heap/overlap and combined
2 GiB logical ceilings remain. Counters are not RSS or every CPU operation.

GNU/Linux x64 Rust 1.98 debug/release each pass the complete 1,204 ordinary CASC
inventory plus two explicit ignored corpora, 20 pure streaming tests, 171 source /
state contracts and 104 distribution/sealer checks; Linux/GNU-Windows library /
test Clippy and scoped formatting pass. The 4,100-row repeated-model corpus has
1,612,694,000 RAW visit bytes and 134,352,900 vertex visits, without 4,100 distinct
model acquisition. Four complete second-filesystem toy-CASC packages match the
resident Rust bytes/inventory; one exact nearer-parent Association rejects.
All 203 final raw traces, source/tool inventories and exact terminal service
observations pass independent review. Prior partial/failed/cancelled validation
remains retained and unaccepted. Scope, caps and hashes are in
`docs/forever-collision-disk-resources.md`.

This is synthetic library source acceptance, not a final whole-workspace, new
native/client, Windows runtime or full-world throughput result. The current
file-per-record backend retains prior-record scans; the separate private append
candidate is not integrated into the product. Resident product/default CLI and
v7 corresponding-source profile remain. Physical-disk preflight, scalable product
publication/resume, encrypted mandatory complete inputs, geometry/runtime and
reproducible distribution remain gates. The full extractor is not complete.


## Linux private collision archive source profile v8 (2026-10-12)

The current mandatory corresponding-source profile is
`forever-seven-crate-linux-collision-leased-archive-source-v8`. GNU/Linux x86_64
write leases protect one private append archive per owner. All six actual
RAW/WDT/cache/placement/VMO/map owners bind the same backend, volume and resource
policies. FileSetV1 remains default. Complete framing/digests, source/namespace /
mount guards and terminal poisoning remain. Geometric descriptors and constant
archive guard counts do not claim whole-world linear work or throughput.

The disk-profile cache parser allowance is reduced to 64 MiB in the inventory
and world runner; no memory ceiling is raised. Metadata-only fixtures
force distinct UNIX timestamps. Production reader behavior is unchanged.
The complete captured root plus helper reservation is admitted before archive
creation; a downward-budget regression retains only the empty private namespace.

Frozen executable/test source passes 2,599 ordinary tests across 41 targets per
Linux debug/release profile (26 ignored), four explicitly executed ignored
corpora per profile, 180 contracts and 108 distribution/sealer checks. Workspace
all-target Linux/GNU-Windows Clippy, both Windows compile profiles and scoped
formatting pass. Each 4,097-record corpus performs 20,485 archive guards with
bounded steady FDs. Four complete six-owner M2/WMO/parent packages match 27
resident-Rust artifacts / 2,684 bytes; one exact terminal nearer-parent
Association is checked, also on a second filesystem. All 27 command traces,
immutable source/tools and live terminal observations pass independent review.
Earlier failed reports remain retained and rejected.

Seven crates, nine packages and two exact registry archives remain. A Linux-local
CASC-to-platform edge and 28 mandatory source paths enter v8. Historical v7
contracts/import pins retain their scope. No new bundle/rebuild, Windows runtime,
native/client/runtime or product acceptance is established. The product still
uses resident assembly. Physical-disk preflight, publication/resume integration,
encrypted mandatory complete inputs, real geometry/runtime and full distribution
remain gates. The extractor is not complete. See
`docs/forever-collision-leased-archive.md` for hashes and retained history.


## Explicit product collision disk source profile v9 (2026-10-12)

The mandatory corresponding-source profile is now
`forever-seven-crate-linux-product-collision-disk-source-v9`. It adds the explicit
product plan v3 parser, Linux GNU x86_64 borrowed-directory space observation,
guarded disk driver, CLI integration, synthetic checks, contract and scope
documentation. Seven crates, nine lock packages and two registry archives remain;
the extractor additionally has a local Linux platform edge. Historical v7/v8
profiles and their frozen verifiers retain their original claims.

The new plan selects `linux-leased-append-disk-world-v1`, seven downward byte
budgets and an explicit `--scratch` for extract/resume. Six fresh private leased
append owners finish the checked package before common product collision writes.
Unfinished collision resume uses a new scratch namespace; no archive adoption or
cleanup is implied. Physical preflight aggregates same-device allowances, but is
not an atomic reservation or capacity guarantee. Common Run live capacity is
reserved without raising conversion memory ceilings. Resident v1/v2 stays default.

Executable validation passes 2,643 ordinary Linux tests per debug/release
profile (41 targets, 26 ignored), four explicit ignored corpora per profile,
49 existing CLI cases per profile, all-target Linux/GNU-Windows Clippy, both
GNU-Windows compile profiles and scoped formatting. Final source association
reruns 187 contract and 112 distribution/sealer checks plus one added
cross-volume CLI case per profile against the exact full-run product binaries.
All Rust/Cargo and existing CLI-test source is unchanged from the full-run freeze.
This is synthetic GNU/Linux product/source acceptance; no new bundle,
real-client/native acceptance, Windows product or RustyCore runtime acceptance
is claimed. Complete encrypted inputs, real geometry, runtime/server integration
and reproducible distribution remain gates. The extractor is not complete. See
`docs/forever-product-disk.md` and the versioned disk contract.


## Accepted Linux v9 bundle of b692ed3 — 2026-10-12

A subsequent terminal run closes the bounded Linux reproducibility gate for
commit `b692ed3eb189f790dbf79609f8cd0958411ffac6`, source freeze
`495d58c7ab7345b5c65461d235c66bb1efd7c3bc772aa8e3872c5b5d179f8358`.
Two fresh builds produce identical archives/manifests/binaries; a moved-source
offline rebuild reproduces the binary. All 50 shipped v1/v2/v3 synthetic CLI
cases pass, with 129 retained actual CLI traces and 33 complete package contexts
bound to the shipped binary. The outer Python CLI harness is not syscall traced.
Archive SHA-256 is
`a99989e79e956822fb80d19668890096e6b1879093eac71ecf82e7d3606f91ab`;
independent terminal review SHA-256 is
`53b660e03bed16187bf4580e1921fc18ba7587e49a89300ac7d085dd61336d5e`.
Complete hashes, runtime dependencies, resource observations and qualified scope
are recorded in `docs/forever-product-disk.md` under this same heading.

This is acceptance of the frozen `b692ed3` bundle. Its contract flags
`bundle_built=false`, `validation.v9_reproducible_bundle_accepted=false` and the
pending distribution record retain their preceding checkpoint values. The later
documentation commit is not rebuilt and replaces no accepted archive bytes.
Historical source profiles and reports retain their original scope. Real complete
inputs/geometry, full-world resources, RustyCore runtime and complete Windows
product/distribution acceptance remain gates. The extractor is not complete.


## Windows private-output native foundation acceptance — 2026-10-12

The separate `forever-windows-private-output-v1` foundation has bounded ordinary
synthetic native Windows x86_64/fixed local NTFS acceptance for functional commit
`a220596da8a29f9f3a867dc7f2bd016d01cd3558`. [CI run 38254527798, attempt 1](https://github.com/alseif0x/rustycore-extractors/actions/runs/38254527798)
and [Windows job 114829043981](https://github.com/alseif0x/rustycore-extractors/actions/runs/38254527798/job/114829043981)
pass on Windows Server 2022, OS `10.0.20348.0`. Both focused debug/release
inventories contain exactly fourteen passing cases, zero failures and zero
ignored cases. Windows workspace debug has 2,151 passing / 21 ignored tests;
Linux debug/release each have 2,643 passing / 26 ignored tests, with 41 workspace
result summaries per job and zero failures.

The independent PowerShell oracle checks persisted directory/file owner and
protected single non-inheriting FullControl ALLOW DACL after the root and parent
leases close. Its live path probe is diagnostic only. The child removes only its
own `PSModulePath`; diagnostics admit two numeric codes, never raw output, SID
or fixture paths. Ordinary impersonation rejection and permanent poison pass;
the DACL restore helper is test-only and production guards remain strict.

The actual checkout merge `8a208b5d01c06dccea92f82cb5cca5822eb13a45` has the same
Git tree `5014b5f12020fc5324c6d4deca1d2335fa9077b4` as the functional commit.
Compile6 source freeze is
`1de7e5ae036d61f5fbabea51fdf2a152486a6622cd9ba6381b0958fc900479cf`
(1,023 files). Accepted terminal native review SHA-256 is
`353c2a48b8094eb4d2dbc5ba42bcc7fd61b505117cf3484f715edb60a757afda`.
The later documentation commit is not rebuilt or tested by this run and creates
no new binary or bundle. Frozen contract native/hosted false flags, pending
status and earlier oracle description retain their authored checkpoint;
the later report binds execution to actual functional source and persisted scope.
See `docs/forever-windows-output.md` for exact evidence and retained failed runs.

Privileged reparse remains ignored. Windows driver, package protocol, recovery,
directory-entry/crash durability and complete product/distribution acceptance
remain open, as do real complete inputs/geometry and RustyCore runtime/server
activation. The Linux v9 source profile, accepted b692ed3 bundle and hardlink
recovery protocol retain their own scopes. No global runner/harness/oracle
network exclusion is established. The extractor is not complete.


## Explicit Windows membership source candidate — 2026-10-12

The separate `forever-windows-private-membership-v1` capability exposes
`output::membership::verify_membership(&PrivateRoot, Limits)` for a complete
observed pass over all owned directories. Root/parent/security guards and full
transient directory snapshots bracket exact observed-name/type/FileId matching.
Unknown, missing, duplicate or mismatched entries fail and observed failures
permanently poison; no unknown directory is adopted or traversed. The original
identity/security `verify_unchanged` and mutations do not auto-enumerate.

Global downward limits are 128 directories, 512 admitted/decoded records
including dots, and 640 queries. A charged lookahead at the record cap can reach
EOF; extra data fails without decoding and poisons. The fixed class-38 buffer is
640 bytes, aligned to eight. Complete observed membership is not an atomic
snapshot or detection of every transient concurrent change, directory write
exclusion, same-SID isolation or a publication/recovery protocol.

This paragraph records the authored source candidate checkpoint, when new
native membership acceptance was pending. The earlier fourteen-case output acceptance of a220596 and its later
5ce8b83 documentary checkpoint retain their original scope. Separate membership
CI steps require exact listed/executed inventories in both profiles; declaring
them is not hosted-run evidence. Historical contracts, Linux mandatory v9 source
profile/bundle and Linux hardlink recovery are unchanged. Windows product,
package/recovery/durability, real complete inputs/geometry and RustyCore server /
runtime remain gates. See `docs/forever-windows-membership.md`.

## Windows membership executed acceptance — 2026-10-12

Functional commit `433d5ce02c5fa541ca9340a20de21889c10216bd`, tree
`7fee5b9f1abbfdc24c3832034ca0c1691b45f154`, passes
[synthetic CI run 38261424386](https://github.com/alseif0x/rustycore-extractors/actions/runs/38261424386).
Each actual job checked out `f4b8a1006d6317d87fd14235439008866840701c`;
its tree equals the functional tree. The Windows Server 2022 job
(`windows-2022`, reported OS `Microsoft Windows NT 10.0.20348.0`) admitted
fixed local NTFS and listed then passed all 24 exact membership cases separately
in debug and release, with zero failed or ignored cases. Thirteen cases use
real temporary NTFS fixtures; eleven exercise pure decoding, matching, status
and limits. The unchanged fourteen private-output cases also pass separately
in both profiles. The privileged reparse case remains ignored and unaccepted.

The full Windows workspace reports 2,175 passed, zero failed and 21 ignored
across 41 summaries. Linux debug and release each report 2,643 passed, zero
failed and 26 ignored across 41 summaries. The separate isolated remote
`compile3` validation passes Linux/GNU-Windows all-target Clippy, scoped format,
both Linux workspace profiles, 219 contracts, 112 distribution cases and both
GNU-Windows compile-only profiles. Its exact terminal invocation, unchanged
source/tools/binaries and independently classified network traces are retained;
GNU-Windows compilation does not supply the native execution evidence.

Retained review: `native-ci1-root-review.json`, SHA-256
`d3ff10adcfa4ec9254e1a54c15e863369c4431906cb2fe1cdad3f49d994231d2`. Source freeze:
`b192bebc605ef7daa039e86cd4bb4df515d02ec19fc49f8b34ab8004acb02713`.
Remote review: `compile3-root-review.json`, SHA-256
`feab62b4ea4537d54d84f2550685ab30bd421843edf52fe490f5aafbd38f3985`.
Reports reside under the external `windows-membership-20261012T133305Z`
acceptance directory. Compile1's permission preflight and compile2's two
Clippy style failures remain failed attempts; compile3 reran all nine commands
after the reviewed style correction. No native membership attempt failed.

This later acceptance does not rewrite the authored contract's pending/native
false flags. It accepts bounded complete observed membership, not an atomic
snapshot or same-SID isolation. Windows adoption, removal, locks, package
publication, restart recovery, product enablement and reproducible Windows
distribution remain open, alongside full real inputs/geometry and RustyCore
runtime acceptance. No new binary bundle or global hosted-runner network
exclusion is claimed. Documentation-only follow-up validation does not rebuild
the functional binaries or establish execution of its later document commit.

### Opt-in regular multi-section DB2 evidence — 2026-10-12

`forever-db2-regular-sections-numeric-v1` is an explicit supplied-byte API for
2..16 complete unencrypted WDC5 sections, using existing reviewed numeric
non-catalog schemas with external IDs and no text or parent fields. Cumulative
limits are 16 MiB, 100,000 direct rows, 100,000 copy pairs and 1,000,000
retained scalar values. The production/default reader and CLI remain single
section; catalog admission and inline IDs remain closed. Debug/release each pass
2,675 workspace tests and 83 original `SpellDuration` signed32 direct/getter/
materializer comparisons. Native does not cover floats, arrays, 64-bit fields or
real-client/runtime acceptance. The retained source checkpoint in the v1
contract records authored-time flags; executed evidence is a separate field and
is detailed in `docs/forever-db2-regular-sections.md`. Full extractor completion
remains open.

The independent Python DB2 oracle now accepts explicit
`--schema-catalog wowdbdefs-70205-v1` selection. It verifies the pinned
1,161-table build-70205 catalog and compares target table/layout hashes; this
enables local oracle comparisons but is not decoder acceptance. The earlier
1,023-file survey used frozen binaries and the previous catalog, so its results
remain historical until files are decoded again through an accepted path.

The explicit Python oracle now parses the pinned catalog's `decode_kinds`
widths and array shapes instead of assuming all DBD integer fields are 32-bit.
On 2026-10-12, its canonical dumps match the Rust standalone diagnostic for
three complete build-70205/esES files: ChrClasses (9 rows), ChrRaces (58), and
CinematicCamera (10). A separate explicit Rust-local v4 batch acquired those
same three files from the client; v4 verification accepts all three, and raw
bytes match the earlier accepted live package. Reports and dumps remain in a
private external run. This does not accept other catalog tables, encrypted
inputs, RustyCore typed loaders, or runtime behavior.

## Forever DB2 sparse-text and empty-column product acceptance — 2026-10-13

The bounded sparse reader now admits external-ID, parent-free schemas with
numeric scalar/array and inline strict-UTF-8 string/string-array fields. It
remains limited to zero or one unencrypted section, 100,000 direct rows/copies/
retained values and 64 MiB cumulative decoded UTF-8; TACT, physical catalog,
parent, inline-ID and multi-section sparse layouts remain excluded. Real
`SceneScriptText` (147 rows, two NUL-terminated UTF-8 strings each) passes v4
product extraction and separate verification, without Python row equality or
RustyCore typed-loader acceptance.

The sectionless, zero-row `SpellMissile` input includes a full per-field column
metadata block. The zero-section reader validates that block and exact EOF when
string/common/pallet payloads are absent. The file passes v4 extraction and
separate verification. A fresh 1,074-table build-70205/esES plan adds both
`SceneScriptText` and `SpellMissile` to the previous 1,072 artifacts and keeps
all previous paths/sizes/hashes unchanged; see `docs/forever-completion.md` and
`docs/forever-product.md` for digests and retained paths.

A fresh 89-plan independent product matrix with release binary SHA-256
`f9ebb26f1561f1cf8a4d039028bfa4f4dcb568c71fce3f4718ae58cf2eb01768` verifies
two tables. The other results are 82 `local_store_no_verified_encoding`, three
unsupported sparse parent schemas, one inline-index/parent schema mismatch and
one invalid UTF-8 record string. The report is outside Git at
`/mnt/nvme2/datos/forever-product-runs/catalog-v4-remaining-89-20261013-r3/summary.json`.
An additional matrix supplied the three matching public keys available in
`wowdev/TACTKeys` at `f800811762b2e9ea638bf6dfdb4707382c497943`. It still
verified only the same two tables; `ItemDisplayInfoMaterialRes` moved from
`local_store_no_verified_encoding` to `unsupported_record_variant`. Aggregate
results are 81 missing verified encodings, four unsupported record variants,
one unsupported schema and one invalid record string. The public source covers
three of ten required frame-key names; the temporary keyfile was removed. Its
summary is outside Git at
`/mnt/nvme2/datos/forever-product-runs/catalog-v4-remaining-89-keys-20261013/summary.json`.
The extractor is incomplete; encrypted real inputs, other DB2 variants, full
geometry and typed RustyCore/runtime acceptance remain gates.

The 2026-10-13 regular-section follow-up checks string compression before row
iteration, including zero-row text sections. It passes 346 DB2 all-target tests
(one ignored), 41 focused release cases and scoped Clippy. A fresh metadata-only
70338/esES census requests all 1,161 catalog FDIDs and acquires 1,078 complete
files: 550 with zero sections, 528 with one and none with multiple sections.
The 83 unacquired headers remain unknown. This does not accept real multisection
decoding; its provenance-bound report is retained in docs/forever-completion.md.

The Linux v10 corresponding-source candidate now ships both target catalogs,
their generator and attribution, and product v4/v5 source/tests. Two offline
archives and a moved-source rebuild reproduce one binary; 64 packaged synthetic
test methods pass across v1-v5. The frozen source passes 2,691 workspace tests
(26 ignored), all-target Clippy, formatting, 248 contracts and 118 distribution
checks. See docs/forever-distribution.md for exact source/artifact hashes and
qualified traces. Historical archive/acceptance identities are retained; this
local candidate does not establish full real extraction or runtime acceptance.

The immutable v10 Linux binary additionally extracts and independently verifies
a new explicit 70338/esES v5 selection of 1,078 complete DB2s / 29,213,383 bytes,
with exact per-file census hashes and three empty network traces. Decryption
is disabled and limits are unchanged. The 83 failed acquisitions remain outside
that separate selection; no new row/native, multisection, geometry or runtime
acceptance follows. See the packaged real evidence in docs/forever-distribution.md.

## Product v6 inline navigation connections — 2026-10-13

The separate Linux product v6 plan now admits up to 1,024 explicit off-mesh
connections with canonical f32 bits, order and duplicates under the existing
128 KiB plan ceiling. It requires navigation and pinned-metadata-v1 for builds
70170/70205; v1–v5 remain unchanged and build 70338 remains DB2-only. Connection
identity participates in the plan hash/recovery context; global MMap verification
compares exact records. Nonempty connections with empty Map reject extraction
and verification. Full navigation inventory/topology verification is not added.

All 165 product library tests pass in debug/release; final local Linux workspace
acceptance passes 2,716 tests / 26 ignored, all-target Clippy and full formatting,
plus 260 contract and 118 distribution checks. Separate debug/release toy-CASC
CLI runs each pass eight methods / 61 processes, sixteen original Detour routes
and one original TileBuilder tile-byte comparison, including provided keys,
leased disk and interrupted recovery. The initial flat corpus remains failed
despite native byte equality; the later varying-height corpus does not establish
general flat routability. Exact source/report guards, hashes and scope are in
docs/forever-completion.md. At that source checkpoint, no new real-client/routes,
Windows product, runtime, v6 reproducible bundle or full extractor completion
was established.

## Accepted Linux v6 product bundle using source recipe v10 — 2026-10-13

Functional commit `6f1a6fa2f17fb174ec74cbd7b9440b026b66e973` is integrated
into forever by PR #21 / merge `62093c477bfd72a1c12ea71db425912f3383838a`.
The unchanged v10 source recipe already includes its nine new shipped paths.
Two fresh offline archives and a moved-source binary rebuild match exactly;
72 packaged synthetic CLI methods pass across v1–v6 without skips. This run
retains eight original Detour consumer calls / sixteen routes, one exact
TileBuilder case, 371 unchanged native guards and 228 runtime traces including
help with no network calls. Compiler IPC is classified separately. All 625
selected source files and thirteen toolchain notice files are bound to the
frozen source; independent coordinator review checks artifacts and retained
evidence. Exact hashes and qualified ABI/scope are in docs/forever-distribution.md.

This is a local candidate for that functional source. Later documentation is
not rebuilt. The older binary's real 1,078-DB2 acceptance does not transfer to
this new binary. The 83 encrypted 70338 inputs, real geometry/runtime, Windows
product/distribution and full extraction remain gates. Nothing is published.

The separate read-only live-client follow-up corroborates selected mapped PE
fields and the exact VERSION resource declaring 1.60.1.70338; it does not hash
or authenticate the complete loaded image. Its relocated header has additional
unknown differences from disk. Exact-name probes over the first 256 MiB of
anonymous/heap mappings and the complete 44,156,385-byte `.data` range find no
matches, candidates or keys. These are bounded live negatives, not absence from
all heaps/channels. Total reads are 312,609,161 bytes across separate phases;
the initial phase's 4,096-byte budget excess is explicitly retained. There are
no dumps, saved candidates, attach, signals or client mutations, and no further
memory scan at this checkpoint. Full phase limits, guards and external report
hashes are recorded in docs/forever-completion.md. No encrypted input gate closes.

## Windows resident product source candidate — 2026-10-13

Issue #24 connects all six resident product producers to the separate
`forever-windows-package-namespace-v1` backend. The public package remains v1;
Windows internal state is v3 / `forever-windows-product-ntfs-v1`, distinct from
Linux state v2. Temporary path leases replace per-artifact retained handles;
same-lease reads, protected owner DACLs, exact case names, closed inventories,
identity-checked rename/removal, locks and recovery retain explicit limits.
Windows client commands require the actual loaded sealed PE. Supplied-key
leases and source/output exclusions survive the complete producer run.
The Linux leased collision disk profile rejects before acquisition on Windows.
Existing plan/build gates remain: build 70338 is DB2-only; full resident geometry
plans retain 70170/70205. Namespace and package tests are cross-compiled locally;
actual Windows/NTFS execution must be recorded separately before acceptance.
The native CI plan uses authored synthetic assets, independent reopening,
TerminateProcess/resume and separate build-bearing artifact goldens. It does
not trace network calls, establish power-loss durability, publish a release or
close real-client/runtime/full-extraction gates. See
`docs/forever-windows-product.md` and its versioned contract.

The later explicit `windows-msvc-seal-v2` extractor feature enables the separate
`producer-msvc-v2` platform payload only on MSVC. V1 remains the feature-free
default and retains its directory-10 rejection. The new versioned candidate
uses its own marker, a native AMD64 machine gate, a closed observed 320-byte
load-config/88-byte volatile shape and typed exact-once ASLR exceptions.
The opaque volatile signature `0x80038003` is not labelled an official ABI
version; no general volatile or ARM64-emulation support is implied. Native
full-product execution and reproducible Windows distribution remain pending.
The five preceding MSVC CI failures are retained as failures. See
`docs/forever-windows-producer-msvc-v2.md`; this does not close real-client,
runtime or full-extractor gates.

The subsequent MSVC-v2 local freeze passes 2,743 Linux workspace tests / 26
ignored across 42 targets per profile, 280 contracts and 158 distribution tests /
one Windows-only skip, plus Clippy and formatting. Focused producer coverage is
58 Rust tests per profile (37 retained v1, 21 v2) and 81 passing Python sealer
tests / one platform skip. Independent source review has no remaining blocker.
The accepted run observes all 1,078 source files unchanged; the first attempt's
one equivalent Clippy correction invalidated its freeze and remains retained.
These are local synthetic/source checks, not native MSVC product, reproducible
Windows distribution, real-client or runtime acceptance. Exact report hashes
are retained in docs/forever-windows-producer-msvc-v2.md.

The first explicit MSVC-v2 native run (38348243944, job 115134527122,
functional 5440090015fc618ad39ff3326eed0b1c61a87a67) passes both offline seal
preflights and native feature Clippy, 2,359 Windows workspace tests / 21 ignored,
and focused 30 namespace / 21 package / one actual AMD64 gate per profile. The full
product helper fails importing authored Python-3.11-incompatible fixture syntax
before any CLI case. That failed run and unchanged 1,078-file source guard are
retained in docs/forever-windows-product.md; no full product or loaded-v2 binding
acceptance is inferred. The correction preserves exact synthetic fixture bytes.

The next native run (38349096456, job 115137168501, functional
3770dc89491d8b0299c3403b26ca7ac71595a30e) passes the Python-3.11 import and
14 of 15 actual debug product methods, including both all-component goldens,
toy keys and interruption/resume. The remaining harness call selects default
v1 while locating the v2 seal; it errors before testing the modified candidate.
The suite remains failed and release is not reached. Explicit v2 test selection
has source regressions. The complete helper moves to a dedicated Windows job
to separate its time budget from workspace checks, retaining both profiles,
all inventories and the 20-minute per-job ceiling. Run/checkout identity is
logged explicitly. Retained partial evidence is in docs/forever-windows-product.md;
complete native product, Windows distribution, real-client/runtime and full
extraction remain gates.

The subsequent source-topology correction shares one exact three-path optional
Windows QA tuple between the Linux packager's selection and admission. The
prior 3731145 source selects 646 paths but rejects those three at inventory
construction. Four regression methods cover the actual source set, optional
presence/absence and exact allowlist; 81 focused packager tests pass with an
authored mock compiler. This repairs source closure while preserving the v10
profile and older snapshots without the optional files. It is not a new
compiled/reproducible Linux bundle or Windows distribution acceptance.


## Shared execution boundary and workflow research — 2026-10-13

The operator's client-folder example is exploratory, not a path-only CLI
requirement. [Issue #28](https://github.com/alseif0x/rustycore-extractors/issues/28)
prioritizes common extraction execution before further OS-specific expansion.
The Windows leased-disk candidate in PR #27 remains separate and unaccepted;
its code and additional CI jobs are not dependencies of this increment.

Reviewed primary sources at TrinityCore Forever `8c5325b`, wow.tools.local
`cf33a49`, cascette-rs `2d1294b` and CascLib `38a3466` distinguish physical
storage access from format conversion. TrinityCore's
[orchestration script](https://github.com/advocaite/TrinityCore/blob/8c5325b37dfa155450a9e87f213965f6e6c00afe/contrib/extractor.sh)
runs map extraction, collision extraction, collision assembly, then navigation.
Its tools allow explicit paths or working-directory defaults. MMaps are generated
from extracted terrain/collision inputs. wow.tools.local separately configures
folder/product/locale and its storage/DB2 dependencies; cascette's README describes
Rust CASC libraries and planned/ported CLI tools, not a completed compatible
server extractor. The newer Trinity tree changes no acquisition implementation
relative to the pinned oracle `02245dcd245e7433e524577656177723d3e4992e`;
the added DB2 list entry is already present in our catalogs.

The candidate moves the existing six-producer loop into private
`driver::execution`, in DB2/GT/cameras/terrain/collision/navigation order.
Concrete producers, public API, plans v1-v6, hashes, build/key gates, resource
ceilings, output bytes and package formats retain their contracts. Linux owns
scratch preflight and collision storage selection. Windows retains its supplied-key
lease and every-return check. The common boundary has no OS selection or path
acquisition; it checks store then adapter before component/final seals and skips
completed stages. Eleven authored lifecycle tests cover order, skips and failures.
The existing three CI roles select its ten source-contract checks; corresponding
source automatically includes the new Rust module, JSON contract and Python tests.

Research report SHA-256:
`a10e9e8de8848375cbefa165d5cb6ad093388ebca0493e62a807cb2676ba4b1e`.
Evidence root:
`/mnt/nvme2/datos/forever-product-runs/common-execution-20261013-w9fqnb60/`.
See `contracts/forever-common-execution-contract-v1.json`. This private refactor
adds no automatic plan, new OS support, real-client or runtime acceptance, or
reproducible distribution. Final baseline/candidate and native acceptance are
recorded separately; the full extractor goal remains open.


### Subsequent common-execution local acceptance

The frozen implementation passes 2,754 ordinary workspace tests / 26 ignored
across 42 targets in each Linux profile, formatting and all-target Clippy.
Windows GNU product Clippy passes both default and explicit seal-v2 selections;
these are compile checks, not native execution. All 301 source-contract checks
pass; distribution source checks pass 162 tests with one platform skip, without
building a new reproducible bundle.

Independent baseline/candidate debug/release comparisons pass 28 authored
synthetic plan cases. Fourteen candidate cases match all six nonempty component
groups: 35 files / 142,622 bytes per case, with 490 direct artifact comparisons /
1,996,708 bytes. Six candidate SIGKILL/resume cases reproduce the entire clean
output inventory, bytes and manifest. Context fields match across binaries
except producer SHA-256. All 104 runtime traces contain no network calls;
84 are empty and the others contain only fsync/signals. Baseline 1,078 and
candidate 1,081 source paths, all four binaries and every plan/input remain
unchanged during the run. Later acceptance documentation is not rebuilt.

QA report SHA-256:
`ba753677b5abc8d6b78f801d915f005b2896bbae7f068f09e4f78ce6c7e70a58`.
Coordinator's independent complete-byte review SHA-256:
`d7a24b459587c84db8841b70c995fcbda0c70755829e2318da393e09db1d8ae0`.
Both are retained under the evidence root above. No native C++, real-client,
new native Windows, runtime, full-world or reproducible-distribution acceptance
is inferred; those gates and the full extractor goal remain open.


### Linux output-links executed local acceptance

The frozen implementation passes 2,777 ordinary Linux workspace tests / 26
ignored across 42 targets in debug and release, with formatting and all-target
Clippy clean. The product has 226 passing tests per profile, including 23 new
unit cases. All 311 source contracts pass; distribution source tests pass 162
with one platform skip, without a new reproducible bundle.

Independent CLI QA passes 20 methods / 64 commands per profile, with 128 empty
denied-network traces. Its authored 35-file / 87,667-byte base packages match
between debug/release. Separately, 20 new-profile checks accept the preceding
35-file / 142,622-byte v1/v2/v3/v6 complete/recovered packages, with exact expected
contexts, unchanged outputs and 20 empty traces. These are separate fixture
inventories; no new geometry producer or real-client acceptance is inferred.
An independent review checks all 1,086 frozen source paths and retained evidence.
The subsequent acceptance documentation is not rebuilt into those binaries.

Evidence root:
`/mnt/nvme2/datos/forever-product-runs/linux-output-links-20261013-pyw2o1xq/`.
QA report SHA-256:
`2f74ca579526efea9c520291fc41806a85a70ca3a8faceb67caf226b2b605d3b`.
Independent acceptance review SHA-256:
`087f3b1895bc08732674e1af5f8275f98ed46fed037dac29159bc8a1bdc2dcbc`.
The Linux real-input, full-world, VMap association, runtime and distribution
gates remain open. Windows development stays deferred.


### Linux selected map-domain product v8 — 2026-10-13

The explicit v8 profile selects one complete map plus actual effective ancestors,
using existing Linux leased-disk storage and builds 70170/70205. Complete Map
validation precedes output create/resume; complete-source graph metadata and
original relative serial order remain. GameObject startup is global. Placement
IDs belong to the selected domain and cannot generally be merged with IDs from
independent domains. V1–v6 semantics remain; v7 is reserved by the deferred draft.
Terrain/VMaps cover the whole domain. Navigation also supplies ancestor MMaps,
using only original own MAPS/payload-VMap candidates; inherited indexes alone
never invent a child's global. A genuinely empty complete domain emits no MMaps.
V8 verification always checks domain membership, exact terrain-list/VMap-tree
sets, terrain/list equality and own-candidate navigation-global equality.
The product domain plus numeric navigation view share 64 KiB / 1,024 members;
verifier fact vectors reserve a separate 24 KiB. No existing ceiling increases
and no RSS bound is claimed. Workspace V3 passes 2,832 Linux tests / 26 ignored
per profile, Clippy and format. Independent integrated acceptance passes 29
methods / 116 commands per profile, six original collision comparisons with
72 exact files / 8,468 bytes, one original terrain output / 49 GridMap queries,
ancestor navigation against explicit v6 closures and exact SIGKILL/resume.
Eight retained legacy golden runs match 280 artifacts / 1,140,976 bytes per
profile. All source/input/binary/native guards pass; 115 traces are empty and
one expected fsync/SIGKILL trace contains no network event. Detailed scope,
separate source inventories and report hashes are in `docs/forever-completion.md`;
failed earlier attempts remain failed. Final documentation is not rebuilt.
Real input, full-world, runtime and distribution gates remain open. Build 70338
continues DB2-only. See `docs/forever-product.md` and the versioned JSON contract.


### Real 70338 liquid startup readers — 2026-10-13

The private terrain_sources example adds LiquidObject through the unchanged
closed reader/materializer. Eight authored tests pass in debug/release. Three
complete retained product-v5/esES sources (26,063 bytes) match original getters,
copy accessors and all three unchanged ReadLiquid* startup functions: 118 direct
records, 1,214 copy pairs and 1,332 materialized entries. Counts are measured,
not inferred. LiquidObject signed16 physical field2 preserves original u16 bits;
unused fields validate in Rust/Python, without claiming native ignored-field or
terrain-query parity. Per profile, 21 authored positives, 27 Rust-only negatives,
three real tables and eight CLI/output guards pass 83 commands with empty
runtime network traces. All 656 source/190 native/external/binary/input guards
pass; CASC is an authored memory adapter, not original native routing.
Workspace passes 2,840 ordinary tests / 26 ignored across 42 targets per profile,
Clippy and format. All 329 contracts and 162 distribution checks/one skip pass;
no bundle is created. Source metadata, exact comparison scope and guarded report
hashes are in docs/forever-terrain.md and docs/forever-completion.md. Final docs
are not rebuilt. Product/geometry gates stay unchanged, 70338 stays DB2-only,
Map/GameObjectDisplayInfo stay unavailable and full Linux extraction stays open.


### Current Linux v8 bundle accepted locally — 2026-10-13

Issue #36 accepts a reproducible local Linux bundle of frozen functional commit
`2452a7e16fade9a08cd71b6a901f83ab488b1a28`, using the unchanged v10 recipe.
Two offline builds produce identical 3,879,295-byte archives and 3,368,520-byte
binaries; a moved-source offline rebuild reproduces the binary. The archive
contains 720 inventoried payloads, including 663 selected source files /
15,928,610 bytes. Archive SHA-256 is
`10c241fbb74fca7209c69fa27b461fe2ee75e59ecb8317b672592d6daf79dd00`;
binary SHA-256 is
`0ea8fc2b4e0b73be63f099343b8e162c8feafa8b41526e25e950e78bd8dc5470`.
All 129 packaged test methods pass: 119 exercise product/link/domain behavior
and ten are pure fixture/path guards, not 129 CLI processes. They include all
29 v8 methods, 20 output-links methods and exact interrupted resume. Receipt-
bound PR #33 comparisons cover 33 inventories / 741 artifact visits /
5,181,615 bytes, including rejected negative inventories, not 33 accepted
packages. Original supplied-input comparisons retain six collision cases /
72 files / 8,468 bytes, one ConvertADT output / 49 GridMap queries, eight
Detour calls / sixteen routes and one TileBuilder comparison. All 823 external
native/dependency/report guards remain unchanged. Runtime traces total 407:
393 empty, thirteen expected SIGKILL and one fsync baseline, with zero network
events; three compiler traces separately classify local AF_UNIX IPC. The ELF
requires GLIBC_2.34 and its recorded dynamic closure, without universal ABI
acceptance. Detailed hashes and scopes are in docs/forever-distribution.md and
docs/forever-completion.md. Only these three Markdown files change after the
frozen source; they are not rebuilt. This closes bounded current Linux
distribution evidence. Historical real 1,078-table acceptance remains bound to
its older binary. Build 70338 stays DB2-only; real geometry, full-world outputs,
server/runtime activation and full extraction remain open. Windows stays
deferred; nothing is published and no client assets or keys are packaged.


### Real 70338 M2 sample accepted — 2026-10-13

Issue #38 adds only the optional Linux `collision_local --m2-70338` diagnostic
profile; existing arguments/defaults and product admission remain unchanged.
Frozen functional commit `d89d58b20fed0d6a9c43976b988e7f77cee88566` replays the
fixed authenticated historical 31-FDID plan after proving all 31 are current
CreatureModelData 70338 members. The complete retained table has 1,156 direct /
1,178 resolved records / 71,674 bytes; pinned WoWDBDefs FileDataID is physical
field 2, unsigned 32. Actual real 70338/esES acquisition accepts 31 complete sources
/ 15,277,222 bytes (maximum 3,661,318), producing 28 RAW / 27,100 bytes and three
NoCollision outcomes. Those are measured current results. All 31 Rust-validated
sources match native CASC bytes before any of the 31 original Model::open calls;
all states/RAWs match, and direct/collector debug/release inventories agree.
Per-backend limits only reduce the existing ceilings. The campaign records
155 client model acquisitions / 76,386,110 bytes plus 31 private original-model
input visits / 15,277,222 bytes: 186 visits / 91,663,332 bytes, not physical
archive I/O or memory/RSS measurements. All 66 real and 44 synthetic runtime
traces are empty; compiler local IPC has separate qualified traces. Workspace
passes 2,852 ordinary tests / 26 ignored across 42 targets per profile, twelve
example tests, Clippy/format, 329 contracts and 162 distribution checks/one skip.
Detailed receipts, memory/native scopes and retained build failures are in
`docs/forever-collision.md` and `docs/forever-completion.md`. Later three-file
Markdown updates are not rebuilt. This accepts only this real M2 selection;
70338 product admission stays DB2-only. WMO, placements, VMO/query, full-world
resources, server runtime and full extraction remain open. The preceding Linux
bundle is unchanged; no new bundle or Windows acceptance is claimed.


### Real 70338 M2 VMO and direct rays — 2026-10-13

Issue #40 accepts the complete retained 28-RAW collision selection from issue
#38 through the existing VMO and direct-model query APIs. Repository source
`fd3e7afa3e661d71bfe1f9fbcd60d7823f576483` is unchanged; only external QA and
later documentation are added. All 28 VMO files / 51,328 bytes (maximum 28,136)
match original conversion/read-write roundtrips, with 723 vertices and 1,302
triangles. Both Rust conversions and all Rust queries complete before any
original consumer; every original primary/roundtrip VMO also passes strict Rust
admission before native queries. Each backend executes 672 query records
(six axis rays × two modes × two ignore settings), with 328 hits / 344 misses
and 336 ignore controls. Two Rust profiles plus native execute 2,016 calls;
Rust records 3,039 node visits / 1,344 triangle tests per profile, without native
counter parity. All 62 real and 80 synthetic runtime traces are empty; the
synthetic run includes 18 exact Rust-only negatives. Ten helper unit methods
pass per profile, with Clippy/format through validation3. Earlier failed build/
validation attempts remain failed. The fresh native closure has 40 compile
invocations (38 original-source compiles, two authored wrappers) / 1,221
dependency inputs, with separate complete source/build guards.
Logical memory is bounded by 8 MiB caller plus 8 MiB active work; process limits,
staged traffic and hash visits are separate, without an RSS claim. Receipt
hashes and full scope are in docs/forever-collision.md and
docs/forever-completion.md. No client/CASC acquisition, product admission,
repository API or bundle changes follow. Product 70338 stays DB2-only; WMO,
placements/instances, real maps, full-world resources, installed runtime and full
extraction remain open. Windows stays deferred; these docs are not rebuilt.


### Bounded 70338 static pilot closed negatively — 2026-10-13

Issue #42's single real manual Ghidra v6 attempt fails loaded/initialized-byte
admission with `initialized_bytes_cap` before seed scanning; controller status
is `script_not_complete` despite engine exit 0. No real reference, function,
hotfix or key conclusion is accepted. Cleanup proves the owned group absent;
nineteen network calls are denied and none succeeds. Final authored v6 passes
one Pcode corroboration (not an xref), one decompilation and one misalignment
rejection; independent review verifies the negative real closure and unchanged
5,682 source/tool guards. The initial ranges hash was not serialized, so ranges
immutability is not claimed. Details/receipts and preserved earlier failures are
in docs/forever-completion.md. No rerun or cap increase follows. Product 70338
stays DB2-only; Map/GameObjectDisplayInfo remain unavailable and full Linux
delivery is incomplete, with Windows deferred. Next proposed: versioned real
GT20 acceptance, with two loaders for six files; camera discovery/catalog
provenance remains separate.


### Explicit real 70338 GT catalog accepted — 2026-10-14

Issue #44 adds standalone `gt-catalog-70338-v1`, Rust-local catalog-only
manifest/contract/schema v4. Legacy GT APIs/decoders now reject 70338; admitted
70170/70205 golden bytes and six-file/native defaults retain their contracts.
Functional source `70f4b03` passes 2,865 ordinary Linux tests / 26 ignored across
43 targets per profile, 62 GT/four CLI cases, four JSON/333 contracts/162
distribution methods plus one skip, Clippy and format. Fresh 70338/esES evidence
accepts twenty sources / 138,537 bytes, strict native complete-byte/CKey parity
before numeric consumers, 22,082 exact f32 cells in fourteen schemas, six
raw-only files and both actual public RustyCore loaders on six files per profile.
The 45 synthetic and 43 real commands pass; their consumer network traces are
empty, separate from untraced denied policy probes. Eighty real source visits
cover twenty identities, not physical archive-I/O accounting. Four copied
loader/test files have provenance; only production modules compile in the
minimal helper crate, and copied tests are not executed. Failed predecessor
attempts remain retained. Exact scope and receipt hashes are in
`docs/forever-game-tables.md`. Later three-file Markdown is not rebuilt. Product
70338 stays DB2-only; camera, Map/GameObject inputs, real geometry/full-world,
runtime, a new bundle and full Linux extraction remain gates. Windows is deferred.

### Explicit real 70338 raw cameras accepted — 2026-10-14

Issue #46 adds standalone `camera-raw-70338-v1`, Rust-local-only manifest/
contract/schema v3, using explicit target-catalog discovery. Legacy batch/CLI/
manifest build gates retain 70170/70205 scope and reject 70338; bare supplied
bytes do not authenticate build. Functional source `bea89ce` passes 2,880 Linux
tests / 26 ignored across 44 targets per profile, 37 focused camera/four CLI
cases, six JSON/339 contracts/162 distribution checks plus one skip, Clippy and
format. Production binaries were compiled from the frozen baseline plus delta;
later source equality binds the commit, and three-file Markdown is not rebuilt.
The 58-command authored campaign passes, with two additional late-inventory
controls and three original DB2 positives only. Fresh 70338/esES source discovery
accepts 674 bytes/ten direct rows/no copies, strict native bytes/CKey before
Rust/Python/original discovery; separate complete acquisition accepts ten opaque
cameras/26,296 bytes, eleven data artifacts/26,970 bytes per profile. Both CLIs,
offline verification, formal v3 schemas and exact inventories pass. The 23 real
commands/traces/cleanup and 2,062 guards/35 aliases pass independent final review.
Fifty-five complete acquisitions/134,850 bytes cover eleven measured identities;
metadata audits and physical I/O are separate. Original DB2/discovery uses an
immutable memory adapter, without executing the full original camera exporter.
No M2/waypoint/playback/runtime/full extraction or new bundle follows. Scope and
receipt hashes are in `docs/forever-cameras.md`. Product 70338 remains DB2-only
pending explicit DB2/GT/camera integration; unavailable Map/GameObject inputs,
real full-world resources, runtime and the Linux package remain gates. Windows
stays deferred and the extractor goal stays active.


### Explicit Linux 70338 DB2/GT/camera product v9 accepted — 2026-10-14

Issue #48 adds plan/contract v9 and typed publication selection, requiring
build 70338, `wowdbdefs-70338-v1`, exactly `db2,gt,cameras`, explicit layouts,
and the existing disabled/provided-key policies. Real acceptance uses disabled
only. Serial execution validates the published sealed DB2 source before camera
discovery, including DB2-skipping resumes; read-only seal proof cannot publish.
Whole inventory metadata/budget preflight precedes payload verification. Existing
caps, manifest v1, Linux state v2 and legacy identities/build gates remain.
A complete nonempty zero-row source may yield no cameras and no camera directory.

Workspace debug/release each pass 2,917 tests / 26 normally ignored / 45 targets.
The validation also passes 347 contracts, 162 distribution checks plus one skip,
Clippy, format and both product builds.
The failed first validation remains retained; two Python structural assertions
were fixed without runtime source changes and all eight commands reran.
Local base-plus-delta binaries are source-bound to functional commit
`6f39cc0f10c0b3c35cd824bb7d2035ebe7157343`, compiled from `a4ad23a` plus
the reviewed two-file delta before that commit. Metadata-only `2119a23` and later
three-file documentation changes do not rebuild them; all 665 compiled source
entries and both binaries remain unchanged at the checkout-policy correction. No new bundle is accepted.

Corrected-binary synthetic acceptance has 78 expected outcomes, eight complete positive packages
and 24 negative copies. Corrected-binary real acceptance has 26 expected outcomes, including
four deliberate SIGKILL cuts, and six complete clean/GT-resumed/camera-resumed
packages across profiles. Each has twenty GT / 138,537 bytes, one source DB2 /
674 bytes and ten raw cameras / 26,296 bytes: 31 files / 165,507 bytes. Exact
inventories and bytes match immutable accepted component oracles; previous native,
numeric, typed-loader and discovery consumers are not rerun. Consumer traces have
zero network calls; child-preexec denial probes are outside those traces. Counts
do not measure CASC requests/OS I/O/RSS. Private assets/IDs/correlations stay local.

Independent final QA accepts bounded real publication only, with no findings;
receipt `qa/review/final-real-review-v2.json` SHA-256
`7a9573cea434ef1fe61bd32d6359eed4023158c020e2118a321efd83745d22a2`.
The evidence root and full receipt list are in `docs/forever-product.md`.
Full catalog, Map/GameObject inputs, real geometry, full-world operation,
RustyCore runtime and a new reproducible Linux distribution remain gates.
Windows remains deferred in draft PR #27. This does not complete the extractor.

Inherited CI exposed the shared callback's `File`/`dyn Read` compilation mismatch,
then canonical TSV checkout CRLF rejection. Preserve per-platform borrowed
reader types/lifetimes and `*.tsv text eol=lf`; do not relax parser bytes or drop
platform checks. All six existing checks pass at `2119a23`; final documentation
requires exact-head CI. Windows product development remains deferred.
New synthetic evidence has 2,463 files / 269 directories, all 78 child records,
and console-only outer capture. New real evidence has 628 files / 49 directories,
980 guards / 38 aliases and raw outer stdout 3,542 bytes / stderr zero. Keep
those capture scopes distinct. Earlier accepted producer proofs remain historical.


### Current local Linux v9 bundle — 2026-10-14

Issue #50 validates the current local v9 candidate with the unchanged v10
source recipe. Functional `0ad65fe5fe0eeccc17e7b896572212299ac53b8e` selects
698 committed source files / 16,238,802 bytes; the packaged source contains
739 files including its 41 vendor/configuration/archive additions. Two fresh
offline builds produce identical archives and binaries; a moved-source rebuild
reproduces that binary.
Six packaging commands / three isolated Cargo builds pass independent QA.
The archive contains 755 payloads / 756 members; no client assets or keys ship.

Both shipped and moved-rebuilt roles pass the existing 129 methods plus one
new v9 method: 260 methods / 18 stages / 892 actual calls, zero skips. The
78 new v9 outcomes comprise 39 per role, with four complete positive packages
and twelve negative copies per role. All 858 empty and 34 classified nonempty
consumer traces show no network calls; compiler IPC has a separate scope.
The two preceding runtime attempts remain failed without accepted prefixes.
Owned evidence uses an explicit reviewed limit of 65,536 nodes per root and
262,144 retained nodes globally, with at most one comparison tree / 327,680
node records; these are not RSS bounds. Strict source limits remain 8,192
nodes per root and product/file/byte limits are unchanged.

The subsequent packaged real campaign completed 26 expected outcomes,
including four deliberate SIGKILLs, and six complete views of the same
31 files / 165,507 bytes against frozen component oracles. Final independent
REAL review status: `passed`; receipt SHA-256: `6e5d0cad73c14ac6749d972626bd20795497157a507259da2b5c60638751484c`.
Real decryption is disabled. No native/original consumer, compiler or real
calibration reruns in that real phase. Full catalog, Map/GameObject inputs,
real geometry/world resources and RustyCore runtime remain Linux gates.
Windows delivery stays deferred; no distribution is released or published. Later
documentation does not rebuild or replace the frozen package. The concise
artifact and receipt identities are in `docs/forever-distribution.md`.

### Public key refresh: negative historical coverage — 2026-10-14

Issue #52 compares authenticated public TACTKeys snapshots `f800811` and
`a3da648` against 83 historical associations / six missing key names.
Entries increase 19,679→19,685: six added, zero removed or changed; old/new
coverage is zero/zero names and zero matching associations. No subset is
exported; client/CASC reads and native/product executions are zero.
Twenty-four fake controls and source QA precede the single comparison.
Final independent QA: `passed-negative`, SHA-256 `93bd2a54aea752ec8d14abb6f7b30ea07ba94c755990c9d3b5d5092264b81993`. Pins are in
`docs/forever-product.md`. Earlier dated `f800811` observations stay historical.
This adds no recovery evidence for the 83 recorded failures and lifts no
Map/GameObject, catalog, geometry or runtime gate. This comparison admits no positive Gate B or CASC retry; Windows stays
deferred and keys/correlations stay private.

### Bounded 70338 static v7/v8 evidence — 2026-10-14

Issue #54 records two closed manual Ghidra methods on the retained, hash-pinned
70338 snapshot; the earlier v6 cap failure stays failed. V7 raises only imported
loaded/initialized admission to 256 MiB; total scan admission remains separately
256 MiB. V7 finds 27 seeds with no lexical code candidate. V8 revalidates them,
then finds six raw pointer cells and 90 caller-defined anchor relations, with no
second-hop instruction candidate. Both have independent limited-method review,
19 denied network calls / zero successful calls, and closed owned groups.
Neither establishes a handler, recovered key or absence of references. V8 covers
only exact seed-start pointers; containing-string starts remain outside scope.
Raw relationships and Pcode corroborations remain `NOT_xref`. These are custom
manual methods, without an REA session, game execution or live-memory reads.
The launcher separately announces 70374 through `.build.info` metadata; no
70374 analysis/product acceptance transfers from 70338. Production source and
the frozen bundle remain unchanged. Full catalog, Map/GameObject, real geometry
and runtime remain gates; Windows stays deferred. Detailed limits and receipts
are in the v7/v8 sections of `docs/forever-completion.md`.

### Explicit Linux 70374 DB2/GT/raw-camera product v11 — 2026-10-14

Issue #60 adds canonical v11, explicit 70374/Linux Rust-local acquisition, `wowdbdefs-70374-v1`
and exactly DB2/GT/cameras (mask 7). The sealed validated CinematicCamera source is proved
before discovery, including skipped-DB2 resume. Complete metadata preflight retains GT 80 MiB
and camera 256 MiB including source once; no raw format or
older/default/native/standalone/Windows admission widens. Functional
`34d9e9c74e7973b5d6e1e0fd5f019aa0feb706ad` matches 717 selected files / 18,625,984 bytes, 465
Rust/Cargo files / 9,871,316 bytes. Compilation precedes the commit; source equality is proved
without claiming recompilation there. Debug/release each pass 2,987 tests / 26 historical
ignores, plus Clippy/format, 363 contracts, 162 distribution checks / one platform skip, catalog
check and builds.

Fresh native/Python/Rust/original-memory discovery agrees on ten direct cameras, zero copies and
a 674-byte source; all four Phase A children pass. Complete native GT20 / camera10 acquisition
and byte/CKey comparison plus 14 source-style C++ numeric oracles and two Rust projections pass
46 children: 31 artifacts / 165,507 bytes, 5,086 numeric data rows / 22,082 exact f32 values,
six opaque GT entries, zero typed GT loaders. The first wrapper failure before acquisition and
first failed whole helper qualification remain preserved. Its 15-command compiled prefix is not
a whole pass; corrected runtime qualification passes 23 authored calls without new compiler
commands. The first product probe plus two offline checks is separate.

Both producer profiles and both key policies pass 56 synthetic outcomes (44 exit0/eight
cuts/four pre-I/O rejections), 12 complete views; fresh GT ordinal 27 / camera ordinal 170 cuts
retain the DB2 seal and the appropriate completed GT stage. Independent synthetic QA SHA256:
`31f055335310384dd8fc217d03b1fd74890fd25100544740f0ca5cbe9bca3e64`. Native terminal QA SHA256:
`d94d2be86c56b2c774421c2153f3f1c6fba794d19740cc005fa9cc608eb4dc0c`. Child traces show zero
network calls and closed groups; parents remain untraced.

The real 26-call campaign closes with 22 exit0/four calibrated cuts, six complete views each
with 31 files / 165,507 bytes and 186 complete byte comparisons; all groups are absent, zero
child network calls, parent untraced. Acceptance SHA256:
`323677ea23da96edb82a72c475ee189a7809c3e9e8064f085fa0efeee4553ffa`. Final independent QA is
`passed-bounded-real26-lifecycle`, findings empty; receipt SHA256:
`968d047b2a48ba10f75a3cfb1e3c54d90c7651ff721f59601d0c5be7ee5e53ba`. No prefix is accepted.
Documentation changes two selected documents; 715 of 717 selected source files and all 465
Rust/Cargo files / 9,871,316 bytes remain unchanged. AGENTS.md is outside that freeze. This
documentation update does not recompile the producers. Raw-camera/selected-GT evidence is not
playback, full catalog, Map/GameObject, real geometry/full-world, runtime or a newly accepted
reproducible Linux bundle. Windows remains deferred; private keys/asset identities/correlations
stay private. Detailed scope and receipt identities are in `docs/forever-product.md`.

### Functional Linux extraction priority — 2026-10-15

The operator explicitly selected stable, usable extraction matching the Forever
TrinityCore tools as the next delivery milestone, with broader coverage later
and Windows still deferred. Issue #72 tracks a separate available-section DB2
capability and checked Map/GameObjectDisplayInfo projections. Unknown encrypted
sections may be omitted only under that explicit capability with retained
coverage; unavailable bytes must not be exposed as verified plaintext. A known
section with an unavailable dependency rejects. Existing complete-file/CKey APIs,
strict product profiles and historical failed batches keep their contracts.
This is an implementation direction, not executed acceptance. First prove the
available readers, then real selected terrain, then the versioned product CLI.

### First Linux 70374 available-row evidence — 2026-10-15

The separate disabled-key diagnostic now reads 71 direct/materialized Map rows
and 3,195 direct GameObjectDisplayInfo rows with 20 unreplayed copies. Map admits
one section and omits three; GODI admits one and omits one. Encoded keys and
frame coverage validate; complete decoded CKeys do not. Independent terminal
QA passes with two requests, zero retries, an empty child trace, closed groups
and stable metadata/private source identity. The source-bound producer is
`2273d4f45b3ad865873e2b48ef681bdd789c0f69`; later private-helper Linux cfg
attributes address non-Linux linting without changing Linux function bodies.
Corrected whole qualification passes 3,043 tests / 26 historical ignores in
each profile, both example builds, Clippy and format. Earlier timeout/format
attempts stay failed. Native getter comparison, real terrain and the versioned
CLI remain pending; this is not full extraction or runtime acceptance. Receipt
identities and limits are in `docs/forever-linux-compatibility.md`.

The subsequent original available-section getter comparison passes eight
authored positive cases / 14 direct rows / 16 copy pairs. All 42 commands close;
independent terminal QA passes without findings. Original ReadMapDBC, native
CASC and real native inputs are not executed. PR #73 merges as
`4b9a67767ef382e5a7accdf53ecbaf8f1663d491` after six exact-head CI passes,
and its branch is deleted. Issue #74 separately implements selected terrain
70374 with available Map coverage and complete liquid/WDT/ADT sources. The
fixed proposed two-tile request must reject missing maps/tiles; no real terrain
availability, product CLI or complete extraction is established. Detailed
receipts and limits remain in `docs/forever-linux-compatibility.md`.

Issue #74's source candidate now provides a separate Linux70374 selected-terrain
API for at most two tiles on one map, with available Map coverage, complete
liquid/WDT/ADT inputs and whole-selection failure. Explicit 70374 pure conversion
and MAPS wrappers retain older gates. The private fixed two-tile example has an
optional bounded native-input witness using the same complete buffers after
Rust conversion; no extra acquisition or raw DB2 export occurs. Focused checks
pass 226 tests per profile with one historical ignore, selected all-target Clippy
and format. Fresh immutable qualification, original converter comparison and
real requested-tile availability remain pending. This is not a product CLI,
whole-world extraction or runtime acceptance; see the compatibility document.

The subsequent immutable qualification binds all 729 selected committed files
at `ffdec1aa86fc4a266f6da323fde6ba5ca0e521c4` plus 41 vendor/config files.
Six commands pass, including 3,061 tests / 26 historical ignores per profile,
both example builds, all-target Clippy and formatting. Independent terminal
QA passes without findings; its receipt is
`46145b344ab5d013420a8ad50ef9a8e4489eea2d6736a366f749e0f3c10cf702`.
Current-original native compilation and static symbol inspection pass separately;
the prior overly broad symbol-rule failure remains failed. No native conversion
or real terrain acceptance follows from these software checks.

The subsequent four authored complete terrain cases pass all 15 commands and
match 200,470 MAPS bytes with the current-original parser/converter. Terminal
QA passes (`c5e06a553ff9774addc33df3aeb8a94017791abea3d31fa243dad129006066eb`).
The first actual fixed Map0 two-tile 70374/esES request also succeeds with
disabled keys: two MAPS / 142,084 bytes, complete liquid/WDT/ADT inputs and
available Map coverage (71 rows, one admitted section, three omitted). Its
single owned group closes with an empty child network trace. Independent
terminal QA passes (`34ed46c7cd581f63d59cf6ba95a015b0c84167679baa5353dcbfa764636a36da`)
without producer reruns. Eight private files include complete same-buffer
witnesses; they are not product artifacts or committed client data. MAPS framing
checks are not an independent complete-format verifier.

The subsequent same-input comparison separately replays and strictly verifies
both MAPS through Rust, then executes the current-original parser/converter
once per tile. All four calls close with empty child traces and exact equality
against the two acquired files / 142,084 bytes; no new CASC acquisition occurs.
Independent terminal QA passes without findings
(`e78aca423acfc6d946b914914c0fcb6091d5a4b6fdb17de1483c688e35b0d629`).
The source-only first comparison proposal's dynamic-evidence guard finding is
retained; only the corrected proposal executes. Native CASC, the complete original
ExtractMaps, scalable map extraction, versioned product CLI and full extraction
remain pending; this two-tile proof is not the requested stable functional
release. Details remain in the compatibility document.

Issue #76 separately adds the Linux70374 full-map terrain API and explicit
terrain-only product v12 candidate. It requires complete known-present
dependencies, whole-map tilelists and producer-reported available Map coverage.
Both verification scopes check exact tile/list/coverage associations; resume
replays retained sealed terrain through existing receipts. The first product
review identifies an inherited unknown-version test using newly supported12;
the root correction uses13. Joint immutable qualification and real full-map
acceptance remain pending. See docs/forever-terrain-v12.md; the preceding
two-tile proof and historical bundles do not establish stable full extraction.

Initial PR #77 CI also finds Linux-specific dispatch in the common execution
boundary. The correction moves v12 terrain/context handling to the platform
adapter, keeps the strict OS-free boundary guard and updates explicit adapter
and twelve-method test inventory facts. Ten common source-contract and five
v12 contract checks pass locally. The first immutable source/qualification
admission remain unexecuted; actual qualification must bind the corrected
commit and source snapshot before any real product call.

The first actual joint v12 qualification then fails at its fifth command:
both Rust profiles pass 3,100 tests / 26 historical ignores and both builds
succeed, but three old verification anchors in two source-contract files omit
the explicit v12 branch. Their test-only correction retains legacy checks and
requires v12 coverage finish. The full selected CI set passes 421 methods with
two existing skips locally. Rust/Cargo inputs remain unchanged; failed whole
attempt1 and its prefix remain unaccepted. A fresh whole qualification is
required before the real Map0 product attempt.

Independent negative closure of attempt1 additionally finds three public
test dependencies absent from the immutable snapshot: tools/generate_forever_catalog.py,
docs/forever-windows-output.md and docs/forever-windows-membership.md. Actual
immutable CI results are 388 methods / three failures / three errors / one skip;
the metadata module never executes. All five groups and the failed service
close, but no producer qualification transfers. Add those exact committed
inputs to the next qualification snapshot; live421 success remains separate.

### Linux70374 Map0 product checkpoint — 2026-10-15

The corrected immutable v12 source at `b40bacf35f5a30b7c3cd0e5a0156ef4714d83680`
contains 741 committed inputs plus 41 offline vendor/config files. Its second
whole eight-command qualification passes: 3,100 tests / 26 historical ignores
per profile, both product builds, 421 source checks / two expected skips,
163 distribution checks / one platform skip, Clippy and formatting. Independent
qualification QA passes without findings
(`706835989b069897c7e26a0084b42b02b7eeab678a53b03ea633ca148b0fedea`).
All six exact-head GitHub checks pass. Later documentation does not recompile
these retained producers or transfer acceptance to a different binary.

The first actual qualified v12 Map0 extraction succeeds in 28.568 seconds:
736 present MAPS, one whole-map tilelist and coverage yield 738 artifacts /
57,334,413 bytes. Both offline verifiers succeed; all three child groups close
with empty traces and zero retries, and all three persistent parents record
numeric exit status zero. The private closing validator preserves the complete
captured inventory and compares both earlier native-compared MAPS in full:
two exact matches / 142,084 bytes. Closing receipt is
`8b839f0fe0ee65be213e2e8cde3b8676077ff7ebd33e1350f32a0fc8c0e24fe9`.
Independent actual terminal review passes 43 checks without findings
(`e514da54d82e8a8b457ecaad6ff2f11872e5367f10e2898f1f0902be9dbe0afa`).
Its first audit failure is retained; the reviewed correction normalizes the
qualification's recorded compact inventory and preserves separate current
source/product identity checks. No qualification inode snapshot is inferred.
No new native execution occurs in this comparison. Map coverage retains 71 rows, one admitted and three
omitted encrypted sections, with encoded authentication but no full decoded
CKey. Requested Map0 completion is not all-map/world or runtime acceptance.

The first post-extract preparation attempt fails before private preparation
because the already-pinned static inspector target is absent from its guard
map; it writes no input directory or receipt. A fresh configuration adds only
that expected tool guard and a new receipt destination, and the unchanged
helper succeeds. No extractor rerun occurs. Full suite and reproducible stable
distribution remain gates; the separate synthetic recovery evidence follows
below. Windows remains deferred.
See docs/forever-terrain-v12.md for the scoped executed evidence.

### Linux70374 terrain recovery lifecycle — 2026-10-15

The qualified b40 debug/release producers pass the actual 48-call authored
lifecycle: 30 successes, four forced cuts and fourteen expected rejections.
Both pending-tile and sealed-before-manifest recovery succeed. Completed resume,
missing present ADT, corrupted-source sealed replay and altered coverage reject
with their exact causes. Eight complete package views match sixteen whole MAPS
files against two separately original-C++-compared outputs / 101,343 bytes.
Independent terminal QA passes without findings
(`3f95af7b7c06b1b498e270478f1e01c520891cb111f57657a47c649a334826b2`),
closing 336 leaf evidence files, fourteen output roots, 4,060 guards/48 aliases,
child groups/traces/seccomp and the retained numeric parent terminal. There are
zero retries. Source-only controller/auditor corrections and earlier metadata
failures are retained; no producer rebuild follows. This closes authored process
recovery, not power-loss or real-client recovery. PR #77 merges into forever
after all six final-head CI checks pass; complete all-map, collision/navigation, runtime and
stable-suite/distribution gates remain. See docs/forever-terrain-v12.md.

### Linux70374 first all-available terrain attempt — 2026-10-15

The qualified release's first actual all-available-maps run fails after 54.131s
with file_unavailable/maps (child 9, parent 1). Its 1,724 MAPS and two tile lists /
128,123,861 bytes remain provisional; coverage, complete manifest and maps seal are
absent. No verifier/resume/retry or accepted prefix follows. Negative terminal
QA closes 4,010 guards / 48 aliases, 782 qualified source files and bounded build metadata
unchanged, with empty child trace and empty owned groups. QA SHA is
`f83372bc6a2d8057a8fde443f64a246240677d190f690f9e7cafbd2dcb4ac55f`.
Private failed outputs and numeric parent proof are retained; only the terminal
service is cleaned after QA. The explicit long helper declares 21,600 wall / 14,400 CPU
seconds; this is an input-read failure, not a timeout. Source review confirms
the original geometry caller passes ALL_WOW, but the pinned CascLib ignores
the file-open locale argument and selects ROOT locale at storage opening.
Both proposed native observations use fresh esES storage; they cannot establish
locale recovery by varying the ignored argument. The original loop continues
unsuccessful loads. Neither native same-request parity
nor a causal missing/encrypted request is established. Issue #78 tracks bounded
private diagnosis before any separately versioned policy change; strict v12 and
accepted real Map0/recovery evidence remain unchanged. See docs/forever-terrain-v12.md.

The subsequent one-shot private Rust diagnostic reproduces file_unavailable at
the first unfinished WDT: two source requests, zero conversions, no accepted
extraction or prefix. Its successful observation closes in 33.704s with child
and numeric parent exit zero, empty trace/group, unchanged metadata, failed
inventory, private prefix, 782 qualified files and 4,102 guards / 49 aliases.
Independent terminal QA passes without findings
(`2c24ff5bfb511cf5ca3b437f4ac1d173fb7ec77cd24ae6c0b890d9503ce86ea5`).
The same-request native comparison remains pending; this error alone proves
neither physical absence nor encryption. A compatible-mode source candidate
has no executed acceptance yet; strict v12 remains unchanged.

The native same-request observer subsequently makes two predeclared fresh esES
storage observations in one invocation: both stores open, both target opens
return error2/missing, and zero complete files/bytes result. Child/parent exit0,
empty runtime trace/groups and unchanged 4,709 physical guards / 88 aliases,
645 native authorities, 4,102 Rust authorities, 782 qualified files and private
request/inventories/metadata close independently. QA passes 859 checks
(`80898c937f7dcdaebe1a7c3f5a5764f130e77acee4eba9c96f9fb9bb26cb1a9d`).
Native built-in keys do not establish policy parity; the ignored open-locale
argument establishes no locale recovery. The earlier native build runner stays
failed; separate static qualification admits its same retained binary without
recompiling. This closes the selected diagnosis, not physical global absence,
encryption or full-loop/runtime acceptance. Issue #80 tracks the separately
versioned compatible terrain implementation and its remaining acceptance gates.

### Linux70374 compatible terrain candidate — 2026-10-15

Issue #80 adds explicit product v13 and a separate compatible full-map API.
Only typed MissingFile during WDT/root-ADT acquisition is omittable. Unavailable
WDTs emit zero lists with unknown MAIN; loaded WDTs distinguish present,
converted and omitted ADTs. Startup, malformed/incomplete/encrypted-only inputs,
integrity/source drift, limits, conversion and publication errors stay terminal.
Coverage v2 preserves source order, ordinals and exact successful MAPS/list
associations. Strict v12 remains separate; resume replays even sealed terrain.
Focused candidate validation passes 389 extractor tests per profile, 424 source
checks/two historical skips, 162 distribution checks/one historical skip,
Clippy and scoped formatting. Receipt is
`2f138088e8c15aee3e8b885db4ee1919c6103855b8d2370cc80666f706b49b8b`.
The tests use authored toy CASC and manufactured recovery states, not actual
client data, killed processes or power-loss evidence. Native original-loop
source preparation redirects four startup calls to authored state; it has no
executed comparison yet. Fresh committed whole-workspace qualification,
original-loop comparison, real all-map and reproducible product acceptance
remain gates. Full suite/runtime completion and Windows delivery stay open.
See docs/forever-terrain-v13.md.

The subsequent committed v13 software qualification pins source `3eb45c1`,
795 files / 202 directories and both actual executable copies. All eight
commands pass, including 3,147 tests / 26 historical ignores per debug/release
profile, 424 source contracts / two skips, 165 distribution tests / one skip,
workspace Clippy and formatting. Independent terminal QA is
`fff748597289d44d43c3957398f22182e45482c908acb6e2f708591845ed79e5`.
The separate release recovery campaign executes eleven authored CLI calls,
including two actual fsync-injected SIGKILL cuts and successful resume with both
verifiers. Three completed views match independent MAPS, tilelist and coverage
expectations. Its independent review passes 251 checks, retaining 4,024 guards /
48 aliases and numeric parent/source/evidence closure
(`b54fb176f3c584d62df4cdbcb0b06191e3352160aff3ce22afa6c5a9de4a2093`).
This is authored process-interruption evidence, not power-loss durability or
real-client extraction. Original-loop comparison, real all-map verification,
stable distribution and the full suite/runtime gates remain open.

The subsequent authored original ExtractMaps comparison passes eleven cases /
44 children, including eleven original native calls after successful Rust
extract/verify/verify-links triplets. All 22 MAPS and 15 tilelists match complete
original bytes and independently calculated list bits (1,495,563 bytes).
Four startup calls use authored preloaded state; original DB2 startup and native
CASC routing do not execute. Independent review closes 5,496 guards / 78 aliases,
source/fixture/output inventories, empty runtime traces and numeric parent exit
zero (`6cbe4eb797096f588ea969df8e3405c8d9d5c8dae2a22e60de20be2451367d02`).
This closes the authored original-loop gate only. Real v13 publication
verification, stable distribution and the remaining component/runtime gates
stay open; see docs/forever-terrain-v13.md.

The subsequent real v13 all-available extraction and one call of each verifier
all exit zero. Its 3,322 MAPS, 71 tilelists and coverage file total 3,394 artifacts /
215,621,491 bytes. Sixty-nine WDTs load; two remain unavailable, accounting for
8,192 unknown coordinates. All 3,322 known-present ADTs convert, with zero
MissingFile root omissions. Map startup still admits one section and omits three;
encoded-key authentication passes, full content-key verification remains false.
Final closing receipt is
`c7dbbe6c8ea7c13ab0c06f05b95c40556f6223db5d0a05a27582d6e71d3fd127`.
Independent final QA
`b5a6df394dc3be190c25b135519f687fb27a818aeddfaca8dfc504e93a7d373f`
passes two full frozen-ledger replays, exact retained Map0 and two native MAPS
comparisons, all 4,908 guards / 48 aliases, source/tool/input/failed-output
continuity and numeric parent/group/empty-trace closure. The preparation-only
hash-reference defect and failed preparation stay retained; corrected frozen
checker v3 passes 72 authored controls and preserves predecessor/current proof
closures without repeating the product triplet or regenerating its snapshot.
This accepts the declared available-map terrain domain and explicit omissions;
coverage is producer-reported. Full-client, collision/navigation for 70374,
runtime and reproducible stable distribution remain gates. See
docs/forever-terrain-v13.md.

## 2026-10-17 — compatible VMaps coverage and product v14

The private lineage is N05 → C5 → C6 → coverage → product-v14; this work had
never been committed. C5's eight-gate qualification stopped at gate 5 (clippy);
the retained summary `../evidence/recovery-and-gate-status-v1.json`
(`gates_observed.C6_frozen.clippy_D_warnings.why_c5_missed`) records that C5
Clippy aborted at the forever-casc lib target with 22 `dead_code`/`result_large_err`
errors, before test-target lints. Gates 6–8 (source contracts, distribution and
format) never ran. This is distinct from the failed `../clippy.stderr` capture,
whose compiler paths identify the earlier `priv-product-v14-check-20261017` tree
and whose five errors are four `possible_missing_else` findings in
`collision_coverage.rs` and one `manual_contains` in `verify/compatible_vmaps.rs`.
The current integration Clippy run succeeded; its snapshot log is
`../evidence/acceptance-20261017T2049Z/logs/clippy.stderr` (the run-local
`../logs/` paths are overwritten by later runs). C6 did not run the C5 gate set.
The historical-unknown-version contract
regression therefore escaped those qualifications. A later separate source-
contract attempt is retained at `../logs/early-source-contracts.stderr`: 426
ran, 2 failed and 2 were skipped because v12/v13 still pinned the old version-14
sentinel. That was corrected: the historical-unknown-version control moved
from plan version 14 to 99 because product plan version 14 now exists; v12 and
v13 contract pins were updated to the same 99 value, matching
`product_v11_cli.rs` and keeping the control pinned. The initial v14-only test
failures (3 passed, 2 failed) are retained in
`../logs/v14-contract-initial-failure.txt`; the initial distribution failure
(166 tests, 2 failures, 1 skipped) is retained in
`../logs/v14-contract-acceptance.txt`.

The retained CI-equivalent Linux run was reproduced from
`.github/workflows/forever-rust.yml`, job `linux`, with debug and release
profiles. Its authoritative retained copy is `../evidence/acceptance-20261017T2049Z/`:
`acceptance-result.tsv` records exit 0 for each of its 12 steps, `logs/` contains
the captured outputs, and `rust-source-sha256.txt` records the source-file hashes.
The run-local paths under `../logs/` are rewritten by each run; the snapshot is
the cited record. Its aggregate Rust-source hash is
`39e7202a6fa95f00a0119d6f37fe26e9124991dc703ea235b5a3f82380327c4e`, identifying
the source revision to which these gates apply. This run predates the v14
admission-contract/test/fixtures/CI-line/capability-documentation artifacts,
added later the same day; the Rust v14 implementation and its unit tests
(`plan::v14_tests`, `verify::compatible_vmaps::tests`, and v14 replay tests) were
already present and passing. It is not v14 admission acceptance. Its exact
results are: format and clippy both exit 0
(`../evidence/acceptance-20261017T2049Z/logs/fmt.stdout`/`fmt.stderr`,
`../evidence/acceptance-20261017T2049Z/logs/clippy.stdout`/`clippy.stderr`);
workspace tests in debug and release each exit 0 with 3,624 passed, 0 failed
and 26 ignored (`../evidence/acceptance-20261017T2049Z/logs/test-debug.stdout`/
`test-debug.stderr`, `../evidence/acceptance-20261017T2049Z/logs/test-rel.stdout`/
`test-rel.stderr`); debug and release binary builds exit 0
(`../evidence/acceptance-20261017T2049Z/logs/bins-debug.stderr`,
`../evidence/acceptance-20261017T2049Z/logs/bins-rel.stderr`); source contracts
exit 0 with 426 tests OK and 2 skipped
(`../evidence/acceptance-20261017T2049Z/logs/contracts.stderr`); all contracts
exit 0 with 373 OK (`../evidence/acceptance-20261017T2049Z/logs/allctr.stderr`);
distribution exits 0 with 166 OK and 1 skipped
(`../evidence/acceptance-20261017T2049Z/logs/distrib.stderr`); DB2 inspect
build exits 0 (`../evidence/acceptance-20261017T2049Z/logs/inspect.stderr`);
metadata CLI exits 0 with 5 OK
(`../evidence/acceptance-20261017T2049Z/logs/metacli.stderr`); and the synthetic
Python suite exits 0 with 389 OK and 156 skipped
(`../evidence/acceptance-20261017T2049Z/logs/synth.stderr`). The complete
per-step commands and exit codes are in
`../evidence/acceptance-20261017T2049Z/acceptance-result.tsv`.

Reviewed fixes in this increment include `Coverage::matches` searching by
ASCII-folded path order while rechecking exact equality (`a.path != e.path`);
sealed resume recomputing artifacts and verifying each against the immutable
receipt instead of rewriting it; and correcting two stale test expectations:
the resume test restores the `INCOMPLETE` marker, and the M2 placement ID is
`u32::MAX - 1`.

The product-v14 admission contract for build 70425, canonical plan fixtures,
contract test, Linux CI command and capability documentation were added. The
source-contract harness `CHECKS` now exactly matches the workflow's 22 command
lines. The two exact distribution optional-input pins were deliberately
extended for `docs/forever-product-v14.md`; the expected combined optional
input count is 6, and negative coverage rejects
`source/docs/forever-product-v14-extra.md`. The v14 contract test was strengthened
after the independent mutation audit finding in this integration handoff showed
that 18 of the 26 fixture field values and several contract numbers were unpinned.

Current closeout used Rust/Cargo 1.98.0, `CARGO_TARGET_DIR=../target` and
`PYTHONDONTWRITEBYTECODE=1`. Exact commands and observed results:
(a) `cargo fmt --all -- --check`: exit 0, no output;
(b) `python3 -B -m unittest discover -s tests/distribution -p 'test*.py'`:
exit 0, `Ran 166 tests in 13.800s`, `OK (skipped=1)`;
(c) `python3 -B -m unittest discover -s tests/contracts -p 'test*.py'`:
exit 0, `Ran 378 tests in 6.843s`, `OK`;
(d) `python3 -B -m unittest discover -s tests/contracts -p 'test_forever_product_v14_contract.py' -v`:
exit 0, `Ran 5 tests in 0.039s`, `OK`;
(e) `python3 -B -m unittest discover -s tests/contracts -p 'test_forever_ci_contract.py' -v`:
exit 0, `Ran 21 tests in 0.005s`, `OK`;
(f) `python3 -S -B /home/joe/projects/dream/wow/rustycore-extractor-work/runs/candidate/compatible-vmaps-coverage-integration-20261017/source_contracts.py`:
exit 0, `Ran 431 tests in 2.267s`, `OK (skipped=2)`. The distribution exact-pin
correction was re-run in the full distribution suite. No fresh current v14
clippy, workspace debug/release, or binary-build run was made in this closeout;
the earlier pre-v14 run above does not transfer acceptance to this target.

Both debug and release logs list 19 phase-1 tests and execute them: 7
`product70425_*` driver cases, 7 `v14_verify_*`, and 5 `plan::v14_tests::*`.
Resume with six fresh owner repositories is tested by
`driver::disk::compatible::tests::product70425_resume_recomputes_with_fresh_six_repositories`;
startup assembly, publication and offline link verification by
`driver::disk::compatible::tests::product70425_genuine_startup_world_models_package_and_offline_links`.
Coverage/admission cases are `verify::compatible_vmaps::tests::v14_verify_*` and
`plan::v14_tests::*`. Synthetic tests only: no real-client extraction,
full-world resources or runtime acceptance.

## Unqualified status

No real-client extraction, RustyCore runtime verification, release acceptance,
or real full-world geometry/world acceptance has been established. Windows is
deferred. No older-build acceptance transfers to build 70425; full extractor
completion remains false.

## 2026-10-17 — v14 CLI admission and Linux package reproduction

Commit `5f890a9` adds `crates/forever-extractor/tests/product_v14_cli.rs` (four
synthetic tests) and one line in `tests/contracts/test_forever_product_v14_contract.py`.
This supplies the dedicated v14 CLI gate missing from v9–v13. It checks v14
`inspect` disclosures; absent and truncated coverage rejection by both `verify`
and `verify-links`, without semantic fallback; and the keys, scratch, backend,
collision-domain, build and component-scope error codes. Details are in
`docs/forever-product-v14.md`.

Independent read-only audit first found three test defects and two observations;
the defects were corrected. Re-audit found no residual defect, verified the six
error codes verbatim and non-vacuous assertions, and confirmed the contract edit
is additive. One residual observation is that the `build 70374` assertion depends
on `validate()` ordering: a reorder could report `product_plan_schema_catalog`
instead of `product_plan_build`.

The local 14-step `acceptance-repo.sh` run exits zero at every step. Format and
all-target workspace Clippy pass; `--no-default-features` workspace tests report
3,628 passed / 0 failed / 26 ignored in debug and 3,628 passed / 0 failed / 26
ignored in release, each across 53 targets. Debug/release workspace binaries build. Source
contracts pass 431 / two skipped; repository contracts 378; distribution 166 / one
skipped; synthetic tests 389 / 156 skipped; metadata CLI five; provenance records
355 imported paths / ten modification notices; conformance passes nine. The debug
test total is four above 3,624, matching the new CLI tests. Exact records:
`/home/joe/projects/dream/wow/rustycore-extractor-work/runs/candidate/compatible-vmaps-coverage-integration-20261017/repologs/console3.txt`
and `.../repologs/repo-acceptance-result-v3.tsv`.

The build command is `tools/package_forever.py build --source
/home/joe/projects/dream/wow/rustycore-extractors --output
/home/joe/.local/share/rustycore-distribution-v14-20261017/attempt1
--cargo-cache <registry cache> --epoch 1791720000`. The
`forever-distribution-v1` Linux x86_64 candidate reports
`schema: forever-distribution-v1`, `created`, 864
files, archive SHA-256 `e57e685cf001da76152a5179e0cae5731eac3a2de4989eaac494ebc3222ef59e`,
binary SHA-256 `9d35a107b3a5d93216c036d02039626e72e20b97f07c55b7199acc7c9ab90694`,
source SHA-256 `27445f6caf5db3a9424b59cbcea8af2972e903f794a8a66119664e0e2f958549`,
and `full_extractor_complete: false`. The verify command
`tools/package_forever.py verify --archive
/home/joe/.local/share/rustycore-distribution-v14-20261017/attempt1/forever-extractor-linux.tar.gz`
reports `verified` with the same binary/files figures. In the extracted
`moved-source`, `python3 source/tools/package_forever.py rebuild --bundle .
--output /home/joe/.local/share/rustycore-distribution-v14-20261017/rebuild1`
reports `rebuilt` and reproduces the original binary byte-for-byte. `attempt1`,
the extracted `moved-source` directory and `rebuild1` are retained under
`/home/joe/.local/share/rustycore-distribution-v14-20261017/`.

Real extraction for target profiles 70374/70425 remains unperformed: neither
profile is installed. The only active product/version rows in the local
`.build.info` are `wow_classic_era 1.15.9.70003` and `wow_classic_beta
1.60.1.70450` (metadata fields only; no client payload was read; the local path
is selected by `.opencode/environment.sh:25`). The bounded live helper admits
only 70170/70205 (`.opencode/live-check.py:35`). No older or other build
acceptance transfers.

Correction (2026-10-17): the earlier wording that no RustyCore server binary
existed was inaccurate: the local integration checkout contains built binaries.
`stat -c '%n %y' target/release/world-server target/debug/forever-world-server`
reported `target/release/world-server` dated 2026-09-20 and
`target/debug/forever-world-server` dated 2026-10-03. The runtime targets
`1.60.1.70170` (`/home/joe/projects/dream/wow/rustycore/AGENTS.md:13`;
`README.md:210`); `grep -R -n -E '70374|70425' crates` returned no matches.
Target-profile runtime acceptance is absent because of that version mismatch,
not because no binary exists. The runtime was not executed; this remains an
unperformed gate.

C++ generations A and B were rejected. R4 retains its static inspection (seven
objects / twenty edges) and software QA; its independent terminal review is
recorded later in this same entry as closed, static software-only, with the
closing record's own `independent_terminal_QA` field left as historical
`pending`. The finite-105 role-rebind plan remains source-plan-only pending
explicit root GO; its 105 real processes were not launched. No full extraction,
runtime, release or publication acceptance follows.

## 2026-10-17 — combined-static terminal QA, clean-HEAD package, and the 105-process block

From clean committed HEAD `ab12d18de2ffc6e3a0e4ea93310c19946310628d`,
`tools/package_forever.py build` created
`/home/joe/.local/share/rustycore-distribution-v14-20261017/attempt2`: 865 files,
archive SHA-256 `8967d98c6484606907283df75737896f940ea05b5d181156667631ebd25c5992`,
source SHA-256 `1b027a4103fb6be7e9e601b864e9aa4b85ace64adef9ef7ee7d7d9ff082a9c3c`,
binary SHA-256 `9d35a107b3a5d93216c036d02039626e72e20b97f07c55b7199acc7c9ab90694`,
and `full_extractor_complete: false`. `verify --archive` reported `verified` with
the same binary digest and 865 files. Extracting to `moved-source2` and running
`rebuild --bundle . --output …/rebuild2` reported `rebuilt`; its binary was
byte-identical to the original. Unlike attempt1 (864 files, packaged from a tree
with in-progress work and predating the new test), attempt2 includes
`crates/forever-extractor/tests/product_v14_cli.rs` and is tied to the audited
commit; attempt1's archive instead matches source `b69c86e`. The two archive builds
and the offline rebuild of each extracted archive produced one binary digest.
Archive and source digests differ because the packaged source sets differ by one
file. All six directories (attempt1, moved-source, rebuild1, attempt2,
moved-source2 and rebuild2) are retained. Packaging establishes archive integrity
and reproducibility only, not real extraction, runtime or release acceptance.

`python3 .opencode/live-check.py live`, run after sourcing
`.opencode/environment.sh`, returned `{"status": "error", "code": "unsupported_client"}`
with exit status 3. The refusal occurs at the `.build.info` admission check, which
uses its `Product`, `Active` and `Version` fields (lines 28–39), before run-directory
creation (lines 40–46); no client payload was read and extraction was not attempted,
so live acceptance cannot run on this workstation for either target profile or for
the authorized 70170/70205 task.

R4 `pathv2` combined-static root-observer terminal QA is closed under static
analysis. Review files are
`…/forever-product-runs/linux-functional-db2-20261015-39o2hd2n/qa/compatible-committed691-pathv2-combined-static-terminal-independent-v1/review-v1.json`
(SHA-256 `817bb19c333f33bd7a3f0aafb36bf2d4f81d4983b2656d244b1dd2fc6c11d04e`)
and `…/forever-product-runs/linux-functional-db2-20261015-39o2hd2n/qa/compatible-committed691-pathv2-combined-static-terminal-independent-v1/review-reference-v1.json`
(SHA-256 `ecbf117686ea8e004ce13c1e5a491b2a35a100a4bb6bd6dc667b77559694a3e3`).
The verdict is `passed-static-software-only`, with no findings, schema
`independent-compatible-serial-placement-combined-static-terminal-QA-v1`. The
reviewed closing is
`~/.local/share/rustycore-caller691-work-v1/next-compatible-committed691-pathv2-combined-static-execution-v1/root-terminal-closing-v1.json`
(SHA-256 `72838c9c32ceaf7f8fee379e0fcf8c2ff67dd4e2b4fa8b6792285493a6b16420`).
The reviewer recomputed 39/39 path/digest citations, revalidated 140 recorded stat
facts, confirmed the terminal facts (unit stopped, initial ownership group empty
before the sole stop, no query after stop), re-derived the 7-object/20-edge
closure counts and byte-equal binary copies, and corroborated non-execution of the
qualified parser, process helper, Rust/native targets, readelf, ldd, loader and
client from the frozen observer, trace and seccomp proof. The closing claims only
static software QA; its own `independent_terminal_QA` remains historical,
unmodified `pending`. This does not establish runtime, product, full-goal,
105-process-campaign or release acceptance, and transfers no older ELF acceptance.

`next-compatible-committed691-finite105-role-rebind-source-plan-v1` remains
source-plan-only; the 105 real processes were not launched and require explicit
authorization from the root. C++ generations A and B remain rejected. The C++
comparison remains open and unaccepted.

Publication record: PR #93 merged into `forever` with merge commit
`7308c4436b52fa25f91c40ccdadd7709992d110d`; `forever` now heads there, and
`codex/compatible-spooled-placements` is deleted locally and remotely. The only
pre-merge conflicts were `AGENTS.md` and this log: `AGENTS.md` took the upstream
version (the sole local difference was one blank line), while this log took the
branch version, a strict superset of the upstream log, so no entry was lost.
Conflict-resolution merge commit `7881de976413c33ed8b1946c4240b9e4748f776e`
changed no product source, test or contract. At that commit the merged tree
re-passed the full 14-step local acceptance (`…/repologs/repo-acceptance-result-v4-merged.tsv`,
console `…/repologs/console4.txt`); after the final documentation change, Python
gates were green: contracts 378 OK, distribution 166 OK with one skip, and
source contracts 431 OK with two skips.

Run 39066276935 (`Forever Rust synthetic checks`, event `pull_request`, head
`fbbac923`) completed: success, with all four jobs successful: `Linux workspace
(debug)`, `Linux workspace (release)`, `Windows workspace read consumers and
output guards`, and `Windows resident product and package recovery`. Run
39066276876 (`Standalone C++ build`, event `pull_request`, head `fbbac923`)
completed: success, with both `build (ubuntu-24.04, Ninja)` and
`build (windows-2022, Visual Studio 17 2022)` successful. `fbbac923` is the
pull-request head whose content landed on `forever`, so this is the full gate set
passing on the merged content. Run 39066300924 (`Forever Rust synthetic checks`,
`push`, head `7308c443`, the merge commit) was cancelled when a later documentation
commit was pushed to `forever` and superseded it in the workflow's concurrency
group. Run 39067172341 is a fresh `Forever Rust synthetic checks` run for
documentation commit `0cae2061`, in progress when recorded. Passing Windows jobs do
not change the deferred Windows scope, and CI on the pull-request head establishes
no real extraction, full-world resources or runtime acceptance. The `3.4.3` branch and
preserved Windows draft `codex/forever-windows-disk-world` are untouched. A merge
to the default branch is not release authorization and establishes no real
extraction, full-world resources or runtime acceptance.

## 2026-10-17 — Forever 70450 admission refusal and compatibility prerequisites

The operator confirmed that the installed Forever CASC root is
`/home/joe/Games/battlenet/drive_c/Program Files (x86)/World of Warcraft`, the
directory holding `.build.info`, `Data/` and `_classic_beta_/`. The root exists;
Forever is product `wow_classic_beta`, distinct from `wow_classic_era`. The
declared active row is `wow_classic_beta 1.60.1.70450`.

Direct inspection with packaged candidate
`/home/joe/.local/share/rustycore-distribution-v14-20261017/attempt2/bin/forever-extractor`
(SHA-256 `9d35a107b3a5d93216c036d02039626e72e20b97f07c55b7199acc7c9ab90694`, built
from source already merged in `forever`), using a copy of
`tests/contracts/fixtures/forever-product-v14/all-available-maps.tsv`, returned
`exit=9`, empty stdout, and stderr
`{"contract":"forever-product-v14","status":"failed","code":"unsupported_client","component":null,"full_extractor_complete":false}`.
No files were created inside the client directory. This is a product CLI
build-admission refusal; it does not indicate that the client is absent.

The gate is `admit_db2_70425` → `admit_selected(parse_supported)` against Linux
`DB2_70425_CLIENTS = [("1.60.1.70425", 70425)]`, so v14 admits exactly
`1.60.1.70425` (`crates/forever-casc/src/admission.rs:29-34`). Legacy generic
admission remains `SUPPORTED_CLIENTS = [70170, 70205, 70338]`
(`crates/forever-casc/src/admission.rs:7`).

The current local WoWDBDefs pin
`996e53f029c0213b223aecb94d754f6b4b9efb49` (2026-10-16, “Merge 1.60.1.70425”)
contains `1.60.1.70425` definitions and no `1.60.1.70450` definition; it is
recorded in `contracts/wowdbdefs-70425-v1.json:3-11`, and the generator maps build
70425 to this catalogue (`tools/generate_wowdbdefs_catalog.py:56-63`). A public
WoWDBDefs source for 70450 is located at
`https://github.com/wowdev/WoWDBDefs/commit/bfebcbc5181f47b954e7886862f92c5577dbbe4a`
(SHA `bfebcbc5181f47b954e7886862f92c5577dbbe4a`, dated `2026-10-16T22:31:48Z`,
“Merge 1.60.1.70450”, with changes in `definitions/*.dbd`). The public source
exists and is located; its acquisition and pinning in the local inputs/catalogue,
analysis, integration and validation remain pending. The 70450 refusal is a
compatibility gap in the current product, not evidence that compatible public
definitions are unavailable.

No acceptance from 70374, 70425 or 70338 transfers to 70450; the plan build was
not changed to bypass admission. No extraction was performed and no extraction
success is claimed. Diagnostic outputs (a plan copy and two diagnostic files)
remain outside every checkout and outside the client at
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/compat-70450-admission-20261017-214617/`.
The two lab evidence records alongside the acceptance tree are
`forever-client-70450-admission-probe-v1.json` and
`forever-70450-catalog-prerequisite-probe-v1.json`.

For any new `1.60.1.70450` profile, compatibility categories requiring their own
gates include client admission (`crates/forever-casc/src/admission.rs:29-34`);
a build-specific schema catalogue, contract and generated Rust
(`contracts/wowdbdefs-70425-v1.json:3-11`,
`crates/forever-db2/src/records/wowdbdefs_70425_generated.rs:10`); plan grammar,
build pin and profile identities (`crates/forever-extractor/src/plan.rs:174,395,418`,
`crates/forever-extractor/src/plan/v14_tests.rs:4`,
`docs/forever-product-v14.md:4-18`); collision coverage checks
(`crates/forever-extractor/src/collision_coverage.rs:506-510`); and the context
whitelist (`crates/forever-casc/src/package/model.rs:57`). Related pinned
surfaces include contract/Rust CLI tests
(`tests/contracts/test_forever_product_v14_contract.py:21-37`,
`crates/forever-extractor/tests/product_v14_cli.rs:15`), fixtures
(`tests/contracts/fixtures/forever-product-v14/all-available-maps.tsv:2,6,16`),
the workflow check (`.github/workflows/forever-rust.yml:113`), package inclusion
(`tools/package_forever.py:54`) and documentation. These are compatibility-gap
categories, not implemented gates or acceptance evidence.

## 2026-10-18 — Forever 70450 product admission, terminal source cause, and validation scope

The `forever` branch carries the following commits locally, pushed separately:
`239bc10` (the earlier admission-refusal entry), `442fefd` (build-70450 schema
catalogue, admission entry and store bootstrap), `df44af1` (product v15 Linux
build-70450 compatible-VMaps profile), `d841257` (independent-audit fixes),
`6aaeef1` (pure-Rust source probe), `ebb6ec3` (source-probe map mode), and
`b4022df` (opt-in terminal-source diagnostic).

The full 14-step CI-equivalent acceptance runner was executed once, exclusively
on `d841257`, and all 14 steps exited 0: fmt, clippy `-D warnings`, workspace
tests in debug and release, bins in debug and release, source contracts,
contracts, distribution, `forever-db2-inspect` build, metadata CLI, synthetic,
provenance, and conformance. At that revision each workspace test profile
reported 3,655 passed, 0 failed and 26 ignored across 54 targets. Its other
reported results were source contracts 431 OK (2 skipped), contracts 383 OK,
distribution 166 OK (1 skipped), synthetic 389 OK (156 skipped), metadata CLI
5 OK, conformance 9 OK, and provenance exit 0.

Later changes were validated on their own surfaces, not by rerunning that
campaign. On `b4022df`, fmt and clippy `-D warnings` were clean; workspace tests
reported 3,664 passed, 0 failed and 26 ignored across 55 targets; contracts
reported 383 OK; distribution 166 OK (1 skipped); source contracts 431 OK
(2 skipped); synthetic 389 OK (156 skipped); provenance exited 0; and
conformance reported 9 OK. The 14-step campaign belongs to `d841257` only and
is not claimed for later revisions.

The operator confirmed the real client root as
`/home/joe/Games/battlenet/drive_c/Program Files (x86)/World of Warcraft`,
product `wow_classic_beta`, declared version `1.60.1.70450`. Admission was
proved by `forever-extractor inspect --plan <v15 all-available-maps plan>
--client '<client root>'`: exit 0 with `status:admitted`, build 70450, schema
catalogue `wowdbdefs-70450-v1`, collision source profile
`linux70450-compatible-gnu15-v2`, `coverage_authentication:producer_reported`,
`whole_client_map_coverage:false`, and `full_extractor_complete:false`. Nothing
was created inside the client.

Real bounded extraction was not achieved. With canonical 1 MiB per-record
budgets, the run stopped at `collision_payload_limit`; with realistic budgets,
it stopped at `local_store_no_verified_encoding`; no artifact was published.
Eleven distinct single-map domains—`389, 34, 36, 43, 48, 33, 129, 230, 289,
349, 209`—failed identically, so the observed failure was not map-specific.

With `FOREVER_PRODUCT_DIAGNOSTIC=<absolute path outside the client>`, the
product's opt-in diagnostic recorded the following terminal source request
verbatim:

```json
{"phase":"startup","request_kind":"gameobject_model","file_data_id":7385605,"ordinal":3765,"typed_cause":{"variant":"NoLocalEncoding","candidate_failures":{"missing":0,"incomplete":0,"encrypted":1,"corrupt":0,"unsupported":0}},"code":"local_store_no_verified_encoding","guards_observed":false,"tolerated_absences":{"db2_table":0,"wdt":0,"tile_adt":0,"root_m2":0,"wmo_root":0,"wmo_group":0,"child":0,"gameobject_model":7,"other":0}}
```

This measures a gameobject-model request during `startup`. Its typed cause is
`NoLocalEncoding`: exactly one encrypted candidate and zero missing, incomplete,
corrupt or unsupported candidates. `crates/forever-casc/src/local_store/io.rs:526-527`
maps BLTE `MissingKey` and `EncryptedUnsupported` rejections to the encrypted
candidate, so the source requires a key that the disabled-key plan cannot
supply. The seven preceding tolerated absences were exact `MissingFile`
omissions already admitted by the compatible collector contract. The selected
map does not change this outcome: startup walks every GameObjectDisplayInfo row
before returning. No census of encrypted sources was run, deliberately; this
record is the first propagated cause only.

### Corrections

Correction to the earlier repository note that attributed the real-extraction
failure to model resolution as a fact: the phase and request are now measured as
above, and that earlier attribution is superseded by this measured record; the
earlier note is retained.

The `raw staging large only` control's exit code was never captured: the shell
piped the extractor through `head`, so the observed `0` was the pipeline's exit
code. Its retained evidence is the failure envelope only. The laboratory
evidence file was corrected; the control was not rerun.

`local_store_no_verified_encoding` is a generic public code. The retained
`NoLocalEncoding(CandidateFailures)` counters distinguish encryption from
absence, incompleteness, corruption and unsupported variants; the generic code
alone does not.

### Boundaries and open items

No key material was supplied or derived; no TACT, CDN or launcher access
occurred; and the client was neither updated nor modified. Changing the client
would change the admitted collection. No acceptance from 70374, 70425 or 70338
transfers to 70450; no plan build number was changed to bypass admission; and
`full_extractor_complete` remains false. Outputs, scratch directories and
diagnostics remain outside every checkout and the client; failed attempts and
their envelopes are retained.

The Linux complete-extraction objective remains open. Resolving this failure
class needs either key material for the build or an explicit, versioned policy
that records an encrypted mandatory source as unavailable without claiming
completeness. Neither is authorized; the generic error must not be relaxed into
an omission to obtain a green output. No extraction, runtime, release or
full-world acceptance is claimed.

## 2026-10-18 — build-70450 DB2-only revision and strict-source evidence

Commit `16c7b7d` adds Linux-only `forever-product-v16` for build 70450 with
catalog `wowdbdefs-70450-v1`: exactly the DB2 component mask and a nonempty
catalog-selected DB2 list, resident storage, disabled decryption, and no map
domain, terrain, navigation or offmesh. It reuses `admit_db2_70450` and the
implemented `Target::Build70450` readers. Revision 15 remains exactly
`Collision + LeasedDiskV1 + Disabled`; builds 70425, 70374 and all other builds
are unchanged. Keys remain forbidden and `full_extractor_complete` remains
false. The only widened gate is the Linux build-70450 package context, which
admits the existing collision mask or the DB2 mask and no other mask.

An independent audit found and fixed one real defect in that increment: the v16
contract promised complete selected-DB2 metadata admission before payload
reads/hashes, but `verify` and `verify-links` did not route v16 through that
preflight. They now use the existing catalog-agnostic v10 `admit_metadata`
before payload access. V16 tests cover exact inventory, empty and oversized
files, component scope and the 16 GiB declared-sum boundary. A route-level
synthetic resident package test drives `verify()` with a 16 MiB + 1 byte DB2
artifact and observes `product_file_limit` from preflight; post-read DB2
inspection would report `product_inventory`. The auditor's two mutations in a
throwaway copy under `/tmp/opencode` showed that the prior Python normalized
source-text assertion alone detected removal of the route, motivating this
test. Re-audit found no weakened/deleted check or scope escalation and confirmed
the 70425 and 70450 package gates are exact for every component-mask byte value.

On that increment, local fmt and Clippy `-D warnings` were clean, including the
`windows-msvc-seal-v2` feature check for target `x86_64-pc-windows-gnu`.
Workspace tests reported 3,678 passed, 0 failed and 26 ignored across 56
suites; contracts reported 389 passed; distribution reported 166 passed with
one skip. The CI run for preceding commit `05c81cb` completed successfully on
every job, including both Windows jobs. CI status for `16c7b7d` is pending or
unknown here; no result is claimed.

The project's agents—not the operator—performed bounded offline client runs
against the operator's installed `wow_classic_beta 1.60.1.70450` client under
the operator's standing authorization, with disabled keys, no client
modification, and each plan, output and run directory outside the client and
every checkout; failed runs were retained. The v16 plan-only `inspect --plan <plan> --client
<client>` exited 0 with `status:admitted`. The three-table plan selecting
GameObjectDisplayInfo 1266277, LiquidMaterial 1132538 and LiquidType 1371380
ran as `extract --plan <plan> --client <client> --output <external-output>`;
it exited 9 with `local_store_no_verified_encoding` in component `db2` and
published no artifact. The same plan with
`FOREVER_PRODUCT_DIAGNOSTIC=<absolute external path>` wrote no record: that
opt-in diagnostic is wired into the compatible collision product path, not the
DB2 path. This is a diagnostic limitation, not evidence about the source.

The two-table complement selecting LiquidMaterial 1132538 and LiquidType
1371380 exited 0 with `status:selected_producers_complete`; package verification
reported `scope:artifact_integrity, status:verified`. It published:

```text
dbc/esES/LiquidMaterial.db2  330 bytes    sha256 prefix a9b3d9f69a6309984ee8
dbc/esES/LiquidType.db2     15438 bytes   sha256 prefix f5fb22b975a546d22c56
```

These are the first real 70450 component artifacts extracted, scoped only to
the selected DB2 producers. Because the two plans differ only by
GameObjectDisplayInfo, that table is the frame-encrypted mandatory source the
strict full-decode route cannot read. An earlier independent availability-route
probe read the same table with `full_ckey_verified:false` and
`encoded_key_authenticated:true`; that is a different read policy, not a
contradiction. These results do not establish readability of other DB2 sources,
collision/VMaps, full-world coverage, runtime compatibility or release
acceptance.

The 70450 collision path remains blocked by encrypted gameobject model 7385605,
measured earlier during startup. Resolving that class needs either build key
material or an explicit versioned policy recording an encrypted mandatory
source as unavailable without claiming completeness. Neither was done: no key
material was supplied or derived, no CDN/TACT or launcher access occurred, the
client was not updated, and no generic error was relaxed into an omission. The
Linux complete-extraction objective remains open.

## 2026-10-18 — build-70450 DB2+GT+cameras revision 19 and deferred key investigation

Commit `8bc8b8f` adds the Linux-only build-70450 revision 19 for DB2, game tables
and cameras, mirroring build-70374 revision 11. It binds build `70450` and
catalog `wowdbdefs-70450-v1` to exactly the `Db2|GameTables|Cameras` component
mask (`7`), resident storage and disabled decryption. Supplied keys are refused
with the existing disabled-key code. The nonempty DB2 selection must resolve
against that catalog and include `CinematicCamera` (FileDataID `1294214`); no
terrain, navigation, offmesh or map-domain selection is admitted. The Linux
package context admits exactly the implemented build-70450 masks: DB2 (`1`;
revisions 16/17), collision (`16`; revisions 15/18), and DB2+GameTables+Cameras
(`7`; revision 19). Build 70425 remains limited to its collision mask and the
70374 context rule is unchanged. The package-context test still iterates every
u8 mask and round-trips each admitted context. The v19 contract keeps
`full_extractor_complete:false`.

Recorded local validation for this commit: workspace **3,737 passed, 0 failed,
26 ignored across 59 suites**; contracts **407 passed**; distribution **166
passed, 1 skipped**; formatting and Clippy `-D warnings` passed, including the
`windows-msvc-seal-v2` lint for `x86_64-pc-windows-gnu`. CI for the preceding
commits was green. **No real-client run was performed for revision 19**: the
separate key investigation asked that real client reads stay deferred, so v19
has no real-client evidence of any kind.

The independent v19 audit found no blocking issue. It falsified plan scope with
an eleven-variant matrix, classified all 31 deleted lines as equal-or-stricter
replacements, and checked revisions 14–18 and the Windows lint. It raised three
informational coverage findings, whose fixes are in the same increment: the
DB2/camera route caps and metadata preflight had been pinned only by source text;
the build-70450 mask source pin could match the test's own array; and a reader
test name overstated its coverage. One limitation remains: the twenty GT file
data IDs come from the pinned reference catalog shared with revision 11 and
cannot be confirmed from the build-70450 catalog. The gate is fail-closed and
must be checked when real runs resume.

### Separate acquisition checkpoint (2026-10-18)

Selected inputs remain unavailable. No complete extraction or runtime acceptance
was established. Detailed investigation records are retained privately.

### Operational consequence

Real client reads, real acceptance and any extraction run remain deferred until
the investigator reports the client closed and the build reviewed. No client
was started, modified or updated by this project's agents. The encrypted sources
remain unresolved, and no revision of this project has demonstrated their
decryption. No claim is made that keys exist or are obtainable, that decryption
is possible, or that any component, full-world, runtime or release gate is met.

## 2026-10-19 — build-70450 terrain v20 and deferred key-source investigation

Commit `59b00ad` adds Linux-only build-70450 revision 20, publication profile
`Build70450CompatibleTerrainV1`, reusing the available-terrain lower layer from
`4ef4413`. It binds `wowdbdefs-70450-v1` to exactly the Terrain component mask
(`8`), resident storage and disabled decryption; supplied keys are refused as in
revisions 14–16. The DB2 output list must be empty because Map and the three
liquid startup tables are read by fixed file data ID in the runner. Selection is
`all-available-maps` or `map:<u32>`; per-tile selection, DB2, GameTables,
cameras, collision, navigation, offmesh and map-domain scope are rejected.
Build-70450 package contexts now admit exactly the implemented masks: DB2 (`1`,
revisions 16/17), collision (`16`, revisions 15/18), DB2+GameTables+Cameras
(`7`, revision 19) and Terrain (`8`, revision 20). The context test remains
exhaustive over all u8 values and round-trips admitted contexts; build 70425 is
unchanged and the 70374 rule is untouched.

The contract records `coverage.authentication: producer_reported` and
`complete_global_map_coverage_claim: false`. For a partially readable Map the
coverage reports `full_ckey_verified=false` and
`encoded_key_authenticated=true`; fewer available bytes than declared are not
accepted as full CKey verification. The ADT/MAPS build-70450 wire-format equality
is an explicit, unproven lower-layer assumption, not parity evidence. Revision
20 has synthetic tests only and **no real-client evidence**: real reads remain
deferred under the separate key investigation. No whole-world, runtime or
release acceptance is claimed.

The independent audit found no blocking issue. It checked a CLI scope matrix,
reproduced the behavioral dispatch and coverage falsifications, and added two
mutations of its own: removing v20 from the availability predicate and forcing
the strict full-map runner; both were caught. It confirmed revisions 14–19
unchanged and found no real-client, format-parity or runtime claim. The strict
runner mutation does not compile as originally written; it only fails after
adapting the assertions. All four new 70450 availability error codes are
asserted by synthetic cases.

Local validation recorded for `59b00ad`: workspace **3,763 passed, 0 failed,
26 ignored across 60 suites**; contracts **411 passed**; distribution **166
passed, 1 skipped**; fmt and Clippy `-D warnings` clean, including the
`windows-msvc-seal-v2` feature lint for `x86_64-pc-windows-gnu`. No client,
keys or network were accessed by this implementation work.

### Source-only ROOT/ENCODING selection audit

The operator-requested source audit compared our local selection with the
pinned CASC reference's `CascRootFile_WoW.cpp`. Its predicates match: it skips
the `0x100` root flag, skips low-violence `0x80` unless overridden, filters the
audio-locale bit and applies the locale mask; the pinned enUS/esES constants
match ours. Locale is selected when storage opens, not per file. The reference
and our native bridge ignore the per-file locale argument. Our resolver orders
rows by file data ID and audio bit, then takes the first eligible row whose CKey
is central-present, with no locale fallback. For one resolved CKey, our reader
tries ENCODING rows in order and may reach a later decodable encoding; the
reference opens only one encoding per CKey. This is a possible difference in
outcome, not in which ROOT variant is selected. Our reader rejects
`archive_index >= 0x1000` as unsupported.

The redacted evidence needed to distinguish locale selection from encryption is
per ROOT row of the three blocked file IDs: block index, locale flags, effective
content flags, audio bit and central-present status; for each resolved CKey, its
ordered ENCODING rows with content size, encoding count and whether the index
has a matching nine-byte prefix for each encoding; per-candidate rejection
class and BLTE code; and the `.build.info` tags plus whether the client's own
storage open used the default locale. No key values are part of this evidence.

The open locale explanation remains a **hypothesis**. The earlier executed
real-run plans declared locale `esES`; the investigator observed that the Map's
esES variant remains encrypted while an enUS encoding exists but is not locally
available. It is not established whether the three blocked IDs are inaccessible
because our plans select a variant the client does not use, or because the
selected variants are genuinely key-encrypted in every locale. Neither
explanation is distinguished. The redacted ROOT/ENCODING row enumeration above
is needed when real reads resume; this record does not claim the locale is wrong.

### Acquisition retry checkpoint (2026-10-19)

The local investigation did not resolve the unavailable inputs. Complete
extraction and runtime acceptance remain open. Detailed records are private.

## 2026-10-19 — distribution revalidation and build-70450 census preparation

At source HEAD `1aad025`, two fresh builds of the frozen shipped source, using
the pinned Rust 1.98.0 toolchain, an explicit epoch and the admitted registry
cache, produced byte-identical archives with SHA-256
`766d31ee3e10e351028e9954190ae4bfff141a6f0de8c38b3c1f544dc6425981`. Archive
`verify` returned 0 and unpacking succeeded. The packaged executable
`bin/forever-extractor` is 4,221,440 bytes with SHA-256
`492e22e76131b14771859aa859a06961d8fbe49508c023d3a2344119a7b5b5f2`.
A moved-source offline rebuild from the unpacked bundle reproduced that exact
binary hash and size. Packaged `--help` exits 0 and `inspect --help` exits 2;
the workspace binary reproduces both results, so this is existing command
behavior, not a packaging defect.

The first rebuild attempt was rejected as `distribution_input`: the caller
passed the bundle's `source` subdirectory rather than the unpacked bundle root.
This was a caller error, not a product defect; the corrected invocation
succeeded. Contract tests report 411, and distribution tests report 167 with
one skip. The tree was clean before and after this acceptance. This revalidates
the reproducible-package gate for the current source only; real extraction,
full-world operation and runtime acceptance remain open.

Five ready build-70450 keyless probe plans are retained outside every checkout
under `/home/joe/.local/share/rustycore-extractor-work/runs/candidate/probe-70450-20261019/plans/`:
two revision-17 plans (Map and GameObjectDisplayInfo, separately for esES and
enUS), two revision-15 collision-domain plans for the gameobject model (one per
locale), and one revision-20 all-available-maps plan. None was executed because
the client is in use. Their purpose is to distinguish a wrong locale-variant
selection from genuine key encryption; they emit no key material. No client,
keys or network were accessed for this checkpoint.

## 2026-10-19 — first real build-70450 encoding probe execution

The Linux `probe-encoding` command was executed against the installed build-70450
client on 2026-10-19. Before access, guards confirmed that the client was closed
(no game process), build-info metadata was unchanged, and no updater process was
running. Five probe plans were executed. Their reports and traces are retained
outside every checkout under
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/probe-70450-20261019/`
in `plans/` and `traces/`. The probe is read-only, wrote only its traces, and
accepted no keys. This is the first execution of the plans prepared in the
preceding checkpoint; that earlier “not executed” status records the state then.

Build-info tags report the same speech and text locale, `esES`. Thus the
client's own selection mask is the esES mask used by these plans; another locale
cannot be assumed to be the locale the client reads.

For Map file data ID `1349477`, the probe enumerated ten ROOT rows, one per
locale mask: `4`, `16`, `32`, `64`, `128`, `256`, `514`, `4096`, `8192`, and
`81920`. All rows have identical effective content flags, and each has exactly
one ENCODING row. Selecting esES chooses locale flags `128`; its encoding has a
matching local index prefix, but the read is rejected as encrypted. Selecting
enUS chooses locale flags `514`; its encoding has no matching local index
prefix, so the read is rejected as missing and that variant is not present
locally. For this file the locale hypothesis is resolved: the only locally
present variant is esES, and it is encrypted. Choosing another locale does not
yield readable Map data.

GameObjectDisplayInfo file data ID `1266277` has one ROOT row and one encoding;
the read is rejected as encrypted, identically under both locales, so locale
plays no role. Gameobject model file data ID `7385605` likewise has one ROOT
row and one encoding; the read is rejected as encrypted under both locales, so
locale plays no role there either.

For all three blocked sources, locale selection is not the cause and the
rejections are genuine encryption. For the two single-variant sources, locale is
irrelevant. The client's own esES locale agrees with the plans, which is
consistent with the missing keys being obtained at runtime rather than shipped
locally; this is a consistency observation, not an established fact. The probe
reports rows and encodings eligible under the plan's locale and the selected
row's encodings. It does not read other locales' variants beyond the selected
row, make any claim about whether another locale variant is locally present,
demonstrate decryption, or recover a key. Keyless rejections appear in the
encrypted-unsupported class, while earlier keyed runs reported the
key-unavailable class; the difference is the presence of a keyring, not a
different cause.

The plan grammar requires declared DB2 entries in catalogue order. Three plans
were initially rejected with a plan-schema or plan-format code because of their
authoring order. This is a plan-authoring rule, not a product defect; future
plans must follow catalogue order.

No key is claimed to exist or be obtainable; decryption has not been
demonstrated. No component, full-world, runtime, or release gate is met by this
probe.

## 2026-10-19 — first real build-70450 DB2 catalogue census

The Linux `census-db2` command was executed against the installed build-70450
client on 2026-10-19 using two plan locales. Reports and stdout are retained
outside every checkout under
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/probe-70450-20261019/census/`:
`db2-census-70450-esES.json` and `db2-census-70450-enUS.json`. The command
accepted no keys, wrote only its reports, and extracts nothing. Both reports
identify `forever-db2-census-contract-v1`, `declarations: 1161`,
`keyless: true`, and `complete_extraction_claim: false`.

For the installation's own locale, esES, 1,055 declarations are
`fully_readable` with reason `complete_keyless_decode_and_ckey_check`; 106 are
`encrypted_no_available_key` with reason
`encrypted_candidate_no_key_available`; none are `file_unavailable` and none
are `unsupported_or_unknown`. Every observed encrypted rejection carried the
encrypted-unsupported class.

For enUS, 826 declarations are `fully_readable`, 81 are
`encrypted_no_available_key`, and 254 are `file_unavailable` with reason
`no_local_index_prefix_match`; none are `unsupported_or_unknown`. Under enUS
the Map table is not encrypted but is absent locally, matching the probe's
observation that the enUS Map variant has no local index prefix. The esES
installation has more locally present tables than the enUS selection.

The esES census quantifies the encryption blocker for the first time: 106 of
1,161 catalogue declarations are key-encrypted, including `Map` and
`GameObjectDisplayInfo`, while 1,055 are decodable without a key and nothing
is missing. This establishes no decryption, recovers no key, proves no reader
correctness or row counts, and is not an extraction or completeness claim. The
earlier two-table blocker was an artefact of the small selection used then; the
encrypted set spans many more declarations than the two names observed so far.

The first twenty encrypted declarations in esES catalogue order are
`Achievement`, `AnimKit`, `AnimKitSegment`, `AreaTable`, `BattlePetSpecies`,
`BeamEffect`, `CharacterLoadout`, `CharacterServiceInfo`, `Creature`,
`CreatureDifficulty`, `CreatureDifficultyTreasure`, `CreatureDisplayInfo`,
`CreatureDisplayInfoExtra`, `CreatureDisplayInfoGeosetData`,
`CreatureDisplayInfoOption`, `CreatureLabel`, `CreatureMovementInfo`,
`CreatureSoundData`, `CreatureSoundFidget`, and `CreatureXDisplayInfo`.

For all three previously blocked sources—Map, GameObjectDisplayInfo, and model
7385605—selection is not the cause and encryption is genuine. Locale is
irrelevant for the two single-variant sources. The client's esES locale matches
the selected plan locale, which is consistent with needed keys being obtained
at runtime rather than shipped locally, but this remains a consistency
observation, not an established fact. The census reports declaration
availability only; it demonstrates no decryption. No key is claimed to exist
or be obtainable, no decryption is claimed possible, and no component,
full-world, runtime, or release gate is met.

## 2026-10-19 — Local acquisition investigation

The investigation has not resolved the selected unavailable inputs. No complete
extraction, runtime acceptance or new build admission is claimed. Detailed REA
and client investigation records are retained only in the private laboratory.

## 2026-10-19: build-70450 readable-plan DB2 extraction and verification

The Linux v16 product ran offline with decryption disabled against the installed
build-70450 client, using the retained esES plan
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/probe-70450-20261019/extract-readable/plan-readable-esES.tsv`.
That plan selects exactly 1,055 catalogue declarations reported keylessly
readable for this installation's locale; it is not the full 1,161-declaration
catalogue. The extraction finished with `selected_producers_complete`. Its
package contains 1,055 files / 24,044,516 bytes, with inventory SHA-256
`1d2be9dd573d2a251d439347f1fad632e7b1c7d41da001d224df3dc9722a224b`.

A separate offline `verify` invocation accepted the same package. The verification
scope is `artifact_integrity_and_intrinsic_formats`; package status is
`verified`. The reported context is build 70450 / esES, DB2-only, decryption
disabled, source SHA-256 `8caee5a30da7aa1b0917d04b0cc79f1c214385d853e63d350a73343fe3983c8e`,
plan SHA-256 `b867896e1d7ab28c87ccfb65c11573a2d8b86c01c85c6db0d943e56b726f962e`,
and producer SHA-256 `b42ffaeb29a63353e6027cbb2284d54e362a6a6f9f9454004713eaa9c37c4584`.
Verification independently reports the same 1,055 files / 24,044,516 bytes
and inventory SHA-256. Package and run logs are retained outside every checkout
under `/home/joe/.local/share/rustycore-extractor-work/runs/candidate/probe-70450-20261019/extract-readable/`.
The earlier 187-file and 570-file partial outputs remain retained.

The initial run stopped after 187 tables at `CollectableSourceEncounterSparse`
(5152908), `unsupported_record_variant`. Redacted structural inspection reported
WDC5 version 5, flags 7, zero sections and records, two fields, record size 8,
and 212 decoded bytes. Its appended-parent sparse layout remains unsupported by
strict row decoding. The three `CollectableSource*Sparse` declarations now use
the scoped build-70450 raw-source path: validation preserves the selected DB2
source bytes without materializing rows or claiming decoded-row support.

The next run stopped after 570 tables at `ManifestInterfaceData` (1375801) with
`record_policy_limit`: build 70450 had not been admitted to the existing
high-volume regular-table allowlist. The committed build-70450 profile now
matches that allowlist shape for `ManifestInterfaceData`, `ModelFileData`, and
`WMOMinimapTexture`, using 160,000 direct records, 100,000 copy pairs, 160,000
parent entries, and 1,250,000 retained values. Defaults are unchanged and the
per-file and per-package byte bounds were not raised. The rerun then completed
the full selected 1,055-declaration plan.

This is the first real complete extraction and intrinsic-format verification
for the keylessly readable declarations selected by this plan, not for the
entire DB2 component or catalogue. The remaining 106 declarations are reported
encrypted with no available key; no decryption or key recovery is demonstrated.
Three sparse files are accepted raw-only rather than row-decoded. Plan-bounded
file counts do not imply full-catalogue acquisition. This DB2-only result does
not establish parity, full-world resources, RustyCore runtime compatibility,
component completeness, release readiness, or any release gate.

## 2026-10-19: build-70450 v19 DB2, game tables, and cameras

The Linux v19 plan models the repository's own v19 fixture: token 19, build
70450, esES, `wowdbdefs-70450-v1`, disabled decryption, components `db2,gt,cameras`,
resident storage, and the single DB2 selection `CinematicCamera` (1294214).
Plan inspection reported `forever-product-v19`, status `planned`, component
mask 7, one DB2 declaration, offline true, and plan SHA-256
`860d9773c976c4bb30167c10c1369f04ebab408bad27c5f8402b563263d32eb4`.

The real extraction exited zero with `selected_producers_complete`. The package
has 31 files / 165,535 bytes and inventory SHA-256
`d6abe767c63f02a05620a1d813b1765687131295a6ebe9a35fd721806de9caac`;
producer SHA-256 is
`268f9579772d4244288c19a5779fd55653f2efae7366dcf6c1cc201675f51159`, source
SHA-256 is `8caee5a30da7aa1b0917d04b0cc79f1c214385d853e63d350a73343fe3983c8e`,
and `full_extractor_complete` remains false. A separate `verify` exited zero
with scope `artifact_integrity_and_intrinsic_formats` and status `verified`.

Component counts are 20 game-table files / 138,537 bytes and 10 camera files /
26,296 bytes, plus the 702-byte `CinematicCamera` DB2 source (the one selected
DB2 artifact). The game-table and camera totals match the historical standalone
70338 Rust-local run's twenty tables / 138,537 bytes and ten cameras / 26,296
bytes; the historical DB2 source was 674 bytes rather than 702. This is a
consistency observation, not a parity proof. All 20 game-table declarations
resolved and their numeric tables parsed for build 70450, establishing that
their file data IDs are present in this client. The earlier note remains true:
those IDs originate in the 3.4.3 reference catalogue, not the 70450 catalogue;
this acquisition does not change that provenance.

Camera outputs remain opaque component bytes with this revision's
source-relative discovery. No runtime camera consumption is demonstrated. The
plan, stdout, package, and verify output are retained outside every checkout at
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/probe-70450-20261019/gt-cameras-70450/`.
No key was supplied or recovered. This selected v19 run is not a complete
extraction, parity, full-world, RustyCore runtime, or release claim; no related
component or release gate is met by this evidence.

## 2026-10-19: build-70450 full-maps terrain (v20)

The 15-line resident-storage plan at
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/probe-70450-20261019/terrain-70450/plan-v20-esES.tsv`
has SHA-256 `8d287c712a0b02e480d7e84f0052a7d09f440fb88acb291df073032ff0dbb7bb`.
It selects `forever-product-v20`, build 70450/esES, schema catalog
`wowdbdefs-70450-v1`, disabled decryption and terrain source profile
`linux70450-compatible-full-maps-available-map-v1`; no `--scratch` is used.
Extraction exited zero with `selected_producers_complete`, producer-reported
coverage authentication, missing-file-only omission policy,
`whole_client_map_coverage=false` and `full_extractor_complete=false`. The package
contains 3,394 files / 215,659,177 bytes, with inventory SHA-256
`dc13093f9b61445c21209041e196d82a48edbadafb0753c7555e1b40ae12f8bd`, producer
SHA-256 `268f9579772d4244288c19a5779fd55653f2efae7366dcf6c1cc201675f51159` and
source SHA-256 `8caee5a30da7aa1b0917d04b0cc79f1c214385d853e63d350a73343fe3983c8e`.

The package has 71 `{map:04}.tilelist` files, 48 maps with at least one tile and
3,322 `{map:04}_{x:02}_{y:02}.map` tiles; all 215,659,177 bytes are under
`maps/`. Each tilelist begins with `MAPS`, version 10, build word 70450 and the
grid byte. Largest maps by tile count are 1 (988), 0 (736), 169 (256), 3104
(240), 3065 (81), 2991 (72) and 3021 (60). A separate `verify` exited zero with
scope `artifact_integrity_intrinsic_formats_and_declared_available_map_omission_coverage_links`
and status `verified`. The client's `Map` declaration is among the encrypted
set, so its own map list cannot be enumerated; this run reports available-map
coverage, not whole-client coverage.

This does not establish parity, runtime acceptance, component completeness or
release readiness. No key was supplied or recovered, and this single-component
run is not a complete extraction.

## 2026-10-19: build-70450 collision attempts (v15, map 48)

Two attempts are retained under
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/probe-70450-20261019/collision-70450/`.
The first used `plan-v15-map48.tsv` with every collision budget field at 1 MiB
(1,048,576); extraction exited 9 with `collision_payload_limit` in component
`vmaps`. The second used `plan-v15-map48-big.tsv`, all seven collision budget
fields set to 268,435,456, with plan SHA-256
`6f16ce7b92bccf917d46f8fc8e783889366b18b1e6db4bb5fdd92b5cd856fc6b`. Inspection
reported `planned`; extraction exited 9 with
`local_store_no_verified_encoding` in `vmaps`, and its package contains only
state: 4 files / 410 bytes.

Raising the resource budget moved the failure from a resource bound to the
content blocker: map-48 collision closure reaches content whose local encoding
is not verified, the same encryption blocker previously recorded for gameobject
model file data ID 7385605. The collision component is blocked by key availability,
not resources. No VMap output was produced; no coverage or parity is claimed, and
no key was supplied or recovered.

## 2026-10-19: Linux distribution revalidation

The retained run directory is
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/distribution-20261019T100806Z/`.
The acceptance observed HEAD `afb59d7482a3861a2de62c1d53ccd4ba5d1ff4f8` and
`dirty_files=1` (the progress-log change). Builds A and B both exited zero with
schema `forever-distribution-v1`, 930 manifest files and source SHA-256
`6d206574dd99cafab356b1047d592b3f36727bbf8085fb2bb22937df5d819f14`; both
archives have SHA-256
`ac8e897c7488dd0142d43d70e9ac255ee753666eea03d2eba864f454fc548cdb` and both
packaged binaries have SHA-256
`20a567190248dff16724b8ee611b93dac9d3bcf927abdda95ef58b4ec2722ae9`. Local
rehashing confirmed both archive hashes and the packaged binary hash. Each
archive contains 931 entries (930 inventory files plus the manifest); the retained
run directory has 4,008 regular files across `a` (1,027), `b` (1,027), `rebuild`
(1,023) and `unpacked` (931).

The corrected moved-source rebuild exited zero; both binaries at
`rebuild/target/release/forever-extractor` and `rebuild/bin/forever-extractor`
hash to `20a567190248dff16724b8ee611b93dac9d3bcf927abdda95ef58b4ec2722ae9`
and are 4,270,120 bytes. The suites report 423 tests in 7.460s, OK, and 167
tests in 15.972s, OK (one skipped). CLI smoke reports `help_rc=0` and
`inspect_help_rc=2`; overall `acceptance_rc=0`, finished
`2026-10-19T10:10:13Z`. The earlier retained acceptance log's scripted rebuild
returned 1 because its caller omitted `--bundle`; the corrected invocation in
`distribution-20261019T095025Z/rebuild2` reproduced the packaged binary hash.

Archive integrity, byte-identical archives and a moved-source rebuild do not
establish real extraction, runtime acceptance, Windows support, full-world
coverage or release authorization; no publication is authorized.

## 2026-10-19: RustyCore consumes the build-70450 outputs (lab harness)

The external lab harness at
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/runtime-consumption-20261019/`
compiled the runtime's own crates read-only as path dependencies against the
runtime checkout at `/home/joe/projects/dream/wow/rustycore`, commit
`544721324`, branch `forever-extractor-static-terrain`. The runtime tree was
not modified. The harness used Rust 1.98.0 offline and reused the runtime's
`Cargo.lock` to retain its pinned dependency graph. Its redacted report is
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/runtime-consumption-20261019/REPORT.md`.

For terrain package
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/probe-70450-20261019/terrain-70450/package-v20-esES`,
the harness checked 150 tiles each for maps 1, 0 and 169. Our
`forever_terrain::maps::verify_70450` accepted all 450; the runtime's
`wow_map::grid_map::GridMap::parse` parsed all 450. Across 11,250 sample
points, runtime `LiveTerrainHeights::grid_height_like_cpp` matched the directly
parsed tile height with zero disagreements, and no point fell outside its
tile's declared min/max range. Map 571 has no tiles in this package because
the run covers the client's available maps only.

The runtime's `wow_data::forever_game_tables::InitialGameTables::load` loaded
the v19 package's twenty `gt/` files, with counts `[124, 124, 124]` and
fingerprints `[12129432390339173315, 3040788807092638946,
14413540324265136651]`. For the 1,055-file DB2 package, opening every file
with runtime `wow_data::wdc4::Wdc4Reader` and comparing against our
`forever_db2::Metadata` yielded `db2_files=1055`, `runtime_opened=1050`,
`our_metadata_read=1050`, and `empty_tables=544`. The five other files share
the runtime error class `WDC5 sparse files are not supported by the regular
reader`. There was no mismatch in record count, declared field count, table
hash, layout hash or version. `ForeverCharacterIds::load` reported classes=9
and races=58; `NameRecords::load` succeeded.

This lab harness exercised the runtime's library code against real extracted
packages; it did not run the world server. The runtime's newer Forever terrain
profile still admits only builds 70170|70205 (`Profile::declared_build`); the
legacy grid-map path exercised here has no build gate. No client bytes, key
material or key names appear in any output. This does not establish full-world
coverage, VMap/MMap availability or release readiness.

## 2026-10-19: selected inputs remain unavailable

Local acquisition attempts did not make the selected encrypted inputs usable.
Affected components and complete extraction remain blocked. Detailed acquisition
procedures and diagnostic records are private; no key material is distributed.

## 2026-10-19: second RustyCore consumption probe for build 70450

The read-only lab harness is under
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/runtime-consumption-70450b-20261019/`,
with its redacted report in `REPORT2.md`.
It compiled RustyCore's runtime crates from
`/home/joe/projects/dream/wow/rustycore` at commit `544721324`, branch
`forever-extractor-static-terrain`; the runtime tree was not modified. It used
Rust 1.98.0 offline (53.45 s), enabling `wow-map`'s `forever-terrain` feature
so the Forever terrain module was reachable. The real package under test was
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/probe-70450-20261019/extract-readable/package-esES-highvolume-70450-20261019/`
(1,055 DB2 files).

`wow_data::forever_hotfix::ForeverTactKeys::load` accepted the package's real
`TactKey.db2` with count 69. Our `forever_db2::Metadata` reported records=69,
fields=1, table_hash=`0xdf2f53cf` and layout_hash=`0xcba490fc`, exactly matching
the runtime constants. The loader also requires format version 5,
`field_count()==1` and `declared_field_count()==1`, zero parent lookups, no
inline ID, and uncompressed 16-byte records.
This is real acceptance by the strict Forever DB2 consumer without relaxation;
the recorded evidence contains counts and header hashes only.

`wow_map::terrain::forever::Profile::declared_build` admits 70170 and 70205 but
rejects 70450 with `forever_terrain_profile`, so the runtime terrain/collision
profile cannot target this build. Against the package,
`InitializationRecords::load(Complete)` lacks `Map.db2`,
`BirthRecords::load(Complete)` lacks `SkillLineAbility.db2`, and
`SpellRecords::load(Complete)` fails with the generic context
`Cannot open private target item prefix`; the failed first open is
`SpellName.db2` (declaration 1990283), absent as
`encrypted_no_available_key`. The runtime's generic context string is outside
this change's ownership and is unchanged here. The redacted census classifies
these declarations as `encrypted_no_available_key`: Map
1349477, SkillLineAbility 1266278, Item 841626, ItemSparse 1572924,
ItemAppearance 982462, Spell 1140089, SpellEffect 1140088 and SpellName
1990283. `ForeverHotfixCatalog::new` was not attempted because the package
lacks its required `HotfixBlobCache` metadata cache.

This harness exercises runtime library code, not the running world server. No
real 70450 VMap/MMap artifacts exist, so collision and navigation consumers
could not be exercised. This is partial real-consumption evidence only;
complete extraction, full-world coverage, navigation, parity and release remain
open, and the runtime build gate remains an explicit pending responsibility.
The harness's key-writing subcommands were not used; no key material was
generated or appears in the outputs, which also contain no key names, client
bytes or client paths.

## 2026-10-19: typed diagnostics for build-70450 product revisions

Commit `1b4ea4e` (“Extend the typed product diagnostic to the remaining 70450
revisions”) extends `FOREVER_PRODUCT_DIAGNOSTIC` to v16/v17/v18/v19/v21; v20 is
intentionally excluded because its terrain route flattens the store error before
the assigned diagnostic layer. `prepare_domain` now registers v21's typed `Map`
read and closes the diagnostic on its error path. For v18/v19/v21 the diagnostic
sink also rejects paths inside the output package or ancestors containing it,
alongside existing client/anchor checks. With the variable unset nothing is
written; exit codes, extraction outputs, limits, omissions, admission and
contracts are unchanged.

Observed software acceptance: `--lib` 474 tests; v18–v21 CLI 28; v15/v16/v17
regressions 4/11/17; `product_v21_cli` 12; Clippy with `-D warnings` returned
0; formatting returned 0. These are the scoped results for this increment, not
a claim that the full suite ran.

Using the current-tree binary (SHA-256
`560928c1bbed00dbd5fe3ab1423d16298ebc8b9206bb865c128a001a2d388dec`), the
canonical v21 plan (build 70450, mask 57, map 2) returned rc 9 and the
unchanged CLI JSON (`local_store_no_verified_encoding`, `component:null`) in
both locales. enUS now writes a typed `db2`/`db2_table` diagnostic for file data
ID 1349477: `NoLocalEncoding`, `missing=1`, `encrypted=0` (no local Map index
prefix). esES writes `encrypted=1` and
`blte_code=blte_encrypted_unsupported`; with decryption disabled, no keyring is
consulted, so this differs from the provided-key route's
`blte_encryption_key_unavailable`. With the variable unset, rc 9 and the same
JSON produce no diagnostic file; neither run created a package directory.
Evidence is retained at
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/v21-real-20261019/`
(`README.txt`, `diag-v21-typed.jsonl`, `diag-v21-esES.jsonl`).

Independent audit status: `passed`, with three non-blocking observations: v20's
exclusion has no extract-level test (only static review and an inspect test); an
unanchorable `--output` can yield `product_disk_path`/`product_disk_changed`
instead of `product_diagnostic_path` when opt-in diagnostics are enabled; and
the CLI summary remains `component:null` for this domain-preparation failure.
The verified source reading used the local reference clone
`/home/joe/projects/dream/wow/rustycore/target/forever-cpp-reference`, remote
`https://github.com/advocaite/TrinityCore.git`, branch `forever`, HEAD
`02245dcd245e7433e524577656177723d3e4992e`. Reads were made in read-only mode
with `GIT_NO_LAZY_FETCH=1` and `GIT_OPTIONAL_LOCKS=0`, so the reference clone
would neither fetch blobs over the network nor be modified. The clone is partial
(`blob:none`) and its working tree has deleted files, so blobs were read with
`git show HEAD:<path>` and `git grep HEAD`. The local reference is configured in
`.opencode/environment.sh` (`RCE_FOREVER_CASC_REFERENCE`) and documented in
`docs/opencode-orchestration.md`; earlier failed attempts for this verification
remain historical only, not active blockers. The flag is
`CASC_OVERCOME_ENCRYPTED` (`0x00000020`); `CASC_OPEN_OVERCOME_ENCRYPTED` does not
exist, and the comment at `dep/CascLib/src/CascLib.h:96` says an encrypted block
without a key is zero-filled and returned as success. The wrapper enables this
only when requested: `src/tools/extractor_common/CascHandles.h:50-51` gives
`zerofillEncryptedParts` a default of `false`, and
`src/tools/extractor_common/CascHandles.cpp:277-278,298-299` applies it when
opening. Exhaustive enumeration at this pin of every CASC `OpenFile` call site
under `src/` establishes that the only caller passing `true` is the DB2 path
(`src/tools/extractor_common/DB2CascFileSource.cpp:25`). Terrain and VMap callers
pass only two or three arguments and therefore use the default:
`src/tools/map_extractor/System.cpp:1320` and `:1373`,
`src/tools/map_extractor/loadlib.cpp:36` and `:63`,
`src/tools/vmap4_extractor/cascfile.cpp:28` and `:46`, and
`src/tools/vmap4_extractor/gameobject_extract.cpp:76`. This exclusivity is
verified by enumerating those call sites at this pin, not inferred from a partial
grep. In `dep/CascLib/src/CascReadFile.cpp:648-655`, the code comment says “We
overcome missing decryption key by zeroing the encrypted portions”; it calls
`memset(..., 0, ...)` and returns `ERROR_SUCCESS` only when
`dwErrCode == ERROR_FILE_ENCRYPTED && hf->bOvercomeEncrypted`. Actual decryption
is handled by `case 'E'` at `dep/CascLib/src/CascReadFile.cpp:588-600`.

The public list is fetched at runtime:
`src/tools/extractor_common/CascHandles.cpp:170-175` (`LoadOnlineTactKeys`)
downloads `raw.githubusercontent.com:443/wowdev/TACTKeys/master/WoW.txt` once
and imports it with `CascImportKeysFromString`;
`src/tools/extractor_common/CascHandles.cpp:205,245` invokes
`LoadOnlineTactKeys` when opening the store, and failure only prints
“Failed to load additional online encryption keys, some files might not be
extracted.” CascLib exposes only import APIs
(`dep/CascLib/src/CascLib.h:417-418`); this fork does not include a key table.
It uses only the same public `wowdev/TACTKeys` list already tested with its own
pin, which has no key for these declarations. In DB2,
`src/tools/extractor_common/DB2CascFileSource.cpp:70` calls `Process` only when
`HasTactKey(TactId)` and otherwise omits the section.
`src/tools/map_extractor/System.cpp:1234-1235` rewrites a section TactId to the
known marker `DUMMY_KNOWN_TACT_ID` (`0x5452494E49545900`, “TRINITY”,
`src/common/DataStores/DB2FileLoader.h:71`; treated as known in
`DB2FileLoader.cpp:118,1928`) only when the key is present.
`src/tools/map_extractor/System.cpp:1293-1299` counts a file when
`ExtractDB2File` returns true, skips paths that already exist without recording
the reason, and prints “Extracted %u files”; accordingly, a file with
zero-filled frames lacking a key counts as extracted just like a complete one.
For terrain/VMap, a missing key makes the read fail and the tile/model is
omitted. Thus the fork uses only the public list already tested negative: DB2
zero-fills frames without a key and counts them as extracted, while omitting
encrypted sections without a key; terrain/VMap omit the tile/model when the read
fails. The fork working (a running game or server) does not prove it has the
missing content keys; attributing those keys to it would be incorrect. This is
source reading at that pin, not an execution, and the final state of a fully
encrypted DB2 file was not traced. `docs/forever-completion.md` already recorded
the same conclusion at the prior pin
`8c5325b37dfa155450a9e87f213965f6e6c00afe`; this reading corroborates it at the
current pin and does not replace it.

This is a diagnostic improvement only: it does not decrypt content, unblock an
extraction, close any extraction gate, or change policy.

The initial qualification of `1b4ea4e` omitted the contract suite; a later
`python3 -B -m unittest discover -s tests/contracts -p 'test_*.py'` run found two
source-text pins broken by the dispatch and preflight changes, and they are
corrected here. In the same validation pass, the distribution suite passed 167
tests with one skip.

## 2026-10-19: Linux distribution revalidation at the typed-diagnostic revision

The retained run directory is
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/distribution-20261019T125011Z/`;
builds `a` and `b` each contain 1,027 regular files. The acceptance observed
HEAD `4936f3b` with `dirty_files=0`, so for the first time the packaged source
matches a published commit. Builds A and B both exited zero with schema
`forever-distribution-v1`, 930 inventory files and source SHA-256
`5bb69a09ecf9a55edfe891cef5fdca6e4c0992229cef76d7aed15bef177f19dd`; both
archives have SHA-256
`190b7636b37ad793d2bdd7ba82a5ba2639847893eae4ac0f822223cc4bcb5a34` and both
packaged binaries have SHA-256
`ad7f115def525125fa20263f29079a723d246574fbac6e2f75a7561358fa6dfc`. Local
rehashing confirmed the two archives are byte-identical. Each archive contains
931 entries (930 inventory files plus the manifest).

`python3 tools/package_forever.py verify --archive <a>/forever-extractor-linux.tar.gz`
returned `status: verified`, 930 files and a matching binary SHA-256. The first
moved-source rebuild attempt was rejected with `distribution_input`/
`toolchain_missing` because the user service did not have `rustup` in `PATH`
(the invocation omitted `~/.cargo/bin`); that failure is retained. The corrected
invocation, with `~/.cargo/bin` in `PATH`, ran in
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/distribution-rebuild-20261019T125321Z/`
over the unpacked archive and returned `status: rebuilt`. Both
`rebuild2/bin/forever-extractor` and
`rebuild2/target/release/forever-extractor` have SHA-256
`ad7f115def525125fa20263f29079a723d246574fbac6e2f75a7561358fa6dfc` and are
4,271,224 bytes. That directory retains `unpacked` (931 files) and `rebuild2`
(1,023 files).

CLI smoke on the unpacked binary from the verified archive reports `help_rc=0`,
`inspect_help_rc=2`, `extract_help_rc=2` and `verify_help_rc=2`; `--version`
returns `product_usage` (there is no version subcommand). The packaged binary is
the pure Rust `--no-default-features` build; searching it for `CascOpenFile`
returned zero matches. It nevertheless reads the real client through the Rust
local store: a bounded real acceptance was executed with exactly this binary,
recorded in the entry below. Reproducible packaging and full real admission
remain separate gates.

On the same HEAD, `python3 -B -m unittest discover -s tests/contracts -p 'test_*.py'`
reported 423 tests OK, and `python3 -B -m unittest discover -s tests/distribution -p 'test_*.py'`
reported 167 tests OK with one skip.

Archive integrity, byte-for-byte identity and a moved-source rebuild do not
establish real extraction, runtime acceptance, full-world coverage or publication
authorization; the package remains a local candidate, and encrypted content
without an available key keeps routes depending on Map, GameObjectDisplayInfo
and models blocked.

## 2026-10-19: bounded real acceptance with the packaged candidate

Producer: the verified archive from
`distribution-20261019T125011Z`, unpacked at
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/distribution-rebuild-20261019T125321Z/unpacked/bin/forever-extractor`,
SHA-256 `ad7f115def525125fa20263f29079a723d246574fbac6e2f75a7561358fa6dfc`,
4,271,224 bytes; source HEAD `4936f3b`, clean tree.

Run directory:
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/packaged-real-v20-20261019T125937Z/`
(retains `README.txt`, both plans, the four stdout files and both packages).

Profile: forever-product v20, build 70450, locale esES, index contiguous, root
header-50893-v2, decryption disabled, components `maps`, pack true.

Plan `map:48`: `inspect` rc 0 with `status: admitted` and
`availability_checked: false`; `extract` rc 0 with
`status: selected_producers_complete` and a verified package of 2 files / 4,756
bytes; `verify` rc 0 and `verify-links` rc 0, both `status: verified`.
`maps/0048.tilelist` is the zero-tilelist case (WDT unavailable, MAIN unknown)
admitted by the v20 omission policy, so this plan yields no tiles.

Plan `map:0`: `extract` rc 0 with `status: selected_producers_complete` and a
verified package of 738 files / 57,366,499 bytes; `verify` rc 0 and `verify-links`
rc 0, both `status: verified`.

Every run reports `whole_client_map_coverage: false` and
`full_extractor_complete: false`. Each package context carries `producer_sha256`
equal to the packaged binary hash above, so the real output is bound to the
reproducible candidate; the two plan hashes are
`4569cab86a6a0c9960250e5948d04853d64034d3f26b723409fd114c8134844b` (`map:48`)
and `031b823c2e0c58d32be7e359ba053cb0ec4d065861e3978b7d53173ddc56d2cc`
(`map:0`).

Parity against the earlier real run produced with the previous candidate
(`20a567190248dff16724b8ee611b93dac9d3bcf927abdda95ef58b4ec2722ae9`): 737 of
the 738 artifacts published for map 0 are byte-identical to
`probe-70450-20261019/terrain-70450/package-v20-esES/maps`; the only differing
file is `compatible-terrain-coverage-v2.tsv`, which records the selection scope
(`map:0` versus `all-available-maps`). The `0000.tilelist` is byte-identical.

The same packaged binary was also run in this directory with profile v16 (build
70450, locale esES, decryption disabled, component `db2`). Plan
`plan-v16-readable-esES.tsv` contains 1,055 DB2 declarations; `extract` returned
rc 0 in about 25 seconds with `status: selected_producers_complete` and a
verified package of 1,055 files / 24,044,516 bytes; `verify` returned rc 0.
Against the earlier real package produced with the previous candidate
(`20a567190248dff16724b8ee611b93dac9d3bcf927abdda95ef58b4ec2722ae9`),
`probe-70450-20261019/extract-readable/package-esES-highvolume-70450-20261019`,
1,055 of 1,056 compared files are byte-identical. The only difference is
`forever-package.json`, which records the producer and plan hashes.

Profile v19 (components `db2,gt,cameras`, including the `CinematicCamera` DB2
table) returned rc 0 from `extract` with `status: selected_producers_complete`
and a verified package of 31 files / 165,535 bytes; `verify` returned rc 0.
Against `probe-70450-20261019/gt-cameras-70450/package-v19-esES`, 31 of 32
compared files are byte-identical; the only difference is
`forever-package.json`. The packages contain ten `cameras/FILE*.xxx` files,
`dbc/esES/CinematicCamera.db2` and GT table files; the camera files remain raw,
opaque files.

This is a bounded single-map real read bound to the packaged candidate, not
full-world coverage, not a complete extraction, not runtime acceptance and not
publication authorization; encrypted content without an available key keeps the
strict DB2, collision and navigation routes blocked, and
`whole_client_map_coverage` stays false. Byte-for-byte parity with earlier runs
does not expand coverage: these runs cover the same available client subset, and
there is still no complete extraction, runtime acceptance or publication
authorization.

## 2026-10-19: v21 domain blocker, gameobject scope and the runtime build gate

### v21 domain derivation

The `prepare_domain` blocker in v21 is not avoidable within the current
contract. In `crates/forever-extractor/src/driver.rs:438-519`, profiles v14–v18
return `Ok(None)` at line 444. For v21, the driver locates `Map` in `plan.db2`
(:451-456), reads it strictly through
`read_file_data_id_with_limit(..., DB2_FILE_BYTES)` (:461), rejects an empty
result or a byte-limit hit (:472-474), validates it with
`validate_db2(plan, "Map", &bytes)` (:483), and derives the domain with
`Domain::derive_70450` (:492-497). That calls `map_domain.rs:39-45` and then
`source::read_vmap_maps_70450(bytes)` at `map_domain.rs:57`; the 70450 path does
not accept partial sections (`terrain_sources.rs:179-184`). An encrypted
section byte propagates an error before package creation (`driver.rs:378-386`).
The v21 invariant is explicit in
`contracts/forever-product-contract-v21.json:72`: “Availability/partial readers
are not used for domain derivation”; encrypted or unavailable bytes are fatal.
Reusing the available-sections reader therefore requires a new versioned
contract review; v21 is unchanged.

Ancestor closure already exists in
`crates/forever-casc/src/collision/plan.rs`: `MapSelection::MapAndAncestors`
at lines 41-44 and 221-332 includes `MissingParent`, `CopiedParent`, and
`InactiveMap`. The collision family already feeds that closure from an
available Map source: `crates/forever-casc/src/collision/compatible/world.rs:419-431`
defines `prepare` as `prepare_selected` with `plan::MapSelection::All`, `:433-440`
takes a `plan::MapSelection`, `:472-482` calls
`plan::Maps::from_materialized_selection(owner.rows(), owner.direct_records().len(), selection, ...)`,
and `crates/forever-casc/src/collision/available_70374.rs:465-505` reads the
available source and dispatches `db2::read_vmap_maps_70450` for the build-70450
target. What the available reader does not do is satisfy v21's strict
`prepare_domain` contract, which is the separate finding above. Any profile that
derives a materialized domain with parent closure must still reject an ancestor
in an unavailable section.

### Global gameobject scope

Global gameobject scope is a declared product decision, not an accident:
`gameobject_scope: global-startup-v1` is in
`contracts/forever-product-contract-v21.json:54` and
`contracts/forever-product-contract-v15.json:49`. The stage does not receive the
selected domain (`crates/forever-casc/src/collision/compatible.rs:445-450`)
and walks all direct rows (`compatible/startup.rs:243-265, 288-297, 344-349`).
The pinned C++ reference does the same: `ExtractGameobjectModels()` runs before
`ReadMapTable`/`ParsMapFiles` and has no map filter
(`src/tools/map_extractor/vmapexport.cpp:713-725` and
`src/tools/vmap4_extractor/gameobject_extract.cpp:88-117`, reference HEAD
`02245dcd245e7433e524577656177723d3e4992e`). Restricting this work by domain
would require a new versioned profile and, while `GameObjectDisplayInfo` and
models remain encrypted without an available key, would not unblock real
extraction.

### Retained real evidence for v15, map 48

`probe-70450-20261019/collision-70450/extract.stdout` records rc 9 with
`{"status":"failed","code":"collision_payload_limit","component":"vmaps"}`
under the 1 MiB limits. `extract-big.stdout`, with larger limits, records rc 9
with `{"status":"failed","code":"local_store_no_verified_encoding","component":"vmaps"}`.
The earlier typed probe recorded `NoLocalEncoding` with `encrypted=1` on the
first request of the startup stage. Neither attempt created an output package.

### Runtime integration gate remains pending

`Profile::declared_build` is gated in
`crates/wow-map/src/terrain/forever.rs:54` and admits only 70170|70205. That
file is part of uncommitted and untracked work in the runtime repository
`/home/joe/projects/dream/wow/rustycore`, at commit `544721324` on branch
`forever-extractor-static-terrain`, which has 22 dirty or untracked entries,
including `crates/wow-world/tests/production_forever_terrain.rs` and
`crates/wow-map/src/grid_map.rs`. Expanding the gate is a one-file change, but
it belongs to that other work and remains an explicit integration responsibility
pending coordination with its owner. The runtime repository has not been
modified.

Full extraction remains unmet. This entry documents why two apparently
avoidable blockers remain real blockers under the current contract and records
the outstanding runtime-integration responsibility.

## 2026-10-19: correction — model selection is not placement-only

`crates/forever-casc/src/collision/assemble/staged/models.rs:5-6` documents the
selection kernel as "every name BEFORE placement ID deduplication plus every
successful startup TempList row". Placement rows from the per-map `DirBin` are
marked `selected = true` around `:700-706`, and every row of the startup TempList
parsed from `stage.lists().temp_bytes()` is marked `selected = true` at `:713-723`.
`crates/forever-casc/src/collision/compatible/world.rs:419-440` delegates to
that kernel. A simple reordering therefore does not remove global models: a
domain scope requires coherently separated scope, lists, model archive and
coverage.

Required gameobject display IDs must not be inferred from WDT/ADT without
justifying the real correspondence: placements use static models, while runtime
gameobjects can depend on server state.

The global profile v15/v21 stays unchanged. Any new scope must be a versioned
profile with its own contract, coherently separated
scope/lists/model-archive/coverage and its own real acceptance.

The independent key investigation advanced without recovering a key (owner
commit `17484fe`); no key material changed and the four pending names remain
unavailable.

This correction narrows the remaining work to a domain-scoped model selection
with separate coverage facts, and does not by itself unblock real extraction
while the required sources remain encrypted.

## 2026-10-19: RustyCore consumes the packaged candidate's terrain (round 3)

The external harness at
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/runtime-consumption-20261019/target/debug/runtime-consumption-probe`
was compiled against the runtime at `/home/joe/projects/dream/wow/rustycore`
as read-only path dependencies, using runtime commit `544721324` on branch
`forever-extractor-static-terrain`. The runtime tree was not modified.

The inputs were real v20 packages produced by the packaged binary with SHA-256
`ad7f115def525125fa20263f29079a723d246574fbac6e2f75a7561358fa6dfc` in
`/home/joe/.local/share/rustycore-extractor-work/runs/candidate/packaged-real-v20-20261019T125937Z/`
(`package-map1` and `package-map0`). For maps 1 and 0, the harness ran
`terrain-check <package> <map> 1000`. For each tile it compared extractor
acceptance (`forever_terrain::maps::verify_70450`) with acceptance by the
runtime's own reader (`wow_map::grid_map::GridMap::parse`); at 25 points per
tile it compared the live path
`LiveTerrainHeights::grid_height_like_cpp(map,x,y)` against
`GridMap::get_height(x,y)`, and checked each height against the tile's declared
range.

Observed results:

- Map 1: `tiles=988 our_verify_ok=988 runtime_parsed=988 points=24700 invalid_holes=8 live_vs_parsed_disagreements=0 points_outside_declared_range=0`.
- Map 0: `tiles=736 our_verify_ok=736 runtime_parsed=736 points=18400 invalid_holes=14 live_vs_parsed_disagreements=0 points_outside_declared_range=0`.

`invalid_holes` counts sampled points where the runtime grid reports
`INVALID_HEIGHT` because the point falls in a hole; these points still produced
no disagreement with the live height path. In total, the runtime's own terrain
reader and live height path consumed 1,724 tiles and 43,100 points from the
packaged candidate output, with zero disagreements and zero points outside the
declared ranges. This exceeds round 1's 450 tiles / 11,250 points.

This links real runtime consumption to the packaged candidate for the available
terrain component. It does not establish the runtime build gate (`Profile::declared_build`
still rejects 70450), navigation/MMaps, collision/VMaps, full-world coverage,
complete runtime parity, or publication authorization.

### Linux build-70450 selected-map geometry v22 — 2026-10-19

The Linux Rust v22 build-70450 selected-map geometry profile is implemented and
connected through the CLI, driver, outputs, and verification. An independent
audit closed five findings: typed failure propagation in `try_render`,
modification warnings, non-tautological assertions, verification mutation tests,
and a coverage-ordinal bound. The audit fixes do not change client-derived VMap
bytes.

Bounded real acceptance used the post-audit binary
`d75acb087b49bdd759c25ff64904085f7909f7e5b2536ddcfc593123b66cce89` with an
`esES` build-70450 map-48 plan, component mask 16 (`vmaps`), decryption disabled,
and leased-append disk storage. GameObject globals were excluded by profile;
models were placement-only; `LiquidObject` was out of scope; available `Map`
included active-ancestor closure and complete liquid sources. `inspect`,
`extract`, `verify`, and `verify-links` returned 0. Extraction reported
`selected_producers_complete` and published a verified package. The persistent
service limits were `RuntimeMaxSec=180` and `MemoryMax=2G`; its private run
directory was outside every checkout.

The package has 66 files / 2,079,754 bytes, inventory SHA-256
`aa9d5cee883beea9789a3e43572d22d7062540696cd168a79729484118e31a0b`, producer
SHA-256 `d75acb087b49bdd759c25ff64904085f7909f7e5b2536ddcfc593123b66cce89`
matching the accepted binary, and source SHA-256
`8caee5a30da7aa1b0917d04b0cc79f1c214385d853e63d350a73343fe3983c8e`. It records
`full_extractor_complete: false`,
`complete_global_map_coverage_claim: false`, and
`coverage_authentication: producer_reported`. Coverage is declared by the
producer; verification does not reread source `Map` to authenticate it.

Against the same plan with the preceding binary (`0ea038c4…`), 65 of the 66
published artifacts are byte-identical (55 .vmo, 4 .vmtile, 4 .vmtileidx, 1
.vmtree, 1 .placements). Only `vmaps/selected-geometry-coverage-v1.bin` differs
among the published artifacts. `forever-package.json` and `.state/sealed/vmaps`
also differ because they incorporate producer context. No client-derived VMap
bytes changed. A private VMO read of the same package, using the producer's own
parser and retained with its private receipt, reports 55 nonempty models, 77
groups, 42,337 vertices, 47,175 triangles, 15 liquid groups, and 1,992,541 VMO
bytes. This is not C++ format parity, RustyCore runtime acceptance, or
navigation.

A separate bounded offline exercise used the existing `forever-vmap`
store/query path on the package: one root map, four tiles, 55 models, and 447
active instances loaded. Twenty-four deterministic rays derived from loaded
triangles passed local-model, instance, and store intersection checks; there
were no misses or query errors. The configured 24-query cap was reached, so the
sweep was not exhaustive. Package and crate-source hashes were stable pre/post.
Receipt SHA-256:
`cbdc9a1c64419eb3f89b0a84d714a05dd7f5e23a645d06b26899e1863097e835`. This is
reader/query evidence only, not native parity, navigation, MMaps, or RustyCore
runtime acceptance.

Earlier same-plan attempts with `enUS` and the preceding binary failed with
`local_store_no_verified_encoding` and produced no package. The local sources
include `esES`; these are retained locale-specific failures, not evidence of an
equivalent `esES` blockage or acceptance.

Format parity with the C++/TrinityCore reference, RustyCore runtime consumption,
navigation/MMaps, full-world or whole-client coverage, Windows, and release
publication remain unproven. This v22 acceptance is independent of and does not
transfer acceptance from v14, v15, v18, or v21.


## 2026-10-19: selected navigation four-tile generation checkpoint

Producer `6eb2f65` passed a bounded offline run over all four selected tiles.
Four nonempty MMap tiles plus a 40-byte global total 838,116 bytes; save/reread,
framing, exact output inventory, input/source/harness/binary guards and parent
context checks passed. The previous tile remains byte-identical. Receipt
SHA-256: `8f97cfb8d1aa745b7139c477480f6306589da6896eb2706db4c7bd5ae9022ea5`.
The selected partial-source coverage and complete LiquidType facts retain their
existing scopes. Native cross-tile queries, selected filesystem product wiring,
a v23 CLI, full-world/server acceptance and release acceptance remain open.
See the dated four-tile checkpoint in `docs/forever-navigation.md`.

## 2026-10-19: available-selected Linux filesystem API and validation

A separate Linux-only library candidate adds
`inventory::fs::available::AvailableSelectedPackage::open_70450` and
`inventory::fs::run::execute_available_selected` for one explicit map or tile
from available build-70450 Map records. The owner retains a partial
`AvailableSelectedPlan` and cannot promote it to a complete-source plan. It
requires rooted inventory for the selected map and each active ancestor,
rejects `Selection::All`, admits at most one output map and 4,096 selected
tiles, and distinguishes a valid authoritative empty tilelist from missing or
malformed input. The caller remains responsible for complete `LiquidTypes`.

Output callbacks stay provisional until `AvailableCompleted`; post-start
failures latch the owner. Pipeline/source errors preserve their exact typed
cause for a retry, while sink and output failures retain the generic `Failed`
state. Metadata, closure/planning, builder/save work and retained-owner limits
are cumulative where the implementation exposes counters; other pipeline
stages retain per-tile ceilings over the bounded tile count. This is not a
universal measured work sum or total RSS claim. The complete-source filesystem
`Package` and `run::execute` paths are unchanged.

Final offline validation of the source set identified by source-manifest
SHA-256 `9ad9bdbff8417c416226f6b8c391a473988e9692ab3d974823246cae86bc70a1`
reported 343 navigation-library tests passed, 20 ignored, and 487 product tests
passed. The navigation suite took 51.79 seconds, the product suite 72.60
seconds, and the combined run exited 0 in 143.693 seconds with unchanged source
hashes. Its receipt SHA-256 is
`54eb35d288498d5fcec432cced593ead21df456a73bab912b841ec57fe9aa238`.
Workspace Clippy with `--all-targets -- -D warnings` passed in 29.732 seconds;
receipt SHA-256 `e546b9f66aed069e59fe03a13c469d4dc10b58a4dca6084034134b8659fe2d17`.
The full contract suite passed 434 cases in 6.999 seconds, the full formatting
check passed, and `git diff --check` passed after trailing blank lines were
removed.

The earlier four-tile real generation at `6eb2f65` came from a separate manual
harness and did not use this filesystem owner. The native query proofs are also
separate from this API. No real-data filesystem-backed run, CLI profile,
complete-source v21 acceptance, full-world/server/runtime acceptance, Windows
support, or release acceptance is established. See the dated filesystem API
section in `docs/forever-navigation.md`.

## 2026-10-19: native SDK probe across four selected tiles

The bounded native SDK probe loaded, verified present, and removed all four
MMap tiles from the earlier separate manual generation, using the original v16
headers and exact unchanged Detour v7 payloads. The legacy-v15 tile container
reader rejected each v16 header as expected. The adapter did not rewrite the
inputs and did not use the new available-selected filesystem owner.

All 64 geometry-derived nearest-poly candidates resolved to distinct native
polygons. A bounded set of 256 route attempts returned 163 complete paths; 93
retained `target_not_last_poly`. At least one complete route traversed multiple
loaded tiles. These results preserve the negative outcomes and are not an
exhaustive tile-pair or route sweep.

The four tiles plus their 40-byte global total 838,116 bytes. Producer and
consumer source were `6eb2f65`; the existing SDK integration source was
`5447213`, with prior work preserved. Source, workspace, harness, toolchain,
input, binary and query guards passed. The offline build took 19.039 seconds,
the native call 0.232 seconds (0.222 seconds in the probe), and the command
20.141 seconds total under a 900-second / 3-GiB / 100%-CPU service limit.

The native binary SHA-256 is
`f35c50d5ca2c9f7edc70f5ec7bd24b4b3ec12c563840171cccfae1b0e8f3a99b`. The
receipt SHA-256 is
`517f0953d988d87c4073eeeaf1f4b03899fa5e5736c1de7230e8cab15b8d74d9`; the
independent review SHA-256 is
`515c6727018514004d00c55e2e11c7b7b6b0b79db965081cccffb6dc3211810a`.

This establishes a bounded cross-tile path through the native adapter for the
loaded tiles. It does not establish legacy `MMapManager` or filename acceptance,
server/gameplay behavior, native Trinity parity, off-mesh completeness,
full-world coverage, a CLI profile, or acceptance of the separate filesystem
owner. See the dated four-tile native checkpoint in
`docs/forever-navigation.md`.

## 2026-10-19: synthetic validation of selected-filesystem growth fix

The retained bounded real-package open failed closed with
`navigation_discovery_limit` before output; resource/input checks and source,
input and tool guards remained stable. Retained failure receipt SHA-256:
`f465eac9414f6c972b2faeeb90a59b410e2031711f772dcd82feb220a794ecfe`. A
separate bounded diagnostic run using an instrumented source copy and the same
read-only inputs stopped after owner open. It identified unconditional
capacity doubling in `fs::Budget::grow` even while capacity remained. That run
had stable guards, no outputs, and receipt
`cbd057599f6c9553031adbb5c113a5aaaa68b70b0e5a0c2691d9633c41914aec`.

The fix grows only when full without raising policy limits. The focused growth
regression passed (one test, 2.391 seconds; receipt
`e828afd6ee45edf5211936e65da6bf670c3484ba3f382077cf8462e327b0f434`). After a
format-only wrap, final validation passed: 345 navigation tests passed with 20
ignored and 487 product tests passed (127.161 seconds total; receipt
`8688d49cc10e14d9a595ba98a12f34f3a2983a59265a65c47e05aa6629b390a6`);
workspace all-target Clippy with `-D warnings` passed in 3.983 seconds (receipt
`1bbb6b95c932810c2d181aee0d13f4fb5382564481ccc4ef9e9d92b6baa074c4`); and
434 contract tests passed in 6.871 seconds; scoped formatting and diff checks
also passed
(receipt `4cee4411c340b784914884b0aab2bbf48ac34c9451e68c62ae593a5238c33cfa`).
New synthetic tests exercise growth ceilings and 64 irrelevant entries for both
complete-source and available-selected owners. Pre/post context and resource
guards were verified.

This is synthetic validation only. A real filesystem-owner rerun remains
pending, and no package output or new real acceptance is claimed. Manual real
tile generation and native SDK query evidence remain separate from this owner.

## 2026-10-19: bounded real available-selected filesystem-owner run

A real bounded run on source commit
`d0aa69ca0fc0fdf8c7b16e7db1dd760f2a516f02` passed through the Linux
build-70450 `AvailableSelectedPackage::open_70450` owner and
`execute_available_selected` runner. It admitted one selected direct Map row,
one map and four tiles. Available Map inventory remained partial, with 73
direct rows across one of four sections; the complete `LiquidType` input had
57 entries.

Strict input parsing, exclusive `0600` staging, rereads, exact inventory and
all four API guard predicates passed. Snapshots of all 1,331 tracked source
files, plus configuration, tool, input and binary checks, remained unchanged. The run emitted five files (one 40-byte
global and four nonempty MMap tiles), totaling 838,116 bytes. Each of the five
files independently matched the corresponding output from the earlier
separate manual-generation run. Producer binary SHA-256:
`15f8d862c2ef2f804b01bacf60f36f37a3f16099694f6122a92307cee14a0858`.

The selected terrain tilelist was authoritatively empty, so the run provides no
ground MAPS proof. It did not run native queries. The prior native SDK query
probe remains evidence for its separate consumer and manual inputs only; output
identity does not transfer that query result to this filesystem-owner run.

The bounded persistent unit was limited to 900 seconds, 3 GiB, one CPU and 64
tasks. Build time was 46.758 seconds and owner runtime was 8.933 seconds. The
parent-recorded total duration, including dispatch and post-context checks, was
56.094 seconds. Parent receipt SHA-256:
`01dedb51a671e9296597f195f595032aede55d073b2896ba263e8488583e4650`; worker
receipt SHA-256:
`9c3e34588b55613429b85061f38f123491897211b947ce1e6ad35c7a55762ecf`.

This is bounded acceptance for the selected filesystem owner and byte-stable
outputs on the admitted partial inventory. CLI integration, complete-source
coverage, native queries through this owner, legacy-v15 container or
`MMapManager`, filename compatibility, cross-tile query behavior, off-mesh,
ground MAPS, full-world coverage, Trinity parity, server/runtime, Windows and
release acceptance remain open. The earlier real failure and synthetic
checkpoints above remain historical and unchanged.

## 2026-10-20: bounded VMap table-growth fix and regression evidence

Issue #98 fixes unnecessary capacity doubling in the VMap store's two model
tables. Spare capacity is reused; policy limits, fallible growth, allocation
overlap accounting and prepare/commit behavior are preserved. Final validation
passed 497 VMap, 345 navigation (20 ignored) and 487 product tests in 168.533
seconds (receipt `b94a30311dbcd5b5cc3824f8b96ea20090f05e29df8a186bbccbcd6c318465a8`).
All-target workspace Clippy passed in 10.170 seconds
(`c8b797a22c83310de5db8c549093fa724c97f60502b2ebbc053ed07e6faedb5e`);
434 contract tests, scoped formatting and diff checks passed
(`f5f281c1f4d8b98c0ae06e6922c5b907ab6e61fcf0ceadf737bb28e3bd0ac7ce`).
Earlier test-only formatting/lint rejections are retained as nonfinal evidence.

A fresh offline real-component run on `1c299b797f6c0b2dec7959f774e7ea5c62f405d2`
produced the same five files (four nonempty tiles and a 40-byte global,
838,116 bytes) with all hashes equal to the prior output pins. All source,
configuration, tool, input, binary and API guard checks passed, with the actual
900-second/3-GiB/one-CPU/64-task unit limits verified. Build/runtime were
46.755/8.430 seconds; parent total was 55.580 seconds.
Parent receipt: `cb9aacda21bef46c80131c3cd7fa4a680f4def561d86938a82ad305d7743dfeb`;
independent review: `e2f8a7889484b978de838be18f09ed2bea21453675c04a4aa2b7e55409d96c0e`.

This is bounded regression evidence for the selected filesystem owner and
partial Map inventory. No ground MAPS, new CLI profile, native query,
server/runtime, full-world, Windows or release acceptance is added. See the
dated regression checkpoint in `docs/forever-navigation.md`.

## 2026-10-20: independent-reader native consumption of filesystem outputs

A bounded consumer used the latest accepted filesystem-owner global/four tiles
through external standalone MMap-v16 reader prototypes and RustyCore's existing
native SDK. Four tiles loaded/removed, 64/64 nearest queries succeeded with 64
distinct results, and 256 route attempts retained 163 complete cross-tile paths
plus 93 `target_not_last_poly` outcomes. The SDK/reader/input/binary guards and
1,434 extra toolchain/registry guards were stable. The unit enforced
900 seconds/3 GiB/one CPU/64 tasks; build/native times were 10.471/0.231 seconds.

An original finalizer scope-label mismatch was repaired through a new offline
report projection. The failed receipt and all execution artifacts are retained;
no build or native execution was repeated. Recovered receipt:
`5f57edff488d99e5e07e494ae1c5cfee91b9489e05fe3944df9ab4d5c53ae58f`;
independent root review:
`909439f37dbe55afb51ef94660227b0fd3f225c1e373e68d87047b6cc4e2c2dc`.

This is selected-output native SDK consumption only. The reader prototypes are
external; CLI generation, production manager/path compatibility, ground MAPS,
off-mesh/full-world, Trinity parity, runtime/server, Windows and release gates
remain open. Details are in the dated independent-reader checkpoint in
`docs/forever-navigation.md`.

## 2026-10-20: v23 CLI local validation remains open

The selected-navigation CLI implementation and its canonical-input-plan fix
were saved locally as `6d7dbdb` and `1d7c8dc`. Scoped validation after the plan
fix passed 641 extractor tests, 438 contract tests, Clippy, formatting and diff
checks. Its receipt is
`fd158f733f1ac48d7ca865db425ffff979509442da8bce854233a4dc9859bb13`.
This software checkpoint does not establish a successful real v23 extraction.

Two bounded real attempts were retained as failures before package acceptance:
`product_navigation_input_profile` and then `product_navigation_map_source`.
Their parent receipt hashes are
`c128edf3359befdb7c512a2f26b1ab23500121a5150dbea3bf80c9c57dfee20f`
and `de06ddc47e15a7e65332ff11e54e21474631ed10dc929d00b365e7d31472a813`.
The input-package trees remained unchanged. The first failure exposed an
incorrect requirement for DB2 outputs in a valid terrain producer plan. The
second exposed an incorrect equality between terrain-filtered and
VMap-preserved Map projection counts. The source APIs intentionally use
separate projection policies.

A bounded local diagnostic confirmed source stability and reader parity;
receipt `f90b232882ce10ec5454e50c45b7e89d7708e71fa608e593f99c1f63def58672`
is diagnostic evidence only. A separate source audit identified rejection of
valid empty BLTE frame ranges as a latent defect; this was not observed in the
real diagnostic. Investigation records and raw local outputs remain private.

The next gate is the versioned identity/count correction, a connected synthetic
CASC-to-v20/v22-to-v23 CLI success case, and then a newly pinned real CLI run
including offline verification and interruption/resume. Real CLI, full-world,
production manager/runtime and release acceptance remain unestablished here.

## 2026-10-20: bounded real v23 CLI succeeds after projection correction

Commit `4030a54` separates terrain-filtered and VMap-preserved Map counts in
inner identity v2 and preserves authenticated zero-length range facts. Nineteen
focused v23 tests, library Clippy and the profile contract passed with receipt
`5703c879268b36df22ae4cdffb73bacb314443b90c27c045afda2efec20e246c`.

The newly pinned binary passed all ten bounded real CLI cases: extraction,
offline verification, linked inputs, expected errors, controlled interruption
and fresh-process resume with both verifiers. Receipt:
`53c65727db2e7b7b7d5b5b9f6888ae36c935b1bae45b1506ad1c6385fb103bd9`.
The six-artifact package totals 842,691 bytes. Its four nonempty tiles and
40-byte global total 838,116 bytes; all five match the preceding filesystem-owner
payload hashes. Fresh/resumed manifests are identical and input packages remain
unchanged. The run took 41.244 seconds under actual 900s / 3 GiB / one CPU /
64-task limits. Detailed scope and receipt hashes are in the
[navigation checkpoint](forever-navigation.md#2026-10-20-bounded-real-v23-selected-navigation-cli).

The connected synthetic CLI fixture and final full extractor-target software
closeout remain pending. This selected terrain inventory is empty; complete
source coverage, nonempty ground MAPS, production manager/server, full-world,
Windows and release acceptance remain open. No key-recovery result is implied.

The connected synthetic CLI follow-up now passes ten integration cases and
targeted Clippy (receipt
`c825d0e2e69b162f2741859ced6c85a733ed653b398722b1345ef3004b79d12d`).
It uses one synthetic local source to generate sealed v20/v22 packages, then
v23 navigation with a nonempty tile and both verifiers. The real producer
sources/dependencies are unchanged; final extractor-target regression follows.

Final extractor-target closeout passed 649 Rust tests across 22 test binaries,
438 contracts, all-target Clippy, formatting and diff checks. Receipt:
`5b4b605819af0277dbaa750cc79508eff50eb7ee6f8e416fe2c1d575841b034a`
(287.467 seconds; actual 600s / 3 GiB / one CPU / 64 tasks). Runtime producer
sources, manifests, lockfile, toolchain and registry pins remain unchanged from
the accepted real CLI run; follow-up changes are test fixtures and documentation.
This completes this selected Linux CLI software checkpoint, with the broader
coverage, manager/runtime, distribution and release gates still open.

## 2026-10-20: nonempty terrain and selected navigation accepted

PR #101 merged into `forever` at `501f654`; all six exact-head CI checks passed
and its completed branch was deleted. A subsequent local-only campaign verified
the full v20 package, admitted six converted terrain tiles with zero missing
root ADTs, acquired and verified a 149-artifact v22 geometry input, and generated
v23 navigation. All four v23 stages passed; eleven candidates produced eight
nonempty tiles and three empty outcomes, with ten artifacts / 3,787,736 bytes.
Observed service limits were 900s / 3 GiB / one CPU / 64 tasks; elapsed 52.846s.
Inputs and frozen source/tool/plan identities stayed stable. Receipt:
`f057f02ee459355f26eef4d6eec7ddb54205352de0785aa24fb48b25f4f29900`.

The earlier VMap harness `package_exists` failure and unexecuted v23 recipe
producer/verifier mismatch remain recorded locally. Neither is a recovered-key
result. The new navigation package has no native SDK, production manager/server
or full-world acceptance. Detailed scope is in the
[ground checkpoint](forever-navigation.md#2026-10-20-bounded-real-v23-navigation-with-nonempty-terrain).
Issue #102 separately versions the Linux corresponding-source closure; its
packaged-binary and reproducibility acceptance remains pending.

## 2026-10-20: v12 Linux candidate passes reproducibility and packaged CLI

Issue #102's frozen source `719faee` passed 87 packaging tests / 439 contracts.
Two fresh offline archives and binaries match; the moved-source rebuild also
matches. The three-build campaign took 171.276s. Archive `a3ff0d9d…455e3`,
binary `afbc1618…e387aa`. The extracted binary passed 37 synthetic product cases
and ten v23 CLI/fixture cases. A separate real ground campaign passed all four
stages in 54.066s and reproduced all nine navigation payloads / 3,782,524 bytes
from the earlier eight-tile ground output. Both inputs, baseline, source, binary
and plans stayed unchanged. The failed build-workspace preflight and empty-parent-
trace wrapper assertion remain retained; the latter has a separate root review
confirming 27 SIGCHLD lines and zero network syscall lines, with all 47 cases passed.
No successful product/test call was repeated.

This is bounded local-candidate qualification; the frozen archive retains its
earlier source-definition status. No production Rust/dependency changed. Complete
geometry/source/world, manager/runtime/server, Windows and release gates remain
open. Details and receipt hashes: [distribution qualification](forever-distribution.md)
and [redacted report](acceptance/forever-v23-distribution-v12-20261020.json).

## 2026-10-20: independent native SDK ground-output acceptance

The eight original ground MMap tiles pass strict v16 reading, typed projection,
native load/unload and per-tile nearest-poly checks: 98/98 nearest queries pass.
A 256-route bounded campaign finds six complete cross-tile paths; the other 250
do not reach the final polygon and their cause remains unestablished. All eight legacy v15 parses reject as expected. The 12.159-second
offline build/probe preserves all 18 integrity checks and existing integration
work. Receipt `be0c80742301fc2f650a7bea42ddaa64c5a89307b05cbfe0426c588e49a9d4fa`.
The failed inventory-shadowing harness attempt is retained separately and ran no
build/native stage. The packaged-output byte-parity check is a separate run, not
a repeated native test. Production manager/server, full-world and release remain
open. See the [native checkpoint](forever-navigation.md#2026-10-20-native-sdk-accepts-the-eight-ground-navigation-tiles).

## 2026-10-20: path-status diagnosis and selected consumer implementation

PR #103 merged into `forever` at `ee0b1d3`; its six exact-head CI checks passed
and the completed branch was removed. The accepted v12 artifacts retain their
frozen source, binary and qualification scope.

The RustyCore SDK now has an independently checked status-preserving path API
and query-node admission. Its isolated SDK acceptance passed 62 tests, scoped
formatting and clippy; the original root-lock refusal and invalid one-node
negative run remain retained. The status-aware replay took 6.358s, preserved all
256 earlier route outcomes and found six complete results plus 250 results with
Detour's partial-result detail bit. No result carried out-of-nodes,
buffer-too-small or failure bits. Receipt
`ed12740f517e860c19611527ad85e10771dfad3f660a6d205491171007361dab`.
This diagnoses the partial outcome, not its geometry/coverage/filter cause.

Issue #104 now owns the complete selected-package library consumer. The shared
canonical V23 codec, verification and bounded owned reads are authored in
`forever-navigation::package_v23`; the CLI delegates to that owner. Strict SDK
ground-payload ingress and checked manager operations are also authored. The
optional RustyCore pathfinder/worker consumer is still being connected, and
combined synthetic, actual-manager and real-package acceptance is pending.
Those new sources have not been tested by the earlier SDK campaign.

The corresponding-source profile advances to v13 for the shared admission API,
tests, consumer contract and explicit Linux navigation-to-CASC edge. Its fresh
packaging qualification remains pending. Complete extraction/geometry/world,
server gameplay/runtime, Windows and release gates remain open. See the
[consumer scope](forever-rustycore-navigation-consumer.md).


## 2026-10-20: bounded selected consumer and reproducible v13 acceptance

The shared package admission and owned reads pass 17 focused tests. The checked
native SDK passes 77 tests and clippy; the public RustyCore worker passes ten
synthetic cases plus one feature-disabled regression. Extractor qualification
composes a retained broad run, one corrected diagnostic assertion and remaining
crate continuation: 3,941 passed / 26 explicit ignores, with formatting, clippy,
436 Forever contracts and 89 packaging tests passing. The initial compilation,
private-visibility, moved-fixture and lint failures are retained. The ordinary
campaign spent 1,241.240s in its attempt units, including negative attempts, so
its 600-second performance target is not met; this is not a reset per retry.

The actual public worker loads/unloads eight real MMap16 tiles, resolves all 98
proximity queries and executes 256 cross-tile requests. Six complete / 250 partial
results match every earlier raw SDK ordinal/status/length/target fact. No node
exhaustion or small-buffer detail appears; final native tile/query counts are
zero and inputs remain unchanged. Worker receipt:
`8551686bc18b2c411ca6ed4e6504ee686f8a3c3a3a6abf643f3e63340b7c4901`.
The 250 partial routes retain their unresolved geometry/coverage/filter cause.

V13 then produced two identical fresh archives/binaries and a matching moved-source
offline rebuild (174.512s), passed 47 packaged synthetic CLI/fixture cases
(45.277s) and reproduced nine real baseline payloads (54.740s). The exact snapshot,
archive, binary and receipt hashes are recorded in the distribution/consumer
guides. The archive retains its definition-stage prose; the later status and
consumer-limit correction is documentation-only. The actual consumer request
limit is 256 references, while the lower-level SDK ceiling is 4,096.

Issue #104 remains open for RustyCore publication: its general final gate still
rejects inherited logical/session baseline drift. The physical source gate and
focused external-path policy/actual metadata graph pass; no ceiling was reset.
No server/world entry or release was activated. Full source/geometry/world,
Windows, runtime/gameplay and release remain open. Detailed investigation and
all real inputs/outputs stay outside Git in the private local laboratory.

## 2026-10-20: isolated core consumer published; merge pending

The isolated core acceptance found a new SDK root physical failure (220 lines
against 218); the earlier physical-pass wording did not establish a clean
publication candidate. Moving the three fixture-only FFI declarations to a
private module fixes it without changing cfgs, symbols, behavior or ceilings.
Seven reviewed preexisting test-only repairs are included, preserving their
original files and pending terrain/operator work.

Code `1bf5ee4b` passes workspace all-target compilation, 5,933 affected-library
tests (three ignored), ten public consumer cases and one disabled-feature case,
plus formatting, focused dependency checks and SDK Clippy. This composes retained
evidence and a pinned-reference continuation. The missing SQL-reference failure
is retained; the two existing reference files match CI's exact source pins.
No unchanged workspace or data suite was repeated to relabel that attempt green.

The general final still fails unchanged inherited logical/Session debt. Core
publication `803449bd` adds only checkpoint documentation after the tested code;
its final retains exactly that rejection with no new failure waived. Published
[RustyCore PR #1454](https://github.com/alseif0x/rustycore/pull/1454) uses only the
existing experimental inherited-debt publication exception. It is a draft,
with merge/runtime authority pending. Issue #104 stays open. The three isolated
attempts plus closing validation total 1,397.524s; the earlier ordinary target
remains unmet. Exact receipt hashes are in the consumer contract and guide.

This public status delta changes no shipped product Rust, dependency, lock or
packaging recipe. Frozen v13 retains its exact source/archive/binary evidence;
there is no claim of a new qualified archive at this later Git SHA. Complete
geometry, full-world/server/gameplay acceptance, Windows and releases remain
open. Detailed investigation stays exclusively in the private local laboratory.

## 2026-10-20: local core CI bootstrap amendment remains unpublished

Core candidate `c89279417bc39a97c703c73cc485099a852640af` records the source-only
adjacent checkout pin `3baac307329bd0391cd7f083a55e03b982081b27` with extractor
lock SHA-256 `8afafe1f5f8b9c98f53ed55155160b2a6d21f6efb5edf1d1c7f0f6e60819af27`.
Actionlint 1.7.12, Bash syntax and 16 synthetic bootstrap cases passed. Public
exact-SHA fetch/checksum and feature-disabled offline locked metadata for 38
packages passed. ShellCheck was unavailable. The initial runner lacked Cargo on
PATH after fetch; the pinned-1.98.0 resume made no source changes or redownload,
so there is no single green campaign. Focused/live bootstrap receipts are
`b95dea4b5d570f49fdfbd768ed0ad0c38fbb521f3fcaacd1a01c3532288c490e` and
`496c840cbc526adc0a58ff1a63091a6d7d7bffb000c963267db78084bd0707b2`.

The core final took 52.636 seconds and retained the same inherited rejection,
without a new failure or waiver; receipt
`c1c363146e52b039d4a61786e533e8b9cc0c4c899c0578d4328c39a92fc64e71`. GitHub
rejected push because the OAuth token lacks workflow scope. Candidate
`c89279417bc39a97c703c73cc485099a852640af` remains unpublished, PR #1454 remains
at `803449bd`, and no retry/bypass occurred. This does not change the historical
code qualification `1bf5ee4b48d8f729e806f7acddfdebad01025b58`, the existing
`documentation_only_delta_after_code_qualification` scope, or Rust/manifests/
lock/dependency policy. No new general-final or server/runtime acceptance is
claimed; merge remains pending.

## 2026-10-20: bounded consumer and manual README guide merged

RustyCore PR #1454 was squash merged into `forever` at
`984a0c6abc6ac0b00bacaaaf58224058d7297df3`. The merge is based on the unchanged
`b8330b1b5ba50c7ec870b8ca9f1f0969df8e667a`; its tree
`7d87fdb8416dd871f97314719ecd1527a29f08bf` exactly matches the qualified
publication tree from `803449bd030ca68d48b906880b78ca8a31810751`. The merged
feature branch was removed. This confirms bounded consumer publication only;
it does not transfer prior test receipts or code qualification to the merge
SHA. The tested code remains `1bf5ee4b48d8f729e806f7acddfdebad01025b58`, the
retained general-final rejection remains, and the ordinary 600-second target
remains unmet.

RustyCore README-only PR #1456 was separately squash merged at
`33820338567870954b9a4a8003aa417efefb12f1`. It documents the manual exact
sibling extractor checkout and lock pin before Cargo, plus the Rust product
build, profile and verification examples. This publication does not include
the CI bootstrap workflow amendment.

Historical bootstrap candidate `c89279417bc39a97c703c73cc485099a852640af`
remains unpublished and preserved in its original detached checkout and
receipts. The local `forever-navigation-ci-bootstrap` branch has since moved
to a prepared follow-up that requires its own committed-candidate
qualification. The required OAuth
workflow scope remains unavailable, the workflow amendment is absent, and no
retry or bypass was attempted. The README's manual preparation is published
independently and does not claim CI bootstrapping. PR #1454 and PR #1456 feature
branches were deleted after their merges. Extractor issue #104 tracks the
bounded consumer closeout; it does not cover complete Linux delivery.

All earlier acceptance counts, timings, receipts and retained failures remain
attached to their original campaigns. The v13 archive, frozen source and binary
are unchanged; this docs/status delta qualifies no new archive and transfers no
extractor-product, complete-geometry, full-world or server-runtime acceptance.

## 2026-10-24: v30 WDT omissions tolerated; later M2 acquisition failed

The qualified v30 source passed 4,166 workspace tests with 26 explicit ignores
across 74 suites, Clippy, formatting and 487 source-contract checks. The frozen
producer has SHA-256
`2c0df54f0e6b266ab475a33e587feec8dc45709f8b0b7269887fab876654e53d`.
These software results qualify that source only, not the later failed package.

Real esES run `v30-root-absent-geometry-20261024T193255Z` passed inspect and
reported two tolerated WDT ROOT absences, then exited 9 after 38 seconds with
`file_unavailable` in `models/child` for FDID 970793. Verify and verify-links
did not run. There is no final manifest, accepted prefix, complete VMap
component, full-world or runtime acceptance. Inputs remained unchanged and no
network attempt was recorded. The redacted report is
`47b3057c3f6be62bdeca22af4da5a4807ad031ac5c43c32f126543e8621bd17e`.

A separate v31 gate is being developed for the narrow case of WMO-doodad M2
requests by FDID whose raw ROOT contains no rows. Source inspection establishes
that `models/child` belongs to `convert_wmo`; direct M2 placements use
`root_m2`. The new gate must omit the absent child, its model binding and its
derived spawns while retaining the parent WMO and its placement. Direct M2,
WMO roots/groups, logical names, ADT, corruption, encryption, guard changes and
resource failures remain fatal. The initial direct-M2 design was corrected
before acceptance; no run was performed under that design. This does not relabel
v30, transfer earlier acceptance or establish that v31 has passed synthetic
validation or a real run. See [v30](forever-product-v30.md) and the versioned
v31 contract when qualified.

## 2026-10-25: v34 separates intrinsically empty WMO declarations; real gate not run

The retained v33 diagnostic established that WMO FDID 462695 was intrinsically
empty before any omission (`local_missing_m2=0`, `omitted_usable=0`), rather than
vacated by a local M2 ROOT absence. V33 correctly retained
`collision_no_valid_collision`; its failed acceptance and diagnostic remain
unchanged. V34 introduces a separate `Build70450AvailableEmptyWmoGeometryV1`
profile and RCVGEO1 v7, with `empty_wmo` immediately after and disjoint from
`missing_wmo` and `missing_m2`. It preserves RequestHeavyV1 and every other
resource limit. Any remaining geometry, binding or usable dependency stays
fatal, and neither WMO category may publish VMOs, model IDs or placements.

The current synthetic checkpoint passes 9/9 v34 plan tests, 29/29 coverage
codec tests, 65/65 compatible-VMap verifier tests, 688/688 extractor library
tests, 13/13 retained v33 CLI tests and 508 source-contract tests. An
independent Sol review found duplicate `coverage_authentication` members in the
new v34 verify JSON; the v34-only composition was corrected without changing
older profiles. The replacement CLI must prove unique JSON keys and genuine v34
extract/resume/verify behavior; the initially copied v33 CLI is not evidence.

The initial external auditor under
`artifacts/v34-acceptance-tools-20261025T195554Z` passed 18 synthetic cases,
including 16 negatives, four placement-bounds cases, six report gates and a
65-ID/two-batch probe. The retained initial `selftest.json` had SHA-256
`d447c259355617c64029a1a5a32126b81b754f83d62142bf49c45ae94bc6aa25`.
Independent review subsequently retained three tooling failures: synthetic
report promotion, incomplete GODI/Map-section/liquid validation and possible
evidence overwrite on a reused run. Those initial results are not auditor
qualification. The corrected auditor passes 32 additional parser negatives,
56 promotion cases with zero synthetic promotions and eight runner cases,
including byte-identical preservation on reuse. The coordinator repeated the
complete selftest successfully. The revised `selftest.json` has SHA-256
`7d8b53877363808e036c4a7561b9d0d21c5de606482eff7c44db75dee88027f5`.
The real gate requires exactly `missing_m2=[970793]`, `missing_wmo=[]`,
`empty_wmo=[462695]` and `RCE_V34_REAL_ACCEPTANCE=1`.

The CASC block now passes 1,820 library tests with five explicit ignores and
its complete crate targets also pass. Independent CASC review confirmed the
geometry/memory predicates; its Windows lint and stale-comment findings are
fixed, and Windows Clippy with warnings denied now passes without warnings.
The initial v34 CLI passed 20/20 cases and Clippy, but independent review found
uncovered residual-WMO modes, mutations exercised only by the test parser,
incorrect EmptyWmoOnly identity and missing ID-allocation proof. The corrected
CLI now passes 23/23 and Clippy, covering every finding. The first shared
workspace run reached its 300-second limit during v30 and was retained as
incomplete. The full rerun then passed 78 suites, 4,342 tests with 26 explicit
ignores and zero failures in 537.537 seconds; its log SHA-256 is
`524bb4fd58b7f7371fc1f49c148e240972e3689f16925233943d5b9ad691e430`.
The real v34 run nevertheless failed: inspect passed, extract exited 9 with
`collision_no_valid_collision`, and probe/verify/verify-links did not run. No
final package or prefix was accepted. Its retained acceptance SHA-256 is
`3a00385706ce85359bd5032fb47853d0a4fed9335436ddf3df1ffd81fdaf019c`.
A bounded offline parser then proved group FDID 463228 has 368 triangles,
1,104 indices, 591 vertices and one batch, without liquid. The WMO is not
intrinsically empty and v34 correctly rejects residual geometry; a distinct
unselected-geometry profile would need its own version and acceptance. The
redacted diagnostic has SHA-256
`8bbaa2e588292980ac2894d30e6c3bac446571439f233e051376d2ab43d3f68f`.
Full-world resources, complete VMap component, RustyCore runtime and
reproducible distribution remain open. See
[v34 scope and acceptance gate](forever-product-v34.md).

### 2026-10-26 — v36 synthetic material-filtered WMO geometry

The v36 completion profile now matches the emitted CASC profile,
`linux70450-available-material-filtered-wmo-collision-v1`; the previous extractor
expectation omitted `available-` and rejected the v36 product during selected
geometry coverage validation. The synthetic v36 CLI now passes 14/14 tests,
including inspect/extract/resume/verify/verify-links, material-filtered and useful
geometry controls, omission predicates, verifier mutation attacks and the
4,096/4,097 list limits. The v36 contract suite passes 5/5, and
`tools/checks fmt-check` passes after formatting only the two v36 test files.

The useful-reference fixture verifies child M2 placement and distinct model
bytes without emitting a VMO for the WMO; useful-bindings verifies both
placements of the shared model. Local missing doodad M2 remains reported as
`missing_m2=[970793]`, distinct from `missing_wmo=[462701]`; it is not classified
as material-filtered. This checkpoint records synthetic evidence only; a later
real run and its failed result are recorded below. Full-world resources,
complete VMap geometry, RustyCore runtime and reproducible distribution remain
open. See [v36 scope and acceptance gate](forever-product-v36.md).

### 2026-10-26 — v36 real run failed at collision policy limit

The run `v36-material-filtered-wmo-20261026T085714Z` inspected successfully
(exit 0), then extraction exited 9 with `collision_policy_limit`. Probe and
verify did not run (exit -1); elapsed time was 23 seconds. Network access was
false and both client and input were unchanged. No accepted prefix, audit or
geometry was produced. The retained report is
`reports/acceptance/v36-material-filtered-wmo-20261026T085714Z-acceptance.json`,
SHA-256 `dfcca8f3c29b655d5d3a0a2e9794cad7d2484bbf2edb25e29bbe9eefff039e03`.
This failure does not prove that WMO 462695 was admitted as
`material_filtered_wmo`.

Diagnostic counters: `request_calls=19243`, `reads=3362`,
`dependency_requests=4096`, `models=2118`, `source_bytes=221090913`,
`raw_bytes=31135205`, `external_bytes=269362435`,
`external_source_bytes=11872896`, `resident_bytes=314993930`,
`store_bytes=306605630`, `memory_limit_bytes=1073741824`. Associated software
evidence: 80 suites, 4,414 passed, 26 ignored, and 519 contracts; binary
SHA-256 `1a6fc2bf5de707b82ebb3e2c3e72d77a1eb2fcfd9dad4a8bee04e9ceb22f624c`, source
SHA-256 `26ab8317baead71a3434b4af7906418057344211075c65bf661169b4d4fa6625`, and
software SHA-256 `a289aeffc2aa216a731f1bce1ff24a2126fb9c5fcb0c997d4c9f820af397ff85`.
The target lists remain intended only: `missing_m2=[970793]`,
`missing_wmo=[]`, `empty_wmo=[]`, `unselected_wmo=[]`,
`material_filtered_wmo=[462695]`; no such output was accepted.

A future v37 DependencyHeavyV1 is proposed, not implemented or accepted: set
only `max_dependency_requests=16000000`, retain RequestHeavyV1
`max_requests=16000000` and all other limits, and plan coverage layout v10 for
the same intended lists. Its target status is `target-not-run`. It requires its
own versioned contract and acceptance and inherits no v36 admission claim. See
[v36 scope and acceptance gate](forever-product-v36.md).

### Product v59, schema-bound later builds — 2026-12-26

The operator chose to admit any later build whose DB2 schema is unchanged
instead of adding one revision per build. v59 admits `wowf` 1.60.x builds later
than 70862 table by table against `wowdbdefs-70862-v1`. The real build-71542 run
`v59-db2-71542-20261226T054958Z` passed inspect, extract (1,161 files /
57,360,162 bytes), verify and verify-links. Build 71619 has not been run. See
`docs/forever-product-v59.md`.

### Build 71619 and product v60 — 2026-12-26

After the client update, v59 passed on build 71619 with unchanged source: run
`v59-db2-71619-20261226T063954Z`, 1,161 files / 57,442,886 bytes. v60 adds
GameTables and cameras under the same schema rule: run
`v60-db2-gt-cameras-71619-20261226T064151Z`, 1,191 files / 57,607,719 bytes; verify and
verify-links pass. Terrain is the next component. See
`docs/forever-product-v60.md`.

### Product v61: terrain for later builds — 2026-12-26

v61 adds terrain to v60 under the same schema rule. Run `v61-all-71619-20261226T065703Z`
on build 71619: 4,587 files / 273,275,748 bytes in 132 s, with
3,322 MAPS tiles for 73 maps (2 encrypted, 2 without a WDT,
0 missing root ADTs). verify and verify-links pass. Collision is the next component. See
`docs/forever-product-v61.md`.

### Product v62: collision geometry for later builds — 2026-12-26

v62 adds VMaps to v61 under the same schema rule. Run `v62-all-71619-20261226T201759Z`
on build 71619: 16,644 files / 766,215,589 bytes in 706 s, with 69 map trees,
2,188 tiles and 5,810 models (2 maps with an encrypted WDT, 2 without one). verify and
verify-links pass. Navigation is the next component. See `docs/forever-product-v62.md`.

### Product v63: navigation for later builds — 2026-12-26

v63 builds MMaps from a sealed v62 package, without reading the client. Run
`v63-navigation-71619-20261226T212124Z` on build 71619: 3,137 files /
1,589,932,221 bytes in 10,623 s, with 69 map meshes and 3,067 of 3,722 candidate tiles
written (655 empty; 2 maps with an encrypted WDT, 2 without one). verify, verify-links
and the library reader, which checks vertical bounds, pass. RustyCore runtime acceptance
is the next step. See `docs/forever-product-v63.md`.

### Linux package v16: later builds — 2026-12-27

Source profile v16 packages v58-v63. Two fresh builds and the offline rebuild give the same
binary. Packaged run `dist16-packaged-71619-20261227T024336Z` repeated the v62
extraction of build 71619 in 679 s; verify and verify-links pass and the data is
identical to the accepted run. Two earlier runs failed and are retained: the open game
changed the client during one, and the output folder of the other was not private. See
`docs/forever-distribution.md`.
