#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Finished packages of every version, sound and spoiled, for both programs to check.

packages.py SEED COUNT OUTPUT POOL              writes the cases
packages.py SEED COUNT DIR RUST BLOOD compare   checks the packages in DIR with both programs
"""
import collections, concurrent.futures, hashlib, json, os, re, struct, subprocess, sys
from pathlib import Path

def compare(root, count, rust, blood):
    def one(i):
        d = f'{root}/{i}'
        if os.path.exists(d + '/lost'): return i, None, None, None
        out = []
        for command in (['verify'], ['verify-links'], ['verify', '--expect-context', d + '/context']):
            line = [command[0], '--plan', d + '/plan', '--output', d + '/package', *command[1:]]
            a, b = (subprocess.run([p, *line], capture_output=True, timeout=120, stdin=subprocess.DEVNULL) for p in (rust, blood))
            out.append((command[0], (a.returncode, a.stdout, a.stderr), (b.returncode, b.stdout, b.stderr)))
        # The same package under another name, or in a folder that cannot be read.
        if not os.path.lexists(d + '/link'): os.symlink('package', d + '/link')
        form = ['/link', '/link/', '/link/.', '/package/', '//package', '/package/.', '/../' + str(i) + '/package', '/plan', '/none', 'shut'][i % 10]
        if form == 'shut': os.chmod(d + '/package', 0o311)
        line = ['verify', '--plan', d + '/plan', '--output', d + ('/package' if form == 'shut' else form)]
        a, b = (subprocess.run([p, *line], capture_output=True, timeout=120, stdin=subprocess.DEVNULL) for p in (rust, blood)); os.chmod(d + '/package', 0o700)
        out.append(('verify ' + form, (a.returncode, a.stdout, a.stderr), (b.returncode, b.stdout, b.stderr)))
        return i, open(d + '/plan').readline().split('\t')[-1].strip(), out, d
    tally, bad, seen = collections.Counter(), 0, collections.defaultdict(collections.Counter)
    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        for i, version, out, d in pool.map(one, range(count)):
            if out is None: tally['impossible'] += 1; continue
            for command, a, b in out:
                code = re.search(rb'"code":"([^"]*)"', a[2]); code = code[1].decode() if code else 'ok'
                if b'blood_port_pending' in b[2]: tally['pending'] += 1; continue
                tally[code] += 1; seen[code][int(version)] += 1
                if a != b:
                    bad += 1
                    if bad <= 6: print('differs:', d, version, command, a, b, sep='\n  ')
    for k, v in sorted(tally.items()): print(v, k, dict(sorted(seen[k].items())))
    print('different' if bad else 'identical', 'checks of packages:', bad or sum(v for k, v in tally.items() if k not in ('pending', 'impossible')))
    sys.exit(1 if bad else 0)

if sys.argv[-1] == 'compare': compare(sys.argv[3], int(sys.argv[2]), sys.argv[4], sys.argv[5])

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'casc-parity'))
from worlds import *
G = load('geometry', 'extractor-parity/geometry.py')
POOL = Path(sys.argv[4]); COUNT = int(sys.argv[2]); M64 = (1 << 64) - 1
sha = lambda b: hashlib.sha256(b).hexdigest()
SOUND = False; SOUNDNESS = .5; LAST = {}; FIVE_DIGITS = True; AGREEING = False
def chance(p): return R.random() * 100 < p and not (SOUND and p < 5)  # Half of the packages have nothing spoilt.
KINDS = ['db2', 'gt', 'cameras', 'maps', 'vmaps', 'mmaps']
GAMES = dict(ArtifactKnowledgeMultiplier=1, ArtifactLevelXP=2, BarberShopCostBase=1, BaseMp=15, BaseProfessionRatings=0, BattlePetTypeDamageMod=0, BattlePetXP=2, CombatRatings=32, CombatRatingsMultByILvl=4, HonorLevel=0, HpPerSta=1, ItemLevelByLevel=1, ItemLevelSquish=0, ItemSocketCostPerLevel=1, NPCManaCostScaler=1, ProfessionRatings=0, SandboxScaling=0, SpellScaling=24, StaminaMultByILvl=4, xp=5)
VERSIONS = [1, 2, 3, 4, 5, 6, 8, 8, 9, 10, 11, 12, 12, 13, 13, 16, 17, 19, 20, 20, 21, 21, 21, 24, 24, 25, 25, 25, 26, 27, 27, 27, 58, 59, 60, 61, 61, 61, 62, 62, 62]
if os.environ.get('GEOMETRY'): VERSIONS = [14, 15, 18] * 5 + [22, *range(28, 52), 49, 50, 51, 62, 62, 62]
else: VERSIONS += [14, 15, 18, 22, *range(28, 52, 3), 47, 49, 50, 51]

read = lambda name: (POOL / name).read_bytes()
def blob(b): b = b.encode() if isinstance(b, str) else bytes(b); return P('<I', len(b)) + b + bytes(-len(b) % 4)

def sections_of(b):
    """The size of every encrypted section of a table."""
    n = struct.unpack_from('<I', b, 200)[0]; heads = [struct.unpack_from('<QI', b, 204 + 40 * i) for i in range(n)]; starts = [h[1] for h in heads] + [len(b)]
    return [starts[i + 1] - starts[i] for i, h in enumerate(heads) if h[0]]
def hide(b):
    """Zeroes in place of what is encrypted, as the extractor writes it."""
    n = struct.unpack_from('<I', b, 200)[0]; b = bytearray(b); heads = [struct.unpack_from('<QI', b, 204 + 40 * i) for i in range(n)]; starts = [h[1] for h in heads] + [len(b)]
    for i, h in enumerate(heads):
        if h[0]: b[starts[i]:starts[i + 1]] = bytes(starts[i + 1] - starts[i])
    return bytes(b)
def frames(sizes, bad):
    """Declared frames that fill the sizes."""
    out = []; at = R.randrange(3)
    for s in sizes:
        if s == 0 and chance(20): out.append([0, at]); at += 1
        while s > 0: k = s if chance(70) else R.randrange(1, s + 1); out.append([k, at]); s -= k; at += R.randrange(1, 3)
    if bad and out:
        j = R.randrange(4)
        if j == 0: out.pop(R.randrange(len(out)))
        elif j == 1: out[R.randrange(len(out))][0] += 1
        elif j == 2: out.append([R.randrange(9), at])
        else: out.insert(R.randrange(len(out) + 1), [0, 0]); out = [[k, i] for i, (k, _) in enumerate(out)]
    return [('%016x' % R.getrandbits(64), i, k) for k, i in out]
def declared(l): return P('<I', len(l)) + b''.join(blob(n) + P('<IQ', i, k) for n, i, k in l)

def tile_list(build, tiles, how=0):
    l = bytearray(b'0' * 4096)
    for x, y in tiles: l[4095 - (y * 64 + x)] = 49
    b = b'MAPS' + P('<II', 10, build) + bytes(l)
    return {1: b[:-1], 2: b[:50] + b'2' + b[51:], 3: b[:8] + P('<I', build + 1) + b[12:]}.get(how, b)
def game(columns):
    if not columns: return rb(R.randrange(1, 60))
    if chance(1.5): return R.choice([b'x', b'a\tb\n1\n', b'\xff', b'a\0b'])
    return ('i\t' + '\t'.join(f'c{i}' for i in range(columns)) + '\n' + ''.join(f'{k}\t' + '\t'.join(R.choice(['0', '1.5', '-3', '1e3']) for _ in range(columns)) + '\n' for k in range(R.randrange(3)))).encode()
def global_file(map_id, links):
    b = P('<IIfffffiiI', *struct.unpack_from('<I', read('tiles/0')), 0, 1., 0., 0., 1., 1., 4096, -2147483648, len(links))
    b = b[:4] + read('tiles/0')[8:12] + b[8:]
    for f in links: b += P('<3I', int(f[1]), int(f[2]), int(f[3])) + b''.join(P('<I', int(v, 16)) for v in f[4:11]) + bytes([int(f[11]), int(f[12])]) + P('<H', int(f[13]))
    return b

def one():
    global SOUND
    SOUND = R.random() < SOUNDNESS
    v = R.choice(VERSIONS); text = R.choice(sorted((POOL / 'plans').glob(f'{v}.*'))).read_text(); lines = [l.split('\t') for l in text.splitlines()]
    field = {l[0]: l[1:] for l in lines}; build = int(field['build'][0]); locale = field['locale'][0]
    cat = {'pinned-metadata-v1': 0}.get(field.get('schema-catalog', ['pinned-metadata-v1'])[0]); cat = int(re.sub(r'.*?-(\d+)-v1', r'\1', field['schema-catalog'][0])) if cat is None else 0; cat = {0: 0, 70205: 1, 70338: 2, 70374: 3, 70425: 4, 70450: 5, 70862: 6}[cat]
    parts = field['components'][0].split(','); mask = sum(1 << KINDS.index(p) for p in parts); domain = v in (8, 21); partial = v in (26, 27) or v >= 58 or 28 <= v <= 51
    all_maps = field['terrain'][0] in ('all', 'all-available-maps'); chosen = None; tile = None
    old, new = v in G.OLD, v in G.NEW
    if (old or new) and field['collision-domain'][0].startswith('map:'): chosen = int(field['collision-domain'][0].split(':')[1])
    if ':' in field['terrain'][0]: w = field['terrain'][0].split(':'); chosen = int(w[1]); tile = tuple(map(int, w[2:])) or None
    if chosen is None and field['navigation'][0].startswith(('map:', 'tile:')): chosen = int(field['navigation'][0].split(':')[1])
    # The maps: a chain of parents, and some that have nothing to do with it.
    top = chosen if chosen is not None else R.choice([0, 1, 13, 571]); ids = [top] + R.sample([i for i in (3, 44, 369, 777, 12345) if i != top], R.randrange(4)); parent = {i: -1 for i in ids}
    chain = [top]
    for i in ids[1:]:
        if chance(50): parent[chain[-1]] = i; chain.append(i)
    node = {}
    if old or new:
        world = G.World(R.choice(sorted((POOL / 'worlds').iterdir()))); size = len(world.parent); j = R.randrange(size); others = [i for i in (0, 1, 3, 13, 44, 369, 571, 777, 12345 if FIVE_DIGITS else 9999) if i != chosen]
        ids = R.sample(others, size)
        if chosen is not None: ids[j] = chosen
        node = {i: k for k, i in enumerate(ids)}; parent = {i: ids[world.parent[k]] if world.parent[k] >= 0 else -1 for i, k in node.items()}
        if chosen is None and chance(6): ids = []; node = {}; parent = {}
    order = ids[:]; R.shuffle(order); order.sort(key=lambda i: i != 0); number = {i: 5000 + k for k, i in enumerate(order)}
    if (old or new) and chosen is None and chance(20):
        spare = [i for i in ids if i not in parent.values() or chance(4)]
        if spare: number[R.choice(spare)] = 0
    elif chosen is not None and (old or new) and chance(2): number[chosen] = 0
    elif not domain and not old and not new and chance(20) and len(order) > 1: number[[i for i in order if i != top or all_maps][0]] = 0
    if domain and chance(2): number[R.choice(ids)] = 0
    if domain and chance(2): parent[ids[-1]] = R.choice([top, 999])
    rows = [(i, {0: 'ñ'.encode() if chance(2) else R.choice([b'Azeroth', b'x']), 13: R.choice([parent[i], parent[i], -1]) if not domain else parent[i], 14: parent[i], 21: number[i], 8: R.randrange(5), 25: R.randrange(4)}) for i in order]
    copies = [(901, R.choice(order))] if order and not old and chance(10) else []; n = R.choice([0, 0, 1, 2]) if v >= 12 else 0; cuts = [R.randrange(len(rows) + 1) for _ in range(n)]
    hidden = [i for i in range(n + 1) if n and (v in (25, 27, 58, 59, 60, 61, 62, 26) or 28 <= v <= 51) and chance(35) and not (new and any(q in parent.values() or q == chosen for q, _ in rows[([0] + sorted(cuts))[i]:(sorted(cuts) + [len(rows)])[i]]) and not chance(4))]
    pieces, flags = lowest(*table(cat, 'Map', rows, copies, cuts, hidden)); map_file = hide(b''.join(pieces))
    edges = [0, *sorted(cuts), len(rows)]; state = [i in hidden for i in range(len(edges) - 1)]
    visible = [r for k, (a, z) in enumerate(zip(edges, edges[1:])) if not state[k] for r in rows[a:z]]; seen = {r[0]: r[1][21] for r in visible}
    if copies and not state[0] and copies[0][1] in {r[0] for r in rows[:edges[1]]} | set(seen): seen[901] = seen.get(copies[0][1], 0)
    files = []; add = lambda k, path, b: files.append([k, path, b]); tables = {}; global_sections = []; cameras = R.sample([5, 0xAB12, 0xFFFFFFFF, 77], R.randrange(4)) if 'cameras' in parts else []
    if v in (12, 13, 20): map_file = None
    liquids = {}; proof = None; tables_of = {}
    for l in [l for l in lines if l[0] == 'db2']:
        name = l[1]; how = None
        if name == 'Map': b = map_file
        elif new and name == 'GameObjectDisplayInfo':
            n = G.level(v); omit = [sorted(R.sample(range(900 + 50 * k, 940 + 50 * k), R.randrange(4))) for k in range(7)]; go = G.object_rows(R, R.choice([0, 1, 1, 6, 6, 12, 12, 30]), omit[5] if n >= 21 else (), omit[6] if n >= 22 else ()); cut = [R.randrange(len(go) + 1)] if go and v < 62 and chance(40) else []; shut_go = [1] if cut and chance(40) else []
            spare = [(1000 + i, R.choice(go[:cut[0]] if cut else go)[0]) for i in range(R.randrange(2))] if (go[:cut[0]] if cut else go) and chance(20) else []
            parts_go, _ = lowest(*table(cat, name, [(d, {1: f}) for d, f, _ in go], spare, cut, shut_go)); b = hide(b''.join(parts_go)); go_sections = [(z - a, len(spare) if k == 0 else 0, k not in shut_go) for k, (a, z) in enumerate(zip([0] + cut, cut + [len(go)]))] if len(parts_go) > 1 else []; go = go[:cut[0]] if shut_go else go
        elif new and name in ('LiquidMaterial', 'LiquidType', 'LiquidObject'):
            some = [(i, {2: R.randrange(90), 3: R.randrange(5), 14: R.randrange(30)} if name != 'LiquidMaterial' else {0: R.randrange(4), 1: R.randrange(3)}) for i in R.sample(range(1, 90), R.randrange(9))]; spare = [(100, some[0][0])] if some and chance(30) else []
            if name == 'LiquidObject': some = [(i, {2: f[2]}) for i, f in some]
            pieces_l, _ = lowest(*table(cat, name, some, spare)); b = b''.join(pieces_l); liquids[name] = (b, len(some), len(spare), len(some) + len(spare)); proof = G.evidence(b, [(i, f[2]) for i, f in some], spare) if name == 'LiquidObject' else proof if 'LiquidObject' in liquids else None
        elif name == 'CinematicCamera':
            rows_c = [(i + 1, {3: c - (1 << 32) if c >> 31 else c}) for i, c in enumerate(cameras)]; cut = [R.randrange(len(rows_c) + 1)] if v >= 58 and rows_c and chance(30) else []; b = b''.join(table(cat, name, rows_c, (), cut)[0])
        else:
            locked = partial and chance(40)
            try: b = D.regular(cat, name, R.choice([1, 2, 3]) if locked or (v >= 9 and chance(30)) else 1, locked)
            except Exception: b = D.empty(cat, name)
            if chance(75): b = D.empty(cat, name)
            if locked: b = hide(b)
            if chance(1): b = D.sparse(cat, name)
        if b and chance(.6): b = damage(b)
        if b and chance(.4): b = R.choice([b'', b[:100], b + b'\0', bytearray(b)])
        try: sizes = sections_of(b)
        except struct.error: sizes = []
        path = f'dbc/{locale}/{name}.db2'; add(0, path, b); tables_of[name] = b
        if partial and (sizes and not chance(1) or chance(1)): tables[path] = frames(sizes or [R.randrange(5)], chance(2))
        if v == 25 and sizes and not chance(3): global_sections = [('%016x' % R.getrandbits(64), i, s + chance(2)) for i, s in enumerate(sizes)]; global_sections = global_sections[1:] if chance(4) else global_sections
    if v == 25 and chance(2): global_sections.append(('%016x' % 9, 40, 5))
    if 'gt' in parts:
        for name, c in GAMES.items(): add(1, f'gt/{name}.txt', game(c))
    for c in cameras: add(2, 'cameras/FILE%08X.xxx' % c, rb(R.randrange(1, 30)))
    # Terrain, and what the record of it says.
    made = {}
    if 'maps' in parts:
        if v in (12, 13, 20): seen = {i: number[i] or 1 for i in order}
        found = chain if domain else [i for i in seen if seen[i]] if all_maps else [chosen]
        available = v >= 12 and v != 21; outcomes = []
        for i in found:
            tiles = [tile] if tile else R.sample([(1, 2), (3, 4), (63, 63), (0, 63), (0, 0)], R.choice([0, 0, 1, 1, 2])); made[i] = tiles; wdt = 'loaded'; missing = 0
            if available and v != 12:
                if not tiles and chance(50) and not (AGREEING and i in parent.values()): wdt = 'encrypted' if build > 70862 and chance(50) else 'unavailable'
                elif chance(30): missing = R.randrange(1, 9)
            for x, y in tiles:
                b = read(f'maps/{build}/{R.randrange(6)}')
                if chance(.6): b = damage(b)
                if not chance(.6): add(3, 'maps/%04d_%02d_%02d.map' % (i, y, x), b)
            if not tile and not chance(.5): add(3, 'maps/%04d.tilelist' % i, tile_list(build, tiles[:-1] if chance(1) else tiles, R.choice([1, 2, 3]) if chance(.7) else 0))
            outcomes.append([i, wdt, len(tiles) + missing if wdt == 'loaded' else None, len(tiles), missing])
        if available: record = (outcomes, rows, copies, state, edges, seen, map_file)
    sets = {}
    if 'vmaps' in parts and v not in G.OLD and v not in G.NEW:
        add(4, 'vmaps/GameObjectModels.dtree', read('dtree') if not chance(1) else damage(read('dtree')))
        for i in range(R.randrange(3)): add(4, f'vmaps/m{i}.vmo', read(f'vmo/{R.randrange(6)}') if not chance(1) else damage(read(f'vmo/{i}')))
        for i in chain if domain else R.sample(ids, R.randrange(len(ids) + 1)):
            k = R.randrange(10); base = 'vmaps/%04d/%04d' % (i, i); sets[i] = False
            if not chance(1): add(4, base + '.vmtree', read(f'sets/{k}/tree'))
            for f in sorted((POOL / f'sets/{k}').iterdir()):
                if f.name != 'tree' and not chance(1): add(4, f'{base}_{f.name}', damage(f.read_bytes()) if chance(.5) else f.read_bytes()); sets[i] |= f.name.endswith('tile')
    if v == 62 and chance(3): add(4, 'vmaps/anything.bin', b'x')
    deferred = None
    if old or new:
        maps = []; copy = [(901, copies[0][1])] if copies and not state[0] and copies[0][1] in seen else []
        for i in [r[0] for r in visible] + [c[0] for c in copy]:
            q = dict(copy).get(i, i); maps.append(dict(id=i, node=node[q], parent=None if parent[q] < 0 else parent[q], file=number[q], listed=number[q] != 0, present=True))
        if chosen is not None:
            keep = set(); q = chosen
            while q is not None and q in node: keep.add(q); q = None if parent[q] < 0 else parent[q]
            for m in maps: m['listed'] = m['id'] in keep
        for m in maps:
            if (old or G.level(v) >= 3) and m['listed'] and (m['id'] not in parent.values() or chance(4)) and chance(25): m['present'] = False; m['encrypted'] = v == 62 and chance(50)
            if AGREEING and v in (51, 62):  # Terrain and geometry miss the same maps.
                q = next((o[1] for o in outcomes if o[0] == m['id']), 'loaded'); m['present'] = q == 'loaded'; m['encrypted'] = q == 'encrypted'
        inventory = []; used = set(); put = lambda path, b: inventory.append((path, b))
        for m in maps:
            if not m['listed'] or not m['present']: continue
            used.update(world.models[m['node']])
            for path, b in world.files(m['node'], m['id']): put(path, b'RCVMPR1\0' + P('<II', m['id'], len(b)) + b if old and path.endswith('.placements') else b)
        if old: go = G.object_rows(R, R.choice([0, 1, 1, 6, 6, 12, 12, 30]))
        if old or G.level(v) >= 20: temp, dtree = G.lists(go); put(G.OBJECTS, dtree); used |= {G.model(f) for _, f, o in go if o == 2}
        for name in sorted(used): put(f'vmaps/{name}', read(f'vmo/{int(name[4:12], 16) - 100}'))
        inventory = [(p.replace('.xxx', '.xxx.vmo') if p.endswith('.xxx') else p, b) for p, b in inventory]
        if chance(6): j = R.randrange(9); inventory = spoil(j, inventory, old)
        deferred = (maps, inventory)
    if 'mmaps' in parts:
        links = [l for l in lines if l[0] == 'offmesh-connection']; w = field['navigation'][0].split(':')
        for i in [i for i in chain if made.get(i) or sets.get(i)] if domain else [int(w[1])] if len(w) > 1 else R.sample(ids, R.randrange(len(ids) + 1)):
            mine = [l for l in links if int(l[1]) == i]
            if chance(3): mine = mine[1:] if mine else [['', str(i), '1', '2', *['3f800000'] * 7, '1', '2', '3']]
            if not chance(2): add(5, 'mmaps/%04d.mmap' % i, global_file(i, mine))
            spots = [(int(w[3]), int(w[2]))] if len(w) == 4 else [(R.randrange(64), R.randrange(64)) for _ in range(R.randrange(3))]
            for r, c in spots: add(5, 'mmaps/%04d_%02d_%02d.mmtile' % (i, r, c), read(f'tiles/{R.randrange(4)}') if not chance(1) else damage(read('tiles/1')))
    # Files that do not belong, are gone, or have another name.
    if not SOUND and chance(28):
        j = R.randrange(4)
        if j == 0 and files: files.pop(R.randrange(len(files)))
        elif j == 1: k = R.choice(range(6)); add(k, R.choice({0: [f'dbc/{locale}/Spell.db2', f'dbc/{locale}/map.db2', f'dbc/{locale}/x/Map.db2', f'dbc/{locale}/Map.txt'], 1: ['gt/x.txt', 'gt/XP.txt'], 2: ['cameras/FILE0000AB12.xxx', 'cameras/FILE0000ab13.xxx', 'cameras/FILE123.xxx', 'cameras/x'], 3: ['maps/9999_01_01.map', 'maps/9999.tilelist', 'maps/1.tilelist', 'maps/0001_1_1.map', 'maps/0001_64_01.map', 'maps/0001_01.map', 'maps/x.map', 'maps/+001.tilelist', 'maps/0001_+1_01.map', 'maps/4294967296.tilelist', 'maps/other'], 4: ['vmaps/x', 'vmaps/x/y.vmo', 'vmaps/1/0001.vmtree', 'vmaps/0999/0999.vmtree', 'vmaps/0999/0999_01_01.vmtile', 'vmaps/x.vmo'], 5: ['mmaps/x', 'mmaps/1.mmap', 'mmaps/0999.mmap', 'mmaps/0999_01_01.mmtile', 'mmaps/0999_64_01.mmtile', 'mmaps/0999_1_1.mmtile', 'mmaps/x.mmap']}[k]), R.choice([b'x', b'', tile_list(build, []), read('maps/70450/1'), read('vmo/1'), read('sets/1/tree'), read('tiles/1'), global_file(999, [])]))
        elif files: f = R.choice(files); f[2] = R.choice([b'', b'x', damage(f[2]) if f[2] else b'', files[0][2]])
    plan = text
    context = json.dumps(dict(build=build, locale=locale, components=mask, source_sha256='01' * 32, plan_sha256=sha(plan.encode()), producer_sha256='03' * 32), separators=(',', ':'))
    if 'maps' in parts and v >= 12 and v != 21: files.append([3, *coverage(v, build, context, field, record)])
    if chance(1.5): context = context.replace(sha(plan.encode()), '04' * 32)
    if chance(1): context = context.replace('enUS', 'frFR').replace('esES', 'enUS').replace('frFR', 'esES'); files = [[k, p.replace('enUS', 'frFR').replace('esES', 'enUS').replace('frFR', 'esES'), b] for k, p, b in files]
    if chance(1): context = context.replace(f'"build":{build}', '"build":%d' % R.choice([70450, 70862, 71001]))
    if deferred:
        maps, inventory = deferred
        if old: path, b = G.OLD_PATH, G.old_record(R, context, build, chosen, world, maps, go, inventory)
        else:
            omitted = [sorted(R.sample(range(600 + 50 * k, 640 + 50 * k), R.randrange(4))) for k in range(5)]; facts = []
            for name, i in (('LiquidMaterial', G.MATERIAL), ('LiquidType', G.TYPE)): facts.append(G.liquid(False, i, *liquids.get(name, (b'WDC5' + bytes(300), 3, 1, 4))))
            hidden_map = sum(k for _, _, k in tables.get(f'dbc/{locale}/Map.db2', [])); hidden_go = sum(k for _, _, k in tables.get(f'dbc/{locale}/GameObjectDisplayInfo.db2', []))
            shown = [(z - a, len(copies) if k == 0 else 0, not state[k]) for k, (a, z) in enumerate(zip(edges, edges[1:]))] if len(pieces) > 1 else []
            path, b = G.new_record(R, v, field, context, chosen, maps, (len(map_file), hidden_map, shown, len(maps)), facts, ((len(tables_of['GameObjectDisplayInfo']), hidden_go, go_sections, len(go)), go, temp, dtree) if G.level(v) >= 20 else None, omitted, inventory)
        if not SOUND and chance(25): b = nudge(b)
        have = {p for p, _ in inventory}; files += [[4, p, b2] for p, b2 in inventory]; files.append([4, path, b])
        if proof is not None and v in (50, 51): files.append([4, 'vmaps/liquid-object-complete-source-v1.bin', nudge(proof) if chance(2) else proof])
    LAST.update(locals()); R.shuffle(files); out = blob(plan) + blob(context) + P('<I', len(files))
    for k, p, b in files: out += P('<I', k) + blob(p) + blob(b)
    out += declared(global_sections) + P('<I', len(tables))
    for p, l in tables.items(): out += blob(p) + declared(l)
    return out

def lowest(parts, flags):
    """Rows are numbered again if their number is not above the first one, so that is 0 here."""
    b = bytearray(parts[0]); struct.pack_into('<I', b, 160, 0); return [bytes(b), *parts[1:]], flags
def nudge(b):
    """The same with one small number changed, or cut off."""
    b = bytearray(b); j = R.randrange(8)
    if j == 0: return bytes(b[:R.randrange(len(b))])
    if j == 1: return bytes(b) + b'\0'
    i = R.randrange(len(b)) if j < 5 else R.randrange(min(len(b), 2500)); b[i] = R.choice([0, 1, 2, 3, 4, 5, 9, 255, b[i] ^ 1, b[i] + 1 & 255]); return bytes(b)
def spoil(j, l, old):
    """Files that the record knows, but that are wrong."""
    if not l: return l
    i = R.randrange(len(l)); p, b = l[i]
    if j < 3: l[i] = (p, nudge(b)) if b else l[i]
    elif j == 3: l.pop(i)
    elif j == 4: l.append((R.choice(['vmaps/FILE00000001.xxx.vmo', 'vmaps/0999/0999.vmtree', 'vmaps/coverage/0999.placements', 'vmaps/other', 'vmaps/x/y.vmo']), b))
    elif j == 5: l.append(l[i])
    elif j == 6: k = R.randrange(len(l)); l[i], l[k] = (p, l[k][1]), (l[k][0], b)
    elif j == 7: l[i] = (p.replace('FILE', 'file').replace('vmtile', 'vmtilf'), b)
    else: l[i] = (p, l[R.randrange(len(l))][1])
    return l

def coverage(v, build, context, field, record):
    outcomes, rows, copies, state, edges, seen, map_file = record; form = 1 if v == 12 else 2 if v in (13, 20) else 3
    name = {70374: 'linux70374', 70450: 'linux70450'}.get(build, 'linux-schema70862'); kind = 'full-maps' if form == 1 else 'compatible-full-maps'; spoilt = lambda p, a, b: b if chance(p) else a
    direct = len(rows) if map_file is None else sum(z - a for k, (a, z) in enumerate(zip(edges, edges[1:])) if not state[k]); copied = len(copies) if map_file is None or not state[0] else 0; whole = map_file is None or not any(state)
    size = len(map_file) if map_file is not None else 4000; got = size if whole else size - 1
    # Every row with a WDT, in file order; one that is chosen keeps its place.
    places = [i for i in seen if seen[i]]; total = len(places) if map_file is not None or v == 13 or v == 20 or True else 0
    if form == 1: outcomes = sorted(outcomes)
    if map_file is None: total = max(total, len(outcomes)); total = len(outcomes) if field['terrain'][0] == 'all-available-maps' else total
    out = f'terrain-coverage\t{form}\nprofile\t{spoilt(.7, name, "linux70999")}-{kind}-available-map-v1\ncontext\t{spoilt(.7, context, context.replace("03", "05"))}\nselection\t{field["terrain"][0]}\npack\t{spoilt(.5, field["pack"][0], "false")}\n'
    out += f'map-bytes\t{spoilt(.7, size, size + 1)}\t{got}\nmap-auth\t{str(whole and chance(80)).lower()}\ttrue\nmap-rows\t{direct}\t{copied}\t{total}\n'
    for k, (a, z) in enumerate(zip(edges, edges[1:])): out += f'section\t{k}\t{z - a}\t{len(copies) if k == 0 else 0}\t{"unknown-tact" if state[k] and map_file is not None else spoilt(.4, "admitted", "unknown-tact")}\n'
    known = made = missing = gone = 0
    for n, (i, wdt, present, count, lost) in enumerate(outcomes):
        known += present or 0; made += count; missing += lost; gone += present is None; path = 'maps/%04d.tilelist' % i; place = places.index(i) if i in places else n
        if map_file is None: place = n if field['terrain'][0] == 'all-available-maps' else place
        if form == 1: out += f'map\t{i}\t{count}\t{count}\t{path}\n'
        else:
            file = '\t%d' % spoilt(.5, seen.get(i, 1) or 1, 9) if form == 3 else ''
            out += f'map\t{n}\t{spoilt(.5, place, place + 1)}\t{i}{file}\t{wdt}\t{"unknown" if present is None else present}\t{count}\t{lost}\t{path}\n'
    n = len(outcomes); loaded = n - gone
    out += f'finish\t{n}\t{n * 4096}\t{known}\t{n * 4096 - known}\t{known}\t{n}\n' if form == 1 else f'finish\t{n}\t{n * 4096}\t{loaded}\t{gone}\t{known}\t{loaded * 4096 - known}\t{gone * 4096}\t{made}\t{missing}\t{n}\n'
    if chance(2):
        l = out.split('\n'); j = R.randrange(len(l) - 1); f = l[j].split('\t'); f[R.randrange(len(f))] = R.choice(['0', '1', '01', '', 'x', '-1', '18446744073709551615', '18446744073709551616', '4294967296', 'true', 'all-available-maps', 'map:1']); l[j] = '\t'.join(f); out = '\n'.join(l)
    if chance(1): out = R.choice([out[:-1], out + '\n', out.replace('\n', '\r\n'), out + 'x', out.replace('finish', 'finis'), 'é' + out, ''])
    return 'maps/' + ('selected-terrain-coverage-v1.tsv' if form == 1 else f'compatible-terrain-coverage-v{form}.tsv'), out.encode()

if __name__ == '__main__':
    with open(sys.argv[3], 'wb') as f:
        for _ in range(COUNT): b = one(); f.write(P('<I', len(b) // 4) + b)
