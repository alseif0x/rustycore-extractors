# SPDX-License-Identifier: GPL-3.0-or-later
"""Scripts that make, stop, spoil, resume and verify packages: packages.py SEED COUNT OUTPUT"""
import hashlib, json
from formats import *
sha = lambda b: hashlib.sha256(b).hexdigest()
KINDS = ['db2', 'gt', 'cameras', 'maps', 'vmaps', 'mmaps']; FOLDERS = ['dbc/enUS', 'gt', 'cameras', 'maps', 'vmaps', 'mmaps']
CONTEXTS = [(70170, 63), (70205, 3), (70338, 9), (70374, 7), (70425, 16), (70450, 9), (70450, 25), (70450, 1), (70862, 1), (71619, 7), (71619, 15), (71619, 32)]
def context(build, mask, plan=2): return '{"build":%d,"locale":"enUS","components":%d,"source_sha256":"%s","plan_sha256":"%s","producer_sha256":"%s"}' % (build, mask, '01' * 32, '%02x' % plan * 32, '03' * 32)
def receipt(k, path, b): return '{"component":"%s","path":"%s","bytes":%d,"sha256":"%s"}' % (KINDS[k], path, len(b), sha(b))
def receipt_name(path): return '.state/files/%s.json' % sha(path.lower().encode())
def hexes(n): return ''.join(R.choice('0123456789abcdef') for _ in range(n))
def sections(bad=.03):
    n = R.choice([1, 1, 2, 3]); o = sorted(R.sample(range(40), n)); v = [f'{hexes(16)} {i} {R.randrange(1 << 40)}' for i in o]
    if R.random() < bad: v = R.choice([v[::-1], [v[0], v[0]], [f'{hexes(15)} 1 1'], [f'{hexes(15)}A 1 1'], [], [f'{hexes(16)} {i} 1' for i in range(17)]])
    return '\n'.join(v).encode()
def filename(k):
    leaf = R.choice(['a', 'b', 'A', 'Long name', 'x-1.db2', 'c.db2', 'z_0.map']); p = FOLDERS[k] + '/' + ('' if R.random() < .6 else R.choice(['sub/', 'sub/deeper/', 'Sub/', 'x/'])) + leaf
    if R.random() < .01: p = R.choice([p + '.', p + ' ', '/' + p, FOLDERS[k], p.replace('/', '//'), 'gt/../x', p + '/.x', 'dbc/esES/a', FOLDERS[k] + '/d' * 17, FOLDERS[k] + '/' + 'n' * 520, FOLDERS[k] + '/ñ', FOLDERS[k] + '/a:b', FOLDERS[k] + '/' + 'n' * 300])
    return p

def one(n):
    build, mask = R.choice(CONTEXTS); ops = []; add = lambda op, a=b'', b=b'': ops.extend([op.encode(), a.encode() if isinstance(a, str) else a, b])
    kinds = [k for k in range(6) if mask >> k & 1]; ctx = context(build, mask)
    if R.random() < .03: build, mask = R.choice([(70450, 63), (1, 1), (70862, 2), (71619, 0), (70170, 64), (70374, 63)])
    files = {}; sealed = set()
    if R.random() < .03: add('mkdir', 'out')
    if R.random() < .02: add('mkdir', '.git')
    if R.random() < .02: add('sym', 'out', b'client')
    add('create')
    def put(k=None):
        k = R.choice(kinds) if k is None else k; p = filename(k); b = text(R.choice([0, 1, 30, R.randrange(3000)]))
        if files and R.random() < .1: (k, p), b2 = R.choice(list(files.items())); b = b2 if R.random() < .85 else b
        if R.random() < .004: k = R.randrange(6)
        add(f'put:{k}', p, b); files.setdefault((k, p), b)
    def spoil():
        names = ['.state/context.json', '.state/protocol.json', '.state/lock', '.forever-package-incomplete', 'forever-package.json', '.state/files', '.state/sealed'] + [p for _, p in files] + [receipt_name(p) for _, p in files] + ['.state/sealed/' + KINDS[k] for k in kinds]
        p = 'out/' + R.choice(names); j = R.randrange(10)
        if j == 0: add('rm', p)
        elif j == 1: add('write', p, text(R.randrange(40)))
        elif j == 2: add('flip', p)
        elif j == 3: add('link', p, (p + 'x').encode())
        elif j == 4: add('sym', 'out/' + R.choice(['x', 'gt/x', 'dbc', '.state/files/x']), b'nowhere')
        elif j == 5: add('mkdir', 'out/' + R.choice(['x', 'gt', 'gt/x', '.state/x', 'dbc/enUS/sub', '.state/files/y']))
        elif j == 6: add('write', 'out/' + R.choice(['x', 'gt/extra', '.state/files/' + '0' * 64 + '.json', '.state/sealed/gt', '.state/sealed/what', 'maps/x']), b'')
        elif j == 7: add('trim', p)
        elif j == 8: add('grow', p)
        else: add('move', p, ('out/' + R.choice(['moved', 'gt/moved', 'vmaps/A'])).encode())
    def stop():
        """What a run leaves when it stops in the middle of one file."""
        k = R.choice(kinds); p = filename(k); b = text(R.choice([1, 30, 400])); r = receipt(k, p, b).encode(); t = ('{"transaction_version":2,"context_sha256":"%s","artifact":%s}' % (sha(ctx.encode()), r.decode())).encode(); rn = receipt_name(p); part = lambda q: q.rpartition('/')[0] + '/.' + q.rpartition('/')[2] + '.part'
        if len(p) > 200 or not p.startswith(FOLDERS[k] + '/'): return
        cutoff = lambda x: x[:R.randrange(len(x) + 1)]; stage = R.randrange(9); tx = 'out/.state/transaction.json'; q = 'out/' + p; rq = 'out/' + rn
        add('mkdirs', q.rpartition('/')[0])
        if R.random() < .06: t = damage(t)
        if stage == 0: add('write', part(tx), cutoff(t)); return
        add('write', tx, t)
        if stage == 1: add('link', tx, part(tx).encode()); return
        if stage == 3: add('write', part(q), cutoff(b))
        if stage >= 4: add('new', q, b if R.random() < .95 else b + b'x')
        if stage == 4: add('link', q, part(q).encode())
        if stage == 6: add('write', part(rq), cutoff(r))
        if stage >= 7: add('new', rq, r)
        if stage == 7: add('link', rq, part(rq).encode())
        if R.random() < .85: files[(k, p)] = b
    def closing():
        """A stop while a seal or the manifest is written."""
        q = 'out/.state/sealed/' + KINDS[R.choice(kinds)]; j = R.randrange(4); m = 'out/forever-package.json'; pp = 'out/.state/package.part'
        if j == 0: add('write', 'out/.state/sealed/.%s.part' % R.choice(KINDS), text(R.randrange(100)))
        elif j == 1: add('link', q, q.replace('sealed/', 'sealed/.').encode() + b'.part')
        elif j == 2: add('head', m, pp.encode())
        else: add('write', 'out/.forever-package-incomplete', b'incomplete\n'); add('link', m, pp.encode()) if R.random() < .7 else None
    for _ in range(R.choice([1, 1, 2, 3])):
        for _ in range(R.randrange(6)): put()
        if mask & 1 and R.random() < .3: add('table', R.choice(['dbc/enUS/c.db2', 'dbc/enUS/a.db2', 'dbc/enUS/x-1.db2', 'dbc/enUS/a', '../x.db2']), sections())
        if (mask == 9 or R.random() < .05) and R.random() < .5: add('sections', b'', sections())
        if R.random() < .2: add(f'admit:{R.randrange(4) > 0:d}', '\n'.join(R.sample(['dbc/enUS/c.db2', 'dbc/enUS/a.db2', 'dbc/enUS/x-1.db2'], R.choice([3, 3, 2]))))
        if files and R.random() < .2: (k, p), b = R.choice(list(files.items())); add(f'sealed:{k}', p, b)
        if R.random() < .3: k = R.choice(kinds); add(f'fin:{k}')
        if R.random() < .2: add('completed')
        if R.random() < .45:
            add('close')
            if R.random() < .5: stop()
            if R.random() < .15: spoil()
            if R.random() < .04: ctx = context(build, mask, 9); add('plan')
            if R.random() < .05: add('verify')
            add('resume')
            if R.random() < .8:
                for (k, p), b in files.items(): add(f'put:{k}', p, b)
    if R.random() < .1: spoil()
    for k in kinds: add(f'fin:{k}') if R.random() < .98 else None
    if R.random() < .2: add('completed')
    if R.random() < .25:
        add('close'); closing(); add('resume')
        for (k, p), b in files.items(): add(f'put:{k}', p, b)
    add('finish'); add('close'); add('verify')
    if R.random() < .25: closing(); add('resume'); add('finish'); add('verify')
    if R.random() < .7: spoil(); add('verify'); add('visit', str(R.randrange(8)))
    else: add('visit', str(R.randrange(8))); add('resume')
    small = [262144, 262144, 1 << 27, 1 << 40, 1 << 28, 96 << 20]
    if R.random() < .1: small[R.randrange(3)] = R.choice([1, 2, 5, 9, 200])
    if R.random() < .04: small[3] = R.choice([100, 3000])
    if R.random() < .04: small[4] = R.choice([131071, 131072, 131500, 132000, 133000, 1 << 29])
    if R.random() < .03: small[5] = R.choice([400, 700, 2000])
    return [build, mask] + small, [str(n).encode()] + ops

if __name__ == '__main__':
  with open(sys.argv[3], 'wb') as out:
      for i in range(int(sys.argv[2])):
          n, b = one(i); d = b''.join(P('<I', len(x)) + x for x in b)
          out.write(P('<3I', 12 + 8 * len(n) + len(d), 9, len(n)) + b''.join(P('<Q', int(x)) for x in n) + d)
