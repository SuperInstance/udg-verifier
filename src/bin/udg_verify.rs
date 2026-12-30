//! udg_verify — CLI: verify a cyclotomic-coordinate UDG against its
//! published edge list and emit the byte-stable report + MAV2 manifest.
//!
//! Usage:
//!   udg_verify <points.json> <edges.txt> --n <N> [--denominator <D>]
//!              [--out <dir>] [--samples <K>] [--seed <S>] [--faithful]
//!              [--no-enclosure] [--coloring <coloring.txt>]
//!
//! Exit status: 0 = ALL-UNIT-DISTANCE, 1 = REJECTED, 2 = input/kernel error.

use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("udg_verify: error: {}", e);
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode, String> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        return Err(format!(
            "usage: {} <points.json> <edges.txt> --n <N> [options]",
            args[0]
        ));
    }
    let points_path = &args[1];
    let edges_path = &args[2];
    let mut n: Option<u32> = None;
    let mut denominator: Option<i128> = None;
    let mut out_dir = String::from(".");
    let mut samples = 64usize;
    let mut seed: u64 = 0x0D6A5EED;
    let mut faithful = false;
    let mut enclosure = true;
    let mut coloring_path: Option<String> = None;
    let mut i = 3;
    while i < args.len() {
        match args[i].as_str() {
            "--n" => {
                n = Some(parse_u32(args.get(i + 1).ok_or("--n needs a value")?));
                i += 2;
            }
            "--denominator" => {
                denominator = Some(parse_i128(
                    args.get(i + 1).ok_or("--denominator needs a value")?,
                ));
                i += 2;
            }
            "--out" => {
                out_dir = args[i + 1].clone();
                i += 2;
            }
            "--samples" => {
                samples = parse_usize(args.get(i + 1).ok_or("--samples needs a value")?);
                i += 2;
            }
            "--seed" => {
                seed = parse_u64(args.get(i + 1).ok_or("--seed needs a value")?);
                i += 2;
            }
            "--faithful" => {
                faithful = true;
                i += 1;
            }
            "--no-enclosure" => {
                enclosure = false;
                i += 1;
            }
            "--coloring" => {
                coloring_path = Some(args[i + 1].clone());
                i += 2;
            }
            other => return Err(format!("unknown option: {}", other)),
        }
    }
    let n = n.ok_or("--n <N> is required (the cyclotomic index)")?;

    let points_text =
        std::fs::read_to_string(points_path).map_err(|e| format!("read {}: {}", points_path, e))?;
    let edges_text =
        std::fs::read_to_string(edges_path).map_err(|e| format!("read {}: {}", edges_path, e))?;
    let points_doc = udg_verifier::input::parse_points_json(&points_text)
        .map_err(|e| format!("points.json: {}", e))?;
    let field_desc = points_doc.field;
    let denom = denominator
        .or(points_doc.denominator)
        .ok_or("no denominator: points.json has none and --denominator was not given")?;
    let points = points_doc.points;
    let edges_doc = udg_verifier::input::parse_edges_txt(&edges_text)
        .map_err(|e| format!("edges.txt: {}", e))?;
    let nv = edges_doc.vertices;
    let edges = edges_doc.edges;
    if nv as usize != points.len() {
        return Err(format!(
            "vertex count mismatch: edges.txt header says {}, points.json has {}",
            nv,
            points.len()
        ));
    }
    let input = udg_verifier::input::UdgInput {
        n,
        denominator: denom,
        points,
        edges,
    };
    let options = udg_verifier::verify::VerifyOptions {
        non_edge_samples: samples,
        non_edge_seed: seed,
        with_enclosure: enclosure,
    };
    let mut report = udg_verifier::verify::verify(&input, &options, faithful)
        .map_err(|e| format!("verify: {}", e))?;
    if let Some(cp) = &coloring_path {
        let col_text = std::fs::read_to_string(cp).map_err(|e| format!("read {}: {}", cp, e))?;
        let coloring = udg_verifier::input::parse_coloring(&col_text)
            .map_err(|e| format!("coloring: {}", e))?;
        let cw = udg_verifier::verify::check_coloring(&input.edges, &coloring)
            .map_err(|e| format!("coloring check: {}", e))?;
        report.coloring = Some(cw);
    }

    let text = udg_verifier::report::render(&report);
    let digest = udg_verifier::report::digest(&report);
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("create {}: {}", out_dir, e))?;
    let report_path = format!("{}/udg-report.txt", out_dir);
    std::fs::write(&report_path, text.as_bytes()).map_err(|e| format!("write: {}", e))?;

    let mut comments = vec![String::from(
        "kernel dependency: cyclotomic-exact ^0.1.0 (crates.io, by version; no local artifact)",
    )];
    if let Some(fd) = &field_desc {
        comments.push(format!("coordinate field description: {}", fd));
    }
    let manifest = udg_verifier::mav::render(
        "udg-verifier@0.1.0",
        "udg-verifier/report/v1",
        &comments,
        &[udg_verifier::mav::Provides {
            path: String::from("udg-report.txt"),
            sha256: digest.clone(),
            schema: String::from("udg-verifier/report/v1"),
        }],
    )
    .map_err(|e| format!("mav: {}", e))?;
    let manifest_path = format!("{}/udg-report.mav2", out_dir);
    std::fs::write(&manifest_path, manifest.as_bytes()).map_err(|e| format!("write: {}", e))?;

    println!("verdict: {:?}", report.verdict);
    if let Some(r) = &report.rejection_reason {
        println!("reason: {}", r);
    }
    println!(
        "edges: {}/{} unit-exact",
        report.edges_unit, report.declared_edges
    );
    println!("report: {} sha256={}", report_path, digest);
    println!("manifest: {}", manifest_path);
    Ok(ExitCode::from(match report.verdict {
        udg_verifier::verify::VerdictKind::AllUnitDistance => 0,
        udg_verifier::verify::VerdictKind::Rejected => 1,
    }))
}

fn parse_u32(s: &str) -> u32 {
    s.parse().unwrap_or_else(|_| panic!("bad u32: {}", s))
}
fn parse_u64(s: &str) -> u64 {
    s.parse().unwrap_or_else(|_| panic!("bad u64: {}", s))
}
fn parse_usize(s: &str) -> usize {
    s.parse().unwrap_or_else(|_| panic!("bad usize: {}", s))
}
fn parse_i128(s: &str) -> i128 {
    s.parse().unwrap_or_else(|_| panic!("bad i128: {}", s))
}
