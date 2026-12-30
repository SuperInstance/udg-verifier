from pathlib import Path
import json, itertools, collections, cmath

if not __debug__:
    raise RuntimeError("enable assertions")
base = Path(__file__).resolve().parent
D = base.parent / "data"
P = json.loads((D / "points.json").read_text())["points"]
assert len(P) == len(set(map(tuple, P))) == 418 and all(
    len(p) == 12 and all(type(x) == int for x in p) for p in P
)


# ζ^k indexed by k mod 3 and mod 7. Row and column sums vanish
# as cyclotomic relations. Remaining 2*6 coordinates are independent.
def reduce(a):
    return tuple(
        a[(7 * i + 15 * j) % 21] - a[(14 + 15 * j) % 21] - a[(7 * i + 90) % 21] + a[20]
        for i in range(2)
        for j in range(6)
    )


for p in P:
    a = p + [0] * 9
    assert all(x % 7 == 0 for x in reduce([v - a[i - 3] for i, v in enumerate(a)]))
V = range(418)
E = []
A = [set() for _ in V]
U = set()
z = cmath.exp(2j * cmath.pi / 21)
Z = [sum(v * z**k for k, v in enumerate(p)) / 7 for p in P]
gap = (100,)
for i, j in itertools.combinations(V, 2):
    d = tuple(x - y for x, y in zip(P[i], P[j]))
    r = [-49] + [0] * 20
    for k, x in enumerate(d):
        if x:
            for l, y in enumerate(d):
                r[k - l] += x * y
    if any(reduce(r)):
        gap = min(gap, (abs(abs(Z[i] - Z[j]) - 1), i, j))
        continue
    E.append((i, j))
    A[i].add(j)
    A[j].add(i)
    U.update([d, tuple(-x for x in d)])
s = f"418 {len(E)}\n" + "".join(f"{i} {j}\n" for i, j in E)
assert s.encode() == (D / "edges.txt").read_bytes()
assert len(E) == 2072 and len(U) == 110
print(len(E), len(U), gap)


def bad(c):
    return [(i, j) for i, j in E if c[i] == c[j]]


c = (D / "coloring5.txt").read_text().split()
assert len(c) == 418 and set(c) == set("01234") and not bad(c)
assert [c.count(str(i)) for i in range(5)] == [89, 91, 84, 74, 80]
seen = set()
for row in (D / "criticality_table.txt").read_text().splitlines()[1:]:
    v, _, c = row.split()
    v = int(v)
    assert (
        len(c) == 418
        and c[v] == "-"
        and set(c[:v] + c[v + 1 :]) <= set("0123")
        and not bad(c)
        and v not in seen
    )
    seen.add(v)
assert seen == set(V)
W = set()
for row in (D / "edge_witness.txt").read_text().splitlines():
    i, j, c = row.split()
    e = int(i), int(j)
    assert len(c) == 418 and set(c) <= set("0123") and bad(c) == [e]
    assert e not in W
    W.add(e)
assert len(W) == 1836 and set.union(*map(set, W)) == seen
print("all witnesses passed")


def bfs(v, skip=None):
    q = [v]
    dist = {v: 0}
    for w in q:
        for u in A[w]:
            if u != skip and u not in dist:
                dist[u] = dist[w] + 1
                q.append(u)
    assert len(q) == 418 - (skip != None)
    return max(dist.values())


assert max(map(bfs, V)) == 5
for v in V:
    bfs(int(v == 0), v)
S = set(V)
deg = 0
while S:
    k, v = min((len(A[v] & S), v) for v in S)
    deg = max(deg, k)
    S.remove(v)
assert (min(map(len, A)), max(map(len, A)), deg) == (5, 26, 6)
R = [(u, v, *sorted(A[u] & A[v])) for u, v in E if len(A[u] & A[v]) >= 2]
assert all(len(r) == 4 and r[2] not in A[r[3]] for r in R)
assert (
    sum(len(A[u] & A[v]) for u, v in E) // 3,
    len(R),
    sum(len(A[u] & A[v]) == 2 for u, v in itertools.combinations(V, 2)) // 2,
) == (462, 18, 2153)
for r, t in itertools.combinations(R, 2):
    if len(set(r + t)) == 7 and set(r[2:]) & set(t[2:]):
        a, b = set(r[2:]) ^ set(t[2:])
        assert a not in A[b]
C = [0] * 418
for _ in range(10):
    ix = {}
    C = [ix.setdefault((C[v], tuple(sorted(C[w] for w in A[v]))), len(ix)) for v in V]
    if len(ix) == 418:
        break
assert len(ix) == 418
print("discrete refinement")
