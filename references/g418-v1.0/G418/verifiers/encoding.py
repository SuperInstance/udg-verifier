if not __debug__:
    raise RuntimeError("Run without -O or PYTHONOPTIMIZE")
from pathlib import Path

D = Path("cubes")
E = {tuple(map(int, l.split())) for l in open("exact.txt").readlines()[1:]}
from itertools import combinations

T = (127, 307, 384)
assert set(combinations(T, 2)) <= E


def read(f):
    with (D / (f + ".cnf")).open("rb") as h:
        first = h.readline()
        if first.startswith(b"c "):
            first = h.readline()
        a, b, n, m = first.split()
        assert (a, b, n) == (b"p", b"cnf", b"1672")
        return int(m), h.read()


M, B = read("base")


def clauses(data):
    for line in data.splitlines():
        *l, z = map(int, line.split())
        assert z == 0 and all(1 <= abs(i) <= 1672 for i in l)
        yield tuple(sorted(l))


expected = set()
for i in range(418):
    v = range(4 * i + 1, 4 * i + 5)
    expected.add(tuple(v))
    expected.update((-y, -x) for x, y in combinations(v, 2))
for i, j in E:
    for c in range(1, 5):
        expected.add((-4 * j - c, -4 * i - c))
expected.update((4 * t + c,) for c, t in enumerate(T, 1))
assert M == len(expected) == len(B.splitlines()) and set(clauses(B)) == expected
neg = set()
for i in range(4096):
    m, b = read(f"c{i}")
    assert b.startswith(B)
    units = list(clauses(b[len(B) :]))
    assert m == M + len(units) and all(len(t) == 1 for t in units)
    neg.add(tuple(sorted(-x for (x,) in units)))
m, b = read("cover")
assert (
    b.startswith(B)
    and m == M + len(neg) == M + 4096
    and set(clauses(b[len(B) :])) == neg
    and len(b[len(B) :].splitlines()) == 4096
)
print("All 11217 base clauses, 4096 extensions and 4096 negations match.")
