#!/usr/bin/env python3
"""Compare dfs4 verdicts with naive enumeration on random small graphs, and K4/K5/odd wheels joins. usage: selftest_dfs.py DFS4_BINARY"""

if not __debug__:
    raise RuntimeError("Run without -O or PYTHONOPTIMIZE")
import random, subprocess, sys, tempfile
from collections import Counter

random.seed(20261228)


def brute(n, A):
    c = [0] * n

    def r(v):
        if v == n:
            return True
        for k in range(4):
            if all(c[u] != k for u in A[v] if u < v):
                c[v] = k
                if r(v + 1):
                    return True
        return False

    return r(0)


tot = Counter()
for it in range(3000):
    n = random.randint(6, 15)
    p = random.uniform(0.45, 0.8)
    E = {(i, j) for i in range(n) for j in range(i + 1, n) if random.random() < p} | {
        (0, 1),
        (0, 2),
        (1, 2),
    }
    A = [{b for a, b in E if a == v} | {a for a, b in E if b == v} for v in range(n)]
    f = tempfile.NamedTemporaryFile("w")
    f.write(f"{n} {len(E)}\n" + "".join(f"{a} {b}\n" for a, b in sorted(E)))
    f.flush()
    o = random.choice(
        [
            [],
            ["-hub", "8"],
            ["-hub", "7", "-look", "8"],
            ["-hub", "8", "-wc", "1", "-dec", "1.0005"],
        ]
    )
    rc = subprocess.run(
        [sys.argv[1], f.name, "0", "1", "2", *o], capture_output=True
    ).returncode
    b = brute(n, A)
    assert rc == (10 if b else 20), (n, E, rc, b)
    tot[b] += 1
print("all agree; SAT/UNSAT cases:", tot[True], tot[False])
