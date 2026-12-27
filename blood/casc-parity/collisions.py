# SPDX-License-Identifier: GPL-3.0-or-later
"""Whole synthetic clients with models to place: collisions.py SEED COUNT NEW_DIR OUTPUT"""
from worlds import *
argv = sys.argv; sys.argv = ['', argv[1], '0', os.devnull]; V = load('vmapcases', 'vmap-parity/cases.py'); sys.argv = argv
HUGE = 0  # How often, in a hundred, a model claims to be larger than any may be.
CALM = False  # Set to leave most files as they should be.
GODI = 1266277; ch = V.ch; NAMES = [b'A.M2', b'World\\b c.mdx', b'World/Tree/OAK.MDL', b'dir\\house.wmo', b'x\\Tower_1.WMO', b'd\\B C.M2']
def words(l): return b''.join(P('<I', v & M32) for v in l)
def m2():
    b = V.m2()
    while b[:3] != b'MD2' and R.random() < .98: b = V.m2()
    return b
def plain_m2(): return b'MD20' + bytes(300) if R.random() < .5 else m2()
def group(kind, refs):
    """`kind`: solid, none (no geometry), hidden (left out of collision), drawn (nothing collides), random."""
    if kind == 'random': return V.group(1, 1, 6)
    n = 0 if kind == 'none' else 3; mat = {'solid': 0x20, 'hidden': 0x20, 'drawn': 0x24}.get(kind, 0); t = R.choice([1, 2]) if n else 0
    kids = [ch(b'MOPY', bytes([mat, 1]) * t), ch(b'MOVI', b''.join(P('<H', R.randrange(3)) for _ in range(3 * t))), ch(b'MOVT', words(V.flt(1) for _ in range(3 * n)))]
    if n and R.random() < .3: kids.append(ch(b'MOBA', rb(24)))
    if refs: kids.append(ch(b'MODR', b''.join(P('<H', r) for r in refs)))
    if R.random() < .05: kids.append(ch(b'MLIQ', P('<4I', 2, 2, 1, 1) + bytes(14) + bytes(32) + b'\x04'))
    return ch(b'MVER', P('<I', 17)) + ch(b'MOGP', P('<iiI', 0, 0, 0x4000000 if kind == 'hidden' else 0) + V.box(1) + P('<HHHHIIIIIhh', 0, 0, 0, 0, 0, 0, R.choice([0, 1, 15, 21, 40]), R.randrange(99), 0, -1, -1) + b''.join(kids))
def root(ids, children, named, spawns, sets):
    at = []; t = b""
    if named:
        for c in children: at.append(len(t)); t += c + b'\0'
        doodads = ch(b'MODN', t)
    else: at = range(len(children)); doodads = ch(b'MODI', words(children)) if children or R.random() < .5 else b''
    sp = b''.join(P('<I', at[c]) + words(V.flt(1) for _ in range(8)) + bytes(4) for c in spawns)
    head = P('<9I', 1, len(ids), 0, 0, 0, 0, 0, 0, R.randrange(9999)) + V.box(1) + P('<HH', R.choice([0, 4, 8]), 0)
    return ch(b'MVER', P('<I', 17)) + ch(b'MOHD', head) + ch(b'MOGN', b'\0room\0') + ch(b'GFID', words(ids)) + ch(b'MODS', b''.join(rb(20) + P('<II', a, n) + bytes(4) for a, n in sets)) + doodads + (ch(b'MODD', sp) if doodads else b'')

def placements(m2s, wmos, few=False):
    """Object chunks that place some of these models, by number or by name."""
    out = b''; wild = R.random() < .03; turn = lambda: words(V.fb(R.uniform(-90, 90)) for _ in range(3)); uid = lambda: R.choice([R.randrange(9), R.getrandbits(32)])
    def near(size=0):
        if wild: return words(V.flt(2) for _ in range(3)) + (turn() + V.box(2) if size else b'')
        c = [R.uniform(9000, 12000) if R.random() < .5 else R.uniform(0, 25000), R.uniform(-900, 900), R.uniform(9000, 12000)]
        return P('<3f', *c) + (turn() + P('<6f', *(v - R.uniform(0, size) for v in c), *(v + R.uniform(0, size) for v in c)) if size else b'')
    ids = [m for m in m2s if isinstance(m, int)]; texts = [m for m in m2s if not isinstance(m, int)]; big = [m for m in wmos if isinstance(m, int)]; long = [m for m in wmos if not isinstance(m, int)]
    out += ch(b'MMDX', b''.join(t + b'\0' for t in texts)) + ch(b'MWMO', b''.join(t + b'\0' for t in long)); a = b''; b = b''
    for _ in range(R.choice([0, 1, 2, 5])):
        m = R.choice(m2s) if m2s else None
        if m is not None and not few: a += P('<II', m if isinstance(m, int) else texts.index(m), uid()) + near() + turn() + P('<HH', R.choice([1024, 512, R.randrange(1, 5000)]), 0x40 if isinstance(m, int) else 0)
    for _ in range(R.choice([0, 1, 1, 3])):
        m = R.choice(wmos) if wmos else None
        if m is not None: b += P('<II', m if isinstance(m, int) else long.index(m), uid()) + near(R.choice([9, 200, 900])) + P('<4H', (8 if isinstance(m, int) else 0) | R.choice([0, 4]), R.randrange(3), R.randrange(9), R.choice([0, 1024]))
    return out + ch(b'MDDF', a) + ch(b'MODF', b)

def build_world(scope, named, base=None, ground=None):
    """`base`: another build and catalog. `ground`: makes a tile's terrain file; without it there is none."""
    loose = scope > 24; target = 0 if scope == 0 else 1 if scope in (1, 25) else 3 if scope == 24 else 4 if scope in (26, 28) else 2
    build = {0: R.choice([70170, 70205]), 1: 70374, 2: 70450, 3: R.choice([70863, 71619]), 4: 70425}[target]; cat = {0: 0, 1: 3, 2: 5, 3: 6, 4: 4}[target]
    if base: build, cat = base
    files = {}; names = {}; seal = {}; lost = set(); locked = set(); num = [5000]; m2s = []; wmos = []; care = scope >= 5; accept = 0 if scope in (0, 1, 2, 3, 4) else 2
    def new():
        num[0] += 1; return num[0]
    def bad(i, p):
        """Sometimes a file is not listed, not stored or locked."""
        if CALM and R.random() < .95: return False
        r = R.random(); p = max(p, .12) if loose and p < .15 else p
        if r < p: files.pop(i, 0); return True
        if loose and R.random() < .8: return False
        if r < p + .004: lost.add(i)
        elif r < p + .008: locked.add(i)
        return False
    for _ in range(R.choice([1, 2, 4])): i = new(); files[i] = plain_m2(); m2s.append(i); bad(i, .01)
    kids = []; empty = []
    for _ in range(3): i = new(); files[i] = m2(); kids.append(i); bad(i, .2 if accept else .01)
    i = new(); files[i] = b'MD20' + bytes(300); empty.append(i)
    if named:
        for n in NAMES:
            if R.random() < .95: i = new(); stored = n.upper().replace(b'/', b'\\'); stored = stored[:-1].replace(b'.MD', b'.M2') if stored.endswith((b'.MDX', b'.MDL')) else stored; names[i] = up(stored); files[i] = None if stored.endswith(b'.WMO') else plain_m2()
        m2s += [n for n in NAMES if not n.lower().endswith(b'.wmo')]
    def wmo(i):
        shape = 'solid' if R.random() < (.6 if accept else .95) else R.choice(['solid'] * 4 + ['random', 'none', 'hidden', 'drawn', 'mixed']); ng = R.choice([1, 1, 2, 3]); ids = [new() for _ in range(ng)]; by_name = named and R.random() < .3; plain = shape in ('none', 'hidden', 'drawn') and R.random() < .8
        children = [] if plain and R.random() < .7 else [R.choice([n for n in NAMES if not n.lower().endswith(b'.wmo')]) for _ in range(R.choice([0, 1, 2]))] if by_name else [R.choice(kids + empty) for _ in range(R.choice([0, 1, 2, 4]))]
        spawns = [R.randrange(len(children)) for _ in range(R.choice([0, 1, 3, 5] + [16, 40, 90] * loose))] if children else []; ns = len(spawns); sets = [(0, ns)] if R.random() < .9 else []
        if R.random() < .3: a = R.randint(0, ns); sets.append((a, R.randint(0, ns - a)))
        files[i] = root(ids, children, by_name, spawns, sets)
        for g in ids: files[g] = group(R.choice(['solid', 'none', 'hidden', 'drawn', 'random']) if shape == 'mixed' else shape, [R.randrange(ns + 1) for _ in range(R.choice([0, 1, 4] + [30, 99] * loose))] if ns else []); bad(g, .004)
        if R.random() < .003: files[i] = damage(files[i])
    for _ in range(R.choice([1, 2, 3])): i = new(); wmo(i); wmos.append(i); bad(i, .008)
    for i in [i for i, d in files.items() if d is None]: wmo(i)
    if named: wmos += [n for n in NAMES if n.lower().endswith(b'.wmo')]
    objects = []
    for _ in range(R.choice([0, 2, 3, 6, 6, 9])):
        r = R.random(); i = R.choice([m for m in m2s if isinstance(m, int)] + [w for w in wmos if isinstance(w, int)] * 2 + kids + empty)
        if r < .1: i = 0
        elif r < .2: i = new(); files[i] = b'BLP2' + rb(9)
        elif r < .23 and (target > 1 or loose): i = new()
        elif r < .26 and target == 3: i = new(); files[i] = V.m2(); locked.add(i)
        elif r < .265: i = new(); files[i] = rb(12)
        elif r < .28 and names: i = R.choice(list(names))
        objects.append((new() if R.random() < .95 else 77, {1: i}))
    copies = [(R.randrange(900, 950), R.choice(objects)[0])] if objects and R.random() < .2 else []

    parts, flags = table(cat, 'GameObjectDisplayInfo', objects, copies, [1] if target > 1 and len(objects) > 1 and R.random() < .3 else [], [1] if R.random() < .3 else []); flags = flags if target > 1 or not any(flags) else [False] * len(flags); files[GODI] = b''.join(parts); seal[GODI] = (parts, flags)
    maps = []; spots = [(R.randrange(64), R.randrange(64)) for _ in range(4)]; many = R.choice([1, 2, 3, 4]); order = R.sample([0, 1, 13, 369, 530, 571, 12345, 77], many)
    for k, i in enumerate(order):
        directory = R.choice([b'Azeroth', b'Test', b'x', b'EmeraldDream', 'ñ'.encode()]) if R.random() < .1 else R.choice([b'Azeroth', b'Test', b'x']) + b'%d' % k; w = new(); by_id = not named or R.random() < .5; tiles = {}
        parent = R.choice(order[:k] if R.random() < .97 else order) if R.random() < .4 and k else -1; parent = -1 if parent == i and R.random() < .98 else parent
        for spot in R.sample(spots, R.choice([0, 1, 2, 3])):
            x, y = spot; t = new(); tiles[x, y] = t; files[t] = ch(b'MVER', P('<I', 18)) + placements(m2s, wmos); bad(t, .004)
            if t in files and R.random() < .004: files[t] = damage(files[t])
            if not by_id: names[t] = up(b'WORLD\\MAPS\\' + directory.upper() + b'\\' + directory.upper() + b'_%d_%d_OBJ0.ADT' % (x, y)) if directory.isascii() else 7 + t
        main = bytearray(32768); maid = bytearray(131072); under = {}
        for (x, y), t in tiles.items():
            under[x, y] = 9
            if not ground: continue
            g = under[x, y] = new(); files[g] = ground(i, x, y); bad(g, .01)
            if not by_id: names[g] = up(b'WORLD\\MAPS\\' + directory.upper() + b'\\' + directory.upper() + b'_%d_%d.ADT' % (x, y)) if directory.isascii() else 7 + g
        for (x, y), t in tiles.items(): struct.pack_into('<II', main, (y * 64 + x) * 8, 1, 0); struct.pack_into('<II', maid, (y * 64 + x) * 32, under[x, y], t)
        files[w] = ch(b'MVER', P('<I', 18)) + ch(b'MPHD', P('<I', 0x200 if by_id else 0) + bytes(28)) + ch(b'MAIN', bytes(main)) + (ch(b'MAID', bytes(maid)) if by_id and R.random() < .995 else b'') + (placements([], wmos, True) if R.random() < .4 else b''); bad(w, .1 if scope >= 4 else .008)
        if target == 3 and R.random() < .1: locked.add(w)
        both = R.random() < .5; maps.append((i, {0: directory, 1: R.choice([b'Name', b'']), 13: parent if both else -1, 14: R.choice([-1, 55]) if both and parent != -1 else -1 if both else parent, 21: 0 if R.random() < .06 else w}))
    if R.random() < .01: maps.append(maps[0])
    copies = [(R.choice([900, 901, 902, order[0]]), R.choice(order + [55]))] if R.random() < .2 else []; n = R.choice([0, 0, 1, 2]) if target else 0; cuts = [R.randrange(1, len(maps) + 1) for _ in range(n)]; hidden = [i for i in range(n + 1) if n and R.random() < .15]
    parts, flags = table(cat, 'Map', maps, copies, cuts, hidden); files[MAP] = b''.join(parts); seal[MAP] = (parts, flags)
    files[MATERIAL] = b''.join(table(cat, 'LiquidMaterial', [(i, {0: R.randrange(4), 1: R.randrange(3)}) for i in R.sample(range(1, 30), R.randrange(1, 8))])[0])
    files[TYPE] = b''.join(table(cat, 'LiquidType', [(i, {3: R.randrange(5), 14: R.randrange(30)}) for i in R.sample(range(1, 45), R.randrange(1, 16))])[0])
    for i in (MAP, MATERIAL, TYPE, GODI):
        if R.random() < .004: del files[i]
        elif R.random() < .004: files[i] = damage(files[i]); seal.pop(i, 0)
    return build, files, names, seal, lost, locked, order

def write_world(path, scope, build, files, names, seal, lost, locked):
    routes = {}; records = []; rows = []
    for i, d in sorted(files.items()):
        ck = md5(d); sealed = seal.get(i); rows.append((i, ck, names.get(i, i)))
        if i in lost: continue
        b, k = sealed_container(*sealed) if sealed and any(sealed[1]) else container(d, 'E' if i in locked else R.choice('NNZ'))
        if R.random() < .0004: b = damage(b)
        routes[ck] = (ck, 70_000_000 if HUGE and i < 99999 and R.random() * 100 < HUGE else len(d), [k])
        if all(x[0] != k for x in records): records.append((k, b, 0))
    blocks = [(2, 0, [(i, k, None) for i, k, _ in rows if i not in names])] + ([(2, 0, [r for r in rows if r[0] in names])] if names else [])
    write_client(path, list(routes.values()), records, root_file([b for b in blocks if b[2]], 3), 'wowf' if scope == 24 else 'wow_classic_beta', f'1.60.1.{build}')
def one(path):
    scope = R.choice([0, 0, 0, 1, 1, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 10, 22, 23, 23, 24, 24, 24, R.randrange(11, 22), 25, 25, 26, 26, 27, 27, 27, 27, 28, 29]); named = R.random() < .5
    build, files, names, seal, lost, locked, order = build_world(scope, named)
    write_world(path, scope, build, files, names, seal, lost, locked)
    limits = []
    if R.random() < .12: limits = [R.randrange(26 if scope > 24 else 16), R.choice([0, 1, 2, 3, 5, 9, R.randrange(40), R.randrange(3000), R.randrange(60000)])]
    return [scope, build, named, R.choice(order) if R.random() < .97 else 424242, *limits], [os.path.basename(path).encode()]

if __name__ == '__main__':
    base = sys.argv[3]; os.makedirs(base)
    with open(sys.argv[4], 'wb') as out:
        for i in range(int(sys.argv[2])):
            n, b = one(f'{base}/{i}'); d = b''.join(P('<I', len(x)) + x for x in b)
            out.write(P('<3I', 12 + 8 * len(n) + len(d), 11, len(n)) + b''.join(P('<Q', int(x)) for x in n) + d)
