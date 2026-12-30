//! Property tests (fixed seeds, house splitmix64):
//!
//! 1. Synthetic faithful-UDG suite acceptance: Moser spindle (Q(zeta_132),
//!    sqrt(11) via the Gauss sum g_11 = i sqrt(11)), wheel W_6 and the
//!    60-120 rhombus (both Q(zeta_12)) verify as faithful UDGs: every
//!    declared edge exactly unit, no coincident vertices, and the pairwise
//!    re-derivation reproduces the declared edge list byte for byte.
//! 2. 10^5 seeded single-coefficient mutations: every mutated input must be
//!    REJECTED (violation with exact certificate, or coincident vertices) —
//!    zero false accepts. Fixed seed, deterministic stream.
//! 3. Determinism: double-run byte-identical reports, digests, MAV2
//!    manifests, and non-edge samples.
//! 4. Negative controls: a planted non-edge violation and a planted
//!    coincident pair are both caught with exact certificates.
//! 5. Supporting invariants: pair-index bijection, RNG stream determinism,
//!    MAV2 grammar rejections.

use udg_verifier::input::{parse_points_json, UdgInput};
use udg_verifier::verify::{pair_count, verify, Rng, VerdictKind, VerifyOptions};

/// Fixed seed for the mutation battery (house determinism law).
const MUT_SEED: u64 = 0x0D6A5;

fn opts(samples: usize, seed: u64) -> VerifyOptions {
    VerifyOptions {
        non_edge_samples: samples,
        non_edge_seed: seed,
        with_enclosure: samples > 0,
    }
}

/// Moser spindle fixture: 7 vertices in Q(zeta_132) over denominator 6,
/// 11 edges — the two-rhombi construction (Wikipedia: two 60/120 rhombi
/// sharing an acute vertex, the remaining acute vertices at unit distance;
/// connection angle cos = 5/6 brings in sqrt(11)). Coordinates pinned in
/// tests/fixtures/synthetic/moser_spindle.json; the exact kernel check below
/// is the arbiter of faithfulness.
fn moser_input() -> UdgInput {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/synthetic/moser_spindle.json"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let doc = parse_points_json(&text).unwrap();
    let denom = doc.denominator;
    let points = doc.points;
    UdgInput {
        n: 132,
        denominator: denom.unwrap_or(6),
        points,
        edges: vec![
            (0, 1),
            (0, 2),
            (0, 3),
            (1, 2),
            (1, 3),
            (2, 4),
            (2, 5),
            (3, 6),
            (4, 5),
            (4, 6),
            (5, 6),
        ],
    }
}

/// Wheel W_6 in Q(zeta_12): hub at 0, rim at zeta_12^{2k} (consecutive rim
/// vertices subtend 60 degrees -> chord 1; non-consecutive chords are
/// sqrt(3) and 2). 7 vertices, 12 edges.
fn wheel_input() -> UdgInput {
    let mut points = vec![vec![0i128; 12]];
    for k in 0..6 {
        let mut row = vec![0i128; 12];
        row[2 * k] = 1;
        points.push(row);
    }
    let mut edges = vec![(0u32, 1u32), (0, 2), (0, 3), (0, 4), (0, 5), (0, 6)];
    edges.push((1, 2));
    edges.push((1, 6));
    edges.push((2, 3));
    edges.push((3, 4));
    edges.push((4, 5));
    edges.push((5, 6));
    UdgInput {
        n: 12,
        denominator: 1,
        points,
        edges,
    }
}

/// The 60-120 rhombus in Q(zeta_12): O=0, B=1, C=zeta_12^2, D=zeta_12^10.
/// 4 vertices, 5 edges; the long diagonal C-D has squared distance 3.
fn rhombus_input() -> UdgInput {
    let mut o = vec![0i128; 12];
    o[0] = 0;
    let mut b = vec![0i128; 12];
    b[0] = 1;
    let mut c = vec![0i128; 12];
    c[2] = 1;
    let mut d = vec![0i128; 12];
    d[10] = 1;
    UdgInput {
        n: 12,
        denominator: 1,
        points: vec![o, b, c, d],
        edges: vec![(0, 1), (0, 2), (1, 2), (0, 3), (1, 3)],
    }
}

fn declared_rendering(edges: &[(u32, u32)]) -> String {
    let mut sorted = edges.to_vec();
    sorted.sort_unstable();
    let mut s = String::new();
    for (u, v) in sorted {
        s.push_str(&format!("{} {}\n", u, v));
    }
    s
}

#[test]
fn synthetic_suite_is_faithful() {
    for (name, input) in [
        ("moser", moser_input()),
        ("wheel", wheel_input()),
        ("rhombus", rhombus_input()),
    ] {
        let report = verify(&input, &opts(0, MUT_SEED), true).unwrap();
        assert_eq!(
            report.verdict,
            VerdictKind::AllUnitDistance,
            "{} verdict",
            name
        );
        assert!(report.violations.is_empty(), "{} violations", name);
        assert!(report.undecided.is_empty(), "{} undecided", name);
        assert!(report.coincident.is_empty(), "{} coincident", name);
        let f = report.faithful.as_ref().unwrap();
        assert_eq!(
            f.pairs_checked,
            pair_count(input.points.len() as u32),
            "{} pairs",
            name
        );
        assert_eq!(f.unit_pairs, input.edges.len(), "{} unit pairs", name);
        assert_eq!(
            f.unit_pair_rendering,
            declared_rendering(&input.edges),
            "{} re-derivation must reproduce the declared edge list",
            name
        );
    }
}

#[test]
fn mutations_never_accepted_1e5() {
    let graphs = [moser_input(), wheel_input(), rhombus_input()];
    let mut rng = Rng::new(MUT_SEED);
    let mut violated = 0usize;
    let mut coincident = 0usize;
    let mut undecided = 0usize;
    let total = 100_000usize;
    let start = std::time::Instant::now();
    for m in 0..total {
        let gi = m % graphs.len();
        let base = &graphs[gi];
        // Pick a vertex, a coefficient, and a nonzero delta in [-3, 3].
        let v = (rng.next_u64() % base.points.len() as u64) as usize;
        let j = (rng.next_u64() % base.points[v].len() as u64) as usize;
        let delta = (rng.next_u64() % 6) as i128 - 3; // -3..=2
        let delta = if delta == 0 { 3 } else { delta };
        let mut points = base.points.clone();
        points[v][j] += delta;
        let mutated = UdgInput {
            n: base.n,
            denominator: base.denominator,
            points,
            edges: base.edges.clone(),
        };
        let report = verify(&mutated, &opts(0, MUT_SEED), false).unwrap();
        match report.verdict {
            VerdictKind::AllUnitDistance => {
                // Fail fast: zero false accepts is the contract.
                panic!(
                    "FALSE ACCEPT at mutation {}: graph {} vertex {} coeff {} delta {}",
                    m, gi, v, j, delta
                );
            }
            VerdictKind::Rejected => {
                if !report.violations.is_empty() {
                    violated += 1;
                    // every violation carries an exact difference certificate
                    for viol in &report.violations {
                        assert!(
                            viol.difference.starts_with("coeffs=["),
                            "difference certificate missing"
                        );
                        assert!(
                            viol.squared.starts_with("coeffs=["),
                            "squared certificate missing"
                        );
                    }
                } else if !report.coincident.is_empty() {
                    coincident += 1;
                } else {
                    undecided += 1;
                }
            }
        }
    }
    let elapsed = start.elapsed();
    eprintln!(
        "mutations: {} total, {} edge-violations, {} coincident, {} undecided, 0 false accepts (fail-fast) ({:.1}s)",
        total, violated, coincident, undecided, elapsed.as_secs_f64()
    );
    assert_eq!(
        undecided, 0,
        "no undecided mutations expected at these coefficient sizes"
    );
}

#[test]
fn determinism_double_run_byte_identical() {
    let input = moser_input();
    // The Moser spindle has C(7,2) - 11 = 10 non-edges; sampling asks for 8
    // (the verifier returns min(requested, available) — honest semantics).
    let o = opts(8, 0x5EED123);
    let r1 = verify(&input, &o, true).unwrap();
    let r2 = verify(&input, &o, true).unwrap();
    let t1 = udg_verifier::report::render(&r1);
    let t2 = udg_verifier::report::render(&r2);
    assert_eq!(t1, t2, "reports must be byte-identical");
    assert_eq!(
        udg_verifier::report::digest(&r1),
        udg_verifier::report::digest(&r2)
    );
    assert_eq!(r1.non_edge_samples.len(), 8);
    for (a, b) in r1.non_edge_samples.iter().zip(r2.non_edge_samples.iter()) {
        assert_eq!(a.pair, b.pair);
        assert_eq!(a.squared, b.squared);
        assert_eq!(a.enclosure, b.enclosure);
    }
    // MAV2 manifests are byte-identical too (no generated_ms: byte-stable).
    let prov = || udg_verifier::mav::Provides {
        path: String::from("udg-report.txt"),
        sha256: udg_verifier::report::digest(&r1),
        schema: String::from("udg-verifier/report/v1"),
    };
    let m1 = udg_verifier::mav::render(
        "udg-verifier@0.1.0",
        "udg-verifier/report/v1",
        &[],
        &[prov()],
    )
    .unwrap();
    let m2 = udg_verifier::mav::render(
        "udg-verifier@0.1.0",
        "udg-verifier/report/v1",
        &[],
        &[prov()],
    )
    .unwrap();
    assert_eq!(m1, m2);
}

#[test]
fn planted_non_edge_violation_caught() {
    // Rhombus plus the long diagonal C-D (squared distance exactly 3):
    // the violation certificate must show |p_C - p_D|^2 = 3 exactly.
    let mut input = rhombus_input();
    input.edges.push((2, 3));
    let report = verify(&input, &opts(0, MUT_SEED), false).unwrap();
    assert_eq!(report.verdict, VerdictKind::Rejected);
    assert_eq!(report.violations.len(), 1);
    let v = &report.violations[0];
    assert_eq!(v.pair, (2, 3));
    assert!(
        v.squared.starts_with("coeffs=[3,"),
        "exact squared distance 3 expected, got {}",
        v.squared
    );
    assert!(v.squared.ends_with("]/1"));
}

#[test]
fn planted_coincident_pair_caught() {
    // Move D onto O: the distinctness check must catch it exactly.
    let mut input = rhombus_input();
    input.points[3] = input.points[0].clone();
    let report = verify(&input, &opts(0, MUT_SEED), false).unwrap();
    assert_eq!(report.verdict, VerdictKind::Rejected);
    assert!(
        !report.coincident.is_empty(),
        "coincident pair must be caught"
    );
    assert_eq!(report.coincident[0].pair, (0, 3));
}

#[test]
fn pair_index_bijection() {
    for n in 2..40u32 {
        let total = pair_count(n);
        let mut seen = std::collections::HashSet::new();
        // index_to_pair is private; exercise the sampling path instead:
        // every sampled pair must be valid and unique.
        let width = n.max(2) as usize;
        let points: Vec<Vec<i128>> = (0..n)
            .map(|i| {
                let mut row = vec![0i128; width];
                row[i as usize % width] = 1;
                row
            })
            .collect();
        let input = UdgInput {
            n: n.max(2),
            denominator: 1,
            points,
            edges: vec![],
        };
        let report = verify(&input, &opts(50, 7), false).unwrap();
        assert_eq!(report.non_edge_samples.len(), 50.min(total));
        for s in &report.non_edge_samples {
            assert!(s.pair.0 < s.pair.1);
            assert!(s.pair.1 < n);
            assert!(seen.insert(s.pair));
        }
    }
}

#[test]
fn rng_stream_determinism() {
    let mut a = Rng::new(0xDC1C107);
    let mut b = Rng::new(0xDC1C107);
    for _ in 0..1000 {
        assert_eq!(a.next_u64(), b.next_u64());
    }
    let mut c = Rng::new(0xDC1C108);
    assert_ne!(a.next_u64(), c.next_u64());
}

#[test]
fn mav2_grammar_rejections() {
    let good = "a".repeat(64);
    // bad digest length
    assert!(udg_verifier::mav::render(
        "udg-verifier@0.1.0",
        "udg-verifier/report/v1",
        &[],
        &[udg_verifier::mav::Provides {
            path: String::from("r.txt"),
            sha256: good.trim_end().to_string() + "",
            schema: String::from("s/v1")
        }]
    )
    .is_ok());
    assert!(udg_verifier::mav::render(
        "udg-verifier@0.1.0",
        "udg-verifier/report/v1",
        &[],
        &[udg_verifier::mav::Provides {
            path: String::from("r.txt"),
            sha256: String::from("deadbeef"),
            schema: String::from("s/v1")
        }]
    )
    .is_err());
    // uppercase digest
    assert!(udg_verifier::mav::render(
        "udg-verifier@0.1.0",
        "udg-verifier/report/v1",
        &[],
        &[udg_verifier::mav::Provides {
            path: String::from("r.txt"),
            sha256: good.to_uppercase(),
            schema: String::from("s/v1")
        }]
    )
    .is_err());
    // unsafe paths
    for bad in ["../r.txt", "/r.txt", "a b.txt", "a\nb.txt"] {
        assert!(
            udg_verifier::mav::render(
                "udg-verifier@0.1.0",
                "udg-verifier/report/v1",
                &[],
                &[udg_verifier::mav::Provides {
                    path: String::from(bad),
                    sha256: good.clone(),
                    schema: String::from("s/v1")
                }]
            )
            .is_err(),
            "path should be rejected: {}",
            bad
        );
    }
    // bad subject
    assert!(udg_verifier::mav::render("no-at-sign", "s/v1", &[], &[]).is_err());
}
