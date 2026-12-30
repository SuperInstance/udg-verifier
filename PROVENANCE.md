# PROVENANCE — fetched sources, HTTP outcomes, licence statements

Discipline (bvh-canon fixtures pattern): the reference data is **fetched, never
vendored**. `references/` is gitignored; `tools/fetch_reference.py` re-fetches
and re-verifies every digest; `references/PROVENANCE.json` (written by the
tool, 2026-12-30) records every HTTP outcome. The crate pins the three data
files it consumes against the publisher's SHA256SUMS **before** verifying
anything (tests/golden_g418.rs).

Fetch date: 2026-12-30. User agent: `udg-verifier-lane/0.1 (research fetch)`.

## Fetch / verdict outcome table

| # | source | URL | HTTP outcome | sha256 / bytes | role |
|---|---|---|---|---|---|
| 1 | Banerjee paper landing | https://hexagonmath.org/abs/2612.11008v1 | 200 | 46,958 B | licence evidence (CC0 1.0); author comment -> GitHub release archive |
| 2 | Banerjee paper PDF | https://hexagonmath.org/pdf/2612.11008v1 | 200 application/pdf | edaafc88772481546a026cbc99e3ebf925ec4a683258cbdf6579cd239bd2189f / 292,462 B | the published certificate claims |
| 3 | paper source zip | https://hexagonmath.org/src/2612.11008v1 | 200 application/zip | 0877115f761b278379c714b6419e577a59056423f85d6e4f18545a219922c2a0 / 14,485 B (main.tex 14,355 B) | main.tex line 238: "Download the G418 verification archive (v1.0)" -> row 6 |
| 4 | source files listing | https://hexagonmath.org/src/2612.11008v1/files | 200 | 17,090 B | main.tex downloadable; graph.pdf "raw download withheld by file policy" |
| 5 | GitHub repo | https://github.com/manyu90/unit-distance-418 | 200 (gh api; created 2026-12-29) | license field: **null** | archive host named by the paper |
| 6 | G418 verification archive v1.0 | https://github.com/manyu90/unit-distance-418/releases/download/v1.0/G418-v1.0.zip | 200 | ee0c4f3a74a24f8ec29dd50a22a819052536807bca97b157125afe937f4b334c / 768,792 B | coordinates + edges + colorings + certificates + verifiers |
| 7 | publisher checksum asset | .../releases/download/v1.0/G418-v1.0.zip.sha256 | 200 | 80 B | pin for row 6 — **matches the fetched bytes exactly** |
| 8 | repo SHA256SUMS | github.com/manyu90/unit-distance-418 (tag v1.0) | 200 | 25 files pinned | the 5 consumed files verified: points.json cb7125fd..., edges.txt e55cee82..., coloring5.txt 180dc99f..., cert.txt 9779282e..., raw.json 26da3d4c... — **all match** |
| 9 | MathWorld Banerjee Graph | https://mathworld.wolfram.com/BanerjeeGraph.html | 200 | 59,265 B | state of the art: 418 vertices, 2072 edges, chi=5, vertex-critical, zeta_21 |
| 10 | MathWorld Hadwiger-Nelson | https://mathworld.wolfram.com/Hadwiger-NelsonProblem.html | 200 | 97,426 B | state of the art 5 <= chi <= 7 |
| 11 | Wikipedia Hadwiger-Nelson | https://en.wikipedia.org/wiki/Hadwiger%E2%80%93Nelson_problem | 200 | 180,004 B | state of the art; OpenAI chi>=6 listed as contested |
| 12 | Heule-Przybocki 449 | https://arxiv.org/abs/2611.28518 | 200 | 38,360 B | predecessor construction |
| 13 | Wicoff 439 paper | https://hexagonmath.org/pdf/2612.09079v2 | 200 application/pdf | 33dac98e... / 368,028 B | predecessor record (439 points, 2103 unit pairs) |
| 14 | Wikipedia Golomb graph | https://en.wikipedia.org/wiki/Golomb_graph | 200 | 88,190 B | 10 vertices, 18 edges, chi=4, coordinates in Q[sqrt(33)] — **no explicit coordinates given** |
| 15 | Wikipedia Moser spindle | https://en.wikipedia.org/wiki/Moser_spindle | 200 | 128,331 B | construction: two 60/120 rhombi sharing an acute vertex; 11 edges = 8 sides + 2 short diagonals + 1 join |
| 16 | MathWorld Moser Spindle | https://mathworld.wolfram.com/MoserSpindle.html | 200 | 92,082 B | chi=4 (Read and Wilson 1998 p.187) — no explicit coordinates given |
| 17 | Pegg "Moser Spindles, Golomb Graphs and Root 33" | https://demonstrations.wolfram.com/MoserSpindlesGolombGraphsAndRoot33/ | **503 "Scheduled Upgrade"** (JS-gated app); web.archive.org snapshot returns the JS shell only | — | **fetch gap**: the one source likely naming Golomb/Moser coordinates could not be read |
| 18 | kernel dependency | https://crates.io/api/v1/crates/cyclotomic-exact | 200 | 4,194 B | cyclotomic-exact 0.1.0 exists — the by-version dependency resolves |

## Licence / permission statements (edge list vs coordinates)

- **The paper (hexagon:2612.11008v1) is CC0 1.0** — explicit on its landing
  page under "Identifiers and rights" ("License CC0 1.0",
  https://creativecommons.org/publicdomain/zero/1.0/). This covers the paper
  text and the construction it describes (the coordinate scheme, the edge
  list as a mathematical object, the claims).
- **The GitHub repository and its release archive carry NO licence
  statement.** The license API returns 404 (no LICENSE file); the README and
  the archive files are silent. There is therefore **no explicit
  redistribution grant for the archive bytes themselves** (points.json,
  edges.txt, cert.txt, ...). Handling, stated plainly: the verifier does not
  redistribute them — it fetches + digest-pins them (rows 6-8) and the crate
  tracks nothing from them. If you want to mirror the archive, ask the author
  (the paper lists abhimanyusid@gmail.com).
- MathWorld / Wikipedia / arXiv pages: consulted for state of the art and
  construction descriptions only; nothing from them is redistributed.
- This lane's synthetic fixtures (`tests/fixtures/synthetic/`) are ours
  (house-written, no third-party licence): the Moser-spindle coordinates were
  derived and pinned in this lane (see README), the Golomb graph is NOT
  shipped because its coordinates could not be fetched (row 17).

## The published certificate claims reproduced (tests/golden_g418.rs)

Exactly as the authors state them (paper sections 2-3, Table 1):

1. 418 vertices, coordinates p_i = (1/7) * sum_{k=0}^{11} a_ik zeta^k,
   zeta = e^{2 pi i/21}, distinct rows -> distinct points. **Reproduced.**
2. Of C(418,2) = 87,153 pairs, exactly 2,072 pass the exact test
   (D(x)D(x^20) = 49 mod Phi_21 — this crate routes it as
   d * sigma_{-1}(d) = 1 via cyclotomic-exact). **Reproduced: 2,072.**
3. "The resulting sorted list agrees byte for byte with data/edges.txt."
   **Reproduced: byte-identical** (rendered sorted unit-pair list == file
   body; digest dbc1d8cf26c94a1c2b1e14cc666b21214b78987c45bbffc7e519cf8530a02144).
4. The five-coloring has class sizes 89, 91, 84, 74, 80 and every edge is
   bichromatic. **Reproduced** (upper-bound witness on chi for this graph —
   never a claim about chi of the plane).
5. Vertex distinctness (no coincident vertices): **verified exactly**,
   87,153/87,153 pairs at nonzero exact distance.

NOT reproduced (out of scope, stated plainly): the branching certificate
(data/cert.txt) 4-color exclusion and the SAT/DRAT machinery are the
authors' tools' job (verify.sh / replay.cpp); this verifier checks geometry
only, and makes no chromatic-number claim beyond the coloring witness.

## Moser-spindle fixture derivation (lane's own, documented)

The Wikipedia construction (two 60/120 rhombi sharing an acute-angled
vertex, the remaining acute-angled vertices at unit distance) forces the
join angle cos(theta) = 5/6, hence sin(theta) = sqrt(11)/6: the coordinates
live in Q(sqrt(3), sqrt(11)) — where sqrt(33) = sqrt(3)*sqrt(11) appears
(the "Root 33" of Pegg's title). sqrt(11) is expressed exactly in
Q(zeta_132) via the Gauss sum g_11 = sum_k zeta_11^{k^2} = i*sqrt(11)
(p = 11 = 3 mod 4): sqrt(11) = -sum_{k=0}^{10} zeta_132^{(33 + 12k^2) mod 132}.
The 7 coordinate vectors are pinned in tests/fixtures/synthetic/moser_spindle.json
(sha256 0ed81157ac4c37b5e02e523cca5bef069a56e8fc3db083ccaac7fa2ffdd14c52);
they were cross-checked against the float construction to 1.1e-16, and the
exact kernel is the arbiter: 11 unit pairs == the declared edge set
(tests/props.rs::synthetic_suite_is_faithful).
