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
| `forever-db2` | | pending |
| `forever-platform` | | pending |
| `forever-vmap` | | pending |
| `forever-casc` | | pending |
| `forever-navigation` | | pending |
| `forever-extractor` | | pending |

```bash
cd blood && blood check && blood test && blood lint
terrain-parity/run.sh NEW_WORK_DIR   # needs cargo too; compares with Rust
```

The comparison uses synthetic cases only. It does not establish extraction of
a real client.
