# SPDX-License-Identifier: GPL-3.0-or-later
"""Adds up how often each outcome was seen: codes.py FILE..."""
import json, sys
from collections import Counter
total = Counter()
for name in sys.argv[1:]: total.update(json.load(open(name)))
for code, n in sorted(total.items()): print(f'{n:6} {code}')
