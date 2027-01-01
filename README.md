<h1 align="center">RustyCore Extractors</h1>

<p align="center">
  <strong>Local client data → versioned server resources</strong><br>
  Rust and standalone C++ extraction tools for RustyCore.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue" alt="GPL-3.0-or-later"></a>
  <a href="https://github.com/alseif0x/rustycore-extractors/tree/forever"><img src="https://img.shields.io/badge/development-forever-6f42c1" alt="Development branch: forever"></a>
  <img src="https://img.shields.io/badge/priority-Linux-1793d1" alt="Delivery priority: Linux">
</p>

<p align="center">
  <a href="#current-status">Status</a> ·
  <a href="#build-the-rust-product">Build</a> ·
  <a href="#extract-and-verify">Extract & verify</a> ·
  <a href="#documentation">Documentation</a>
</p>

> [!IMPORTANT]
> **Forever is still in development.** Real component packages and bounded
> runtime checks exist, but complete extraction and full-world resources are not
> finished. Windows delivery is deferred.

![Extraction workflow: choose a client folder and an explicit plan, extract through local CASC, package versioned components, then verify offline.](docs/assets/extraction-flow.svg)

## What does this project do?

These tools turn a local WoW installation into resources for
[RustyCore](https://github.com/alseif0x/rustycore): DB2 tables, GameTables,
cameras, terrain, collision and navigation packages.

There are two separate version lines:

| Version | Purpose |
| --- | --- |
| [`3.4.3`](https://github.com/alseif0x/rustycore-extractors/tree/3.4.3) | Preserved C++ suite for WotLK Classic, build 51943 |
| [`forever`](https://github.com/alseif0x/rustycore-extractors/tree/forever) | Active Rust development for WoW Forever 1.60.1 Beta x64 |

The Rust CLI is `forever-extractor`. The C++ tools keep their original 3.4.3
contract even when built from `forever`.

## Current status

| Component | What works now | What remains open |
| --- | --- | --- |
| DB2 | Build-specific decoding and verification, including all 1,161 selected esES artifacts in v26: 1,055 complete and 106 explicitly partial | Encrypted sections, complete decoded content and all server consumers |
| GameTables & cameras | Real package with 20 GameTables, ten raw camera files and the selected `CinematicCamera` DB2 | Full target coverage and playback |
| Terrain & collision | Available-map terrain and selected geometry packages with offline verification | Complete geometry, C++ parity and full-world coverage |
| Navigation | Real v57 package: 3,137 artifacts, 3,067 written tiles and 69 planned maps, with bounded Detour query/load/unload checks | Complete source/geometry, movement, off-mesh coverage and server acceptance |
| Packaging | Reproducible local Linux v15 candidate and offline rebuild | Complete extractor release |
| RustyCore integration | Bounded navigation workers consume selected packages; Trinity-compatible omissions are verified | Normal gameplay, full-world resources and complete runtime acceptance |

`full_world_complete=false`, `runtime_accepted=false` and
`full_extractor_complete=false`. For detailed evidence, see the
[completion checklist](docs/forever-completion.md).

## Build the Rust product

The workspace pins **Rust 1.98.0**. Keep builds and extraction output outside
the repository and the client.

```bash
git clone --branch forever https://github.com/alseif0x/rustycore-extractors.git
cd rustycore-extractors

WORK_DIR="$PWD/../rustycore-extractor-work"
export CARGO_TARGET_DIR="$WORK_DIR/builds/rust"

# Fetch only the locked dependency closure.
cargo fetch --locked

# Build offline afterwards.
cargo build --offline --locked --release \
  -p forever-extractor --no-default-features

BIN="$CARGO_TARGET_DIR/release/forever-extractor"
"$BIN" --help
```

The fetch needs network access only when dependencies are not already cached.
Client acquisition stays local.

## Extract and verify

Choose a canonical plan for your exact client build and components from the
[product guide](docs/forever-product.md). The client is read-only. Use fresh
absolute paths outside the repositories and client installation.

For a profile without linked input packages:

```bash
PLAN=/absolute/path/to/admitted-plan.tsv
CLIENT=/absolute/path/to/matching-client
OUTPUT=/absolute/path/to/new-package

# Validate the plan without reading selected assets.
"$BIN" inspect --plan "$PLAN"

# Create the package from local client data.
"$BIN" extract --plan "$PLAN" --client "$CLIENT" --output "$OUTPUT"

# Verify it offline.
"$BIN" verify --plan "$PLAN" --output "$OUTPUT"
"$BIN" verify-links --plan "$PLAN" --output "$OUTPUT"
```

Some profiles also need sealed input packages and their exact producer plans;
others need `--scratch`. Check the versioned guide before running. Use `resume`
only for an existing interrupted run, never to bypass missing inputs.

A successful exit alone is not a compatibility claim. Verification checks the
package and its intrinsic formats, not full-world or server-runtime acceptance.

### Verify Trinity-compatible omissions

This certifies existing v51/v57 partial omission behavior without reextracting:

```bash
"$BIN" verify-trinity-compat \
  --terrain-package /absolute/path/to/v51-package \
  --terrain-plan /absolute/path/to/v51-producer-plan.tsv \
  --navigation-package /absolute/path/to/v57-package \
  --navigation-plan /absolute/path/to/v57-producer-plan.tsv
```

See [Trinity-compatible verification](docs/forever-trinity-compatibility.md).
It creates no resources and does not establish complete extraction.

### Other useful commands

- `census-db2`: keyless availability survey for an admitted build-70450 plan.
- `inspect-db2`: redacted structural inspection of selected DB2 declarations.
- `resume`: continue an interrupted extraction with its original inputs.

Use `"$BIN" --help` and the [product interface](docs/forever-product.md) for the
exact arguments of each profile.

## Build the preserved C++ suite

Requirements: CMake 3.25+, a C++20 compiler, Python 3 and OpenSSL 3 development
files.

```bash
cmake -S . -B ../rustycore-extractor-work/builds/standalone \
  -DCMAKE_BUILD_TYPE=Release
cmake --build ../rustycore-extractor-work/builds/standalone --parallel 1
cmake --install ../rustycore-extractor-work/builds/standalone \
  --prefix ../rustycore-extractor-work/artifacts/standalone
```

The suite provides `mapextractor`, `vmap4extractor`, `vmap4assembler` and
`mmaps_generator`. See the [standalone guide](docs/standalone-cpp-suite.md) for
invocation and the 3.4.3/51943 contract.

## Documentation

- [Completion checklist](docs/forever-completion.md) — current gates and remaining work
- [Product interface](docs/forever-product.md) — plans, extraction, resume and verification
- [Navigation evidence](docs/forever-navigation.md) — native reader and package results
- [Trinity-compatible verification](docs/forever-trinity-compatibility.md) — partial omissions and their limits
- [Linux distribution](docs/forever-distribution.md) — local packaging and reproducibility
- [Standalone C++ suite](docs/standalone-cpp-suite.md) — preserved legacy tools
- [Contributor operating guide](AGENTS.md) — development, data and acceptance rules

## Data stays local

- Client acquisition uses local CASC; implicit remote downloads are disabled.
- Treat the client as read-only and keep scratch/output directories separate.
- Never commit client-derived DB2, maps, VMaps, MMaps, models, cameras,
  GameTables, caches, keys or intermediate files.
- Share only synthetic fixtures and sanitized reports.

For contributions and bug reports, read [AGENTS.md](AGENTS.md) and include the
exact build, profile and sanitized reproduction steps.

## License and attribution

Project code is licensed under **GPL-3.0-or-later**. Preserve the original
TrinityCore and third-party notices. See [LICENSE](LICENSE),
[NOTICE.md](NOTICE.md), [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and
[LICENSES](LICENSES).

World of Warcraft belongs to Blizzard Entertainment. This project is not
affiliated with, endorsed by, or sponsored by Blizzard Entertainment.
