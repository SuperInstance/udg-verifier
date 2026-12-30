if not __debug__:
    raise RuntimeError("Run without -O or PYTHONOPTIMIZE")
import itertools


def q(x, y):
    return x * x + y * y - x * y


def sub(a, b):
    return a[0] - b[0], a[1] - b[1]


def corr(b, k):
    x = y = 0
    for i, (a, c) in enumerate(b):
        d, e = b[i - k]
        x += a * (d - e) + c * e
        y += c * d - a * e
    return x, y


digits = [v for v in itertools.product(range(-2, 3), repeat=2) if q(*v) <= 4]
U = []


def rec(b, s):
    if len(b) == 7:
        if s != 14:
            return
        co = [corr(b, k) for k in range(7)]
        if all(
            sub(co[i], co[3]) == (x, 0) for i, x in enumerate([2, -1, 0, 0, 0, 0, -1])
        ):
            U.append(b)
        return
    for v in digits:
        r = s + sum(q(*sub(v, w)) for w in b)
        if r <= 14:
            rec(b + [v], r)


rec([(0, 0)], 0)
print("units", len(U))


def residue(b, t):
    return sum(x + t * y for x, y in b) % 7


from collections import Counter

print(Counter((residue(b, 2) == 0, residue(b, 4) == 0) for b in U))
for t in (2, 4):
    B = [b for b in U if residue(b, t) == 0]
    vec = [sum((v % 2) << i for i, v in enumerate(sum(b[1:], ()))) for b in B]
    masks = [
        sum((((i & v).bit_count() + 1) % 2) << j for j, v in enumerate(vec))
        for i in range(4096)
    ]
    pairs = [
        (i, j)
        for i, x in enumerate(masks)
        for j, y in enumerate(masks)
        if i < j and not x & y
    ]
    print(t, len(B), len(pairs) * 2, len(pairs) // 3, pairs[:1])
    assert len(U) == 126 and len(B) == 84 and len(pairs) == 126
    assert len({tuple(sorted([i, j, i ^ j])) for i, j in pairs}) == 42


# Coordinates for the two parities printed in the paper.
def bits(b):
    return sum((v % 2) << i for i, v in enumerate(sum(b[1:], ())))


assert all(
    any((bits(b) & m).bit_count() % 2 for m in (285, 550))
    for b in U
    if residue(b, 2) == 0
)
from collections import Counter
import json
from pathlib import Path

P = json.loads((Path(__file__).resolve().parents[1] / "data/points.json").read_text())[
    "points"
]
E = [
    tuple(map(int, l.split()))
    for l in open(Path(__file__).resolve().parents[1] / "data/edges.txt").readlines()[
        1:
    ]
]


def point_residue(p):
    # z = w t^5. Divide (1-t) times numerator by 7 in the power basis.
    a = list(p) + [0] * 9
    r = [v - a[i - 3] for i, v in enumerate(a)]
    for i in range(20, 11, -1):
        for j, k in enumerate([1, -1, 0, 1, -1, 0, 1, 0, -1, 1, 0, -1, 1]):
            r[i - 12 + j] -= r[i] * k
    assert all(v % 7 == 0 for v in r)
    return sum((x // 7) * 2**i for i, x in enumerate(r)) % 7


R = list(map(point_residue, P))
print(Counter(R))

assert Counter(R) == {0: 411, 6: 3, 4: 3, 3: 1}
assert sum(R[i] != R[j] for i, j in E) == 32
print("Proposition 2 and coset counts verified.")
