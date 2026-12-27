# SPDX-License-Identifier: GPL-3.0-or-later
"""Runs both source probes on synthetic clients: probe.py SEED COUNT NEW_DIR RUST_BIN_DIR BLOOD_BIN_DIR."""
import json, os, re, shutil, subprocess, sys
from collections import Counter
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'casc-parity'))
from collisions import *
codes = Counter(); base = sys.argv[3]; os.makedirs(base)
for n in range(int(sys.argv[2])):
    path = f'{base}/{n}'; scope = R.choice([1, 2, 4, 24, 24, 25, 26, 27]); build, files, names, seal, lost, locked, order = build_world(scope, R.random() < .4)
    if scope == 24: build = 70862
    write_world(path, scope, build if R.random() < .98 else R.choice([70338, 70374, 70450, 70863]), files, names, seal, lost, locked)
    maps = [*order, *order, 900, 901, 424242, 0]
    for _ in range(3):
        args = {'--client': path, '--locale': R.choice(['enUS'] * 5 + ['esES', 'deDE']), '--build': R.choice([build] * 12 + [70374, 70862, 70338, '070450', '+70425'])}
        if R.random() < .8: args['--map'] = R.choice(maps)
        if R.random() < .2: args['--max-bytes'] = R.choice([134217728, 134217729, 0, 1, 300, 900, 5000, '+9000', 'x', ''])
        if R.random() < .3: args['--tile-bytes'] = R.choice([134217728, 134217729, 0, 1, 60, 200, 33000, 170000, '--map'])
        flat = [str(x) for pair in args.items() for x in pair]
        if R.random() < .04: flat = R.choice([flat[:-1], flat + ['--map', '1'], flat + ['--other', '1'], flat[2:], [], ['--help']])
        a, b = ((r.returncode, r.stdout, r.stderr) for r in (subprocess.run([f'{d}/forever-source-probe', *flat], capture_output=True, stdin=subprocess.DEVNULL) for d in sys.argv[4:6]))
        if a != b: sys.exit(f'source probe differs: {flat}\n rust  {a}\n blood {b}')
        codes[f'source-probe {a[0]}'] += 1
        for c in re.findall(rb'"(?:\w+_)?(?:code|status)":"(\w+)"', a[1]): codes['  ' + c.decode()] += 1
    shutil.rmtree(path)
print(json.dumps(codes, indent=0, sort_keys=True))
