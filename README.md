# udg-verifier

Exact unit-distance-graph verification on cyclotomic coordinates — the
second artifact of the order `cyclotomic-exact -> udg-verifier` (see
`.research-cache/clay-ns/qwen2/FAMILIES.md` section 1). The lane's play is
**verification, not discovery**: the product is the faithful reproduction of
published certificates, drift-free, independent of the authors' code and of
any SAT-solver trust.

## What this crate verifies

Given vertices as exact elements of Q(zeta_n) (integer coefficient vectors
over an integer denominator — the G418 format: 12 integers per point over
sevenths, zeta = e^{2 pi i/21}) and a declared edge list:

- **Per-edge unit distance, exactly.** Every declared edge (u, v) is decided
  by `cyclotomic-exact`'s norm-to-real-subfield route: |p_u - p_v| = 1 iff
  d * sigma_{-1}(d) = 1 with d = p_u - p_v. No tolerance, no floating point,
  no drift. An `IntervalOnly` verdict (i128 overflow in the exact route) is
  never accepted — it is reported undecided, with the proven enclosure.
- **Violation certificates.** A non-unit edge is reported with the exact
  |p_u - p_v|^2 real-subfield element and the exact difference d — a
  certificate, not a boolean.
- **Vertex distinctness, exactly.** Every pair is tested for |p_u - p_v| > 0
  (exact distance zero = coincident vertices = rejection).
- **Faithful re-derivation (optional mode).** All C(n,2) pairs are tested
  pairwise; the sorted unit-pair list is rendered for byte comparison with a
  published edge list. This is the faithfulness claim of the record graphs:
  not "these edges are unit" but "EXACTLY these pairs are unit".
- **Non-edge sanity subset (DATA only).** A seeded sample of non-edges is
  reported with their exact squared distances (and proven rational
  enclosures) — data for eyeballing, never a claim about chi.
- **Coloring witness.** A supplied coloring is checked edge-by-edge: class
  sizes and "every edge bichromatic". This is an UPPER bound witness
  (chi <= k for this graph), nothing more.
- **Byte-stable, digest-pinned reports.** The report is a pure function of
  the verdict data — no timestamps — and its SHA-256 digest is pinned in a
  MAV2 manifest (`manifest-audit-verifier` 0.1.1 grammar; `generated_ms`
  deliberately omitted so reruns are byte-identical).

## What this crate explicitly does NOT do

- **No chromatic-number claims.** Not "chi = 5", not "chi >= 6", not about
  chi(R^2) at all. The coloring check is a witness for the given graph; the
  4-color exclusion (branching certificate, DRAT, SAT) is the authors' tools'
  job and is out of scope here.
- **No discovery, no search.** This crate does not hunt for smaller graphs,
  does not construct colorings, does not refute 4-colorability.
- **No tolerance-based verification anywhere.** The float-free policy is the
  point: the estate's f64+epsilon tools are explicitly not the substrate.
- **No vendored third-party data.** The G418 archive is fetched and
  digest-pinned (PROVENANCE.md), never redistributed — the GitHub archive
  carries no licence statement (the paper itself is CC0 1.0).

## Reproduction of published certificates (the product)

The golden test (tests/golden_g418.rs) reproduces Banerjee's G418 claims
exactly as the authors state them (hexagon:2612.11008v1, 28 Dec 2026;
verification archive v1.0, github.com/manyu90/unit-distance-418):

- 418 vertices in Q(zeta_21) over sevenths;
- C(418,2) = 87,153 pairs tested by exact arithmetic -> **exactly 2,072
  unit pairs**;
- the sorted unit-pair list **byte-identical** with the published edges.txt;
- coloring class sizes 89, 91, 84, 74, 80, every edge bichromatic;
- no coincident vertices (87,153/87,153 pairs at exact nonzero distance).

Full fetch outcomes, licence statements, and the citation table:
**PROVENANCE.md**. Machine-readable record: `references/PROVENANCE.json`
(written by `tools/fetch_reference.py`; `references/` is gitignored).

## Example

Library:

```rust
use udg_verifier::input::UdgInput;
use udg_verifier::verify::{verify, VerifyOptions, VerdictKind};

let input = UdgInput {
    n: 21,                 // Q(zeta_21)
    denominator: 7,        // G418 coordinates are over sevenths
    points: vec![/* 418 rows of 12 integers */],
    edges: vec![/* 2,072 (u, v) pairs, u < v */],
};
let report = verify(&input, &VerifyOptions::default(), true).unwrap();
assert_eq!(report.verdict, VerdictKind::AllUnitDistance);
assert_eq!(report.faithful.unwrap().unit_pairs, 2_072);
```

CLI (writes the byte-stable report + MAV2 manifest):

```sh
cargo run --release --bin udg_verify -- \
    references/g418-v1.0/G418/data/points.json \
    references/g418-v1.0/G418/data/edges.txt \
    --n 21 --denominator 7 --faithful --samples 16 --out out/
# verdict: AllUnitDistance; edges: 2072/2072 unit-exact
```

## Synthetic suite (independent of any fetched data)

tests/fixtures/synthetic/: the **Moser spindle** (7 vertices, 11 edges,
Q(zeta_132) — two 60/120 rhombi sharing an acute vertex per the Wikipedia
construction; the join angle cos = 5/6 brings in sqrt(11), expressed exactly
via the Gauss sum g_11 = i sqrt(11); derivation documented in PROVENANCE.md),
plus the **wheel W_6** and the **60/120 rhombus** in Q(zeta_12). Every
fixture's faithfulness is arbitrated by this crate's own exact kernel:
declared edges == the pairwise unit-pair set, byte for byte. The **Golomb
graph is deliberately NOT shipped**: its coordinates could not be fetched
(Wolfram Demonstrations 503/JS-gated; Wikipedia/MathWorld give the graph
parameters and the field Q[sqrt(33)] but no coordinates) — the lane's
negative result, documented in PROVENANCE.md row 17.

## Property tests (fixed seeds)

- **10^5 seeded single-coefficient mutations** (seed 0x0D6A5, splitmix64)
  across the three synthetic graphs: every mutated input must be REJECTED
  (violation with exact certificate, or coincident vertices) — the test
  panics on the first false accept. Measured: 100,000/100,000 rejected,
  0 false accepts (RESULTS.md).
- **Determinism**: double-run byte-identical reports, digests, MAV2
  manifests, and non-edge samples.
- **Negative controls**: a planted non-edge (the rhombus long diagonal,
  squared distance exactly 3) and a planted coincident pair are both caught
  with exact certificates.

## House gates

`#![forbid(unsafe_code)]`; zero dependencies beyond `cyclotomic-exact`
(our kernel crate, by version — `cyclotomic-exact = "0.1.0"`, the single
declared dependency); `cargo clippy --all-targets -- -D warnings`;
`cargo fmt --check`; MSRV 1.70 verified with `cargo +1.70.0 test`;
debug + release test runs green. SHA-256 is hand-written (FIPS 180-4, NIST
vectors + coreutils block-boundary checks) — the zero-deps gate excludes a
hashing crate, the same deliberate choice cyclotomic-exact made for its
interval core.

## Known limits (v0.1, stated plainly)

- The faithful re-derivation is O(n^2) exact decisions; fine for the record
  graphs (87,153 pairs in ~0.2 s at n=21) but it does not scale to the
  20,425-vertex de Grey graph without work.
- `IntervalOnly` edges are reported, never guessed; at G418's coefficient
  sizes no edge hits that path (measured: 0 undecided).
- The points.json parser reads the authors' file shape, not general JSON.
- MAV2 emission covers `provides` records for this crate's artifacts; the
  kernel dependency is pinned by version in Cargo.toml, not as a `requires`
  edge (no local artifact to pin).

## License

MIT OR Apache-2.0 — see [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).
