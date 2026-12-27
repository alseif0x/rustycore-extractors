# Blood port

A port of the Rust crates to [Blood](https://github.com/anomalyco/blood), one
package per crate. The Rust crates remain the reference: a package counts as
ported only when its output and error codes match them byte for byte.

The compiler is pinned to 0.0.24 in `workspace.blood`. Blood is pre-alpha and
makes no compatibility promise before 1.0, so change the pin only together with
a new comparison run.

| Rust crate | Blood package | State |
|---|---|---|
| `forever-terrain` | `forever-terrain` | ported; synthetic comparison identical |
| `forever-db2` | `forever-db2`, `db2-inspect` | ported; synthetic comparison identical |
| (all programs) | `forever-arguments` | reads the arguments as text |
| `forever-platform` | `forever-platform` | Linux part ported and tested; Windows is deferred |
| `forever-vmap` | `forever-vmap` | ported; synthetic comparison identical (Linux file source) |
| `forever-casc` | `forever-casc`, `casc-tools` | storage, tables, game tables, cameras, packages, terrain runs, collision and the command-line tools ported; synthetic comparison identical |
| `forever-navigation` | `forever-navigation` | ported; synthetic comparison identical |
| `forever-extractor` | `forever-extractor`, `forever-extractor-cli` | every command and plan version ported; synthetic comparison identical |

```bash
cd blood && blood check && blood test && blood lint
terrain-parity/run.sh NEW_WORK_DIR   # needs cargo too; compares with Rust
db2-parity/run.sh NEW_WORK_DIR
vmap-parity/run.sh NEW_WORK_DIR
navigation-parity/run.sh NEW_WORK_DIR NEW_CASE_DIR
extractor-parity/run.sh NEW_WORK_DIR   # PACKAGE_DIR for a place outside any Git checkout; fastest in memory
casc-parity/run.sh NEW_WORK_DIR NEW_CASE_DIR   # the second outside any Git checkout
casc-tools/run.sh NEW_WORK_DIR NEW_CASE_DIR
```

Known differences: the Rust crate counts every byte a collision run holds, and
stops at a memory ceiling. The port bounds the counts and sizes instead. When a
collision run fails, the events before the failure may differ; the code does not.

Building a navigation tile counts memory and work like the Rust crate. The scan of
the package folders limits only the number of files and of looks at them.

A run with omitted files (builds 70425 and 70450) keeps in memory what the Rust
crate keeps in private files on disk. The Rust crate also reads each of its maps
again with room for only the fullest tile, and refuses a sound tree that needs
more with `assembly_bih`. The port accepts it, and the comparison allows for it.

The strict disk plans (3 to 6, 8 and 21) read their maps again in the same way, so
the same holds for them.

The Rust crate spreads a disk run over private files, whose sizes the plan limits.
The port keeps that in memory: it checks the scratch folder, its space and its
rights in the same way, but writes nothing there and does not enforce the limits of
the files between. All maps of a package are checked before the first is written.

The checks of collision geometry leave out the Rust crate's own count of its memory.

A failure report (`FOREVER_PRODUCT_DIAGNOSTIC`) at a resource limit has `null` for
`resident_bytes`, `external_bytes` and `external_source_bytes`, for the same reason.

Paths must be UTF-8. An argument that is not gives a usage error, and such a value of
`FOREVER_PRODUCT_DIAGNOSTIC` counts as a bad path. If the answer itself cannot be
printed, the Rust programs panic with exit code 101 and these end with 1.

`forever-casc-probe` and `--backend native` need the native CascLib library, which the
default Rust build leaves out as well; they are not ported. Neither are the example
programs under `crates/*/examples`.

Navigation is made from finished packages. The Rust crate keeps them locked while
it works; the port checks them before and once more afterwards, so a package that
changes for a moment and changes back would go unseen. This holds for navigation of
one map (plan 23) as well. The switches
`RCE_V52_DEBUG` to `RCE_V57_DEBUG` and `RCE_V56_DEBUG_MESH`, which print Rust values,
have no counterpart.

The comparison uses synthetic cases only. It does not establish extraction of
a real client.
