# SPDX-License-Identifier: GPL-3.0-or-later
"""Builders of synthetic storage files. The first command-line argument is the seed."""
import hashlib, random, struct, sys, zlib
R = random.Random(int(sys.argv[1])); P = struct.pack; M32 = 0xffffffff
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

NAMES = [b'World/Maps/a.wdt', b'world\\maps\\A.WDT', b'x', b'interface/long/name/of/a/file.blp', b'DBFilesClient\\Map.db2', b'abcdefghijkl', b'abcdefghijklm']
def up(name):
    """The hash of a name in ROOT."""
    a, b = hash2(name.upper().replace(b'/', b'\\')); return a << 32 | b
