#!/usr/bin/env python3
"""Pillar 1 (methods A, A', B). Std-lib only. usage: python3 -I geometry.py CANDIDATE_DIR OUT_EDGES"""

if not __debug__:
    raise RuntimeError("Run without -O or PYTHONOPTIMIZE")
import json, sys
from decimal import Decimal as D, getcontext
from itertools import combinations

d, out = sys.argv[1:3]
PHI = [1, -1, 0, 1, -1, 0, 1, 0, -1, 1, 0, -1, 1]  # constant term first


# derive Phi_21 = (x^21-1)(x-1)/((x^7-1)(x^3-1)) and compare
def mul(a, b):
    r = [0] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            r[i + j] += x * y
    return r


def xn(n):
    return [-1] + [0] * (n - 1) + [1]


assert mul(PHI, mul(xn(7), xn(3))) == mul(xn(21), xn(1))
print("Phi_21 identity OK")
P0 = json.load(open(d + "/points.json"))
P = P0["points"]
R0 = json.load(open(d + "/raw.json"))
R = R0["points"]
print(
    "field:",
    P0["field"],
    "| raw keys:",
    [k for k in R0],
    {k: v for k, v in R0.items() if k != "points"},
)
assert all(len(p) == 12 and all(type(c) is int for c in p) for p in P + R)
print(
    "n points",
    len(P),
    "n raw",
    len(R),
    "identical lists:",
    P == R,
    "same sets:",
    set(map(tuple, P)) == set(map(tuple, R)),
)
n = len(P)
L = open(d + "/edges.txt").read().split("\n")
hn, hm = map(int, L[0].split())
E = [tuple(map(int, l.split())) for l in L[1:] if l.strip()]
assert all(len(e) == 2 and 0 <= e[0] < e[1] < n for e in E)
print("header", hn, hm, "edge lines", len(E), "distinct", len(set(E)))
Eset = set(E)
print(
    "max |coef|",
    max(abs(c) for p in P for c in p),
    "distinct coefficient vectors",
    len(set(map(tuple, P))),
)


def reduce(a):  # long division by monic Phi_21
    a = a[:]
    for k in range(len(a) - 1, 11, -1):
        q = a[k]
        if q:
            for i, c in enumerate(PHI):
                a[k - 12 + i] -= q * c
    return a[:12]


A = set()
zero = 0
ONE = [49] + [0] * 11
for i, j in combinations(range(n), 2):
    v = [a - b for a, b in zip(P[i], P[j])]
    if not any(v):
        zero += 1
        continue
    r = [0] * 21
    nz = [(k, c) for k, c in enumerate(v) if c]
    for k, c in nz:
        for l, e in nz:
            r[(k - l) % 21] += c * e  # conj(z)=z^-1=z^20
    if reduce(r) == ONE:
        A.add((i, j))
print(
    f"METHOD A pairs {n * (n - 1) // 2} coincident {zero} unit {len(A)} missing-from-file {len(A - Eset)} false-in-file {len(Eset - A)}"
)
# A': F_p evaluation at all 12 primitive roots (p = 1 mod 21), CRT Z[z]/p = F_p^12
p = 2**61 + 1


def isp(m):  # Miller-Rabin, deterministic for < 3.3e24
    s = m - 1
    r = 0
    while s % 2 == 0:
        s //= 2
        r += 1
    for a in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41):
        if a % m == 0:
            continue
        x = pow(a, s, m)
        if x in (1, m - 1):
            continue
        for _ in range(r - 1):
            x = x * x % m
            if x == m - 1:
                break
        else:
            return False
    return True


p = 2**61 - (2**61 - 1) % 21
while not isp(p):
    p += 21
assert p % 21 == 1
g = 2
while True:
    w = pow(g, (p - 1) // 21, p)
    if pow(w, 3, p) != 1 and pow(w, 7, p) != 1:
        break
    g += 1
rts = [pow(w, k, p) for k in range(21) if k % 3 and k % 7]
assert len(rts) == 12
ev = [
    [
        (
            sum(c * pow(r, k, p) for k, c in enumerate(q)) % p,
            sum(c * pow(r, -k, p) for k, c in enumerate(q)) % p,
        )
        for r in rts
    ]
    for q in P
]
A2 = set()
for i, j in combinations(range(n), 2):
    if all((a - c) * (b - e) % p == 49 for (a, b), (c, e) in zip(ev[i], ev[j])):
        A2.add((i, j))
# coefficient bound: |coef of (7^2|d|^2-49) reduced| << p so equality mod p <=> equality
print(f"METHOD A' p={p} unit {len(A2)} equals A: {A2 == A}")
# B: 120-digit decimals
getcontext().prec = 120


def atan_inv(m):
    x = D(1) / m
    s = x
    k = 1
    m2 = m * m
    tt = x
    while abs(tt) > D(10) ** -125:
        tt /= -m2
        k += 2
        s += tt / k
    return s


pi = 4 * (4 * atan_inv(5) - atan_inv(239))


def cs(x):
    c = s = D(0)
    t_ = D(1)
    k = 0
    while abs(t_) > D(10) ** -125 or k < 5:
        if k % 4 == 0:
            c += t_
        elif k % 4 == 1:
            s += t_
        elif k % 4 == 2:
            c -= t_
        else:
            s -= t_
        k += 1
        t_ = t_ * x / k
    return c, s


Z = [cs(2 * pi * k / 21) for k in range(12)]
XY = [
    (
        sum(c * Z[k][0] for k, c in enumerate(q)) / 7,
        sum(c * Z[k][1] for k, c in enumerate(q)) / 7,
    )
    for q in P
]
B = set()
me = D(0)
gap = D(9)
mind = D(9)
for i, j in combinations(range(n), 2):
    dd = (XY[i][0] - XY[j][0]) ** 2 + (XY[i][1] - XY[j][1]) ** 2
    if dd < mind:
        mind = dd
        mp = (i, j)
    e = abs(dd - 1)
    if e < D(10) ** -100:
        B.add((i, j))
        me = max(me, e)
    else:
        e = abs(dd.sqrt() - 1)
        if e < gap:
            gap = e
            gp = (i, j)
print(
    f"METHOD B unit {len(B)} equals A: {B == A}; max |d^2-1| on edges {me:.3E}; min |d-1| off edges {gap:.12E} at {gp}; min distance {mind.sqrt():.12E} at {mp}"
)
c = [int(x) for x in open(d + "/coloring5.txt").read().split()]
print(
    "5-COLOURING entries",
    len(c),
    "colours",
    sorted(set(c)),
    "class sizes",
    [c.count(k) for k in sorted(set(c))],
    "monochromatic",
    sum(c[i] == c[j] for i, j in A),
)
with open(out, "w") as f:
    f.write(f"{n} {len(A)}\n")
    [f.write(f"{i} {j}\n") for i, j in sorted(A)]
ok = (
    P == R
    and n == 418
    and len(A) == 2072 == len(E) == hm
    and hn == n
    and A == Eset == A2 == B
    and not zero
    and len(c) == n
    and len(set(c)) <= 5
    and all(c[i] != c[j] for i, j in A)
)
if not ok:
    sys.exit("FAILURE")
print("ALL OK")
