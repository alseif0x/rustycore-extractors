# SPDX-License-Identifier: GPL-3.0-or-later
"""Whole synthetic clients with questions to ask them: clients.py SEED COUNT NEW_DIR OUTPUT"""
import os
from formats import *
HEAD = ['Product!STRING:0', 'Active!DEC:1', 'Version!STRING:0', 'Build Key!HEX:16', 'CDN Key!HEX:16', 'Tags!STRING:0']

def container(data, mode='N', key=None):
    """One record's container and its key. `mode`: N, Z, E (secret key), K (known key), P (part encrypted)."""
    def frame(d, i, m):
        if m == 'N': return b'N' + d
        if m == 'Z': return b'Z' + zlib.compress(d)
        n = 0 if m == 'K' else 3; name = names[n] if m == 'K' else 0x1122334455667788; nonce = rb(8)
        return b'E\x08' + P('<Q', name) + b'\x08' + nonce + b'S' + salsa(secrets[n], bytes(a ^ b for a, b in zip(nonce, P('<I', i) + bytes(4))), b'N' + d)
    if mode == 'n': b = b'BLTE' + bytes(4) + b'N' + data; return b, md5(b)
    cut = sorted({0, len(data), *(R.randrange(len(data) + 1) for _ in range(3 if mode == 'P' else R.randrange(3)))}); parts = [data[a:b] for a, b in zip(cut, cut[1:])] or [data]
    modes = [R.choice('NZE') for _ in parts] if mode == 'P' else [mode] * len(parts)
    if mode == 'P': modes[R.randrange(len(parts))] = 'E'
    f = [frame(d, i, m) for i, (d, m) in enumerate(zip(parts, modes))]
    h = b'BLTE' + P('>I', 12 + 24 * len(f)) + b'\x0f' + P('>I', len(f))[1:] + b''.join(P('>II', len(x), len(d)) + md5(x) for x, d in zip(f, parts))
    return h + b''.join(f), md5(h)

def index_file(bucket, rows, bits=30, paged=False):
    f = bytes([7, 0, bucket, 0, 4, 5, 9, bits]) + P('<Q', 1 << bits); b = P('<II', 16, hash2(f)[0]) + f + bytes(8)
    if paged:
        b = b.ljust(4096, b'\0')
        for i in range(0, len(rows), 21): b += b''.join(P('<I', hash2(r + b'\0')[0] | 0x80000000) + r + b'\0\0' for r in rows[i:i + 21]).ljust(512, b'\0')
        return b
    x = y = 0
    for r in rows: x, y = hash2(r, x, y)
    return b + P('<II', 18 * len(rows), x) + b''.join(rows)

def encoding_file(rows):
    pages = []; page = b''
    for key, size, keys in rows:
        r = P('<H', len(keys)) + P('>I', size) + key + b''.join(keys)
        if len(page) + len(r) > 1024: pages.append(page.ljust(1024, b'\0')); page = b''
        page += r
    if page: pages.append(page.ljust(1024, b'\0'))
    return b'EN' + bytes([1, 16, 16]) + P('>HHII', 1, 1, len(pages), 0) + b'\0' + bytes(4) + b''.join(p[6:22] + md5(p) for p in pages) + b''.join(pages)

def root_file(blocks, layout=3):
    """`blocks`: (locale, flags, [(id, key, name hash or None)])."""
    body = b''; total = 0
    for loc, flags, rows in blocks:
        named = bool(rows) and rows[0][2] is not None; flags |= 0 if named else 0x10000000; prev = -1; d = []
        for i, _, _ in rows: d.append(i - prev - 1); prev = i
        body += P('<I', len(rows)) + (P('<IIIB', loc, flags, 0, 0) if layout == 3 else P('<II', flags, loc)) + b''.join(P('<I', x) for x in d) + b''.join(k for _, k, _ in rows) + (b''.join(P('<Q', h) for _, _, h in rows) if named else b'')
        total += len(rows)
    return b'TSFM' + (P('<II', total, total) if layout == 1 else P('<IIII', 20, layout - 1, total, total)) + body

def info(product, version, key, cdn=b'\x55' * 16, extra=''):
    return ('|'.join(HEAD) + '\n' + '|'.join([product, '1', version, key.hex(), cdn.hex(), 'Windows enUS? "x"\t\\é'.replace('é', '')]) + '\n' + extra).encode()

def write_client(path, routes, records, root, product, version, aux='', paged=(), bits=30, archives=None, spare=()):
    """`records`: (key, container, archive). Returns the index rows' place for later damage."""
    data = path + '/Data/data'; os.makedirs(data)
    rk = md5(root); b, k = container(root, 'Z'); records = records + [(k, b, 0)]; routes = [(rk, len(root), [k])] + routes
    enc = encoding_file(routes); ek = md5(enc); b, k = container(enc, 'n'); records = records + [(k, b, 0)]
    config = f'root = {rk.hex()}\nencoding = {ek.hex()} {k.hex()}\nencoding-size = {len(enc)} {len(b)}\nbuild-uid = {product}\nbuild-name = synthetic\n{aux}'.encode(); ck = md5(config); h = ck.hex()
    os.makedirs(f'{path}/Data/config/{h[:2]}/{h[2:4]}'); open(f'{path}/Data/config/{h[:2]}/{h[2:4]}/{h}', 'wb').write(config); open(path + '/.build.info', 'wb').write(info(product, version, ck))
    files = {}; rows = [[] for _ in range(16)]
    for k, b, a in records:
        f = files.setdefault(a, bytearray()); rows[R.randrange(16)].append(k[:9] + ((a << bits) | len(f)).to_bytes(5, 'big') + P('<I', 30 + len(b))); f += bytes(30) + b
    for r in spare: rows[R.randrange(16)].append(r)
    for a, f in files.items():
        if a != 7: open(f'{data}/data.{a:03}', 'wb').write(f)
    for i, r in enumerate(rows): open(f'{data}/{i:02x}00000001.idx', 'wb').write(index_file(i, r or [bytes([0xe0 + i]) * 9 + bytes(5) + P('<I', 39)], bits, i in paged))
    return h

def one(path):
    """A client with a dozen small files of every kind, and what to ask it."""
    gate, product, version = R.choice([(0, 'wow_classic_beta', '1.60.1.70205'), (70450, 'wow_classic_beta', '1.60.1.70450'), (70862, 'wowf', '1.60.1.70862'), (1, 'wowf', '1.60.1.%d' % R.randrange(70863, 80000)), (1, 'wowf', '1.60.12.71000')])
    if R.random() < .04: version = R.choice(['1.60.1.99', '1.60.01.71000', '1.61.1.71000', '1.60.1.71000.1', '1.60.1.+71000', '1.60.1'])
    if R.random() < .03: gate = R.choice([0, 70374, 70425, 70450, 70862, 1])
    ids = sorted(R.sample([1, 2, 3, 5, 9, 1266277, 1266278, 1349477, 4000000], R.randrange(3, 10))); routes = []; records = []; keys = {}; refs = ''
    for i in ids:
        d = text(R.choice([0, 1, 40, R.randrange(900), R.randrange(5000)])); ck = md5(d); keys[i] = ck; ek = []
        for _ in range(R.choice([1, 1, 1, 2, 3])):
            m = R.choice('NNNZZZnEKPPP'); b, k = container(d, m); a = R.choice([0, 0, 1, 1, 7, 999, 1000]) if R.random() < .3 else 0
            if R.random() < .08: b = damage(b)
            if R.random() < .08: k = rb(16)
            ek.append(k)
            if R.random() < .93: records.append((k, b, a))
            if R.random() < .05: records.append((k, damage(b), a))
        size = len(d) if R.random() < .95 else R.choice([M32, len(d) + 1]); row = (ck, size, ek)
        k = R.random()
        if k < .9: routes.append(row)
        if k > .85:
            n = R.choice(['install', 'size', 'vfs-1', 'vfs-root', 'patch', 'download'])
            if n + ' ' not in refs: refs += f'{n} = {ck.hex()} {ek[0].hex()}\n' + (f'{n}-size = {len(d)} 9\n' if R.random() < .7 else '')
        if R.random() < .05: routes.append((ck, len(d), [rb(16)]))
    R.shuffle(routes); blocks = []; hashes = {i: up(NAMES[n % 7]) for n, i in enumerate(ids)}
    for _ in range(R.choice([1, 1, 2, 4])):
        pick = sorted(R.sample(ids, R.randrange(1, len(ids) + 1))) if R.random() < .6 else ids; named = R.random() < .7
        blocks.append((R.choice([0, 2, 2, 2, 0x82, 0x80, M32]), R.choice([0, 0, 0, 0x80, 0x80000000, 8]), [(i, keys[i] if R.random() < .95 else rb(16), (hashes[i] if R.random() < .99 else 5) if named else None) for i in pick]))
    layout = R.choice([3, 3, 1, 2]); paged = [i for i in range(16) if R.random() < .2] if R.random() < .5 else []; bits = R.choice([30, 30, 30, 24])
    spare = [R.choice(records)[0][:9] + R.getrandbits(40).to_bytes(5, 'big') + P('<I', R.choice([38, 39, 200])) for _ in range(R.randrange(3)) if R.random() < .3 and records]
    h = write_client(path, routes, records, root_file(blocks, layout), product, version, refs, paged, bits, spare=spare); config = f'Data/config/{h[:2]}/{h[2:4]}/{h}'
    if R.random() < .12:
        f = R.choice([config, '.build.info', '.build.info', 'Data/data/0%x00000001.idx' % R.randrange(16), 'Data/data/data.000']); k = R.randrange(4); p = path + '/' + f
        if k == 0: os.remove(p)
        elif k == 1: b = damage(open(p, 'rb').read()); open(p, 'wb').write(b)
        elif f == '.build.info': b = open(p, 'rb').read(); l = b.split(b'\n'); open(p, 'wb').write(R.choice([b + l[1] + b'\n', b.replace(b'|1|', b'|0|'), b.replace(b'Active!DEC:1', b'Active!DEC:2'), b.replace(b'\n', b'\r\n'), b + b'x|0\n', b + l[1].replace(b'|1|', b'|0|') + b'\n\n', b.replace(b'Tags!STRING:0', b'Tags!STRING:0|Tags!X'), b'']))
        else: open(path + '/Data/data/' + R.choice(['0100000002.idx', '0100000000.idx', 'xx.idx', '11.IDX', '0100000001.IDX', 'readme']), 'wb').write(R.choice([b'', index_file(1, [rb(9) + bytes(9)])]))
    q = []; some = lambda: R.choice(ids + [0, M32, 77])
    for _ in range(R.randrange(4, 14)):
        k = R.choice([0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 3, 4, 5, 5, 6, 6, 7, 9] + [8] * (R.random() < .2)); v = [k, 0, 0, 0]
        if k in (0, 3): v = [k, some(), R.choice([1 << 40, 1 << 40, R.randrange(3000)]), gate if R.random() < .95 else 70374]
        elif k == 1: v = [k, R.randrange(7), 1 << 40, 0]
        elif k == 2: v = [k, R.choice([1 << 28, 1 << 28, 1 << 20, R.randrange(900), 1 << 40]), 0, 0]
        elif k in (4, 5): v = [k, R.choice([64, 64, 2, 65]), R.choice([192, 192, 3, 193]), R.choice([1 << 17, 1 << 17, 1 << 17, 900, 1 << 18])]
        elif k == 6: v = [k, R.choice([64, 64, 3]), R.choice([1 << 24, 1 << 24, 900]), R.choice([1 << 26, 700])]
        elif k == 7: v = [k, some(), 0, 0]
        elif k == 8: v = [k, R.randrange(6), 0, 0]
        q.append(v)
    small = [805306368, 1073741824, 536870912, 64, 4096, 64 << 20]
    if R.random() < .12: small[R.randrange(3)] = R.choice([16384, 17000, 20000, 25000, 40000])
    if R.random() < .06: small[3] = R.choice([1, 2])
    if R.random() < .03: small[4] = R.choice([60, 200])
    if R.random() < .05: small[5] = R.randrange(3000)
    probe = sorted(R.sample(ids, R.randrange(1, len(ids)))) if R.random() < .95 else [5, 5]
    return [gate, R.random() < .1, layout, sum(1 << i for i in paged), R.random() < .25, len(probe)] + small + probe + [x for v in q for x in v], [os.path.basename(path).encode(), ring(), config.encode()] + NAMES

if __name__ == '__main__':
    base = sys.argv[3]; os.makedirs(base)
    with open(sys.argv[4], 'wb') as out:
        for i in range(int(sys.argv[2])):
            n, b = one(f'{base}/{i}'); d = b''.join(P('<I', len(x)) + x for x in b)
            out.write(P('<3I', 12 + 8 * len(n) + len(d), 8, len(n)) + b''.join(P('<Q', int(x)) for x in n) + d)
