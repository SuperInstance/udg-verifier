#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! udg-verifier — exact unit-distance-graph verification on cyclotomic
//! coordinates. Second artifact of the order `cyclotomic-exact ->
//! udg-verifier` (see `.research-cache/clay-ns/qwen2/FAMILIES.md` section 1).
//!
//! **What it verifies.** Given vertices as exact elements of Q(zeta_n)
//! (integer coefficient vectors over an integer denominator) and a declared
//! edge list, it decides per edge whether `|p_u - p_v| = 1` EXACTLY, via
//! `cyclotomic-exact`'s norm-to-real-subfield route (`d * sigma_{-1}(d) =
//! 1`). No tolerance, no floating point, no drift. It also checks vertex
//! distinctness (exact distance > 0 for every pair), can re-derive ALL unit
//! pairs pairwise (the faithful-UDG claim of the record graphs), samples
//! non-edges and reports their exact squared distances as DATA, and renders
//! a byte-stable, digest-pinned verdict report with a MAV2 manifest.
//!
//! **What it does NOT do.** No chromatic-number claims of any kind: the
//! coloring check is an upper-bound witness (chi <= k for the given graph),
//! never a claim about chi(R^2) or about 4-colorability. No discovery, no
//! search, no certificate refutation checking (the branching/SAT
//! certificates are the authors' tools' job). The product is the faithful
//! reproduction of published certificates — e.g. G418's 2,072 unit pairs
//! out of C(418,2) = 87,153 pairs, byte-identical with the published
//! edges.txt.
//!
//! Zero dependencies beyond `cyclotomic-exact` (our kernel crate, by
//! version). `forbid(unsafe_code)`; MSRV 1.70.

extern crate alloc;

pub mod input;
pub mod mav;
pub mod report;
pub mod sha256;
pub mod verify;
