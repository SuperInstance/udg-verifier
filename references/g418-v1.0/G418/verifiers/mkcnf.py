#!/usr/bin/env python3
"""4-colouring CNF. var(v,c)=4v+c+1. usage: mkcnf.py edges out.cnf [--del v] [--tri a b c]
Clauses: at-least-one, at-most-one (WLOG), edge conflicts, and 3 unit clauses fixing a triangle
to colours 0,1,2 (sound: S4 acts transitively on ordered triples of distinct colours).
A deleted vertex simply contributes no clauses."""

if not __debug__:
    raise RuntimeError("Run without -O or PYTHONOPTIMIZE")
import sys

L = [tuple(map(int, l.split())) for l in open(sys.argv[1])]
n, m = L[0]
E = L[1:]
assert len(E) == m
dele = -1
tri = None
a = sys.argv[3:]
while a:
    if a[0] == "--del":
        dele = int(a[1])
        a = a[2:]
    elif a[0] == "--tri":
        tri = tuple(map(int, a[1:4]))
        a = a[4:]
    else:
        sys.exit("bad arg")
E = [e for e in E if dele not in e]
A = [set() for _ in range(n)]
for u, v in E:
    A[u].add(v)
    A[v].add(u)
if tri is None:
    tri = max(
        (
            (len(A[u]) + len(A[v]) + len(A[w]), (u, v, w))
            for u, v in E
            for w in A[u] & A[v]
            if w > v
        )
    )[1]
x, y, z = tri
assert y in A[x] and z in A[x] and z in A[y] and dele not in tri
V = lambda v, c: 4 * v + c + 1
C = []
for v in range(n):
    if v == dele:
        continue
    C.append([V(v, c) for c in range(4)])
    C += [[-V(v, c), -V(v, d)] for c in range(4) for d in range(c)]
C += [[-V(u, c), -V(v, c)] for u, v in E for c in range(4)]
C += [[V(t, i)] for i, t in enumerate(tri)]
with open(sys.argv[2], "w") as f:
    f.write(
        f"c 4-col tri {x} {y} {z} del {dele}\np cnf {4 * n} {len(C)}\n"
        + "".join(" ".join(map(str, c)) + " 0\n" for c in C)
    )
print("triangle", tri, "vars", 4 * n, "clauses", len(C))
