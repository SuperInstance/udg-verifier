//! Golden test: reproduce the published certificate claim of the fetched
//! source EXACTLY as its authors state it.
//!
//! Source: Banerjee, "A faithful five-chromatic unit-distance graph on 418
//! points" (hexagon:2612.11008v1, 28 Dec 2026; paper CC0 1.0) + the G418
//! verification archive v1.0 (github.com/manyu90/unit-distance-418 release
//! v1.0). The authors state: 418 vertices; C(418,2) = 87,153 pairs tested by
//! exact arithmetic; exactly 2,072 unit pairs; the sorted list agrees byte
//! for byte with data/edges.txt; the five-coloring has class sizes
//! 89, 91, 84, 74, 80 and every edge is bichromatic.
//!
//! The archive is FETCHED, not vendored (references/ is gitignored; see
//! tools/fetch_reference.py + PROVENANCE.md). This test locates the archive,
//! pins the fetched bytes against the publisher's SHA256SUMS, and then
//! reproduces every claim above with this crate's exact kernel. If the
//! archive is absent, the test skips with a message (the lane's negative
//! result is documented in RESULTS.md; here the fetch succeeded).

use std::path::{Path, PathBuf};

/// Publisher SHA256SUMS values for the three files this test consumes
/// (github.com/manyu90/unit-distance-418, SHA256SUMS at tag v1.0).
const POINTS_SHA: &str = "cb7125fdf5eb7e50188bf4c7a215fb1d0086ed2878aeed76c0ac1c12e312bc64";
const EDGES_SHA: &str = "e55cee824926b3f407f45996b7e7a0e06c7ebbab387b39231da6cdf24725e7b2";
const COLORING_SHA: &str = "180dc99fb46176fbda9ba373aeac9bdc4b53dd47946cd1476115562a1bb3f38d";

fn archive_dir() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("UDG_G418_DIR") {
        let p = PathBuf::from(dir);
        return p.is_dir().then_some(p);
    }
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let p = Path::new(manifest_dir).join("references/g418-v1.0/G418");
    p.is_dir().then_some(p)
}

fn sha256_file(path: &Path) -> String {
    let bytes = std::fs::read(path).expect("read archive file");
    udg_verifier::sha256::hex(&udg_verifier::sha256::sha256(&bytes))
}

#[test]
fn g418_published_certificate() {
    let dir = match archive_dir() {
        Some(d) => d,
        None => {
            eprintln!(
                "SKIP: G418 verification archive not found (run tools/fetch_reference.py \
      or set UDG_G418_DIR). The fetch outcome is documented in PROVENANCE.md."
            );
            return;
        }
    };

    // 1. Provenance pinning: the fetched bytes must match the publisher's
    //    SHA256SUMS exactly, or we verify nothing.
    let points_path = dir.join("data/points.json");
    let edges_path = dir.join("data/edges.txt");
    let coloring_path = dir.join("data/coloring5.txt");
    assert_eq!(sha256_file(&points_path), POINTS_SHA, "points.json drift");
    assert_eq!(sha256_file(&edges_path), EDGES_SHA, "edges.txt drift");
    assert_eq!(
        sha256_file(&coloring_path),
        COLORING_SHA,
        "coloring5.txt drift"
    );

    // 2. Parse the authors' formats.
    let points_text = std::fs::read_to_string(&points_path).unwrap();
    let points_doc = udg_verifier::input::parse_points_json(&points_text).unwrap();
    let field_desc = points_doc.field;
    let denom_file = points_doc.denominator;
    let points = points_doc.points;
    assert!(points.len() == 418, "vertex count {}", points.len());
    assert!(
        points.iter().all(|r| r.len() == 12),
        "coordinate rows must be 12 integers"
    );
    // The field description states the construction: zeta_21, sevenths.
    let fd = field_desc.unwrap_or_default();
    assert!(
        fd.contains("21"),
        "field description must mention zeta_21: {}",
        fd
    );
    assert!(
        fd.contains("/7"),
        "field description must mention sevenths: {}",
        fd
    );
    let denominator = denom_file.unwrap_or(7);
    assert_eq!(denominator, 7, "G418 coordinates are over sevenths");

    let edges_text = std::fs::read_to_string(&edges_path).unwrap();
    let edges_doc = udg_verifier::input::parse_edges_txt(&edges_text).unwrap();
    let nv = edges_doc.vertices;
    let me = edges_doc.edges_declared;
    let edges = edges_doc.edges;
    assert_eq!(nv, 418);
    assert_eq!(me, 2072);
    assert_eq!(edges.len(), 2072);

    let input = udg_verifier::input::UdgInput {
        n: 21,
        denominator,
        points,
        edges,
    };

    // 3. The published certificate, reproduced exactly:
    //    - C(418,2) = 87,153 pairs tested by exact arithmetic;
    //    - exactly 2,072 unit pairs;
    //    - the sorted unit-pair list agrees byte for byte with edges.txt.
    let options = udg_verifier::verify::VerifyOptions {
        non_edge_samples: 0,
        non_edge_seed: 0x0D6A5EED,
        with_enclosure: false,
    };
    let report = udg_verifier::verify::verify(&input, &options, true).unwrap();
    let faithful = report.faithful.as_ref().unwrap();
    assert_eq!(faithful.pairs_checked, 87_153, "C(418,2) pairs");
    assert_eq!(faithful.unit_pairs, 2_072, "exactly 2,072 unit pairs");
    assert_eq!(report.edges_unit, 2_072, "all declared edges unit");
    assert!(report.violations.is_empty(), "no edge violations");
    assert!(report.undecided.is_empty(), "no undecided edges");
    assert!(report.coincident.is_empty(), "no coincident vertices");
    assert_eq!(
        report.verdict,
        udg_verifier::verify::VerdictKind::AllUnitDistance
    );

    // Byte-for-byte: rendered sorted unit-pair list == edges.txt body.
    let body: String = edges_text
        .lines()
        .skip(1)
        .map(|l| format!("{}\n", l.trim()))
        .collect();
    assert_eq!(
        faithful.unit_pair_rendering, body,
        "sorted unit-pair list must agree byte for byte with edges.txt"
    );

    // 4. The coloring witness, as the authors state it: class sizes
    //    89, 91, 84, 74, 80; every edge bichromatic.
    let coloring_text = std::fs::read_to_string(&coloring_path).unwrap();
    let coloring = udg_verifier::input::parse_coloring(&coloring_text).unwrap();
    assert_eq!(coloring.len(), 418);
    let cw = udg_verifier::verify::check_coloring(&input.edges, &coloring).unwrap();
    assert_eq!(
        cw.class_sizes,
        vec![89, 91, 84, 74, 80],
        "published class sizes"
    );
    assert!(cw.all_edges_bichromatic, "every edge bichromatic");
    assert_eq!(cw.monochromatic_edges, 0);

    // 5. The report is byte-stable and digest-pinned.
    let r1 = udg_verifier::report::render(&report);
    let r2 = udg_verifier::report::render(&report);
    assert_eq!(r1, r2, "report rendering must be deterministic");
    let d1 = udg_verifier::report::digest(&report);
    assert_eq!(d1.len(), 64);
    assert!(d1
        .bytes()
        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));

    eprintln!(
        "G418 golden: 87,153 pairs -> 2,072 unit pairs, byte-identical with edges.txt; \n         coloring 89/91/84/74/80 all-bichromatic; report sha256 {}",
        d1
    );
}

#[test]
fn g418_report_mav2_manifest_shape() {
    let dir = match archive_dir() {
        Some(d) => d,
        None => {
            eprintln!("SKIP: G418 archive absent");
            return;
        }
    };
    let points_text = std::fs::read_to_string(dir.join("data/points.json")).unwrap();
    let edges_text = std::fs::read_to_string(dir.join("data/edges.txt")).unwrap();
    let points = udg_verifier::input::parse_points_json(&points_text)
        .unwrap()
        .points;
    let edges = udg_verifier::input::parse_edges_txt(&edges_text)
        .unwrap()
        .edges;
    let input = udg_verifier::input::UdgInput {
        n: 21,
        denominator: 7,
        points,
        edges,
    };
    let options = udg_verifier::verify::VerifyOptions {
        non_edge_samples: 8,
        non_edge_seed: 42,
        with_enclosure: true,
    };
    let report = udg_verifier::verify::verify(&input, &options, false).unwrap();
    assert_eq!(report.non_edge_samples.len(), 8);
    for s in &report.non_edge_samples {
        // sampled pairs are non-edges by construction
        assert!(!input.edges.contains(&s.pair));
        assert!(s.enclosure.is_some());
    }
    let text = udg_verifier::report::render(&report);
    let digest = udg_verifier::report::digest(&report);
    let mav = udg_verifier::mav::render(
        "udg-verifier@0.1.0",
        "udg-verifier/report/v1",
        &[],
        &[udg_verifier::mav::Provides {
            path: String::from("udg-report.txt"),
            sha256: digest,
            schema: String::from("udg-verifier/report/v1"),
        }],
    )
    .unwrap();
    assert!(mav.starts_with("MAV2\n"));
    assert!(mav.contains("manifest udg-verifier@0.1.0\n"));
    assert!(mav.contains("provides udg-verifier@0.1.0 artifact udg-report.txt sha256 "));
    assert!(text.contains("non-edge sanity subset"));
    assert!(text.contains("DATA only"));
}
