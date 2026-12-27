#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes random synthetic worlds: cases.py SEED COUNT OUTPUT"""
import math, random, struct, sys

NAN, INF = 0x7FC00000, 0x7F800000


def bits(x):
    if isinstance(x, tuple): return x[0]
    return struct.unpack('<I', struct.pack('<f', x))[0]


class Case:
    def __init__(self): self.w = []
    def u(self, *v): self.w += [x & 0xFFFFFFFF for x in v]
    def f(self, *v): self.w += [bits(x) for x in v]


def ground(r, size, cs):
    """Terrain with hills, some steps and holes."""
    v, t = [], []
    n = r.choice([1, 2, 4, 8, 12]); step = size / n
    kind = r.random(); high = r.choice([0, 0.5, 0.5, 2, 2, 6, 15])
    a, b = r.uniform(0.1, 1.5), r.uniform(0.1, 1.5)
    def y(i, j):
        if kind < 0.3: return 0.0
        if kind < 0.7: return high * math.sin(i * a) * math.cos(j * b)
        if kind < 0.85: return high * r.random()
        return high * (i // 2 % 2)
    for j in range(n + 1):
        for i in range(n + 1): v.append((i * step, y(i, j) + 3, j * step))
    hole = r.choice([0, 0, 0.1, 0.4])
    for j in range(n):
        for i in range(n):
            if r.random() < hole: continue
            k = j * (n + 1) + i
            for tri in ((k, k + n + 1, k + 1), (k + 1, k + n + 1, k + n + 2)):
                t.append(tri if r.random() < 0.98 else tri[::-1])
    return v, t


def box(r, v, t, size):
    k = len(v); x, z = r.uniform(-2, size), r.uniform(-2, size); w, d = r.uniform(0.2, size / 2), r.uniform(0.2, size / 2)
    lo, hi = r.uniform(-1, 8), 0; hi = lo + r.uniform(0.1, 6); s = r.choice([0, 0, r.uniform(-3, 3)])
    for yy in (lo, hi):
        for (a, b) in ((0, 0), (1, 0), (1, 1), (0, 1)): v.append((x + a * w, yy + a * s, z + b * d))
    for f in ((4, 7, 6), (4, 6, 5), (0, 1, 2), (0, 2, 3), (0, 4, 5), (0, 5, 1), (1, 5, 6), (1, 6, 2), (2, 6, 7), (2, 7, 3), (3, 7, 4), (3, 4, 0)):
        t.append(tuple(k + q for q in f))


def case(r):
    c = Case(); odd = lambda p: r.random() < p
    cs = r.choice([0.25, 0.2666666805744171, 0.5, 1.0]); ch = r.choice([0.25, 0.2, 0.5, 0.1])
    cells = r.choice([8, 16, 24, 32, 48]); nx, nz = r.choice([(1, 1), (1, 1), (2, 1), (2, 2), (1, 3)]); border = r.choice([0, 2, 3, 5, 5])
    size = cs * cells * max(nx, nz); off = r.choice([0, 0, -r.uniform(0, 17000), r.uniform(0, 17000)]); offz = r.choice([off, 0])
    low = r.choice([-1.0, 0.0, -20.5]); top = low + r.choice([20, 40, 100])
    c.u(nx * nz)
    for j in range(nz):
        for i in range(nx):
            w = cells + 2 * border; x0 = off + i * cells * cs - border * cs; z0 = offz + j * cells * cs - border * cs
            q = [w, w]; m = [x0, low, z0]; mm = [x0 + w * cs, top, z0 + w * cs]
            if odd(0.004): q[r.randrange(2)] = r.choice([0, 1, 1025])
            if odd(0.004): m[r.randrange(3)] = r.choice([(NAN,), (INF,), 1e30])
            c.u(*q); c.f(*m, *mm, cs if not odd(0.002) else r.choice([0.0, -1.0, (NAN,), 1e-39]), ch)
    small = lambda top, p=0.02: top if not odd(p) else int(math.exp(r.uniform(0, math.log(top + 2))))
    tight = odd(0.1)
    c.u(small(1048576, 0.005), small(2000000, 0.01), small(2000000, 0.005), small(1000000, 0.005), r.choice([1, 2]) * r.randrange(2000, 400000) if tight and odd(0.6) else small(134217728), r.randrange(1000, 3000000) if tight and odd(0.6) else small(128000000))
    s = r.choice([(55.0, 55.0), (55.0, 55.0), (70.0, 50.0), (89.0, 30.0), (45.0, 0.0)]) if not odd(0.005) else r.choice([(91.0, 3.0), ((NAN,), 1.0), (10.0, 20.0)])
    c.f(*s); c.u(r.choice([4, 6, 8, 3]), r.choice([1, 2, 4, 6]), r.choice([0, 1, 1, 2, 3]) if not odd(0.003) else 128)
    c.u(border if odd(0.95) else r.randrange(0, 12), r.choice([0, 0, 4, 20, 60, 600]) if not odd(0.002) else 1 << 31, r.choice([0, 10, 50, 2500]))
    c.f(r.choice([1.8, 1.3, 0.0, 0.5, 4.0]) if not odd(0.004) else r.choice([(NAN,), -1.0, 1e25])); c.u(r.choice([0, 0, 4, 12, 81]), r.randrange(2), r.randrange(2))
    c.u(r.choice([6, 6, 6, 3, 4, 5]) if not odd(0.004) else r.choice([2, 7]), odd(0.7))
    c.f(r.choice([cs * 16, cs * 16, cs * 6, cs * 2, cs]) if not odd(0.004) else r.choice([0.0, (NAN,)]), r.choice([ch, ch, 0.0, ch * 4]) if not odd(0.004) else r.choice([-1.0, 1e30])); c.u(r.choice([2, 2, 1, 0]))
    # Loose spans, mostly none.
    c.u(r.choice([1, 2, 65535])); n = r.choice([0] * 6 + [5, 60, 800]); c.u(n)
    for _ in range(n):
        a = r.randrange(0, 200) if odd(0.9) else r.randrange(65534)
        c.u(r.randrange(cells), r.randrange(cells), a, a + r.randrange(1, 30) if not odd(0.0002) else a, r.choice([0, 11, 11, 10, 63]))
    v, t = ground(r, size, cs) if not odd(0.05) else ([], [])
    for _ in range(r.choice([0, 0, 1, 3, 8, 20])): box(r, v, t, size)
    if odd(0.1):
        for _ in range(r.randrange(1, 40)):
            k = len(v); v += [tuple(r.uniform(-1, size + 1) * (1 if q != 1 else 0.3) for q in range(3)) for _ in range(3)]; t.append((k, k + 1, k + 2))
    v = [(x + off, y, z + offz) for x, y, z in v]
    if v and odd(0.005): v[r.randrange(len(v))] = ((NAN,), 0.0, 0.0)
    if t and odd(0.005): t[r.randrange(len(t))] = (0, 1, len(v))
    c.u(len(v)); [c.f(*x) for x in v]; c.u(len(t)); [c.u(*x) for x in t]
    lv, lt = [], []
    if odd(0.35):
        lv, lt = ground(r, size, cs); y = r.uniform(0, 6)
        lv = [(a + off, y + r.choice([0, 0, b * 0.1]), d + offz) for a, b, d in lv]
    c.u(len(lv)); [c.f(*x) for x in lv]; c.u(len(lt)); [c.u(*x) for x in lt]
    pick = r.choice([[9], [8, 9], [7, 8, 9, 10]]); la = [r.choice(pick) for _ in lt]
    if la and odd(0.01): la[0] = 64
    c.u(len(la), *la)
    c.u(small(4096), small(134217728, 0.03), small(128000000, 0.03))
    lo, hi = [off, low, offz], [off + nx * cells * cs, top, offz + nz * cells * cs]
    if odd(0.005): lo[0] = (NAN,)
    if odd(0.005): lo[1] = 1e9
    c.u(r.randrange(64), r.randrange(64), 0 if not odd(0.005) else -1, r.randrange(1 << 32)); c.f(*lo, *hi, r.choice([2.0, 1.5]), r.choice([0.3, 0.5]), r.choice([1.0, 0.5, 2.0]) if not odd(0.005) else -1.0); c.u(odd(0.7), odd(0.8))
    c.u(small(65536, 0.01), small(67108864), small(134217728), small(128000000))
    mapid = r.choice([0, 1, 571, 2597]); row, col = r.randrange(64), r.randrange(64); c.u(mapid, row, col if not odd(0.005) else 64)
    n = r.choice([0, 0, 1, 3, 12]); c.u(n)
    for _ in range(n):
        p = [r.uniform(lo[0] - 1 if not isinstance(lo[0], tuple) else 0, hi[0] + 1), r.uniform(1, 8), r.uniform(offz - 1, hi[2] + 1)]
        q = [p[0] + r.uniform(-8, 8), p[1] + r.uniform(-3, 3), p[2] + r.uniform(-8, 8)]
        if odd(0.05): p[1] = r.uniform(-500, 500)
        if odd(0.01): q[1] = (NAN,)
        c.u(mapid if not odd(0.1) else 5, row if not odd(0.05) else 64, col)
        # Files keep these with x, y, z in another order.
        c.f(p[2], p[0], p[1], q[2], q[0], q[1], r.choice([0.5, 2.0, 5.0, 0.0]) if not odd(0.01) else -1.0); c.u(r.randrange(256) if odd(0.2) else r.randrange(2), r.randrange(256), r.randrange(65536))
    c.u(small(65536, 0.01), small(65536, 0.01), small(2097152, 0.01), small(128000000))
    c.f(r.choice([-17066.666, 0.0]) if not odd(0.01) else (NAN,), 0.0, 1.0, 533.3333 if not odd(0.01) else 0.0, 533.3333)
    c.u(r.choice([1, 4096, 1 << 21]) if not odd(0.01) else r.choice([0, (1 << 21) + 1]), r.choice([1 << 31, 1 << 20]) if not odd(0.01) else 0, odd(0.3))
    c.u(small(65536), small(67108884), small(67108884))
    n = 0 if odd(0.4) else r.randrange(1, 4); c.u(n)
    for _ in range(n): c.u(r.randrange(1 << 24), r.randrange(256) if not odd(0.1) else 256)
    return struct.pack('<%dI' % (len(c.w) + 1), len(c.w), *c.w)


if __name__ == '__main__':
    r = random.Random(int(sys.argv[1]))
    with open(sys.argv[3], 'wb') as f:
        for _ in range(int(sys.argv[2])): f.write(case(r))
