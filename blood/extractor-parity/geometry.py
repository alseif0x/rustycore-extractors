# SPDX-License-Identifier: GPL-3.0-or-later
"""The geometry of a package and its record, for packages.py."""
import hashlib, re, struct
P = struct.pack; sha = lambda b: hashlib.sha256(b).digest()
OLD = (14, 15, 18); NEW = (22, *range(28, 52), 62); OBJECTS = 'vmaps/GameObjectModels.dtree'; OLD_PATH = 'vmaps/compatible-collision-coverage-v1.bin'
MAP, OBJECT, MATERIAL, TYPE = 1349477, 1266277, 1132538, 1371380
level = lambda v: 1 if v in (22, 28) else v - 27 if v <= 49 else 22
text = lambda t: P('<I', len(t.encode())) + t.encode()
ids = lambda l: P('<I', len(l)) + b''.join(P('<I', i) for i in l)
model = lambda i: 'FILE%08X.xxx' % i

class World:
    """One world of the pool. Every map of it can stand for any map number."""
    def __init__(s, path):
        s.path = path; s.maps = [l.split('\t') for l in (path / 'maps').read_text().splitlines()]
        s.parent = [int(m[0]) for m in s.maps]; s.count = [int(m[1]) for m in s.maps]; s.models = [[n for n in m[2].split(',') if n] for m in s.maps]
    def files(s, j, i):
        """The proof, tree and tiles of map j under the number i."""
        read = lambda n: (s.path / n).read_bytes(); base = 'vmaps/%04d/%04d' % (i, i); yield 'vmaps/coverage/%04d.placements' % i, read(f'{j}.bin'); yield base + '.vmtree', read(f'{j}.tree')
        for f in sorted(s.path.glob(f'{j}_*')): yield f'{base}_{f.name.split("_", 1)[1]}', f.read_bytes()

def object_rows(R, n, missing=(), encrypted=()):
    """Display number, file and outcome of every row. Files 100 to 105 have collision."""
    pick = [(0, 0), (301, 1), (302, 3), (303, 4)] + [(i, 2) for i in range(100, 106)] * 2 + [(i, 5) for i in missing] + [(i, 6) for i in encrypted]
    return [(d, *R.choice(pick)) for d in R.sample(range(1, 500), n)]
def lists(rows):
    """The first list of the models with collision, and the final one."""
    temp, tree = b'VMAP04E\0', b'VMAP_4.E'
    for d, f, o in rows:
        if o == 2: temp += P('<I', d) + text(model(f)); tree += P('<I', d) + text(model(f)) + P('<6f', -1, -1, -1, 1, 1, 2)
    return temp, tree
def table_facts(total, hidden, rows, copies, sections, old):
    """What was read of a table. `sections`: rows, copies, admitted."""
    r, c = (sum(x[k] for x in sections if x[2]) for k in (0, 1)); whole = all(x[2] for x in sections)
    n = P('<QQBB', total, total - hidden, whole and not hidden, 1) + P('<4Q', sum(x[0] for x in sections), sum(x[1] for x in sections), r, c)
    s = b''.join(P('<IIIB', i, *x) for i, x in enumerate(sections)); return n, P('<Q' if old else '<I', len(sections)) + s
def liquid(old, i, b, rows, copies, made):
    return P('<IQ', i, len(b)) + bytes(b[:4]) + P('<3Q', rows, copies, made)

def old_record(R, context, build, chosen, world, maps, rows, inventory):
    """`maps`: id, node of the world, parent, WDT, listed, present; in file order."""
    direct = len(rows); at = {m['id']: m for m in maps}; depth = lambda m: 0 if m['parent'] is None else 1 + depth(at[m['parent']]); parents = {m['parent'] for m in maps}
    out = b'RCVMCV1\0' + text(context) + P('<BI', chosen is not None, chosen or 0) + text(f'linux{build}-compatible-disk-world-gnu15-native-order-coverage-v1')
    for i, n in ((MAP, len(maps)), (OBJECT, direct)):
        a, s = table_facts(204 + R.randrange(9999), 0, n, 0, [(n, 0, True)], True); out += P('<I', i) + a + P('<Q', n) + s
    for i in (MATERIAL, TYPE): k = R.randrange(9); out += liquid(True, i, b'WDC5' + bytes(300), k, 0, k)
    out += P('<Q', direct) + b''.join(P('<QIIB', n, d, f, o if o < 5 else 0) for n, (d, f, o) in enumerate(rows))
    out += P('<Q', len(maps))
    for n, m in enumerate(maps): out += P('<IBIIBQQB', m['id'], m['parent'] is not None, m['parent'] or 0, m['file'], m['file'] != 0, n, depth(m), m['id'] in parents)
    used = sorted((m for m in maps if m['listed']), key=lambda m: m['id']); out += P('<Q', len(used)); cells = {}; own = missing = with_records = replays = empty = cached = total = low = 0
    for m in sorted(used, key=depth):
        if not m['present']: continue
        up = cells.get(m['parent']); n = world.count[m['node']]; c = bytearray(4096); spots = R.sample(range(4096), 4); theirs = up or bytes(4096); m['global'] = n and R.choice([0, 0, 1])
        for k in spots[:3]: c[k] = R.choice([1, 2])
        if n and not m['global']: c[spots[3]] = 3
        for k in range(4096):
            if c[k] < 2 and theirs[k] & 3 > 1:
                if theirs[k] & 3 == 3 and not n: c[k] = 2  # A map without models gets none from its parent.
                else: c[k] |= (theirs[k] & 3) - 1 << 2
        cells[m['id']] = bytes(c); total += n; low += m['global'] + sum((v & 3 == 3) + (v >> 2 == 2) for v in c)
        missing += sum(v & 3 == 1 for v in c); own += sum(v & 3 > 1 for v in c); replays += sum(v > 3 for v in c); empty += sum(v >> 2 == 1 for v in c); cached += (m['id'] in parents) * sum(v & 3 > 1 for v in c)
    for m in used: out += P('<IIBIBBQ', m['id'], m['file'], m['parent'] is not None, m['parent'] or 0, m['present'], m['present'], m.get('global', 0)) + cells.get(m['id'], b'')
    present = sum(m['present'] for m in used); n = len(used); records = max(total, low) + R.randrange(3)
    out += P('<15Q', n, n * 4096, own, present, n - present, missing, own, replays, empty, cached, records, records * R.randrange(39, 80), 5, 20 + R.randrange(9), present + own + replays)
    return out + P('<Q', len(inventory)) + b''.join(text(p) + P('<Q', len(b)) + sha(b) for p, b in inventory)

def names(v, field):
    n = level(v); series = re.fullmatch(r'linux70450-(.*)-vmap-product-v1', field['collision-profile'][0]); series = series[1] if series else ''; cover = field['collision-coverage'][0]
    if v == 50: cover = 'linux70450-gameobject-root-encrypted-unavailable-material-filtered-wmo-coverage-v22'; series = 'gameobject-root-encrypted-unavailable-material-filtered-wmo'
    if n == 1: return cover, 'linux70450-selected-map-geometry-v1', 'available-map-active-ancestors-v1', 'vmaps/selected-geometry-coverage-v1.bin'
    if v == 29: return cover, 'linux70450-available-map-geometry-v1', 'available-map-all-active-v1', 'vmaps/available-geometry-coverage-v2.bin'
    if v == 51: return cover, 'linux70450-db2-terrain-liquid-vmap-geometry-v1', 'db2-terrain-liquid-vmap-available-map-domain-v1', 'vmaps/available-db2-terrain-liquid-gameobject-root-encrypted-unavailable-geometry-coverage-v1.bin'
    if v == 62: return cover, 'linux-schema70862-available-map-geometry-v1', 'available-map-root-or-encrypted-wdt-omissions-v1', 'vmaps/available-schema-bound-geometry-coverage-v1.bin'
    short = {30: 'root-absent', 31: 'model-root-omissions', 32: 'request-capacity'}.get(v, series.removeprefix('available-'))
    return cover, f'linux70450-{series}-v1', f'{series}-v1', f'vmaps/available-{short}-geometry-coverage-v{n}.bin'
RESOURCES = {**{n: 'request-heavy' for n in range(5, 10)}, 10: 'dependency-heavy', 11: 'source-heavy', 12: 'read-heavy', 13: 'model-heavy', 14: 'source-expanded', 15: 'model-output-expanded', 16: 'model-bytes-expanded', 17: 'source-expanded', 18: 'placement-expanded', 19: 'assembly-expanded', 20: 'gameobject-expanded', 21: 'gameobject-missing-root-expanded', 22: 'gameobject-root-encrypted-unavailable-expanded'}

def new_record(R, v, field, context, chosen, maps, table, liquids, objects, omitted, inventory, extra=''):
    """`table` and the first of `objects`: size, hidden bytes, sections, rows with the copies."""
    n = level(v); cover, codec, domain, path = names(v, field); has = n >= 20
    go, mo = {20: ('available-fdid-direct-v1', 'placement-and-gameobject-v1'), 21: ('available-fdid-direct-missing-root-v1', 'placement-and-gameobject-with-missing-root-v1'), 22: ('available-fdid-direct-root-absent-or-encrypted-unavailable-v1', 'placement-and-gameobject-with-root-absent-or-encrypted-unavailable-v1')}.get(n, ('excluded-by-profile-v1', 'placement-only-v1'))
    only = has and R.random() < .06 or not has; mo = 'placement-only-v1' if only else mo
    bit = lambda b: bytes([b]); out = b'RCVGEO1\0' + P('<I', n) + text(context) + (P('<I', chosen) if n == 1 else b'') + text(cover) + text(codec) + text(domain) + (b'\1' if n >= 3 else b'') + text(go) + (text(mo) if R.random() > .01 else text('x') + R.choice([b'', P('<I', 4097)])) + text('available-section-map-partial-scope-v1') + b'\0'
    out += text(go if has else 'excluded') + text('none' if has else 'excluded_by_profile') + bit(has) + text('placement_only' if only else mo) + text('complete-LiquidMaterial-LiquidType-v1') + text('out_of_scope') + b'\0\0' + P('<IQI', OBJECT, has and 1 + R.randrange(9), 0x3FF)
    size, hidden, sections, made = table; a, s = table_facts(size, hidden, 0, 0, sections, False); out += P('<I', MAP) + a + P('<Q', made) + s + P('<I', 2) + b''.join(liquids)
    at = {m['id']: m for m in maps}; depth = lambda m: 0 if m['parent'] is None else 1 + (depth(at[m['parent']]) if m['parent'] in at else 0); used = sorted((m for m in maps if m['listed']), key=lambda m: m['id']); parents = {m['parent'] for m in maps}; out += P('<I', len(used))
    for m in used: out += P('<IBIIIB', m['id'], m['parent'] is not None, m['parent'] or 0, m['file'], depth(m), m['id'] in parents) + (bit(not m['present']) if n >= 3 else b'') + (bit(m.get('encrypted', False)) if v == 62 else b'')
    if n >= 4: out += b'\1' + ids(omitted[0])
    if n >= 5: out += text(f'linux-collision-{RESOURCES[n]}-resources-v{2 if n == 17 else 1}')
    if n >= 6: out += b'\1' + ids(omitted[1])
    for k in (2, 3, 4):
        if n >= k + 5: out += ids(omitted[k])
    if has:
        (size, hidden, sections, made), rows, temp, tree = objects; a, s = table_facts(size, hidden, 0, 0, sections, False); by = [sum(r[2] == k for r in rows) for k in range(7)]; gone = [sorted({r[1] for r in rows if r[2] == k}) for k in (5, 6)]; m2 = R.randrange(by[2] + 1)
        out += P('<I', OBJECT) + a + P('<Q', made) + P('<14Q', sum(r[1] != 0 for r in rows), len(rows), by[0], by[1], by[3], by[4], by[2], by[2], m2, by[2] - m2, R.randrange(99), R.randrange(999), len(temp), len(tree))
        if n >= 21: out += P('<Q', by[5]) + ids(gone[0])
        if n >= 22: out += P('<Q', by[6]) + ids(gone[1])
        out += sha(temp) + sha(tree) + P('<3Q', R.randrange(32), R.randrange(32), R.randrange(9999)) + s + P('<I', len(rows)) + b''.join(P('<QIII', i, *r) for i, r in enumerate(rows))
    return path, out + P('<I', len(inventory)) + b''.join(text(p) + P('<Q', len(b)) + sha(b) for p, b in sorted(inventory, key=lambda f: f[0].encode()))

def evidence(b, rows, copies):
    """The proof that the liquid objects were read whole. `rows`: id and liquid type."""
    all_rows = dict(rows); all_rows.update({n: dict(rows)[s] for n, s in copies}); f = b'liquid-object-complete-source-facts-v1\0' + P('<Q', len(rows)) + b''.join(P('<IH', *r) for r in rows) + P('<Q', len(copies)) + b''.join(P('<II', *c) for c in copies) + P('<Q', len(all_rows)) + b''.join(P('<IH', *r) for r in sorted(all_rows.items()))
    return b'RCLIQ01\0' + P('<IIQ', 1, 1308058, len(b)) + sha(b) + P('<3Q', len(rows), len(copies), len(all_rows)) + sha(f)
