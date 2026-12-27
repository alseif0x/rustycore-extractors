# SPDX-License-Identifier: GPL-3.0-or-later
"""Synthetic WDC5 cases: cases.py SEED COUNT OUTPUT.

Case: size, operation, catalog, argument, hole start, hole end, name size, name, file.
"""
import random, re, struct, sys
from pathlib import Path
R = random.Random(int(sys.argv[1])); P = struct.pack
rows = Path(__file__).resolve().parents[1].joinpath('forever-db2/catalog_rows.blood').read_text()
sets = {n: {l.split()[0]: l.split() for l in t.strip().splitlines()} for n, t in re.findall(r'pub const (\w+): str = r#"\n(.*?)"#', rows, re.S)}
CATALOGS = ['pinned', 70205, 70338, 70374, 70425, 70450, 70862]
def schema(cat, name):
    if cat == 0: row = sets['REVIEWED'].get(name) or sets['PINNED'].get(name)
    elif cat == 6: row = sets['CHANGED_70862'].get(name) or sets['WOWDBDEFS'].get(name)
    else: row = sets['WOWDBDEFS'].get(name)
    _, fdid, thash, layout, index, parent, physical, *fields = row
    out = []
    for f in fields:
        m = re.fullmatch(r'([A-Za-z])(\d+)(?::(\d+))?', f); k = m[1].upper()
        out.append((k, int(m[3] or {'B': 8, 'H': 16, 'L': 64}.get(k, 32)), int(m[2]), m[1].isupper()))
    return (None if thash == '-' else int(thash, 16)), int(layout, 16), int(index), int(parent), out[:int(physical)], len(out)
def header(cat, name, n, rs, strings, lo, hi, flags, parents, cm, common, pallet, sections, packed, mode='rows'):
    h, layout, index, parent, fields, total = schema(cat, name)
    nf = len(fields)
    tf = nf
    if sections == 0 and total > nf and R.random() < .5: nf = tf = total
    b = bytearray(204); b[:4] = b'WDC5'
    def w(o, v): struct.pack_into('<I', b, o, v & 0xffffffff)
    w(4, 5)
    for o, v in [(136, n), (140, nf), (144, rs), (148, strings), (152, R.getrandbits(32) if h is None else h), (156, layout), (160, lo), (164, hi), (168, 2), (176, tf), (180, packed), (184, parents), (188, cm), (192, common), (196, pallet), (200, sections)]: w(o, v)
    struct.pack_into('<Hh', b, 172, flags, R.choice([0, index]))
    return b, nf
def section(tact, *v): return (R.randbytes(8) if tact else bytes(8)) + P('<8I', *v)
def word(): return R.choice([b'', b'a', b'World', 'ñandú'.encode(), b'x' * R.randrange(40), 'épée €'.encode()])
def regular(cat, name, nsec, tact=False, limit=12):
    _, _, index, parent, fields, total = schema(cat, name)
    ns = [R.randrange(limit) for _ in range(nsec)]; n = sum(ns)
    bit = 0; cols = []; pals = {3: [], 4: [], 2: []}
    plain = R.random() < .3
    direct = []
    for i, (k, bits, cnt, sg) in enumerate(fields):
        if k in 'SN' or plain or bits == 64: c = 0
        else: c = R.choice([0, 1, 5, 2, 3] if cnt == 1 else [0, 4])
        if i == index: c = R.choice([0, 1]) if bits <= 32 else 0
        cols.append([c, 0, 0, 0, 0, 0])
        if c == 0: direct.append(i); cols[i][1] = bit; bit += bits * cnt
    packed = bit // 8; a = 0
    lo = R.choice([1, 5, 100]); hi = lo + n + R.choice([0, 3, 50])
    ids = R.sample(range(lo, hi + 1), n) if hi - lo + 1 >= n else []
    for i, (k, bits, cnt, sg) in enumerate(fields):
        c = cols[i]
        if c[0] == 0: continue
        if c[0] == 2:
            v = b''.join(P('<II', R.choice(ids or [1]), R.getrandbits(32)) for _ in range(R.randrange(5))); c[3] = R.getrandbits(32); pals[2].append(v); c[2] = len(v); continue
        c[4] = min(bits, 32) if i == index else R.choice([1, 3, 7, min(bits, 32)]) if c[0] in (1, 5) else R.randint(1, 5)
        c[3] = a; a += c[4]
        if c[0] in (3, 4):
            size = (1 << c[4]) * (cnt if c[0] == 4 else 1)
            if R.random() < .04: size -= 1
            v = R.randbytes(size * 4); pals[c[0]].append(v); c[2] = len(v); c[5] = cnt
    rs = packed + (a + 7) // 8 + R.randrange(3)
    rs = max(rs, 1)
    if R.random() < .7: rs = (rs + 3) // 4 * 4
    pool = [bytearray() for _ in ns]; base = []; recs = []; refs = []
    for s in range(nsec):
        for _ in range(R.randrange(5)): pool[s] += word() + b'\0'
        if R.random() < .03: pool[s] += b'\xff\xfe\0'
        if nsec > 1 and R.random() < .1: pool[s] += b'open'
    joined = b''.join(pool); starts = [0] + [m.start() + 1 for m in re.finditer(b'\0', joined[:-1])]
    for r in range(n):
        rec = bytearray(R.randbytes(rs)) if rs else bytearray()
        for i, (k, bits, cnt, sg) in enumerate(fields):
            if k in 'SN':
                for j in range(cnt):
                    at = cols[i][1] // 8 + j * 4; v = 0
                    if joined and R.random() < (.85 if name != 'Map' or i > 1 else .999): v = n * rs + R.choice(starts) - (r * rs + at)
                    if R.random() < .002: v = R.getrandbits(32)
                    if name == 'Map' and i < 2 and not joined and v == 0: v = 1
                    struct.pack_into('<I', rec, at, v & 0xffffffff)
            if name in ('Map', 'LiquidMaterial', 'LiquidObject') and False: pass
        if index >= 0 and ids:
            c = cols[index]; bits = fields[index][1]
            off = c[1] if c[0] == 0 else packed * 8 + c[3]; width = bits if c[0] == 0 else c[4]
            v = int.from_bytes(rec, 'little'); m = ((1 << width) - 1) << off
            rec = bytearray(((v & ~m) | ((ids[r] << off) & m)).to_bytes(rs, 'little'))
        recs.append(bytes(rec))
    if R.random() < .04 and n > 1 and index < 0: ids[0] = ids[-1]
    parents = 0
    if parent >= 0 and nsec == 1: parents = R.choice([0, 1, 1, 1])
    meta = b''.join(P('<HHIIIII', c[1] if c[0] == 0 else (packed * 8 + c[3]) & 0xffff, 0, c[2], c[0], c[3], c[4], c[5]) for c in cols)
    pallet = b''.join(pals[3] + pals[4]); common = b''.join(pals[2])
    allcopies = [[P('<II', R.choice([hi, lo + R.randrange(60), R.choice(ids or [1])] if R.random() > .3 else [hi + 1 if R.random() < .1 else hi]), R.choice([0, R.choice(ids or [1]), R.choice(ids or [1]), hi])) for _ in range(R.choice([0, 0, 1, 4]))] for _ in ns]
    prefix = 204 + 40 * nsec + 4 * len(fields) + len(meta) + len(pallet) + len(common)
    tacts = [tact and R.random() < .5 for _ in ns]
    enc = b''.join(P('<I', k) + R.randbytes(4 * k) for t in tacts if t for k in [R.randrange(3)])
    at = prefix + len(enc); secs = b''; body = b''; r = 0; zero = R.random() < .9
    for s, k in enumerate(ns):
        part = b''.join(recs[r:r + k]) + pool[s]
        idb = b''.join(P('<I', R.choice([v, v, v, 0]) if R.random() < .05 else v) for v in ids[r:r + k]).ljust(4 * k, b'\0') if index < 0 else b''
        part += idb + b''.join(allcopies[s]); pb = 0
        if parents:
            pe = [P('<II', R.choice([R.randrange(200), R.randrange(1 << 32) if R.random() < .05 else 3]), R.randrange(k) if k else 0) for _ in range(R.randrange(k + 1))]
            if R.random() < .02: pe.append(P('<II', 1, k))
            blk = P('<III', len(pe), 0, 0) + b''.join(pe); part += blk; pb = len(blk)
        if tacts[s] and zero: part = bytes(len(part))
        secs += section(tacts[s], at, k, len(pool[s]), 0, len(idb), pb, 0, len(allcopies[s])); body += part; at += len(part); r += k
    h, _ = header(cat, name, n, rs, len(joined), lo, hi, 0, parents, len(meta), len(common), len(pallet), nsec, packed)
    return bytes(h) + secs + bytes(4 * len(fields)) + meta + pallet + common + enc + body
def empty(cat, name):
    h, nf = header(cat, name, 0, R.choice([0, 4]), 0, 0, 0, R.choice([0, 1]) if R.random() < .3 else 0, 0, 0, 0, 0, 0, 0)
    cm = R.random() < .4
    if cm: struct.pack_into('<I', h, 188, nf * 24)
    return bytes(h) + bytes(nf * 4) + bytes(nf * 24 if cm else 0)
def sparse(cat, name):
    _, _, index, parent, fields, total = schema(cat, name)
    n = R.randrange(10); lo = 1; hi = n + 20; ids = R.sample(range(1, hi + 1), n)
    slots = [{8: 24, 16: 16}.get(b, 0) if k not in 'SNF' else 0 for k, b, c, s in fields]
    slots = [R.choice([0, 0, 0, 3, 8]) if b == 32 and k not in 'SNF' and R.random() < .3 else u for u, (k, b, c, s) in zip(slots, fields)]
    cmeta = R.random() < .5; meta = bytes(24 * len(fields)) if cmeta else b''
    parents = 1 if parent >= len(fields) and R.random() < .7 else 0
    start = 204 + 40 + 4 * len(fields) + len(meta); body = b''; ents = b''
    for _ in range(n):
        rec = b''
        for u, (k, b, c, s) in zip(slots, fields):
            for _ in range(c): rec += (word() if R.random() > .01 else b'\xff') + b'\0' if k in 'SN' else R.randbytes(4 - u // 8)
        rec += bytes(R.randrange(3)) if rec else b'\0'
        ents += P('<IH', start + len(body), len(rec)); body += rec
    copies = [P('<II', R.choice([hi, hi + 1, R.randrange(1, hi + 1)]), R.choice([0, hi, R.choice(ids or [1])])) for _ in range(R.choice([0, 2, 5]))]
    cat_at = start + len(body); idb = b''.join(P('<I', i) for i in ids); pb = b''
    if parents: k = R.randrange(4); pb = P('<III', k, 0, 0) + R.randbytes(8 * k)
    h, _ = header(cat, name, n, R.choice([4, 40]), 0, lo, hi, 1, parents, len(meta), 0, 0, 1, 0)
    sec = section(False, start, n, 0, cat_at, len(idb), len(pb), n, len(copies))
    return bytes(h) + sec + b''.join(P('<hH', u, 0) for u in slots) + meta + body + idb + b''.join(copies) + ents + idb + pb
SMALL = ['Map', 'GameObjectDisplayInfo', 'LiquidType', 'LiquidMaterial', 'LiquidObject']
COLLECT = ['CollectableSourceEncounterSparse', 'CollectableSourceQuestSparse', 'CollectableSourceVendorSparse']
HIGH = ['ManifestInterfaceData', 'ModelFileData', 'WMOMinimapTexture']
allnames = [sorted(sets['PINNED'])] + [sorted(sets['WOWDBDEFS'])] * 6
def tame(b, cat, name):
    """Small values where a projection demands a narrow range."""
    return b
if __name__ == '__main__':
    with open(sys.argv[3], 'wb') as f:
        for _ in range(int(sys.argv[2])):
            op = R.choice([0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 7, 8, 8, 8, 9, 9, 9, 10, 10, 10]); cat = R.randrange(7); arg = 0
            name = R.choice(allnames[cat]); nsec = 1; tact = False
            if op == 1: arg = R.randrange(4)
            elif op == 2: name = R.choice(HIGH + [name])
            elif op == 3: name = R.choice([name, R.choice(COLLECT), R.choice(HIGH)])
            elif op == 4: name = R.choice(COLLECT + [name]); cat = 5
            elif op in (5, 6): cat = R.choice([0, 0, 0, cat]); name = R.choice(sorted(sets['REVIEWED'])); arg = R.choice([16, 16, 4, 1, 17]); nsec = R.choice([2, 3, 5])
            elif op == 7: arg = R.choice([16, 16, 3]); nsec = R.choice([1, 2, 3, 6])
            elif op == 8:
                cat, names = R.choice([(0, SMALL), (4, SMALL[2:4]), (5, ['Map', *SMALL[2:]]), (6, SMALL[2:])]); name = R.choice(names); arg = R.randrange(3) if name == 'Map' else 0
            elif op == 9:
                cat = R.choice([3, 4, 5, 6]); name = R.choice(SMALL[:2]); arg = R.randrange(3) if name == 'Map' and cat >= 5 else R.randrange(2) if name == 'Map' else 0; nsec = R.randrange(5); tact = True
            elif op == 10: cat = R.choice([5, 6]); arg = R.choice([0, 1, 2]) if cat == 6 else R.choice([0, 1]); nsec = R.randrange(5); tact = True; name = R.choice([name, 'Item', 'ItemSparse', 'SpellEffect'])
            r = R.random()
            if op in (3, 4) and name in COLLECT and r < .8 or op in (0, 1, 3) and r < .15 or op == 10 and r < .3: b = sparse(cat, name)
            elif r > .95 or nsec == 0: b = empty(cat, name)
            else: b = regular(cat, name, nsec, tact)
            r = R.random()
            if r < .03: b = b[:R.randrange(len(b) + 1)]
            elif r < .12:
                k = bytearray(b); at = R.randrange(len(k)) if R.random() < .4 else R.randrange(130, min(len(k), 400))
                k[at] = R.choice([0, 1, 255, k[at] ^ (1 << R.randrange(8)), (k[at] + 1) & 255]); b = bytes(k)
            elif r < .13: b += b'\0'
            hole = (0, 0)
            if op in (9, 10) and R.random() < .15 and b: h0 = R.randrange(len(b)); hole = (h0, min(len(b), h0 + R.randrange(1, 9)))
            if R.random() < .01: name = 'NoSuchTable'
            nb = name.encode()
            f.write(P('<7I', len(b), op, cat, arg, *hole, len(nb)) + nb + b)
