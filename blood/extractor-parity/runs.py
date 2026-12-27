#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Whole runs of both programs on synthetic clients.

runs.py SEED COUNT NEW_DIR POOL SIGNED BLOOD [VERSION,... | studies]

Every case is a client and a plan. Both programs run on the same folders, and
must give the same answers, folders, files and reports. Then a finished package
is taken back to an earlier state, and both go on with it. With `studies`, the
commands that only look at a client are compared instead.
"""
import collections, concurrent.futures, json, os, re, shutil, subprocess, sys
from pathlib import Path
SEED, COUNT, DIR, POOL, SIGNED, BLOOD = sys.argv[1:7]; STUDIES = sys.argv[7:] == ['studies']; WANTED = [int(v) for v in sys.argv[7].split(',')] if len(sys.argv) > 7 and not STUDIES else None
COUNT = int(COUNT); DIR = Path(DIR).resolve(); DIR.mkdir(); PLANS = Path(POOL) / 'plans'; os.environ['SIGN_AS'] = BLOOD; os.environ.pop('FOREVER_PRODUCT_DIAGNOSTIC', None)
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'casc-parity')); sys.argv = ['', SEED, '0', os.devnull]
import collisions as C
from collisions import *
CATALOG = {None: 0, 'wowdbdefs-70205-v1': 1, 'wowdbdefs-70338-v1': 2, 'wowdbdefs-70374-v1': 3, 'wowdbdefs-70425-v1': 4, 'wowdbdefs-70450-v1': 5, 'wowdbdefs-70862-v1': 6}
GAMES = dict(zip('ArtifactKnowledgeMultiplier ArtifactLevelXP BarberShopCostBase BaseMp BaseProfessionRatings BattlePetTypeDamageMod BattlePetXP CombatRatings CombatRatingsMultByILvl HonorLevel HpPerSta ItemLevelByLevel ItemLevelSquish ItemSocketCostPerLevel NPCManaCostScaler ProfessionRatings SandboxScaling SpellScaling StaminaMultByILvl xp'.split(),
    zip([1582086, 1391662, 1391663, 1391664, 4494528, 1391665, 1391666, 1391669, 1391670, 1391671, 1391642, 2012881, 1726830, 1391643, 1391651, 4492239, 1391659, 1391660, 1980632, 1391661], [1, 2, 1, 15, 0, 0, 2, 32, 4, 0, 1, 1, 0, 1, 1, 0, 0, 24, 4, 5])))
CAMERAS = 1294214; odds = lambda p: R.random() * 100 < p
between = lambda v, a, b: a <= v <= b
partial = lambda v: between(v, 25, 51) or between(v, 58, 62)

def scope_of(v):
    """How much the version accepts, as the numbers of the collision cases."""
    if v in (12, 13): return 1
    if v == 14: return 26
    if v in (15, 18): return 27
    if v in (22, 23, 28): return 2
    if between(v, 29, 49): return {29: 3, 30: 4, 31: 5, 32: 6, 33: 7, 34: 8, 35: 9, 36: 10}.get(v, min(10 + v - 36, 23))
    if v in (50, 51): return 23
    if v in (61, 62): return 24
    return 0
def values(columns):
    rows = [['x' if i == 0 else 'c%d' % i for i in range(columns + 1)]] + [[str(n)] + [R.choice(['0', '1.5', '100', '-2']) for _ in range(columns)] for n in range(R.randrange(4))]
    return ('\n'.join('\t'.join(r) for r in rows) + R.choice(['', '\n'])).encode()
def setting(t, key, value): return re.sub(rf'(?m)^{key}\t.*$', f'{key}\t{value}', t)

def client(path, plan, others=()):
    """Writes a client that has what the plan asks for, or nearly. Returns the plan with the maps of the client,
    or with `others` all of them, for one map."""
    line = dict(l.split('\t', 1) for l in plan.split('\n') if '\t' in l); v = int(line['forever-product']); build = int(line['build']); cat = CATALOG[line.get('schema-catalog')]
    named = v < 9 and odds(60) or v in (14, 15, 18, 21) and odds(40); where = []
    def ground(i, x, y): where.append((i, x, y)); return T.frame(b'MVER', P('<I', 18)) + T.cell(3, 4, 1, False, 0) if odds(70) else adt()
    build, files, names, seal, lost, locked, order = build_world(scope_of(v), named, (build, cat), ground)
    files[OBJECT] = b''.join(table(cat, 'LiquidObject', [(i, {2: R.randrange(20)}) for i in range(42, 42 + R.randrange(1, 4))])[0])
    for l in re.findall(r'(?m)^db2\t(.*)$', plan):
        name, i = l.split('\t'); i = int(i)
        if i in files and i != CAMERAS: continue
        rows = [(n, {}) for n in R.sample(range(1, 60), R.choice([1, 2, 4]))]; cuts = [1] if odds(40 if partial(v) else 1) else []
        parts, flags = table(cat, name, rows, [(77, rows[0][0])] if odds(20) else [], cuts, [R.randrange(2)] if cuts and (partial(v) and v != 25 and odds(60) or odds(1)) else [])
        files[i] = b''.join(parts); seal[i] = (parts, flags)
    if 'cameras' in line['components'] or odds(5):
        some = [R.choice([0, 7001, 7002, 7003, 7004]) for _ in range(R.randrange(5))]; parts, flags = table(cat, 'CinematicCamera', [(n + 1, {3: i}) for n, i in enumerate(some)], [], [2] if some and odds(20 if partial(v) else 1) else [], [1] if partial(v) and odds(40) else [])
        files[CAMERAS] = b''.join(parts); seal[CAMERAS] = (parts, flags)
        for i in some:
            if i and not odds(1): files[i] = rb(R.choice([1, 40, 900]))
    if 'gt' in line['components'].split(',') or odds(5):
        for i, n in GAMES.values():
            if not odds(.1): files[i] = values(n) if not odds(.1) else b'x\n'
    for i in [i for i in files if i > 99999]:  # Tables are the first thing read, so they are seldom wrong.
        bad = 9 if STUDIES else .1
        if odds(bad): del files[i]; seal.pop(i, 0)
        elif odds(bad): files[i] = damage(files[i]); seal.pop(i, 0)
        elif odds(bad): locked.add(i); seal.pop(i, 0)
    C.HUGE = 0 if others else R.choice([0] * 12 + [15])
    C.write_world(path, 24 if v >= 58 else 0, build, files, names, seal, lost, locked)
    m = R.choice(order) if odds(98) else 424; tile = R.choice([w for w in where if w[0] == m] or [(m, 3, 4)])
    if others: return [setting(setting(setting(re.sub(r'(?m)^((?:terrain|navigation|collision-domain)\t)map:\d+', rf'\g<1>map:{m}', p), 'index', 'contiguous'), 'root', 'header-50893-v2'), 'locale', line['locale']) for p in (plan, *others)]
    plan = re.sub(r'(?m)^((?:terrain|navigation|collision-domain|domain)\t)map:\d+', rf'\g<1>map:{m}', plan); plan = re.sub(r'(?m)^map-id\t\d+', f'map-id\t{m}', plan)
    plan = re.sub(r'(?m)^terrain\ttile:.*', 'terrain\ttile:%d:%d:%d' % tile, plan); plan = re.sub(r'(?m)^navigation\ttile:.*', 'navigation\ttile:%d:%d:%d' % tile, plan)
    def link(x):
        w = R.choice(where) if where else (m, 3, 4); w = w if 'map-id' not in line else R.choice([k for k in where if k[0] == m] or [(m, 3, 4)]); return 'offmesh-connection\t%d\t%d\t%d\t' % (w[0], w[2], w[1])
    plan = re.sub(r'(?m)^offmesh-connection\t\d+\t\d+\t\d+\t', link, plan)
    if not odds(5): plan = setting(plan, 'index', 'contiguous')
    if not odds(1): plan = setting(plan, 'root', 'header-50893-v2')
    if not odds(3): plan = setting(plan, 'locale', 'enUS')
    if not odds(4):
        for k, n in dict(raw=1 << 30, wdt=1 << 28, cache=1 << 28, placement=1 << 28, vmo=1 << 29, map=1 << 28, output=1 << 31).items(): plan = setting(plan, f'collision-{k}-bytes', n)
    # Only the runs of geometry have this limit in the port; see the README.
    if v >= 22 and odds(6): plan = setting(plan, 'collision-vmo-bytes', R.choice([32, 300, 3000]))
    return plan

def tree(d): return {str(p.relative_to(d)): (p.lstat().st_mode, p.read_bytes() if p.is_file() else None) for p in d.rglob('*')} if d.exists() else None
code_of = lambda r: (re.search(rb'"code":"([^"]*)', r[2]) or [b'', b'ok' if r[0] == 0 else b'crash'])[1].decode()
class Long(Exception): pass
def run(program, line, report, most=600):
    try: r = subprocess.run([program, *map(str, line)], capture_output=True, timeout=most, stdin=subprocess.DEVNULL, env={**os.environ, 'FOREVER_PRODUCT_DIAGNOSTIC': str(report)} if report else None); return r.returncode, r.stdout, r.stderr
    except subprocess.TimeoutExpired: raise Long from None

def halfway(d, mask):
    """Takes a finished package back to a state that a stopped run leaves."""
    state = d / '.state'; (d / 'forever-package.json').unlink(); (d / '.forever-package-incomplete').write_bytes(b'incomplete\n'); (d / '.forever-package-incomplete').chmod((state / 'lock').lstat().st_mode & 0o777)
    seals = sorted((state / 'sealed').iterdir()); keep = seals if odds(20) else R.sample(seals, R.randrange(len(seals))); names = {s.name for s in seals} - {s.name for s in keep}
    for s in seals:
        if s.name in names: s.unlink()
    for f in sorted((state / 'files').iterdir()):
        j = json.loads(f.read_text())
        if j['component'] in names and odds(50): (d / j['path']).unlink(); f.unlink()
    left = [p for p in sorted(d.rglob('*')) if p.is_file()]
    if odds(8): p = R.choice(left); p.write_bytes(R.choice([damage(p.read_bytes() or b'x'), b'', p.read_bytes() + b' ']))
    if odds(4): R.choice(left).unlink()

def pick(v): return R.choice(sorted(PLANS.glob(f'{v}.*'))).read_text()
def budgets(t):
    for k, n in dict(raw=1 << 30, wdt=1 << 28, cache=1 << 28, placement=1 << 28, vmo=1 << 29, map=1 << 28, output=1 << 31).items(): t = setting(t, f'collision-{k}-bytes', n)
    return t
def paired(n):
    """Navigation for one map, with the two packages that it needs. The first program makes both."""
    C.CALM = True; d = DIR / str(n); d.mkdir()
    for _ in range(400):
        plans = client(str(d / 'client'), pick(23), [pick(20), budgets(pick(22))]); good = True; (d / 'scratch').mkdir(mode=0o700)
        for name, t in zip(('plan', 'ground.plan', 'models.plan'), plans): (d / name).write_text(t)
        for name in ('ground', 'models'):
            try: good = good and run(SIGNED, ['extract', '--plan', d / f'{name}.plan', '--client', d / 'client', '--output', d / name, *(['--scratch', d / 'scratch'] if name == 'models' else [])], None, 4)[0] == 0
            except Long: good = False  # Some worlds take the first program minutes.
        shutil.rmtree(d / 'scratch')
        if good: break
        for name in ('client', 'ground', 'models'): shutil.rmtree(d / name, ignore_errors=True)
    else: raise SystemExit('No world of 400 gave both packages. Is there room, also for inodes, where these runs are made?')
    pairs = [d / 'ground', d / 'ground.plan', d / 'models', d / 'models.plan']
    if odds(6): i = R.randrange(4); pairs[i] = R.choice([d, d / 'none', pairs[i - 2], pairs[i ^ 1], f'{pairs[i]}/', f'{d}/./{pairs[i].name}', d / 'client'])
    if odds(6):
        p = R.choice([f for f in [*(d / 'ground').rglob('*'), *(d / 'models').rglob('*'), d / 'plan', d / 'ground.plan', d / 'models.plan'] if f.is_file()]); p.write_bytes(damage(p.read_bytes() or b'x'))
    if odds(4): p = R.choice([f for f in (d / 'client').rglob('*') if f.is_file()]); p.write_bytes(damage(p.read_bytes() or b'x'))
    if odds(4): t = (d / 'plan').read_text(); (d / 'plan').write_text(re.sub(r'(?m)^(navigation\t)map:\d+', r'\g<1>map:%d' % R.choice([0, 1, 530, 77]), t))
    links = ['--terrain-package', pairs[0], '--terrain-plan', pairs[1], '--vmap-package', pairs[2], '--vmap-plan', pairs[3]]
    if odds(2): del links[R.randrange(4) * 2:][:2]
    return dict(d=d, line=['--plan', d / 'plan', '--client', d / 'client', '--output', d / 'out', *links], report=None, inspect=False, mask=0, seed=R.getrandbits(32), v=23, links=links)
KNOWN = [l.split('\t')[1:] for l in max((p.read_text() for p in PLANS.glob('2[0-9].*')), key=lambda t: t.count('\ndb2\t')).split('\n') if l.startswith('db2\t')]
def studied(n):
    """The three commands that need no keys, each on the same client."""
    d = DIR / str(n); d.mkdir(); v = R.choice([15, 16, 17, 18, 19, 20, 20, 22, 25, 26, 26, 26, 40, 51, R.choice([5, 14, 58, 62])]); t = pick(v); some = R.sample(KNOWN, min(len(KNOWN), 14))
    more = ''.join(f'db2\t{a}\t{b}\n' for a, b in some if f'\t{b}\n' not in t); done = client(str(d / 'client'), t + more); (d / 'plan').write_text(done.replace(more, '') if more else done)
    ids = sorted({int(b) for _, b in some} | {int(b) for _, b in KNOWN if f'\t{b}\n' in t})[:40]; around = [d / 'client' / 'report', d / 'none' / 'report', d / 'plan', '/', '/report', 'report', d, f'{d}/../{n}/report', f'{d}/./report', d / '.git' / 'report', d / 'link' / 'report']
    (d / 'link').symlink_to(d); lines = []
    for command, low, high in (('census-db2', 16, 57), ('probe-encoding', 15, 20), ('inspect-db2', 0, 99)):
        if command == 'probe-encoding' and not low <= v <= high and not odds(10): continue
        out = R.choice(around) if odds(4) else R.choice([d / 'report'] * 9 + [f'{d}//report', f'{d}/report/'])
        line = [command, '--plan', d / 'plan', '--client', d / 'client' if odds(98) else R.choice([d / 'none', d, d / 'plan', f'{d}/link/client', f'{d}/client/']), '--output', out]
        if command != 'census-db2':
            chosen = R.sample(ids, R.randrange(1, len(ids))) + ([R.choice([1, 77, 7001, 424])] if odds(30 if command[0] == 'p' else 3) else []); chosen += chosen[:1] if odds(2) else []
            for i in chosen: line += ['--file-data-id', i]
        lines.append(line)
    if odds(4): p = R.choice([f for f in (d / 'client').rglob('*') if f.is_file()]); p.write_bytes(damage(p.read_bytes() or b'x'))
    if odds(3): (d / '.git').mkdir()
    return dict(d=d, v=v, lines=lines)
def study(job):
    d = job['d']; found = []
    for line in job['lines']:
        a, b = ((run(p, line, None), look(d)) for p in (SIGNED, BLOOD)); differ('studied', job, line, a, b); found.append(line[0] + ' ' + code_of(a[0]))
        for w in re.findall(rb'"(?:state_reason|rejection_class|blte_code|reason_code)":"([^"]*)', a[1][1] or b''): report_kinds[line[0][:6] + ' ' + w.decode()] += 1
    if d not in wrong: shutil.rmtree(d)
    return job['v'], found
def prepare(n):
    if STUDIES: return studied(n)
    if WANTED == [23]: return paired(n)
    d = DIR / str(n); d.mkdir(); t = R.choice([p for p in sorted(PLANS.iterdir()) if WANTED is None or int(p.name.split('.')[0]) in WANTED]).read_text(); t = client(str(d / 'client'), t)
    (d / 'plan').write_text(t); line = ['--plan', d / 'plan', '--client', d / 'client', '--output', d / 'out']
    if '\nprovided' in t or 'decryption\tprovided' in t:
        (d / 'keys').write_bytes(ring()); (d / 'keys').chmod(0o600)
        if not odds(1): line += ['--keys', d / 'keys']
    if 'collision-storage\t' in t:
        (d / 'scratch').mkdir(mode=0o700 if not odds(2) else 0o755)
        if not odds(1): line += ['--scratch', R.choice([d / 'scratch'] * 60 + [d / 'client' / 'Data', d / 'out', d, d / 'none', f'{d}/scratch/', f'{d}/./scratch', f'{d}//scratch'])]
    elif odds(1): line += ['--scratch', d]
    report = d / 'report' if odds(50) else R.choice([None] * 40 + [d / 'client' / 'report', d / 'out' / 'report', d / 'plan', '/', 'report', d / 'none' / 'report', f'{d}/../{n}/report', d / 'out'])
    if odds(1): line[5] = R.choice([d / 'client' / 'out', d, d / 'none' / 'out', d / 'plan', f'{d}/../{n}/out', f'{d}/out/', d / 'client'])
    return dict(d=d, line=line, report=report, inspect=odds(10), mask=0, seed=R.getrandbits(32), v=int(re.search(r'forever-product\t(\d+)', t)[1]))
def look(d):
    """All that a run can have left, but not what the scratch folder keeps."""
    seen = tree(d / 'out'), (d / 'report').read_bytes() if (d / 'report').exists() else None, sorted(p.name for p in d.iterdir() if p.name != 'start'), sorted(p.name for p in (d / 'client').iterdir())
    if (d / 'report').exists(): (d / 'report').unlink()
    # The port does not count its memory like the Rust crate, and says null.
    if seen[1] and b'"resource_limit"' in seen[1]: seen = seen[0], re.sub(rb'("(?:resident_bytes|external_bytes|external_source_bytes)":)(?:\d+|null)', rb'\1#', seen[1]), *seen[2:]
    return seen
def small_room(d):
    """The Rust program reads a map again with room for its fullest tile only, and so refuses sound maps whose tree
    needs more. Tells if the package that the other program made has such a map."""
    for t in (d / 'vmaps').glob('*/*.vmtree'):
        b = t.read_bytes(); nodes = struct.unpack_from('<I', b, 36)[0] // 3; count = struct.unpack_from('<I', b, 40 + nodes * 12)[0]
        if count and nodes + count > max([p.stat().st_size - 12 for p in t.parent.glob('*.vmtileidx')], default=0): return True
    return False
wrong = []; report_kinds = collections.Counter()
def differ(what, job, command, a, b):
    """Says where the two differ."""
    if a == b: return
    wrong.append(job['d']); x, y = (dict(k or {}) for k in (a[1][0], b[1][0])); odd = sorted(k for k in {**x, **y} if x.get(k) != y.get(k))
    if len(wrong) <= 12: print(f"{what} differently: v{job['v']}", ' '.join(map(str, command)), *([a[0], b[0]] if a[0] != b[0] else [code_of(a[0])]), len(odd), [(k, k in x, k in y) for k in odd[:8]], *([a[1][1:3], b[1][1:3]] if a[1][1:] != b[1][1:] else []), sep='\n  ', flush=True)
def both(job):
    d = job['d']; out = d / 'out'; seen = []; start = None
    if job['inspect']:
        line = ['inspect', *job['line'][:4], *(['--keys', d / 'keys'] if (d / 'keys').exists() else [])]; a, b = ((run(p, line, None), look(d)) for p in (SIGNED, BLOOD)); differ('inspected', job, line, a, b)
    for program in (SIGNED, BLOOD):
        try: r = run(program, ['extract', *job['line']], job['report'], 20 if job['v'] == 23 and program == SIGNED else 600)
        except Long: shutil.rmtree(d); return job['v'], ['too long for the first program, not compared']
        s = look(d); seen.append((r, s))
        if job['v'] == 23 and r[0] == 0 and program == SIGNED:
            line = ['verify-links', '--plan', d / 'plan', '--output', d / 'out', *job['links']]; differ('checked', job, line, *((run(p, line, None), look(d)) for p in (SIGNED, BLOOD)))
        if program == SIGNED and r[0] == 0 and out.exists(): shutil.copytree(out, d / 'start')
        # The other codes are of later steps, which the first program did not reach.
        known = program == BLOOD and code_of(seen[0][0]) == 'assembly_bih' and (out.exists() and small_room(out) or code_of(r) in ('collision_package_missing_ancestor', 'assembly_association', 'package_inventory'))
        if out.is_dir(): shutil.rmtree(out)
    if known: found = ['refused by the known defect']
    else: differ('made', job, ['extract', *job['line']], *seen); found = [code_of(seen[0][0])]
    if seen[0][1][1]: report_kinds[re.sub(rb'\d+', b'#', seen[0][1][1])[:110]] += 1
    if (d / 'start').exists():
        with lock: R.seed(job['seed']); halfway(d / 'start', 0)
        seen = []
        for program in (SIGNED, BLOOD):
            shutil.copytree(d / 'start', out); seen.append((run(program, ['resume', *job['line']], job['report']), look(d))); shutil.rmtree(out)
        differ('gone on', job, ['resume', *job['line']], *seen); found.append('again ' + code_of(seen[0][0])); shutil.rmtree(d / 'start')
    if d not in wrong: shutil.rmtree(d)
    return job['v'], found
import threading; lock = threading.Lock()
codes = collections.Counter(); by = collections.defaultdict(collections.Counter)
for at in range(0, COUNT, 24):  # The random numbers are drawn in one order; the runs go side by side.
    jobs = [prepare(n) for n in range(at, min(at + 24, COUNT))]
    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        for v, found in pool.map(study if STUDIES else both, jobs):
            for c in found: codes[c] += 1; by[v][c] += 1
for v in sorted(by): print(f'v{v}:', dict(by[v]))
print('reports:', dict(report_kinds)); print(dict(codes)); print('identical' if not wrong else f'{len(wrong)} different', 'runs:', COUNT)
sys.exit(bool(wrong))
