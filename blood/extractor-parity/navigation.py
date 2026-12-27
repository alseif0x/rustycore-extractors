#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Navigation packages together with the packages that they were made from.

navigation.py SEED COUNT NEW_DIR POOL REFERENCE RUST BLOOD SIGNED

The Rust program makes navigation from synthetic packages of version 51 and 62.
Then copies of it are spoiled, and both programs check them. Version 23 needs a
client, so its packages are put together here.
"""
import collections, concurrent.futures, json, os, re, struct, shutil, subprocess, sys
from pathlib import Path
SEED, COUNT, DIR, POOL_DIR, REFERENCE, RUST, BLOOD, SIGNED = sys.argv[1:9]; COUNT = int(COUNT); DIR = Path(DIR); DIR.mkdir()
sys.argv = ['packages.py', SEED, str(COUNT), '', POOL_DIR]
import packages as K
from packages import *
P = struct.pack; NAVIGATION = [52, 53, 54, 55, 56, 57, 63]
K.SOUNDNESS = .97; K.FIVE_DIGITS = False  # Navigation has no name for such maps.
odds = lambda p: R.random() * 100 < p  # K.chance leaves a sound package alone.

def make(name, cases):
    with open(DIR / (name + '.in'), 'wb') as f:
        for b in cases: f.write(P('<I', len(b) // 4) + b)
    (DIR / name).mkdir(); subprocess.run([REFERENCE, 'make', DIR / (name + '.in'), DIR / name], check=True, stdout=subprocess.DEVNULL)
def run(program, *line, cwd=None):
    r = subprocess.run([program, *map(str, line)], capture_output=True, timeout=300, stdin=subprocess.DEVNULL, cwd=cwd); return r.returncode, r.stdout, r.stderr
def many(f, items):
    with concurrent.futures.ThreadPoolExecutor(3) as pool: return list(pool.map(f, items))
def plan_of(v, **change):
    t = R.choice(sorted((K.POOL / 'plans').glob(f'{v}.*'))).read_text()
    for k, x in change.items():
        if x is not None: t = re.sub(rf'(?m)^{k.replace("_", "-")}\t.*$', f'{k.replace("_", "-")}\t{x}', t)
    return t
line_of = lambda t, k: next(l.split('\t')[1] for l in t.split('\n') if l.startswith(k + '\t'))
def context_of(build, locale, mask, source, plan, producer='03' * 32): return json.dumps(dict(build=build, locale=locale, components=mask, source_sha256=source, plan_sha256=sha(plan.encode()), producer_sha256=producer), separators=(',', ':'))
def case(plan, context, files):
    out = blob(plan) + blob(context) + P('<I', len(files))
    for k, p, b in files: out += P('<I', k) + blob(p) + blob(b)
    return out + P('<II', 0, 0)
def summary(d):
    """What the program says about a finished package, as in its records."""
    m = re.search(rb'"package":(\{.*\})\}$', run(RUST, 'verify', '--plan', d / 'plan', '--output', d / 'package')[1].strip()); return json.loads(m[1]) if m else None

ODD = ['0', '1', '2', '', '+1', '01', '-1', '64', '4096', '4097', '9999', '10000', '65537', '100001', '4294967295', '4294967296', '18446744073709551616', 'none', 'true', 'false', 'planned', 'empty', 'root-absent', 'wdt-encrypted', 'written', 'é', '0' * 64]
def shift(t, near=70):
    """Changes one word, mostly a number by one."""
    l = t.split('\n'); i = R.randrange(max(1, len(l) - 1)); f = l[i].split('\t'); j = R.randrange(1, len(f)) if len(f) > 1 else 0
    f[j] = str(max(0, int(f[j]) + R.choice([1, -1]))) if f[j].isdigit() and len(f[j]) < 20 and odds(near) else {'true': 'false', 'false': 'true'}[f[j]] if f[j] in ('true', 'false') and odds(near) else sha(f[j].encode()) if len(f[j]) == 64 and odds(near) else R.choice(ODD); l[i] = '\t'.join(f)
    if odds(4): l.pop(i)
    elif odds(4): l.insert(i, l[R.randrange(len(l))])
    elif odds(2): l[i] += R.choice(['\r', '\tx', ' '])
    return '\n'.join(l)
def spoil_files(files, record, map_id):
    """Files that are not what the record says."""
    k = R.randrange(9); i = R.randrange(len(files)); f = files[i]
    if k == 0: files.pop(i)
    elif k == 1: files.append([5, R.choice(['mmaps/0999.mmap', 'mmaps/%04d_63_61.mmtile' % map_id, 'mmaps/x', 'mmaps/0999_1_1.mmtile']), read('tiles/1')])
    elif k == 2: files.append([R.choice([0, 3, 4]), R.choice(['dbc/enUS/Map.db2', 'maps/0001.tilelist', 'vmaps/x']), b'x'])
    elif k == 3: f[2] = damage(f[2])
    else:
        # Wrong contents that the record agrees with.
        some = [f for f in files if f[1] != record and f[1].startswith('mmaps/')]
        if not some: return
        f = R.choice(some); old = f[2]; f[2] = R.choice([damage(old) if old else b'x', read('tiles/2'), K.global_file(map_id, [['', str(map_id), '1', '2', *['3f800000'] * 7, '1', '2', '3']]), b'x']); own = next((f for f in files if f[1] == record), None)
        if own: own[2] = own[2].replace(f'{len(old)}\t{sha(old)}'.encode(), f'{len(f[2])}\t{sha(f[2])}'.encode())

os.environ['SIGN_AS'] = BLOOD; wrong = []
def tree(d): return {str(p.relative_to(d)): (p.lstat().st_mode, p.read_bytes() if p.is_file() else None) for p in d.rglob('*')} if d.exists() else None
code_of = lambda r: (re.search(rb'"code":"([^"]*)', r[2]) or [b'', b'ok'])[1].decode()
def later_sources(n):
    """Sound packages of version 51 and 62, and navigation of every version made from them."""
    cases = []
    for i in range(n): K.VERSIONS = [51, 51, 62]; K.AGREEING = odds(70); cases.append(K.one())
    make('sources', cases); reasons = collections.Counter()
    def check(i):
        d = DIR / 'sources' / str(i)
        if (d / 'lost').exists(): return None
        r = run(RUST, 'verify-links', '--plan', d / 'plan', '--output', d / 'package'); reasons[code_of(r)] += r[0] != 0; return i if r[0] == 0 else -1 - i
    found = [i for i in many(check, range(n)) if i is not None]; jobs = []
    for i in [i for i in found if i >= 0]:
        d = DIR / 'sources' / str(i); t = (d / 'plan').read_text(); v = int(line_of(t, 'forever-product'))
        for w in [63] if v == 62 else [57] + R.sample(NAVIGATION[:5], 2):
            jobs.append((i, w, plan_of(w, build=line_of(t, 'build'), locale=line_of(t, 'locale'))))
    (DIR / 'made').mkdir()
    def extract(job):
        i, w, plan = job; d = DIR / 'made' / f'{i}.{w}'; d.mkdir(); (d / 'plan').write_text(plan); s = DIR / 'sources' / str(i)
        line = ['extract', '--plan', d / 'plan', '--terrain-package', s / 'package', '--terrain-plan', s / 'plan', '--output']
        r, b = run(SIGNED, *line, d / 'package'), run(BLOOD, *line, d / 'other')  # The same folders, files, contents and answers.
        if r != b or tree(d / 'package') != tree(d / 'other'): wrong.append(d); print('made differently:', d, r, b, sep='\n  ')
        return (i, w, d, r[2] if r[0] else None)
    made = many(extract, jobs); why = collections.Counter(code_of((0, 0, m[3])) for m in made if m[3])
    print(len(found), 'sources of', n, '| sound', sum(i >= 0 for i in found), dict(+reasons), '| made', sum(m[3] is None for m in made), 'refused', dict(why)); return [m[:3] for m in made if m[3] is None], [-1 - i for i in found if i < 0]

def halfway(d, done):
    """A finished package as it was when the work on it had stopped."""
    shutil.copytree(done, d); state = d / '.state'; (d / 'forever-package.json').unlink(); shutil.copy(state / 'lock', d / '.forever-package-incomplete'); (d / '.forever-package-incomplete').write_bytes(b'incomplete\n')
    if odds(75): (state / 'sealed/mmaps').unlink()
    for f in R.sample(sorted((state / 'files').iterdir()), R.randrange(1 + len(list((state / 'files').iterdir())))): (d / json.loads(f.read_text())['path']).unlink(); f.unlink()
    left = [p for p in sorted(d.rglob('*')) if p.is_file()]
    if odds(20): p = R.choice(left); p.write_bytes(R.choice([damage(p.read_bytes() or b'x'), b'', p.read_bytes() + b' ']))
    if odds(5): R.choice(left).unlink()
    if odds(5): shutil.copy(R.choice(left), d / R.choice(['mmaps/0999.mmap', 'x', '.state/x', '.state/files/x']))
def makings(made, count):
    """Runs that go on with earlier work, and runs with odd paths."""
    jobs = []
    for n in range(count):
        i, w, d = R.choice(made); s = DIR / 'sources' / str(i); own = DIR / 'makings' / str(n); own.mkdir(parents=True); out, start = own / 'out', None
        plan = d / 'plan'; line = [['--plan', plan], ['--terrain-package', s / 'package'], ['--terrain-plan', s / 'plan'], ['--output', out]]; command = 'resume'
        if odds(60): start = own / 'start'; halfway(start, d / 'package')
        elif odds(15): start = d / 'package'  # Already finished.
        if odds(15): command = 'extract'
        if odds(30):
            k = R.randrange(4); path = line[k][1]; command = R.choice(['extract', 'resume']); os.symlink(path, own / 'link')
            line[k][1] = R.choice([own / 'link', f'{path}/', f'{path}/.', str(path).replace('/makings/', '/makings/../makings/').replace('/package', '/./package'), s / 'package' / 'new', s, own, own / 'no' / 'out', s / 'plan', '/', R.choice(made)[2] / 'plan'])
        jobs.append((own, start, out, [command, *(x for p in line for x in p)]))
    def both(job):
        own, start, out, line = job; seen = []
        for program in (SIGNED, BLOOD):
            if start: shutil.copytree(start, out)
            seen.append((run(program, *line), tree(out)))
            if out.exists(): shutil.rmtree(out)
        if seen[0] != seen[1]: wrong.append(own); print('made differently:', own, line, seen[0][0], seen[1][0], sorted(k for k in {**(seen[0][1] or {}), **(seen[1][1] or {})} if (seen[0][1] or {}).get(k) != (seen[1][1] or {}).get(k)), sep='\n  ')
        return code_of(seen[0][0])
    print('identical' if not wrong else 'different', 'makings:', dict(collections.Counter(many(both, jobs))))

def later_case(made, bad):
    i, w, d = R.choice(made); plan = (d / 'plan').read_text(); package = d / 'package'; record = f'mmaps/available-navigation-v{w}.tsv'; context = (package / '.state/context.json').read_text().strip()
    files = [[5, str(p.relative_to(package)), p.read_bytes()] for p in sorted(package.rglob('*')) if p.is_file() and str(p.relative_to(package)).startswith('mmaps/')]; own = next(f for f in files if f[1] == record)
    if odds(45):
        t = own[2].decode(); how = R.randrange(4)
        for _ in range(1 + (R.random() < .2)): t = shift(t)
        if how:  # The hash over the source is right again.
            f = dict(l.split('\t', 1) for l in t.split('\n') if '\t' in l)
            try:
                a = f['source'].split('\t'); s = '{"report_version":1,"scope":"artifact_integrity","status":"verified","context":%s,"files":%d,"bytes":%d,"inventory_sha256":"%s"}' % (f['source-context'], int(a[0]), int(a[1]), a[2])
                c = json.loads(f['context']); c['source_sha256'] = sha(f'rustycore-navigation-v{w}-sealed-v{62 if w == 63 else 51}\n{s}\n'.encode()); c = json.dumps(c, separators=(',', ':')); t = t.replace('context\t' + f['context'] + '\n', 'context\t' + c + '\n', 1); context = c if odds(90) else context
            except (KeyError, IndexError, ValueError, TypeError): pass
        own[2] = t.encode()
    if odds(25): m = re.search(rb'(?m)^map\t(\d+)', own[2]); spoil_files(files, record, int(m[1]) if m else 1)
    if odds(3): plan = plan_of(w, build=line_of(plan, 'build'), locale=line_of(plan, 'locale'))
    if odds(2): context = re.sub('"components":32', '"components":%d' % R.choice([33, 40, 31]), context)
    source = i if odds(90) else R.choice([m[0] for m in made] + bad); return dict(v=w, sources=[DIR / 'sources' / str(source)]), case(plan, context, files)

def other_cut(edges):
    """Now and then the same rows, divided in another way."""
    return [e + (0 < i < len(edges) - 1 and e < edges[-1]) for i, e in enumerate(edges)] if odds(15) and len(edges) == 3 else edges
def first_sources(n):
    """Terrain and geometry of one map with its parents, from the same tables."""
    cases, facts = [], []
    for _ in range(n):
        K.VERSIONS = [22]; vmap = K.one(); x = dict(K.LAST); locale = x['locale']; listed = sorted((m for m in x['maps'] if m['listed']), key=lambda m: m['id']); near = {m['id'] for m in listed}
        plan = plan_of(20, locale=locale, terrain='all-available-maps'); field = {l.split('\t')[0]: l.split('\t')[1:] for l in plan.splitlines()}; files, outcomes = [], []
        for i in [i for i in x['seen'] if x['seen'][i]]:
            tiles = R.sample([(1, 2), (3, 4), (0, 0)], R.randrange(3)); missing = 0 if i in near else R.randrange(3)
            for a, b in tiles: files.append([3, 'maps/%04d_%02d_%02d.map' % (i, b, a), read(f'maps/70450/{R.randrange(6)}')])
            files.append([3, 'maps/%04d.tilelist' % i, tile_list(70450, tiles)]); outcomes.append([i, 'loaded', len(tiles) + missing, len(tiles), missing])
        context = context_of(70450, locale, 8, '01' * 32, plan); K.SOUND = True
        path, b = K.coverage(20, 70450, context, field, (outcomes, x['rows'], x['copies'], x['state'], other_cut(x['edges']), x['seen'], x['map_file'])); b = re.sub(rb'map-auth\t\w+', b'map-auth\ttrue', b)
        files.append([3, path, b]); cases += [case(plan, context, files), vmap]; facts.append((x, listed, {o[0]: o for o in outcomes}, len(outcomes)))
    make('pairs', cases); out = []
    def check(n):
        d = [DIR / 'pairs' / str(2 * n + k) for k in (0, 1)]
        if any((e / 'lost').exists() for e in d): return None
        ok = [run(RUST, 'verify-links', '--plan', e / 'plan', '--output', e / 'package')[0] == 0 for e in d]; return (d, all(ok), [summary(e) for e in d])
    out = [(facts[n], *r) for n, r in enumerate(many(check, range(n))) if r]; print(len(out), 'pairs of', n, '| sound', sum(o[2] for o in out)); return [o for o in out if o[2]]

def first_case(pairs):
    (x, listed, terrain, total), dirs, _, sums = R.choice(pairs); chosen = x['chosen']; locale = x['locale']; plan = plan_of(23, locale=locale, navigation=f'map:{chosen}'); at = {m['id']: m for m in listed}; top = chosen
    while at[top]['parent'] is not None: top = at[top]['parent']
    spots = sorted(R.sample([(0, 0), (1, 2), (1, 3), (7, 63)], R.randrange(4))); files, tiles = [], []
    for r, c in spots:
        if odds(25): tiles.append(f'tile\t{r}\t{c}\tempty\t0\t{"0" * 64}'); continue
        b = read(f'tiles/{R.randrange(4)}'); files.append([5, 'mmaps/%04d_%02d_%02d.mmtile' % (chosen, r, c), b]); tiles.append(f'tile\t{r}\t{c}\twritten\t{len(b)}\t{sha(b)}')
    g = K.global_file(chosen, []); files.append([5, 'mmaps/%04d.mmap' % chosen, g]); shown = [] if len(x['pieces']) < 2 else list(zip(x['edges'], x['edges'][1:])); direct = sum(z - a for a, z in shown); copied = len(x['copies']) if shown else 0
    size = len(x['map_file']); fact = lambda n: f'{sums[n]["files"]}\t{sums[n]["bytes"]}\t{sums[n]["inventory_sha256"]}\t' + sha((dirs[n] / 'package' / ['maps/compatible-terrain-coverage-v2.tsv', 'vmaps/selected-geometry-coverage-v1.bin'][n]).read_bytes()); ctx = lambda n: json.dumps(sums[n]['context'], separators=(',', ':')); planned = lambda n: sha((dirs[n] / 'plan').read_bytes()); none = lambda v: 'none' if v is None else v
    s = f'identity\t2\nprofile\trustycore-v23-selected-navigation-identity-v2\nselected-map\t{chosen}\nbuild\t70450\nlocale\t{locale}\nplan-sha256\t{sha(plan.encode())}\nproducer-sha256\t{"03" * 32}\ncurrent-source-sha256\t{"01" * 32}\n'
    s += f'map-snapshot\t1349477\t{size}\t{size}\ttrue\ttrue\t3\t{len(shown)}\t{direct}\t{copied}\t{direct}\t{copied}\t{total}\t{len(x["maps"])}\t{"05" * 32}\t{"06" * 32}\n'; parents = {m['parent'] for m in listed}
    for m in listed: a, b = R.choice([(m['parent'], m['parent']), (None, m['parent']), (m['parent'], None)]); s += f'closure\t{m["id"]}\t{top}\t{none(a)}\t{none(b)}\t{m["file"]}\t{str(m["id"] == chosen).lower()}\t{str(m["id"] in parents).lower()}\t{len(spots) if m["id"] == chosen else 3}\n'
    s += f'liquid-type\t1371380\t304\t3\t1\t{"07" * 32}\nterrain-context\t{ctx(0)}\nterrain-plan-sha256\t{planned(0)}\nterrain-package\t{fact(0)}\n'
    for m in listed: o = terrain.get(m['id'], [0, 0, 0, 0]); s += f'terrain-map\t{m["id"]}\ttrue\t{o[2]}\t{o[3]}\t0\n'
    s += f'vmap-context\t{ctx(1)}\nvmap-plan-sha256\t{planned(1)}\nvmap-package\t{fact(1)}\n'
    if odds(50):
        if odds(15): m = R.choice(listed)['id']; s = re.sub(rf'(terrain-map\t{m}\ttrue\t).*', lambda q: q[1] + '7\t7\t0', s)
        elif odds(60):  # One fact that the sources do not share.
            l = s.split('\n'); i = R.choice([i for i, t in enumerate(l) if t.startswith(('map-snapshot', 'closure', 'liquid-type', 'terrain-map', 'terrain-package', 'vmap-package'))]); f = l[i].split('\t'); j = R.randrange(1, len(f)); f[j] = str(int(f[j]) + R.choice([1, 1, -1])) if f[j].isdigit() and len(f[j]) < 20 else {'true': 'false', 'false': 'true', 'none': str(top)}.get(f[j], '08' * 32 if len(f[j]) == 64 else 'none'); l[i] = '\t'.join(f); s = '\n'.join(l)
        else: s = shift(s)
    raw = s.encode(); digest = sha(raw); context = context_of(70450, locale, 32, digest, plan); written = [t for t in tiles if 'written' in t]; total_bytes = len(g) + sum(int(t.split('\t')[4]) for t in written)
    t = f'navigation-coverage\t1\nprofile\tlinux70450-selected-navigation-v1\ncontext\t{context}\nidentity-sha256\t{digest}\nidentity-hex\t{raw.hex()}\nglobal\t{chosen}\t{len(g)}\t{sha(g)}\n' + ''.join(l + '\n' for l in tiles) + f'finish\t1\t{len(tiles)}\t{len(written)}\t{len(tiles) - len(written)}\t{total_bytes}\t{R.randrange(999) if tiles else 0}\t{R.randrange(999) if tiles else 0}\nmetadata-calls\t{R.randrange(999)}\n'
    if odds(8): t = shift(t)
    record = 'mmaps/selected-navigation-coverage-v1.tsv'; files.append([5, record, t.encode()])
    if odds(12): spoil_files(files, record, chosen)
    if odds(5): dirs = R.choice([[dirs[0], R.choice(pairs)[1][1]], [R.choice(pairs)[1][0], dirs[1]], dirs[::-1]])
    return dict(v=23, sources=list(dirs)), case(plan, context, files)

def lines_of(n, facts):
    d = DIR / 'cases' / str(n); v = facts['v']
    if (d / 'lost').exists(): return v, None, []
    pairs = [('--terrain-package', facts['sources'][0] / 'package'), ('--terrain-plan', facts['sources'][0] / 'plan')]
    if v == 23: pairs += [('--vmap-package', facts['sources'][1] / 'package'), ('--vmap-plan', facts['sources'][1] / 'plan')]
    base = [('--plan', d / 'plan'), ('--output', d / 'package')]; expect = ('--expect-context', d / 'context'); lines = [['verify', *base], ['verify', *base, expect], ['verify-links', *base, *pairs], ['verify-links', *base, *pairs, expect]]; odd = d / 'odd'; odd.mkdir(); cwd = None
    spare = list(base + pairs); j = R.randrange(len(spare)); name, path = spare[j]; own = str(path); how = R.randrange(27)
    if how == 0: os.symlink(path, odd / 'link'); own = odd / 'link'
    elif how == 1: os.symlink(path, odd / 'link'); own = f'{odd}/link/'
    elif how == 2: own += '/'
    elif how == 3: own += '/.'
    elif how == 4: own = '/' + own.replace('/package', '//./package')
    elif how == 5: cwd = Path(own).parent; own = Path(own).name
    elif how == 6: cwd = Path(own).parent; own = './' + Path(own).name + '//'
    elif how == 7: own = str(Path(own).parent / '..' / Path(own).parent.name / Path(own).name)
    elif how == 8: own = odd / 'none'
    elif how == 9: own = R.choice(['/', '.', '..', '/none/x', 'x' * 4097, '/' * 4097])
    elif how == 10: own = str(R.choice(spare)[1])
    elif how == 11: own = R.choice(spare)[1] / 'maps'
    elif how == 12: own = Path(own).parent
    elif how == 13: os.symlink(Path(own).parent, odd / 'up'); own = odd / 'up' / Path(own).name
    elif how in (14, 15, 16, 17, 18):  # A plan that is not itself.
        i = R.choice([i for i, s in enumerate(spare) if s[0].endswith('-plan')]); j = i; name, path = spare[i]; t = path.read_bytes(); own = odd / 'plan'
        own.write_bytes(R.choice([t + b'\n', t.replace(b'\n', b'\r\n'), t[:-1], b'', t + b'\xff', b'x' * 131073, t.replace(b'enUS', b'esES') if b'enUS' in t else t.replace(b'esES', b'enUS'), t, re.sub(rb'maximum-slope\t\d+', b'maximum-slope\t54', t), plan_of(R.choice([51, 20, 22, 57])).encode()]))
        if how == 18: os.link(own, odd / 'second')
    elif how == 19: os.mkfifo(odd / 'pipe'); own = odd / 'pipe'
    elif how == 20: own = ''
    elif how in (22, 23): size = R.choice([4094, 4095, 4096, 4097]); own = '/' * (size - len(own) + 1) + own[1:] if odds(50) else own + '/' * (size - len(own))
    elif how in (24, 25): own = odd / 'shut'; own.mkdir(); own.chmod(0o600); own = f'{own}' + R.choice(['', '/.', '/'])
    elif how == 26: cwd = '/'; own = own[1:] + '/' * (4095 - len(own) + 1)
    spare[j] = (name, own); lines.append([R.choice(['verify-links', 'verify-links', 'verify']), *spare])
    if how == 21: lines[-1] = ['verify-links', *spare[:-1]]
    if v == 57 or odds(5):
        t = [pairs[0], pairs[1], ('--navigation-package', d / 'package'), ('--navigation-plan', d / 'plan')]
        if odds(15): j = R.randrange(4); t[j] = (t[j][0], R.choice([own, t[R.randrange(4)][1], spare[j % len(spare)][1]]))
        lines.append(['verify-trinity-compat', *t])
    return v, cwd, [[l[0], *(x for pair in l[1:] for x in pair)] for l in lines]
def compare(work):
    v, cwd, lines = work; return v, cwd, [(line, run(RUST, *line, cwd=cwd), run(BLOOD, *line, cwd=cwd)) for line in lines]

amount = max(6, COUNT // 12); made, bad = later_sources(amount); pairs = first_sources(amount); makings(made, COUNT // 3) if made else None; facts, cases = [], []
for n in range(COUNT):
    f, b = first_case(pairs) if pairs and odds(30) else later_case(made, bad); facts.append(f); cases.append(b)
make('cases', cases); tally, seen, different = collections.Counter(), collections.defaultdict(collections.Counter), 0
for v, cwd, out in many(compare, [lines_of(n, facts[n]) for n in range(COUNT)]):
    if not out: tally['impossible'] += 1; continue
    for line, a, b in out:
        code = re.search(rb'"code":"([^"]*)"', a[2]); code = code[1].decode() if code else 'ok ' + line[0]; tally[code] += 1; seen[code][v] += 1
        if a != b:
            different += 1
            if different <= 6: print('differs:', cwd, ' '.join(map(str, line))[:900], a, b, sep='\n  ')
for k, x in sorted(tally.items()): print(x, k, dict(sorted(seen[k].items())))
print('different' if different else 'identical', 'checks of navigation:', different or sum(x for k, x in tally.items() if k != 'impossible')); sys.exit(1 if different or wrong else 0)
