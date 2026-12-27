# SPDX-License-Identifier: GPL-3.0-or-later
"""Synthetic storage files, whole and damaged: cases.py SEED COUNT OUTPUT"""
import hashlib, random, struct, sys, zlib
seed, count, path = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
R = random.Random(seed); P = struct.pack; M32 = 0xffffffff
md5 = lambda b: hashlib.md5(b).digest()
rb = R.randbytes

def hash2(b, c=0, d=0):
    rot = lambda x, k: ((x << k) | (x >> (32 - k))) & M32
    x = (0xdeadbeef + len(b) + c) & M32; y = x; z = (x + d) & M32; at = 0
    w = lambda t, i: struct.unpack_from('<I', t, i)[0]
    while len(b) - at > 12:
        x = (x + w(b, at)) & M32; y = (y + w(b, at + 4)) & M32; z = (z + w(b, at + 8)) & M32; at += 12
        x = ((x - z) & M32) ^ rot(z, 4); z = (z + y) & M32
        y = ((y - x) & M32) ^ rot(x, 6); x = (x + z) & M32
        z = ((z - y) & M32) ^ rot(y, 8); y = (y + x) & M32
        x = ((x - z) & M32) ^ rot(z, 16); z = (z + y) & M32
        y = ((y - x) & M32) ^ rot(x, 19); x = (x + z) & M32
        z = ((z - y) & M32) ^ rot(y, 4); y = (y + x) & M32
    if at == len(b): return z, y
    t = b[at:] + bytes(12 - len(b) + at)
    x = (x + w(t, 0)) & M32; y = (y + w(t, 4)) & M32; z = (z + w(t, 8)) & M32
    z = ((z ^ y) - rot(y, 14)) & M32; x = ((x ^ z) - rot(z, 11)) & M32; y = ((y ^ x) - rot(x, 25)) & M32
    z = ((z ^ y) - rot(y, 16)) & M32; x = ((x ^ z) - rot(z, 4)) & M32; y = ((y ^ x) - rot(x, 14)) & M32
    z = ((z ^ y) - rot(y, 24)) & M32
    return z, y

def salsa(key, nonce, data):
    rot = lambda x, k: ((x << k) | (x >> (32 - k))) & M32
    k = struct.unpack('<4I', key); s = struct.unpack('<4I', b'expand 16-byte k'); n = struct.unpack('<2I', nonce); out = bytearray()
    for block in range((len(data) + 63) // 64):
        v = [s[0], *k, s[1], *n, block, 0, s[2], *k, s[3]]; x = v[:]
        for _ in range(10):
            for a, b, c, d in ((0, 4, 8, 12), (5, 9, 13, 1), (10, 14, 2, 6), (15, 3, 7, 11), (0, 1, 2, 3), (5, 6, 7, 4), (10, 11, 8, 9), (15, 12, 13, 14)):
                x[b] ^= rot((x[a] + x[d]) & M32, 7); x[c] ^= rot((x[b] + x[a]) & M32, 9); x[d] ^= rot((x[c] + x[b]) & M32, 13); x[a] ^= rot((x[d] + x[c]) & M32, 18)
        out += P('<16I', *((p + q) & M32 for p, q in zip(x, v)))
    return bytes(a ^ b for a, b in zip(data, out))

def damage(b):
    b = bytearray(b)
    for _ in range(R.choice([1, 1, 1, 2, 3])):
        if not b: break
        k = R.randrange(6); i = R.choice([R.randrange(len(b)), R.randrange(min(len(b), 40)), len(b) - 1 - R.randrange(min(len(b), 8))])
        if k < 3: b[i] ^= 1 << R.randrange(8)
        elif k == 3: b[i] = R.randrange(256)
        elif k == 4: del b[i:]
        else: b += rb(R.randrange(1, 5))
    return bytes(b)

def text(n):
    k = R.randrange(5)
    if k == 0: return rb(n)
    if k == 1: return bytes(n)
    if k == 2: return bytes(R.choice(b'abcd') for _ in range(n))
    if k == 3: w = rb(R.randrange(1, 300)); return (w * (n // len(w) + 1))[:n]
    return bytes(R.choice([0, 0, 0, 1, 2, R.randrange(256)]) for _ in range(n))

class Bits:
    def __init__(s): s.v = s.n = 0
    def put(s, v, n): s.v |= v << s.n; s.n += n
    def code(s, v, n): s.put(int(format(v, f'0{n}b')[::-1], 2) if n else 0, n)
    def done(s): return s.v.to_bytes((s.n + 7) // 8, 'little')

def codes(lengths):
    c = 0; out = {}
    for n in range(1, 16):
        for i, l in enumerate(lengths):
            if l == n: out[i] = (c, n); c += 1
        c <<= 1
    return out

def wild():
    """A deflate stream made by hand: odd code tables, distances and lengths."""
    b = Bits(); size = 0
    for last in [0] * R.randrange(3) + [1]:
        b.put(last, 1); k = R.choice([0, 1, 2, 2, 2, 3 if R.random() < .1 else 1]); b.put(k, 2)
        if k == 0:
            b.put(0, -b.n % 8); n = R.choice([0, 1, R.randrange(300)]); b.put(n, 16); b.put(n ^ 0xffff ^ (R.random() < .05), 16)
            for x in rb(n): b.put(x, 8)
            size += n; continue
        if k == 3: break
        lit = [8] * 144 + [9] * 112 + [7] * 24 + [8] * 8; dist = [5] * 32
        if k == 2:
            def lengths(n, used):
                l = [0] * n; pick = R.sample(range(n), min(used, n)); todo = 1 << 15
                if len(pick) == 1: l[pick[0]] = R.choice([1, 1, 2, 11, 15]); return l
                depth = [1, 1]
                while len(depth) < len(pick):
                    i = R.choice([0, -1, R.randrange(len(depth))]); d = depth[i]
                    if d == 15: i = depth.index(min(depth)); d = depth[i]
                    depth[i] = d + 1; depth.append(d + 1)
                if R.random() < .04: depth[0] = min(15, depth[0] + 1)
                for i, d in zip(pick, depth): l[i] = d
                return l
            lit = lengths(R.choice([257, 280, 286, 286]), R.randrange(1, 60)); dist = lengths(R.choice([1, 20, 30, 30]), R.randrange(1, 12))
            if R.random() < .9 and lit[256] == 0:
                i = next(i for i, x in enumerate(lit) if x); lit[256], lit[i] = lit[i], 0
            seq = []; every = lit + dist; i = 0
            while i < len(every):
                run = 1
                while i + run < len(every) and every[i + run] == every[i]: run += 1
                if every[i] == 0 and run >= 11: run = min(run, 138); seq.append((18, run - 11, 7))
                elif every[i] == 0 and run >= 3: seq.append((17, run - 3, 3))
                elif i and every[i - 1] == every[i] and run >= 3: run = min(run, 6); seq.append((16, run - 3, 2))
                else: run = 1; seq.append((every[i], 0, 0))
                i += run
            if R.random() < .03: seq[-1] = (18, 127, 7)
            if R.random() < .02: seq[0] = (16, 0, 2)
            used = sorted({s for s, _, _ in seq}); hl = [0] * 19; n = 1
            while 1 << n < len(used): n += 1
            for s in used: hl[s] = n
            free = (1 << n) - len(used)
            for s in reversed(used):
                if free <= 0: break
                if free >= 1 and n > 1: hl[s] = n - 1; free -= 1
            if len(used) == 1: hl[(used[0] + 1) % 19] = 1
            order = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15]
            b.put(len(lit) - 257 + (R.random() < .01) * 3 & 31, 5); b.put(len(dist) - 1 + (R.random() < .01) * 2 & 31, 5); b.put(15, 4)
            for s in order: b.put(hl[s], 3)
            hc = codes(hl)
            for s, x, w in seq:
                if s in hc: b.code(*hc[s])
                b.put(x, w)
        lc, dc = codes(lit), codes(dist); names = [s for s in lc if s != 256]
        for _ in range(R.choice([0, 3, 40, 400])):
            if not names: break
            s = R.choice(names); b.code(*lc[s])
            if s < 256: size += 1; continue
            if s > 285:
                if R.random() < .5: break
                continue
            x = [0] * 8 + [1] * 4 + [2] * 4 + [3] * 4 + [4] * 4 + [5] * 4 + [0]; e = x[s - 257]; v = R.getrandbits(e) if e else 0; b.put(v, e)
            base = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258][s - 257]
            if not dc: break
            near = [d for d in dc if d < 30 and (1 << max(0, (d >> 1) - 1)) * (2 + (d & 1)) < size] or list(dc)
            d = R.choice(near if R.random() < .97 else list(dc)); b.code(*dc[d]); e = max(0, (d >> 1) - 1) if d < 30 else 0; b.put(R.getrandbits(e) if e and R.random() < .5 else 0, e); size += base + v
        if 256 in lc: b.code(*lc[256])
    raw = b.done()
    try: o = zlib.decompressobj(-15); out = o.decompress(raw)
    except zlib.error: out = rb(R.randrange(600))
    return b'\x78\x9c' + raw + P('>I', zlib.adler32(out)), out

names = sorted(R.getrandbits(64) for _ in range(4)); secrets = [rb(16) for _ in names]
def ring():
    k = R.sample(range(4), R.choice([4, 4, 4, 3, 1])); k.sort()
    b = b'forever-tact-keys\t1\n' + b''.join(b'%016x\t%s\n' % (names[i], secrets[i].hex().encode()) for i in k)
    return b if R.random() < .93 else R.choice([damage(b), b'', b[:20], b + b[20:70]])

def pack(d, i, deep=False):
    k = R.random()
    if k < .3: return b'N' + d
    if k < .82 or deep:
        c = zlib.compressobj(R.randrange(10), 8, R.choice([15, 15, 9, 12]), R.randrange(1, 10), R.randrange(5)); z = c.compress(d)
        if R.random() < .2: z += c.flush(R.choice([zlib.Z_SYNC_FLUSH, zlib.Z_FULL_FLUSH]))
        z += c.flush()
        if R.random() < .12: z = damage(z)
        return b'Z' + z
    if k < .985:
        n = R.randrange(4); size = R.choice([4, 4, 8]); nonce = rb(size); whole = nonce + bytes(8 - size)
        whole = bytes(a ^ b for a, b in zip(whole, P('<I', i) + bytes(4)))
        head = b'E\x08' + P('<Q', names[n]) + bytes([size]) + nonce + R.choice([b'S'] * 30 + [b'A', b''])
        f = head + salsa(secrets[n], whole, pack(d, i, True))
        return f if R.random() < .9 else damage(f[:R.choice([1, 2, 10, 11, 15, 16, len(f), len(f)])])
    return R.choice([b'F' + d, b'X' + d, b'', b'E' + d])

def blte():
    sizes = [R.choice([0, 1, 5, R.randrange(80), R.randrange(700), R.randrange(700), R.randrange(9000)]) for _ in range(R.choice([1, 1, 2, 3, 5]))]
    parts = [text(n) for n in sizes]; frames = []
    for i, d in enumerate(parts):
        if R.random() < .35: f, parts[i] = wild(); frames.append(b'Z' + f)
        else: frames.append(pack(d, i))
    if R.random() < .1: j = R.randrange(len(parts)); parts[j] = parts[j] + b'x' if R.random() < .5 else parts[j][:-1]
    whole = b''.join(parts)
    if len(parts) == 1 and R.random() < .4: head = b'BLTE' + bytes(4)
    else:
        n = 12 + 24 * len(parts); head = b'BLTE' + P('>I', n) + b'\x0f' + P('>I', len(parts))[1:]
        for f, d in zip(frames, parts): head += P('>II', len(f), len(d)) + (md5(f) if R.random() < .99 else rb(16))
    b = head + b''.join(frames)
    if R.random() < .1: b = damage(b)
    framed = b[4:8] != bytes(4); size = struct.unpack('>I', b[4:8].ljust(4, b'\0'))[0]
    ekey = md5(b[:size] if framed else b)
    return b, len(whole) + (R.random() < .03), ekey if R.random() < .97 else rb(16), md5(whole) if R.random() < .97 else rb(16), whole

def few(big, small): return big if R.random() < .97 else R.randrange(small)

def case(op, nums, blobs):
    d = b''.join(P('<I', len(b)) + b for b in blobs); n = [int(x) for x in nums]
    out.write(P('<3I', 12 + 8 * len(n) + len(d), op, len(n)) + b''.join(P('<Q', x) for x in n) + d)

def container():
    b, size, ek, ck, whole = blte(); n = len(whole)
    ranges = [R.choice([0, R.randrange(n + 3), R.randrange(n + 1)]) for _ in range(8)]
    if R.random() < .05: ranges[0] = (1 << 64) - 1
    case(0, [size, few(1 << 20, 900), few(1 << 20, 900), few(64, 3), R.random() < .8, R.choice([1 << 14, R.randrange(3000)])] + ranges, [b, ek, ck, ring()])

def record():
    b, size, ek, ck, _ = blte(); r = rb(30) + b; off = R.randrange(9000); n = len(r) + (R.random() < .03)
    case(6, [R.randrange(9), off, n, few(off + n + R.randrange(9), 9000), few(1 << 20, 900), size, 1 << 20, 1 << 20, 64], [r, ek[:9] if R.random() < .97 else rb(9), ek, ck, ring()])

def index():
    paged = R.random() < .45; bucket = R.randrange(16); bits = R.choice([30, 30, 30, 1, 40, R.randrange(1, 41)])
    f = bytearray(bytes([7, 0, bucket, 0, 4, 5, 9, bits]) + P('<Q', R.getrandbits(40)))
    if R.random() < .08: f[R.randrange(8)] = R.randrange(256)
    head = P('<II', 16 if R.random() < .99 else 17, hash2(bytes(f))[0]) + f + bytes(8)
    rows = [rb(9) + R.getrandbits(40 if R.random() < .3 else 14).to_bytes(5, 'big') + P('<I', R.choice([0, 38, 39, 500, R.getrandbits(32)])) for _ in range(R.choice([0, 1, 5, 30]))]
    if paged:
        b = bytes(head).ljust(4096, b'\0')
        for i in range(0, max(1, len(rows)), 21):
            page = b''
            for r in rows[i:i + 21]: r += rb(1); page += P('<I', hash2(r)[0] | 0x80000000) + r + rb(1)
            b += page.ljust(512, b'\0')
    else:
        x = y = 0
        for r in rows: x, y = hash2(r, x, y) if MODE else (hash2(r, x)[0], 0)
        b = head + P('<II', 18 * len(rows), x) + b''.join(rows) + bytes(R.choice([0, 0, 24, 4056]))
    if R.random() < .15: b = damage(b)
    case(1, [paged, bucket if R.random() < .98 else R.randrange(18), few(1 << 20, 900), few(4096, 20), few(64, 2), R.choice([1 << 40, R.randrange(20000)]), R.choice([1 << 32, 600])], [b])

def files():
    v = []
    for _ in range(R.randrange(12)):
        s = '%02x%08x.idx' % (R.randrange(18 if R.random() < .1 else 16), R.randrange(6))
        k = R.random()
        v.append((s.upper() if k < .1 else s[:-1] if k < .13 else 'é' + s[2:] if k < .16 else s.replace('0', 'g', 1) if k < .19 else s).encode())
    case(2, [few(16, 9)], v)

def config():
    h = lambda: rb(16).hex(); z = lambda: str(R.choice([0, 7, R.getrandbits(32), M32, M32 + 1 if R.random() < .1 else 9]))
    two = lambda f: f() + R.choice([' ', '\t', '  ']) + f()
    rows = [('root', R.choice([h(), h(), two(h)])), ('encoding', two(h)), ('root-size', R.choice([z(), two(z)])), ('encoding-size', two(z)), ('build-uid', 'wowf'), ('build-name', R.choice(['B1é', 'x = y', 'a\tb']))]
    rows = [r for r in rows if R.random() < .97]
    for b in ['download', 'install', 'patch', 'size', 'vfs-root', 'vfs-1', 'vfs-2', 'vfs-007', 'vfs-x', 'vfs-', 'VFS-12', 'other', 'patch-config']:
        if R.random() < .35: rows.append((b, R.choice([h(), two(h)])))
        if R.random() < .3: rows.append((b + '-size', R.choice([z(), two(z)])))
    if R.random() < .12: rows.append(R.choice([('vfs-0', h()), ('vfs-4294967296', h()), ('root', h()), ('n' * R.choice([79, 80]), 'v'), ('a b', 'v'), ('x', ''), ('install', 'zz'), ('size', two(h) + ' ' + h()), ('install-size', '+5'), ('patch-size', two(z) + ' 1'), ('vfs-9', h()[:-1])]))
    if R.random() < .5: R.shuffle(rows)
    if R.random() < .15: rows = [(k.upper() if R.random() < .5 else k, v.upper() if R.random() < .2 else v) for k, v in rows]
    e = R.choice(['\n', '\n', '\r\n']); t = R.choice(['', '# Build' + e + e, ' \t' + e]) + e.join(k + R.choice([' = ', '=', '\t= ']) + v for k, v in rows) + R.choice(['', e, e + e, '\r' if R.random() < .1 else ''])
    b = t.encode()
    if R.random() < .1: b = damage(b)
    n = b.count(b'\n')
    case(3, [few(1 << 16, 900), few(4096, 40) if R.random() < .95 else n + R.randrange(-1, 2) if n else 1, few(1024, 30)], [b, md5(b) if R.random() < .98 else rb(16)])

def encoding():
    size = R.choice([1, 1, 2]) * 1024; pages = []
    for _ in range(R.choice([0, 1, 2, 3])):
        p = b''
        for _ in range(R.choice([1, 3, 40])):
            n = R.choice([1, 1, 1, 2, 5]); r = P('<HI', n, struct.unpack('>I', P('<I', R.choice([M32, 5, R.getrandbits(32)])))[0]) + rb(16) + rb(16 * n)
            if len(p) + len(r) > size: break
            p += r
        pages.append(p.ljust(size, b'\0') if R.random() < .97 else (p + b'\0\0' + rb(3)).ljust(size, b'\0')[:size])
    if R.random() < .05 and pages: pages[0] = damage(pages[0]).ljust(size, b'\0')[:size]
    spec = rb(R.randrange(30)); tail = rb(R.randrange(60)); other = R.choice([0, 0, 2])
    b = b'EN' + bytes([1, 16, 16]) + P('>HHII', size // 1024, 1 if other else R.randrange(2), len(pages), other) + b'\0' + P('>I', len(spec)) + spec
    for p in pages: b += (p[6:22] if R.random() < .99 else rb(16)) + (md5(p) if R.random() < .99 else rb(16))
    b += b''.join(pages) + tail
    if R.random() < .15: b = damage(b)
    case(4, [few(1 << 20, 3000), few(64, 3), few(4096, 2000), few(64, 20), few(64, 40), few(4096, 9), few(4096, 9)], [b, md5(b) if R.random() < .98 else rb(16)])

NAMES = [b'World/Maps/a.wdt', b'world\\maps\\A.WDT', b'x', b'interface/long/name/of/a/file.blp', b'DBFilesClient\\Map.db2', b'abcdefghijkl', b'abcdefghijklm']
up = lambda t: (lambda h: h[0] << 32 | h[1])(hash2(t.upper().replace(b'/', b'\\')))
def root():
    layout = R.randrange(4); body = b''; blocks = R.choice([0, 1, 2, 4, 7]); total = 0
    named = {i: up(NAMES[i % 7]) if i % 7 != 1 else 0 for i in range(12)}
    for i in range(7, 12): named[i] = R.choice([0, R.getrandbits(64)])
    ck = {i: rb(16) for i in range(12)}
    for _ in range(blocks):
        ids = sorted(R.sample(range(12), R.randrange(9))); flags = R.choice([0, 0, 0, 0x80, 0x100, 0x80000000, 0x10000000, 0x8]); loc = R.choice([0, 2, 0x82, 0x80, M32, 4]); no = layout and flags & 0x10000000
        prev = -1; deltas = []
        for i in ids: deltas.append(i - prev - 1); prev = i
        if ids and R.random() < .02: deltas[-1] = R.choice([M32, M32 - prev, M32 - 1 - 12])
        keys = [ck[i] if R.random() < .7 else rb(16) for i in ids]; hashes = [named[i] if R.random() < .985 else R.getrandbits(64) for i in ids]
        body += P('<I', len(ids)) + (P('<IIIB', loc, flags, R.choice([0, 0, 0x80 if R.random() < .1 else 0]), R.choice([0, 0, 1])) if layout == 3 else P('<II', flags, loc)) + b''.join(P('<I', d) for d in deltas)
        if layout == 0: body += b''.join(k + P('<Q', h) for k, h in zip(keys, hashes))
        else: body += b''.join(keys) + (b'' if no else b''.join(P('<Q', h) for h in hashes))
        total += len(ids)
    n = R.choice([20, 20, 24, 30]); t = [total, total if R.random() < .97 else total + 1]
    head = b'' if layout == 0 else b'TSFM' + (P('<II', *t) if layout == 1 else P('<IIII', n, layout - 1 if R.random() < .98 else 3, *t) + rb(n - 20))
    b = head + body
    if R.random() < .12: b = damage(b)
    l = [few(1 << 16, 9), few(1 << 16, 30), few(1 << 16, 9), few(1 << 16, 9), few(1 << 20, 900), few(1024, 20)]
    if R.random() < .02: l[R.randrange(6)] = 1 << 40
    case(5, [layout if R.random() < .97 else R.randrange(4), few(1 << 20, 900), few(64, 30), few(64, 5), few(1024, 20), R.randrange(2)] + l, [b, md5(b) if R.random() < .98 else rb(16)] + R.sample(NAMES, 4) + [R.choice([b'root', b'', b'\xc3\xa9', b'a\0', b'Encoding', b'y' * 30])])

out = open(path, 'wb')
for i in range(count):
    MODE = R.random() < .5
    R.choice([container, container, container, container, record, index, index, files, config, config, encoding, root, root, root, lambda: case(7, [R.choice([1024, 1024, 12, 1025])], [bytes(R.randrange(0 if R.random() < .1 else 1, 128) for _ in range(R.randrange(40))) for _ in range(5)] + [R.choice([b'install', b'patch', b'SIZE', b'download'])])])()
