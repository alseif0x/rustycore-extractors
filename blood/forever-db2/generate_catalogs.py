#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes catalog_rows.blood from the Rust crate's schema tables.

One row per table: name, file id, table hash or '-', layout hash, inline index,
parent index, physical field count, then the fields. A field is a kind letter
(S text, N nonlocalized text, B byte, H short, I int, L long, F float; lower
case when unsigned), its array size, and ':bits' when the decoder width differs
from the declared kind. A '!' marks an unsigned appended parent.
"""
import re
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[2]
src = root / "crates/forever-db2/src/records"
KINDS = {"String": ("S", None), "NonLocalizedString": ("N", None), "Byte": ("B", 8), "Short": ("H", 16),
         "Int": ("I", 32), "Long": ("L", 64), "Float": ("F", None)}
ROW = re.compile(
    r'TableMetadata \{ name: "([^"]+)", file_data_id: (\d+), table_hash: (None|Some\(0x[0-9A-F]+\)), '
    r"other_layout_hashes: &\[\], layout_hash: 0x([0-9A-F]{8}), index: (-?\d+), parent_index: (-?\d+), "
    r"field_count: (\d+), file_field_count: (\d+), fields: &\[(.*?)\], blockers: &\[\], "
    r"decode_fields: Some\(&\[(.*?)\]\) \},$")
FIELD = re.compile(r"FieldMetadata \{ kind: FieldType::(\w+), array_size: (\d+), signed: (true|false) \}")
DECODE = re.compile(r"(?:Kind::)?(StringArray|String|Unsigned|Signed|Float)(?:\((\d+)(?:, (\d+))?\))?")


def decoder(text):
    out = []
    for kind, a, b in DECODE.findall(text):
        if kind in ("Unsigned", "Signed"):
            out.append((kind, int(a), int(b)))
        else:
            out.append((kind, None, int(a or 1)))
    return out


def rows(path):
    result = []
    for line in path.read_text().splitlines():
        if not line.startswith("    TableMetadata"):
            continue
        name, fdid, thash, layout, index, parent, total, physical, fields, decode = ROW.fullmatch(line.strip()).groups()
        declared, wanted = FIELD.findall(fields), decoder(decode)
        assert len(declared) == int(total) and len(wanted) == int(physical), name
        out = []
        for i, (kind, count, signed) in enumerate(declared):
            letter, bits = KINDS[kind]
            text = (letter if signed == "true" else letter.lower()) + count
            if i < len(wanted):
                k, width, n = wanted[i]
                assert n == int(count), name
                if bits is None:
                    assert k == {"S": "StringArray" if n > 1 else "String", "N": "StringArray" if n > 1 else "String", "F": "Float"}[letter], (name, k)
                else:
                    assert k == ("Signed" if signed == "true" else "Unsigned"), name
                    if width != bits:
                        text += f":{width}"
            out.append(text)
        thash = "-" if thash == "None" else thash[7:-1]
        result.append(" ".join([name, fdid, thash, layout, index, parent, physical, *out]))
    names = [r.split()[0].encode() for r in result]
    assert names == sorted(names)
    return result


def reviewed():
    text = (src / "schema.rs").read_text()
    names = dict((v, n) for n, v in re.findall(r'^\s+"(\w+)" => Some\(Self::(\w+)\),$', text, re.M))
    ids = dict(re.findall(r"^\s+Self::(\w+) => (\d+),$", text, re.M))
    schemas = re.findall(
        r"Self::(\w+) => Schema \{\s*hash: (None|Some\(0x\w+\)),\s*layout: 0x(\w+),\s*index: (-?\d+),\s*parent: (-?\d+),"
        r"\s*appended_parent_unsigned: (true|false),\s*fields: &\[(.*?)\],\s*\},", text, re.S)
    assert len(schemas) == len(names) == len(ids) == 56, (len(schemas), len(names), len(ids))
    result = []
    for variant, thash, layout, index, parent, unsigned, fields in schemas:
        fields = re.sub(r"//[^\n]*", "", fields)
        assert unsigned == "false"
        out = []
        for kind, width, n in decoder(fields):
            letter = {"String": "S", "StringArray": "S", "Float": "F", None: ""}.get(kind) or {8: "B", 16: "H", 32: "I", 64: "L"}[width]
            out.append((letter.lower() if kind == "Unsigned" else letter) + str(n))
        thash = "-" if thash == "None" else f"{int(thash[7:-1], 16):08X}"
        result.append(" ".join([names[variant], ids[variant], thash, f"{int(layout, 16):08X}", index, parent, str(len(out)), *out]))
    return sorted(result, key=str.encode)


def const(name, doc, lines):
    return f"/// {doc}\npub const {name}: str = r#\"\n" + "\n".join(lines) + "\n\"#\n"


def pins(name):
    """The lines in which the Rust file names its sources."""
    return [l[3:].strip() for l in (src / f"{name}_generated.rs").read_text().split("\n")[:8] if l.startswith("// Source")]

pinned = rows(src / "catalog_generated.rs")
builds = {b: rows(src / f"wowdbdefs_{b}_generated.rs") for b in (70205, 70338, 70374, 70425, 70450, 70862)}
common = builds[70205]
for build in (70338, 70374, 70425, 70450):
    assert builds[build] == common, build
changed = [r for r in builds[70862] if r not in set(common)]
assert [r.split()[0] for r in common] == [r.split()[0] for r in builds[70862]]
text = "\n".join([
    "// SPDX-License-Identifier: GPL-3.0-or-later AND CC-BY-SA-4.0",
    "// Generated by generate_catalogs.py from the Rust crate's tables; do not edit by hand.",
    "// Schema facts: TrinityCore contributors (GPL-2.0-or-later) for PINNED and REVIEWED;",
    "// WoWDBDefs contributors (CC-BY-SA-4.0) for WOWDBDEFS and CHANGED_70862. See",
    "// contracts/WOWDBDEFS-LICENSE.md. No client data is included.",
    "// Changed 2026-12-27: joined and rewritten as text for the Blood port.",
    *(f"// From {name}: {line}" for name in ["catalog", *(f"wowdbdefs_{b}" for b in builds)] for line in pins(name)),
    "namespace db2.rows\n",
    const("REVIEWED", "Hand-reviewed schemas, which take precedence in the pinned catalog.", reviewed()),
    const("PINNED", "The pinned TrinityCore catalog.", pinned),
    const("WOWDBDEFS", "Builds 70205, 70338, 70374, 70425 and 70450, whose facts are identical.", common),
    const("CHANGED_70862", "Rows that build 70862 replaces in `WOWDBDEFS`.", changed),
])
Path(sys.argv[1] if len(sys.argv) > 1 else Path(__file__).with_name("catalog_rows.blood")).write_text(text)
print(f"reviewed {len(reviewed())}, pinned {len(pinned)}, common {len(common)}, changed {len(changed)}")
