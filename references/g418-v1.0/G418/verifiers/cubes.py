#!/usr/bin/env python3
"""Cube-and-conquer split on a triangle DISJOINT from cert.txt's. usage: cubes.py edges outdir target
Writes base.cnf (F with the new triangle), c<i>.cnf = F + units(cube i), cover.cnf = F + {not cube_i}.
If every c<i>.cnf and cover.cnf are UNSAT (each with a RUP proof), F is UNSAT. The splitter itself need not be trusted."""

import sys, subprocess, heapq

ed, out, target = sys.argv[1], sys.argv[2], int(sys.argv[3])
L = [tuple(map(int, l.split())) for l in open(ed)]
n = L[0][0]
E = L[1:]
A = [set() for _ in range(n)]
for a, b in E:
    A[a].add(b)
    A[b].add(a)
bad = {181, 332, 387}
tri = max(
    (len(A[u]) + len(A[v]) + len(A[w]), (u, v, w))
    for u, v in E
    for w in A[u] & A[v]
    if w > v and not bad & {u, v, w}
)[1]
subprocess.check_call(
    [sys.executable, "mkcnf.py", ed, f"{out}/base.cnf", "--tri", *map(str, tri)]
)


def assign(D, v, c):
    D = D[:]
    D[v] = 1 << c
    q = [v]
    while q:
        u = q.pop()
        for w in A[u]:
            if D[w] & D[u]:
                D[w] &= ~D[u]
                if not D[w]:
                    return None
                if D[w] & (D[w] - 1) == 0:
                    q.append(w)
    return D


D = [15] * n
for i, t in enumerate(tri):
    D = assign(D, t, i)
free = lambda D: sum(x & (x - 1) != 0 for x in D)
heap = [(-free(D), 0, D, [])]
k = 1
while len(heap) < target:
    _, _, D, cu = heapq.heappop(heap)  # split the least constrained cube
    v = max(
        (x for x in range(n) if D[x] & (D[x] - 1)),
        key=lambda x: (
            -bin(D[x]).count("1"),
            sum(D[y] & (D[y] - 1) != 0 for y in A[x]),
        ),
    )
    for c in range(4):
        if D[v] >> c & 1:
            N = assign(D, v, c)
            if N is not None:
                heapq.heappush(heap, (-free(N), k, N, cu + [4 * v + c + 1]))
                k += 1
ls = open(f"{out}/base.cnf").read().splitlines()
h = ls[1].split()
m = int(h[3])
body = "\n".join(ls[2:]) + "\n"
cu = [x[3] for x in heap]
for i, c in enumerate(cu):
    open(f"{out}/c{i}.cnf", "w").write(
        f"p cnf {h[2]} {m + len(c)}\n" + body + "".join(f"{x} 0\n" for x in c)
    )
open(f"{out}/cover.cnf", "w").write(
    f"p cnf {h[2]} {m + len(cu)}\n"
    + body
    + "".join(" ".join(str(-x) for x in c) + " 0\n" for c in cu)
)
print("cubes", len(cu), "depths", min(map(len, cu)), max(map(len, cu)))
