# SPDX-License-Identifier: GPL-3.0-or-later
"""Runs both sets of tools on synthetic clients and damaged results:
compare.py SEED COUNT NEW_DIR RUST_BIN_DIR BLOOD_BIN_DIR. Stops at the first difference."""
import importlib.util, json, os, re, shutil, subprocess, sys
from collections import Counter
from pathlib import Path
here = Path(__file__).resolve().parents[1]; sys.path.insert(0, str(here / 'casc-parity'))
from clients import *
import packages as K
spec = importlib.util.spec_from_file_location('db2cases', here / 'db2-parity/cases.py'); D = importlib.util.module_from_spec(spec); spec.loader.exec_module(D)
count, base, rust, blood = int(sys.argv[2]), Path(sys.argv[3]).resolve(), sys.argv[4], sys.argv[5]
GT = dict(zip('ArtifactKnowledgeMultiplier ArtifactLevelXP BarberShopCostBase BaseMp BaseProfessionRatings BattlePetTypeDamageMod BattlePetXP CombatRatings CombatRatingsMultByILvl HonorLevel HpPerSta ItemLevelByLevel ItemLevelSquish ItemSocketCostPerLevel NPCManaCostScaler ProfessionRatings SandboxScaling SpellScaling StaminaMultByILvl xp'.split(),
              [(1582086, 1), (1391662, 2), (1391663, 1), (1391664, 15), (4494528, 0), (1391665, 0), (1391666, 2), (1391669, 32), (1391670, 4), (1391671, 0), (1391642, 1), (2012881, 1), (1726830, 0), (1391643, 1), (1391651, 1), (4492239, 0), (1391659, 0), (1391660, 24), (1980632, 4), (1391661, 5)]))
LAYOUTS = ['headerless-18125', 'header-30080', 'header-50893-v1', 'header-50893-v2']
codes = Counter(); STAMP = re.compile(rb'\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ')

def number():
    k = R.random()
    if k < .6: return R.choice(['0', '1', '-2.5', '1e3', '.5', '7.', '+3', '0.1', '16777217', '1E-5', repr(R.random() * 10 ** R.randrange(-30, 30)), str(R.randrange(10 ** 9))])
    return repr(R.uniform(-1000, 1000)) if k < .9995 else R.choice(['1e39', '1e-60', 'x', '', '0x1', 'inf', 'nan', ' 5', '5 ', '1e', '0e5', '3.4028235e38', '3.4028236e38', '1e-45', '1e999', '1_0', '-', '1.2.3', '\x0b1', '\x0c1'])
def gametable(columns):
    n = columns or R.randrange(1, 5); end = R.choice(['\r\n', '\n', '\n']); rows = ['\t'.join(['Level'] + ['c%d' % i for i in range(n)])]
    for i in range(R.randrange(12)): rows.append('\t'.join([str(i)] + [number() for _ in range(n)]) + R.choice(['', '', '', '\t', '\t\t']))
    if R.random() < .04: rows.insert(R.randrange(1, len(rows) + 1), R.choice(['', '7', '\t', '\r', 'a\tb']))
    b = (end.join(rows) + R.choice(['', end])).encode()
    if R.random() < .008: b = damage(b)
    return b
def cameras(cat, ids):
    fields = D.schema(cat, 'CinematicCamera')[4]; n = len(ids); size = sum(b * c for _, b, c, _ in fields) // 8; at = 0; meta = b''; ends = []
    for _, b, c, _ in fields: meta += P('<HHIIIII', at, 0, 0, 0, 0, 0, 0); ends.append(at // 8); at += b * c
    recs = b''
    for i in ids: r = bytearray(rb(size)); struct.pack_into('<I', r, ends[3], i); recs += r
    nums = sorted(R.sample(range(1, n + 9), n)); idb = b''.join(P('<I', i) for i in nums); prefix = 204 + 40 + 4 * len(fields) + len(meta)
    h, _ = D.header(cat, 'CinematicCamera', n, size, 0, nums[0] if n else 0, nums[-1] if n else 0, 0, 0, len(meta), 0, 0, 1, size)
    if not n: return D.empty(cat, 'CinematicCamera')
    return bytes(h) + D.section(False, prefix, n, 0, 0, len(idb), 0, 0, 0) + bytes(4 * len(fields)) + meta + recs + idb

def client(path, files, build):
    """`files`: number to bytes; None leaves the file out."""
    routes = []; records = []; rows = []
    for i, d in sorted(files.items()):
        ck = md5(d if d is not None else P('<I', i)); rows.append((i, ck, None))
        if d is None: continue
        b, k = container(d, R.choice('NNZ') if R.random() < .985 else 'E'); routes.append((ck, len(d), [k]))
        if R.random() < .01: b = damage(b)
        if all(r[0] != k for r in records): records.append((k, b, 0))
    routes = list({r[0]: r for r in routes}.values()); layout = R.choice([1, 2, 3]); paged = R.random() < .4
    write_client(path, routes, records, root_file([(R.choice([0x82, 0x82, 2]), 0, rows)], layout), 'wow_classic_beta', f'1.60.1.{build}', paged=range(16) if paged else ())
    if R.random() < .02: layout = R.randrange(4)
    return ['--backend', 'rust-local', '--index-layout', 'paged' if paged ^ (R.random() < .01) else 'contiguous', '--root-layout', LAYOUTS[layout]]

def tree(root):
    out = {}
    for d, _, files in os.walk(root):
        out[os.path.relpath(d, root) + '/'] = os.stat(d).st_mode
        for f in files: p = os.path.join(d, f); out[os.path.relpath(p, root)] = (os.lstat(p).st_mode, STAMP.sub(b'TIME', open(p, 'rb').read()))
    return out
def run(tool, args): r = subprocess.run([tool, *map(str, args)], capture_output=True, stdin=subprocess.DEVNULL, cwd=base); return r.returncode, r.stdout, r.stderr
def compare(tool, first, second, at):
    a = run(f'{rust}/{tool}', first); b = run(f'{blood}/{tool}', second)
    if a != b: sys.exit(f'{tool} differs in {at}: {first}\n rust  {a}\n blood {b}')
    m = re.search(rb'"code":"(\w+)"', a[1]); codes[f'{tool[8:]} {a[0]} {m[1].decode() if m else ""}'] += 1
    for c in re.findall(rb'"(?:error_)?code":"(\w+)"', a[1]): codes['  ' + c.decode()] += 1
    return a

def edit(d):
    """One change to the text of a manifest."""
    try: v = json.loads(d)
    except ValueError: return damage(d)
    k = R.randrange(9)
    if k == 0: return damage(d)
    if k == 1: return json.dumps(v, indent=1).encode()
    if k == 2 and isinstance(v, dict): return json.dumps(dict(sorted(v.items(), key=lambda _: R.random()))).encode()
    if k == 3: return re.sub(rb'("[a-z_]+":)', lambda m: m[1] * 1 + (b'' if R.random() < .97 else b'null,"x":'), d)
    if k == 4: return d.replace(b',"', b',"build":1,"', 1)
    spots = []
    def walk(x):
        for key in (x if isinstance(x, dict) else range(len(x))):
            spots.append((x, key))
            if isinstance(x[key], (dict, list)): walk(x[key])
    walk(v); x, key = R.choice(spots); old = x[key]
    if k == 5 and isinstance(x, dict): del x[key]
    elif k == 6 and isinstance(x, dict): x[key + 'x'] = 1
    else: x[key] = R.choice([None, True, 0, 1, -1, 1.5, '', 'a', [], {}, 2 ** 40]) if R.random() < .5 or old is None else (not old if isinstance(old, bool) else old + 1 if isinstance(old, int) else old[:-1] if isinstance(old, (str, list)) else [old])
    return json.dumps(v, separators=(',', ':')).encode()
def spoil(root):
    files = [p for p in root.rglob('*') if p.is_file()]
    if not files: return
    dirs = [p for p in root.rglob('*') if p.is_dir()] + [root]; k = R.randrange(14); f = R.choice(files); m = next((p for p in files if 'manifest' in p.name or p.name == 'forever-package.json'), f)
    if k < 6: m.write_bytes(edit(m.read_bytes()))
    elif k == 6: f.unlink()
    elif k == 7: f.write_bytes(damage(f.read_bytes()))
    elif k == 8: (R.choice(dirs) / R.choice(['x', '.a.part', '.forever.pending', 'a.partial', '.x.tmp', 'ñ'])).write_bytes(b'')
    elif k == 9: d = R.choice(dirs); shutil.rmtree(d)
    elif k == 10: t = f.with_name('zz'); f.rename(t); f.symlink_to('zz')
    elif k == 11: (R.choice(dirs) / 'dir').mkdir()
    elif k == 12: f.unlink(); f.mkdir()
    else: f.rename(f.with_name(f.name.lower() + 'x'))

def package(root):
    """A finished package made by hand, and the text of its context."""
    build, mask = R.choice(K.CONTEXTS); context = K.context(build, mask); kinds = [k for k in range(6) if mask >> k & 1]; files = {}
    for _ in range(R.randrange(5)): k = R.choice(kinds); files[f'{K.FOLDERS[k]}/{R.choice(["a", "b", "sub/c", "x.db2"])}'] = (k, text(R.randrange(300)))
    def put(name, b): p = root / name; p.parent.mkdir(parents=True, exist_ok=True); p.write_bytes(b if isinstance(b, bytes) else b.encode())
    rows = [(k, p, K.receipt(k, p, b), len(b)) for p, (k, b) in sorted(files.items(), key=lambda x: x[0].lower())]; total = lambda r: (len(r), sum(x[3] for x in r), K.sha(''.join(x[2] + '\n' for x in r).encode()))
    for p, (k, b) in files.items(): put(p, b)
    for k, p, r, _ in rows: put(K.receipt_name(p), r)
    (root / '.state/files').mkdir(parents=True, exist_ok=True); h = K.sha(context.encode()); put('.state/lock', b''); put('.state/context.json', context); put('.state/protocol.json', '{"state_version":2,"context_sha256":"%s"}' % h)
    for k in kinds: put('.state/sealed/' + K.KINDS[k], '{"component":"%s","context_sha256":"%s","files":%d,"bytes":%d,"inventory_sha256":"%s"}' % (K.KINDS[k], h, *total([x for x in rows if x[0] == k])))
    put('forever-package.json', '{"manifest_version":1,"scope":"artifact_integrity","status":"complete","context":%s,"artifacts":[\n' % context + ',\n'.join(x[2] for x in rows) + '\n' * bool(rows) + '],"file_count":%d,"total_bytes":%d,"inventory_sha256":"%s"}\n' % total(rows)); return context

base.mkdir()
for i in range(count):
    if R.random() < .15:
        here = base / str(i); root = here / 'out'; root.mkdir(parents=True); context = package(root); args = ['verify', '--output', root]
        if R.random() < .5: (here / 'c').write_text(context if R.random() < .6 else R.choice([context + ' ', context.replace('02', '05'), context[:-1], '', context * 4, 'ñ', context.replace('enUS', 'deDE')])); args += ['--expect-context', here / 'c' if R.random() < .95 else here / 'none']
        if R.random() < .05: args = R.choice([['--help'], [], args[1:], args + ['x'], ['verify', '--output', '']])
        compare('forever-package', args, args, here)
        for _ in range(4):
            try: spoil(root)
            except OSError: pass
            compare('forever-package', args, args, here)
        shutil.rmtree(here); continue
    here = base / str(i); path = str(here / 'client'); kind = R.choice(['db2', 'gt', 'camera']); build = R.choice([70170, 70205, 70338, 70338]); newer = build == 70338; extra = []
    if R.random() < .02: build = 70450
    some = lambda d: d if R.random() < .985 else R.choice([None, damage(d)])
    if kind == 'db2':
        cat, name = R.choice([(0, None), (0, 'pinned-metadata-v1'), (1, 'wowdbdefs-70205-v1'), (2, 'wowdbdefs-70338-v1')]) if R.random() < .7 else (0, 0)
        if name == 0: tables = ['ChrClasses', 'ChrRaces']
        else: tables = R.sample(D.allnames[cat] if name else sorted(D.sets['REVIEWED']), R.randrange(1, 7))
        files = {}; lines = []
        for t in tables:
            row = D.schema(cat, t); fid = int((D.sets['REVIEWED'].get(t) or D.sets['PINNED'].get(t) if cat == 0 else D.sets['WOWDBDEFS'][t])[1])
            k = R.random(); files[fid] = some(D.empty(cat, t) if k < .1 else D.sparse(cat, t) if k < .14 else D.regular(cat, t, 1 if R.random() < .95 else 2)); lines.append(f'{t}\t{fid}')
        if name != 0:
            if R.random() < .06: lines.append(R.choice([lines[0], 'x', 'Unknown\t5', '1x\t6', 'Q\t0', 'ChrRaces\t9', '']))
            text_ = '\n'.join(lines) + R.choice(['', '\n']); 
            if R.random() < .1: text_ = text_.replace('\n', '\r\n')
            here.mkdir(); (here / 'list.tsv').write_text(text_, newline=''); extra = ['--manifest', here / 'list.tsv'] + (['--schema-catalog', name] if name else [])
    elif kind == 'gt':
        group = R.choice(['all', 'initial', 'spell-values', 'catalog', None]) if not newer or R.random() < .05 else 'catalog'
        files = {fid: some(gametable(c)) for fid, c in GT.values() if R.random() < .999}
        if group: extra = ['--group', group]
        if newer or R.random() < .02: extra += ['--profile', 'gt-catalog-70338-v1']
    else:
        ids = [R.choice([5, 9, 77, 1000, 4000000000, 123456]) for _ in range(R.randrange(8))]; table = cameras(2 if newer else 0, ids) if R.random() < .95 else D.regular(2 if newer else 0, 'CinematicCamera', 1)
        files = {i: some(text(R.randrange(600))) for i in ids if R.random() < .98}; files[1294214] = some(table)
        if newer or R.random() < .02: extra = ['--profile', 'camera-raw-70338-v1']
    limit = {'gt': 4194304, 'db2': 16777216, 'camera': 16777216}[kind]
    args = client(path, files, build) + extra + ['--locale', R.choice(['enUS', 'enUS', 'esES'])]
    if R.random() < .2: args += ['--max-file-bytes', R.choice([limit, limit + 1, 0, 1, 200, 5000, '07', 'x'])]
    if R.random() < .05: args = args[2:] if R.random() < .4 else args + R.choice([['--locale', 'enUS'], ['x'], ['--nothing', '1'], ['--help']])
    if R.random() < .02: args = R.choice([[], ['--help'], ['--locale', 'deDE'], args[:-1]])
    if R.random() < .02: here.mkdir(exist_ok=True); [(here / s).mkdir() for s in ('r', 'b')]
    where = [here / 'r', here / 'b']
    if R.random() < .02: where = [here / 'client/r', here / 'client/b']
    if R.random() < .01: where = [here / 'client/../r', here / 'client/../b']
    a = compare(f'forever-{kind}-extract', ['--client', path, '--output', where[0]] + args, ['--client', path, '--output', where[1]] + args, here)
    if os.path.isdir(where[0]) or os.path.isdir(where[1]):
        x, y = tree(where[0]), tree(where[1])
        if x != y: sys.exit(f'files differ in {here}: ' + ' '.join(sorted(k for k in x.keys() | y.keys() if x.get(k) != y.get(k))))
        tool = f'forever-{kind}-verify'; compare(tool, ['--output', here / 'r'], ['--output', here / 'b'], here)
        if a[0] == 0 or R.random() < .3:
            for n in range(6):
                bad = here / f'bad{n}'; shutil.copytree(here / 'b', bad)
                try: spoil(bad)
                except (OSError, IndexError): pass
                compare(tool, ['--output', bad], ['--output', bad], bad)
    shutil.rmtree(here)
print(json.dumps(codes, indent=0, sort_keys=True))
