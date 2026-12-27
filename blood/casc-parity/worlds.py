# SPDX-License-Identifier: GPL-3.0-or-later
"""Whole synthetic clients with maps to convert: worlds.py SEED COUNT NEW_DIR OUTPUT"""
import importlib.util, os
from pathlib import Path
from clients import *
def load(name, path):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).resolve().parents[1] / path); m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m); return m
D = load('db2cases', 'db2-parity/cases.py'); T = load('terraincases', 'terrain-parity/cases.py')
MAP, MATERIAL, OBJECT, TYPE = 1349477, 1132538, 1308058, 1371380

def table(cat, name, rows, copies=(), cuts=(), sealed=()):
    """A plain table. `rows`: id, {field: value}; other fields are random but small. Returns the parts
    of the file and which are encrypted: `cuts` splits the rows in sections, `sealed` names the TACT ones."""
    _, _, own, _, fields, _ = D.schema(cat, name); size = sum(b * c for _, b, c, _ in fields) // 8; n = len(rows); at = 0; meta = b''; place = []
    for _, b, c, _ in fields: meta += P('<HHIIIII', at, 0, 0, 0, 0, 0, 0); place.append(at // 8); at += b * c
    if not n and not copies: return [D.empty(cat, name)], [False]
    edges = [0, *sorted(min(c, n) for c in cuts), n]; sections = list(zip(edges, edges[1:])); pools = []; start = 0; recs = []
    for a, z in sections:
        pool = bytearray(b'\0')
        for r in range(a, z):
            rec = bytearray()
            for i, (k, b, c, _) in enumerate(fields):
                v = rows[r][0] if i == own else rows[r][1].get(i)
                if k in 'SN':
                    for j in range(c): t = v if v is not None else R.choice([b'', b'text']); rec += P('<I', n * size + start + len(pool) - (r * size + len(rec)) & M32); pool += t + b'\0'
                elif k == 'F': rec += bytes(4 * c)
                else:
                    for j in range(c): rec += ((v if v is not None and j == 0 else R.randrange(100)) & ((1 << b) - 1)).to_bytes(b // 8, 'little')
            recs.append(bytes(rec))
        pools.append(bytes(pool)); start += len(pool)
    ids = [r[0] for r in rows]; low, high = min(ids, default=1), max(ids + [c[0] for c in copies], default=1); prefix = 204 + 40 * len(sections) + 4 * len(fields) + len(meta)
    locks = b''.join(P('<I', 1) + P('<I', ids[a] if z > a else 0) for i, (a, z) in enumerate(sections) if i in sealed); at = prefix + len(locks); heads = b''; parts = []
    for i, (a, z) in enumerate(sections):
        tail = b''.join(P('<II', *c) for c in copies) if i == 0 else b''; part = b''.join(recs[a:z]) + pools[i] + (b''.join(P('<I', x) for x in ids[a:z]) if own < 0 else b'') + tail
        heads += (P('<Q', 0x1122334455667788) if i in sealed else bytes(8)) + P('<8I', at, z - a, len(pools[i]), 0, 4 * (z - a) * (own < 0), 0, 0, len(tail) // 8); parts.append(part); at += len(part)
    h, _ = D.header(cat, name, n, size, sum(map(len, pools)), low, high, 0, 0, len(meta), 0, 0, len(sections), size)
    return [bytes(h) + heads + bytes(4 * len(fields)) + meta + locks] + parts, [False] + [i in sealed for i in range(len(sections))]

def sealed_container(parts, sealed):
    """One frame per part, so that whole sections can be unreadable."""
    f = []
    for i, (d, s) in enumerate(zip(parts, sealed)):
        nonce = rb(8); f.append(b'E\x08' + P('<Q', 0x1122334455667788) + b'\x08' + nonce + b'S' + salsa(secrets[3], bytes(a ^ b for a, b in zip(nonce, P('<I', i) + bytes(4))), b'N' + d) if s else b'N' + d)
    h = b'BLTE' + P('>I', 12 + 24 * len(f)) + b'\x0f' + P('>I', len(f))[1:] + b''.join(P('>II', len(x), len(d)) + md5(x) for x, d in zip(f, parts))
    return h + b''.join(f), md5(h)

def adt():
    mode = R.randrange(6); wet = R.random() < .5; base = T.flt(mode); b = T.frame(b'MVER', P('<I', 18))
    if R.random() < .3: b += T.frame(b'MFBO', rb(36))
    if wet and R.random() < .6: b += T.frame(b'MH2O', T.mh2o())
    for i in range(R.choice([0, 1, 5, 20])): b += T.cell(R.randrange(16), R.randrange(16), mode, wet, base)
    return damage(b) if R.random() < .02 else b
def wdt(tiles, by_id=True):
    """`tiles`: (x, y) to the number of its ADT."""
    main = bytearray(32768); maid = bytearray(4096 * 32)
    for (x, y), i in tiles.items(): struct.pack_into('<II', main, (y * 64 + x) * 8, 1, R.randrange(9)); struct.pack_into('<I', maid, (y * 64 + x) * 32, i)
    b = T.frame(b'MVER', P('<I', 18)) + T.frame(b'MPHD', P('<I', 0x200 if by_id else 0) + bytes(28)) + T.frame(b'MAIN', bytes(main))
    return b + (T.frame(b'MAID', bytes(maid)) if by_id or R.random() < .3 else b'')

def world(path, target, legacy_450):
    """Files of a few small maps. Returns what a request can name."""
    build = {0: 70450 if legacy_450 else R.choice([70170, 70205]), 1: 70374, 2: 70450, 3: R.choice([70863, 71619])}[target]; cat = {0: 5 if build == 70450 else 0, 1: 3, 2: 5, 3: 6}[target]
    files = {}; names = {}; seal = {}; maps = []; grid = {}; number = 5000; loose = R.random()
    for k in range(R.choice([0, 1, 2, 2, 3])):
        i = R.choice([0, 1, 13, 369, 530, 571, 12345, 77]); directory = R.choice([b'Azeroth', b'Test/Sub', b'x', 'ñ'.encode(), b'EmeraldDream']); number += 1; w = number; by_id = target != 0 or R.random() < .5; tiles = {}
        for _ in range(R.choice([0, 1, 2, 4])):
            x, y = R.randrange(64), R.randrange(64); number += 1; tiles[x, y] = number
            if R.random() < .93: files[number] = adt()
            up_dir = directory.replace(b'/', b'\\').decode().encode().upper() if directory.isascii() else directory
            names[number] = up(b'WORLD\\MAPS\\' + up_dir + b'\\' + up_dir + b'_%d_%d.ADT' % (x, y))
            if R.random() < .01: tiles[x, y] = R.choice([0, M32])
        if R.random() < .93: files[w] = wdt(tiles, by_id if R.random() < .98 else not by_id)
        if R.random() < .02 and w in files: files[w] = damage(files[w])
        maps.append((i, {0: directory, 1: R.choice([b'Name', b'']), 21: 0 if R.random() < .1 else w})); grid[i] = list(tiles)
    if R.random() < .95: maps = list({m[0]: m for m in maps}.values())
    copies = [(R.choice([900, 901, 1]), R.choice([m[0] for m in maps] + [55])) for _ in range(R.choice([0, 0, 0, 1, 2]))] if maps else []
    n = R.choice([0, 0, 1, 2]) if target else 0; cuts = [R.randrange(len(maps) + 1) for _ in range(n)]; hidden = [i for i in range(n + 1) if n and R.random() < .4]

    parts, flags = table(cat, 'Map', maps, copies, cuts, hidden); files[MAP] = b''.join(parts); seal[MAP] = (parts, flags)
    files[MATERIAL] = b''.join(table(cat, 'LiquidMaterial', [(i, {0: R.randrange(4), 1: R.randrange(3)}) for i in R.sample(range(1, 30), R.randrange(8))])[0])
    files[OBJECT] = b''.join(table(cat, 'LiquidObject', [(i, {2: R.randrange(20)}) for i in range(42, 42 + R.randrange(4))])[0])
    files[TYPE] = b''.join(table(cat, 'LiquidType', [(i, {3: R.randrange(5), 14: R.randrange(30)}) for i in R.sample(range(1, 30), R.randrange(16))])[0])
    for i in (MAP, MATERIAL, OBJECT, TYPE):
        if R.random() < .015: del files[i]
        elif R.random() < .015: files[i] = damage(files[i]); seal.pop(i, 0)
    return build, files, names, seal, grid

def one(path):
    target = R.choice([0, 1, 2, 3, 3]); named = R.random() < .6; build, files, names, seal, grid = world(path, target, R.random() < .4); routes = {}; records = []; rows = []; shut = target == 3
    for i, d in sorted(files.items()):
        ck = md5(d); sealed = seal.get(i); r = R.random()
        if sealed and any(sealed[1]): b, k = sealed_container(*sealed)
        else: b, k = container(d, 'E' if r < (.06 if shut and i < 9999 else .006) else R.choice('NNZ'))
        if R.random() < .004: b = damage(b)
        rows.append((i, ck, names.get(i, i))); routes[ck] = (ck, len(d), [k])
        if all(x[0] != k for x in records): records.append((k, b, 0))
    plain = [r for r in rows if r[0] not in names or not named]; blocks = [(R.choice([2, 2, 0x82]), 0, [(i, k, None) for i, k, _ in plain])]
    if named: blocks.append((2, 0, [r for r in rows if r[0] in names]))
    write_client(path, list(routes.values()), records, root_file([b for b in blocks if b[2]], 3), 'wowf' if target == 3 else 'wow_classic_beta', f'1.60.1.{build}')
    mode = 1 if target == 0 else 2 if shut else R.choice([0, 0, 1, 2]); ids = list(grid) + [901]; kind = R.choice([0, 0, 1, 2]); chosen = []
    if mode == 0: kind = 2 if R.random() < .98 else 0
    elif target and kind == 2 and R.random() < .95: kind = 0
    if kind == 1: chosen = R.sample(ids, R.randrange(1, len(ids) + 1)) if R.random() < .95 else R.choice([[], [1, 1], [424242]])
    if kind == 2:
        m = R.choice(ids)
        for _ in range(R.choice([1, 1, 2]) if mode == 0 else R.choice([1, 2, 5])):
            if mode or R.random() < .03: m = R.choice(ids)
            x, y = R.choice(grid.get(m) or [(3, 4)]) if R.random() < .95 else (R.randrange(65), R.randrange(65)); chosen += [m, x, y]
        if R.random() < .02: chosen = []
    ceilings = [16777216, 1048576, 100000, 100000, 300000, 7 if mode == 0 else 1000000, (97 << 20) if mode == 0 else 1 << 36, 404224 if mode == 0 else 1 << 36, 1 if mode == 0 else 4096]
    exact = list(ceilings)
    if R.random() < .15: j = R.randrange(9); exact[j] = R.choice([ceilings[j] + 1, R.randrange(12), R.randrange(9000)])
    return [target, mode, R.random() < .5, build, named and R.random() < .95, *exact, kind, *chosen], [os.path.basename(path).encode()]

if __name__ == '__main__':
    base = sys.argv[3]; os.makedirs(base)
    with open(sys.argv[4], 'wb') as out:
        for i in range(int(sys.argv[2])):
            n, b = one(f'{base}/{i}'); d = b''.join(P('<I', len(x)) + x for x in b)
            out.write(P('<3I', 12 + 8 * len(n) + len(d), 10, len(n)) + b''.join(P('<Q', int(x)) for x in n) + d)
