# SPDX-License-Identifier: GPL-3.0-or-later
"""Synthetic storage files, whole and damaged: cases.py SEED COUNT OUTPUT"""
from formats import *
count, path = int(sys.argv[2]), sys.argv[3]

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
