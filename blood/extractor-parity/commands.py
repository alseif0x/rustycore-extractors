#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Runs both programs with the same arguments and compares output and exit code.

commands.py RUST_PROGRAM BLOOD_PROGRAM PLAN_CASES NEW_DIR SEED COUNT
"""
import collections, concurrent.futures, os, random, re, struct, subprocess, sys

rust, blood, cases, base, seed, count = sys.argv[1:7]
os.mkdir(base)
r = random.Random(int(seed))
data = open(cases, "rb").read()
plans, at = [], 0
while at < len(data):
    words, size = struct.unpack_from("<2I", data, at)
    plans.append(data[at + 8:at + 8 + size])
    at += 4 + 4 * words

def put(name, content):
    path = os.path.join(base, name)
    open(path, "wb").write(content)
    return path

files = [put(f"p{i}", p) for i, p in enumerate(plans)]
context = b'{"build":70450,"locale":"enUS","components":1,"source_sha256":"' + b"1" * 64 + b'","plan_sha256":"' + b"2" * 64 + b'","producer_sha256":"' + b"3" * 64 + b'"}'
contexts = [put("c0", context), put("c1", context + b"\n"), put("c2", b"\xff"), put("c3", context + b" " * 1024), put("c4", b""), put("c5", context.replace(b"enUS", b"deDE"))]
odd = [os.path.join(base, "missing"), base, "", put("empty", b""), put("latin", b"forever-product\t1\n\xe9"), put("large", b"x" * 131073), "/dev/null"]
os.symlink(files[0], os.path.join(base, "link")); odd.append(os.path.join(base, "link"))
os.mkfifo(os.path.join(base, "pipe")); odd.append(os.path.join(base, "pipe"))
commands = ["inspect", "extract", "resume", "verify", "verify-links", "verify-trinity-compat", "probe-encoding", "census-db2", "inspect-db2"]
options = ["--client", "--output", "--keys", "--scratch", "--expect-context", "--terrain-package", "--terrain-plan", "--vmap-package", "--vmap-plan", "--navigation-package", "--navigation-plan", "--file-data-id"]
nowhere = os.path.join(base, "nowhere")

def arguments():
    if r.random() < 0.02: return r.choice([[], ["--help"], ["--help", "x"], ["help"], ["inspect", "--plan"], ["", "--plan", files[0]], ["extract"]])
    command = "inspect" if r.random() < 0.45 else r.choice(commands)
    out = [command]
    if command == "verify-trinity-compat":
        given = ["--terrain-package", "--terrain-plan", "--navigation-package", "--navigation-plan"]
    else:
        given = ["--plan"] if r.random() < 0.98 else []
        if command != "inspect":
            given.append("--output")
            if command not in ("verify", "verify-links"): given.append("--client")
        if r.random() < 0.3: given.append("--expect-context")
        if command in ("extract", "resume") and r.random() < 0.6: given.append("--scratch")
        if r.random() < 0.15: given.append("--keys")
        if r.random() < 0.2: given += ["--terrain-package", "--terrain-plan"]
        if r.random() < 0.2: given += ["--vmap-package", "--vmap-plan"]
        if command in ("probe-encoding", "inspect-db2"): given += ["--file-data-id"] * r.choice([0, 1, 1, 2, 5, 64, 65])
        if command == "inspect" and r.random() < 0.8: given = ["--plan"]
    if r.random() < 0.12: given.append(r.choice(options + ["--plan", "--unknown"]))
    if r.random() < 0.06 and given: given.pop(r.randrange(len(given)))
    r.shuffle(given)
    for name in given:
        if name.endswith("plan"): value = r.choice(files) if r.random() < 0.96 else r.choice(odd)
        elif name == "--expect-context": value = r.choice(contexts) if r.random() < 0.9 else r.choice(odd)
        elif name == "--file-data-id": value = str(r.randrange(1, 4000)) if r.random() < 0.98 else r.choice(["0", "007", "+7", "", "x", "4294967295", "4294967296"])
        else: value = nowhere
        out += [name, value]
    if r.random() < 0.02: out.append("--plan")
    return out

def run(program, arguments):
    p = subprocess.run([program, *arguments], capture_output=True, timeout=30, stdin=subprocess.DEVNULL)
    return p.returncode, p.stdout, p.stderr

def compare(arguments):
    return arguments, run(rust, arguments), run(blood, arguments)

tally, bad = collections.Counter(), 0
with concurrent.futures.ThreadPoolExecutor(4) as pool:
    for arguments, a, b in pool.map(compare, [["inspect", "--plan", f] for f in files[:1500]] + [arguments() for _ in range(int(count))]):
        code = re.search(rb'"code":"([^"]*)"', a[2])
        if b"blood_port_pending" in b[2]:
            # The Rust program went on to work that this port does not do yet.
            tally["pending"] += 1
            continue
        tally[code[1].decode() if code else "ok"] += 1
        if a != b:
            bad += 1
            if bad <= 5: print("differs:", arguments, a, b, sep="\n  ")
for k, v in sorted(tally.items()): print(v, k)
print("different" if bad else "identical", "commands:", bad or sum(tally.values()) - tally["pending"])
sys.exit(1 if bad else 0)
