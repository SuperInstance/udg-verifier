# RESULTS — udg-verifier v0.1.0

Date: 2026-12-30. Lane: Hadwiger-Nelson program, second artifact of the order
`cyclotomic-exact -> udg-verifier` (`.research-cache/clay-ns/qwen2/FAMILIES.md`
section 1). Scope lived entirely under `breakthroughs/rnd/udg-verifier/`.
The 2026-12-30 build record set `publish = false` in Cargo.toml; no git
remotes were touched; no /tmp usage. The crate was later published to
crates.io as 0.1.0 and 0.1.1.

## Asked vs measured

| # | Asked | Measured | Status |
|---|---|---|---|
| 1 | Fetch the G418 source per FAMILIES.md citations; record every HTTP outcome + licence statements for edge list vs coordinates; fetch-not-vendor discipline | 18 sources probed/recorded (PROVENANCE.md + references/PROVENANCE.json): paper PDF 200 (CC0 1.0), source zip 200, GitHub release zip 200 with publisher-pinned sha256 match, repo license API **404 (no licence statement — gap recorded)**, Wolfram demo **503 (gap recorded)**, 12 reference pages 200. Verifier vendors nothing; tools/fetch_reference.py re-fetches + re-verifies | done |
| 2 | Verifier: (coords in cyclotomic form, edge list, n); per-edge \|p_u-p_v\|^2 == 1 exactly via cyclotomic-exact; verdict report with violation #i + exact difference certificate; vertex distinctness (exact > 0); non-edge sanity subset as DATA; digest-pinned byte-stable MAV2-friendly report | src/verify.rs + src/report.rs + src/mav.rs + src/bin/udg_verify.rs: all of it; IntervalOnly never accepted (typed undecided + enclosure); report has no timestamps; MAV2 manifest pins the report digest; CLI exit 0/1/2 | done |
| 3 | Golden test reproducing the published certificate EXACTLY as the authors state it; else synthetic fallback | Fetch succeeded — no fallback needed for the golden: tests/golden_g418.rs reproduces 418 vertices, C(418,2)=87,153 pairs -> exactly 2,072 unit pairs, sorted list byte-identical with edges.txt, coloring 89/91/84/74/80 all-bichromatic, 0 coincident. Synthetic suite ALSO built (independent): Moser spindle + wheel W_6 + rhombus, all exact; Golomb graph NOT shipped (coordinates un-fetchable — documented negative result) | done |
| 4 | Property tests: 10^5 seeded mutations must violate with exact difference, zero false accepts; determinism double-run byte-identical; fixed seeds; house gates | 100,000/100,000 rejected (100,000 edge-violations with certificates, 0 coincident, 0 undecided, **0 false accepts**, 7.5 s); determinism byte-identical (reports, digests, MAV2, samples); seeds 0x0D6A5 / 0x5EED123 / 0xDC1C107 fixed | done |
| 5 | README (house voice: verifies / does NOT verify / reproduction as product) + RESULTS.md asked-vs-measured + citation table | README.md + this file + PROVENANCE.md (fetch table + licence statements + citation table) | done |
| gates | forbid unsafe; zero deps beyond cyclotomic-exact by version; clippy -D warnings; fmt; MSRV 1.70 | all green (below) | done |

## Gate outputs (2026-12-30)

```
cargo test                    -> 3 lib + 2 golden + 8 property tests: 13 passed, 0 failed
cargo test --release          -> 13 passed, 0 failed
cargo +1.70.0 test            -> 13 passed, 0 failed   (MSRV count: 13)
cargo clippy --all-targets -- -D warnings -> clean
cargo fmt --check             -> clean
#![forbid(unsafe_code)]       -> in src/lib.rs; grep unsafe: none
[dependencies]                -> cyclotomic-exact = "0.1.0" ONLY (by version, crates.io; resolves)
edition 2021, rust-version 1.70 -> set in Cargo.toml; verified above
publish = false               -> set on the 2026-12-30 build record; later published as 0.1.0 and 0.1.1
CLI end-to-end on G418        -> verdict ALL-UNIT-DISTANCE, 2072/2072 unit-exact,
                                 report sha256 ca87ee2e9ee88f15231eb414ac59c67020069bf25df6693d0e4cba71d85b39c7,
                                 MAV2 manifest pin == sha256sum of the written report file
```

## Golden verdict (the product, reproduced)

Banerjee G418 (hexagon:2612.11008v1 + verification archive v1.0), claims as
the authors state them:

| claim | authors' value | this verifier | match |
|---|---|---|---|
| vertices | 418 | 418 | yes |
| field | Q(zeta_21), sevenths | Q(zeta_21), denominator 7 | yes |
| pairs tested | C(418,2) = 87,153 | 87,153 | yes |
| unit pairs | 2,072 | 2,072 | yes |
| sorted list vs edges.txt | byte for byte | byte-identical (list sha256 dbc1d8cf26c94a1c2b1e14cc666b21214b78987c45bbffc7e519cf8530a02144) | yes |
| coloring sizes | 89, 91, 84, 74, 80 | 89, 91, 84, 74, 80 | yes |
| edges bichromatic | all | all (0 monochromatic) | yes |
| coincident vertices | none | 0 | yes |
| undecided edges | — | 0 | exact route sufficed |

Not reproduced (out of scope, stated): the branching certificate's 4-color
exclusion and the SAT machinery — the authors' verify.sh/replay.cpp own
those; this crate checks geometry only and claims no chi.

## Property-test measurements (fixed seeds)

| property | measured |
|---|---|
| 10^5 seeded single-coefficient mutations (seed 0x0D6A5, round-robin over Moser n=132 / wheel n=12 / rhombus n=12) | 100,000 total: 100,000 edge-violations with exact difference certificates, 0 coincident, 0 undecided, **0 false accepts** (7.5 s, test profile opt-level 2) |
| synthetic suite faithfulness (exact kernel arbiter) | Moser: 11/11 unit pairs == declared edges; wheel: 12/12; rhombus: 5/5; re-derivations byte-identical with declared lists |
| determinism | double-run reports/digests/MAV2/samples byte-identical |
| planted non-edge (rhombus long diagonal) | caught; certificate shows \|p_C - p_D\|^2 = 3 exactly |
| planted coincident pair | caught; pair (0,3) named |
| pair-index sampling | 38 field sizes x 50 samples: all valid, unique, u < v |
| SHA-256 | NIST vectors + coreutils block-boundary vectors (63/64/65/136 B) |
| MAV2 grammar | bad digest length/uppercase, unsafe paths (.., absolute, space, newline), bad subject: all rejected |

## Findings (8)

1. **The hand-rolled parser sign bug was caught only by the byte-exact
   golden**: parse_i128 initially dropped '-' (negative coefficients became
   positive), yielding a 357-unit-pair graph instead of 2,072 — a whole-graph
   wrong answer that no small-input unit test would flag. The published
   certificate comparison is the real gate; that is why it is the product.
2. **The O(n^2) exact route is cheap at record-graph scale**: 87,153 exact
   unit-distance decisions + 2,072 edge checks + distinctness in ~0.2 s at
   n=21 (opt-level 2). Faithfulness needs no sampling and no trust in the
   authors' edge file.
3. **The Moser spindle's join geometry forces cos(theta) = 5/6** (sin =
   sqrt(11)/6): the classical two-rhombi construction lives in
   Q(sqrt(3), sqrt(11)), not Q(sqrt(3)) alone — sqrt(33) = sqrt(3)*sqrt(11)
   appears (Pegg's "Root 33"). sqrt(11) was expressed exactly in Q(zeta_132)
   via the Gauss sum g_11 = i*sqrt(11) (p = 11 = 3 mod 4), cross-checked to
   1.1e-16 against floats before pinning.
4. **A brute-force over rigid motions (shared vertex x rotation/reflection)
   found NO two-rhombi configuration with exactly one cross unit pair under
   the wrong vertex-role reading** — the shared vertex is an ACUTE vertex and
   the join edge connects the remaining acute vertices (both at distance
   sqrt(3) from the shared vertex). Deriving the structure before computing
   it matters; the exact kernel then arbitrates faithfulness independently of
   any literature.
5. **The Golomb graph's coordinates are not fetchable in this environment**
   (Wolfram Demonstrations 503 "Scheduled Upgrade", JS-gated; archive.org
   returns the JS shell; Wikipedia/MathWorld give parameters — 10 vertices,
   18 edges, chi=4, Q[sqrt(33)] — but no coordinates). Honest negative
   result: the suite ships Moser + wheel + rhombus instead; no graph is
   shipped under a name whose embedding was not verified.
6. **Licence asymmetry recorded, not hidden**: the paper is CC0 1.0; the
   GitHub repository/archive carrying the actual data bytes has NO licence
   statement (license API 404, README silent). The fetch + digest-pin,
   never-vendor discipline (references/ gitignored; publisher SHA256SUMS
   checked before verification) makes the verifier's output reproducible
   without redistributing anything.
7. **IntervalOnly is dormant at G418's coefficient sizes** (0 undecided over
   89,225 exact decisions) — the honest "not decided at this precision" path
   exists and is typed, but the record graph never needs it; the i128 exact
   route covers the whole faithful re-derivation.
8. **Byte-stability is a MAV2 feature here, not a detail**: omitting
   generated_ms makes reruns byte-identical (manifest pin ca87ee2e... ==
   sha256sum of the written report); sampled non-edges render as canonical
   cyclotomic elements (coeffs=[...]/den) with the kernel's strict interval
   enclosures as DATA (e.g. non-edge (121,228): enclosure width ~1.7e-15) —
   data for eyeballing, never a chi claim. cyclotomic-exact 0.1.0 resolved
   from crates.io by version with zero path dependencies, and n=132
   (degree-40 Phi_132) works within v0.1's checked arithmetic — the kernel's
   "modest n" honesty held at 132.

## 0.1.2 packaging addendum (2027-01-01)

Packaging and metadata only. `src/`, `tests/`, and `README.md` are
byte-identical to published 0.1.1. PRE-REGISTRATION sha256
`214cdcbf5e7caaaa538bd976e55e06f99202ce807189580b8ad873421f67a5f6`.
No new kills. Nothing published in that packaging session. Subsequently published on crates.io (max 0.1.2 at this prose correction).

- Added `LICENSE-MIT` and `LICENSE-APACHE`.
- Added `homepage = "https://crates.io/crates/udg-verifier"`.
- Added `documentation = "https://docs.rs/udg-verifier"`.
- Version 0.1.1 -> 0.1.2. `cyclotomic-exact` stays 0.1.0.
- The two `publish = false` lines above now record the 2026-12-30 build
  history and the later crates.io publication of 0.1.0 and 0.1.1.

Re-measured gates [measured]:

| gate | result |
|---|---|
| published 0.1.1 `cargo test --locked` stable | 13/13 (3 lib + 2 golden + 8 property) |
| published 0.1.1 `cargo +1.70.0 test --locked` | 13/13 |
| candidate 0.1.2 `cargo test --locked` stable | 13/13 |
| candidate 0.1.2 `cargo +1.70.0 test --locked` | 13/13 |
| candidate clippy 1.101 `--all-targets -- -D warnings` | clean |
| candidate `cargo fmt --check` | clean |

Golden report sha256 stayed
`ca87ee2e9ee88f15231eb414ac59c67020069bf25df6693d0e4cba71d85b39c7`.
The report renderer and CLI still print `udg-verifier@0.1.0`; those bytes
are pinned by the golden and were not changed. README rust fence is not
included by `lib.rs`; that doctest gap stays [design]. crates.io reverse
dependencies: 0/0 at the freeze fetch.

