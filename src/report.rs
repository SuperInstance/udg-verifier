//! Byte-stable verdict-report rendering. The report is a pure function of
//! the verdict data: no timestamps, no host names, no iteration-order
//! accidents — the same input always renders the same bytes, and the
//! report's SHA-256 digest pins it (MAV2-friendly).

use crate::sha256::sha256_hex;
use crate::verify::{VerdictKind, VerdictReport};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// Render the verdict report. Byte-stable: deterministic for identical
/// input data, LF line endings, no timestamp fields.
pub fn render(report: &VerdictReport) -> String {
    let mut s = String::new();
    s.push_str("udg-verifier report v1\n");
    s.push_str("crate udg-verifier@0.1.0 kernel cyclotomic-exact@0.1.0\n");
    s.push_str(&format!(
        "field Q(zeta_{}) denominator {}\n",
        report.n, report.denominator
    ));
    s.push_str(&format!(
        "vertices {} declared-edges {}\n",
        report.vertices, report.declared_edges
    ));
    s.push_str("--- edge checks ---\n");
    s.push_str(&format!(
        "edges-checked {}\nedges-unit-exact {}\nedge-violations {}\nedge-undecided {}\n",
        report.declared_edges,
        report.edges_unit,
        report.violations.len(),
        report.undecided.len()
    ));
    if !report.violations.is_empty() {
        s.push_str("violation certificates (exact):\n");
        for v in &report.violations {
            s.push_str(&format!(
                "violation #{} edge ({}, {}): |p_u - p_v|^2 = {} difference p_u - p_v = {}\n",
                v.edge_index, v.pair.0, v.pair.1, v.squared, v.difference
            ));
        }
    }
    if !report.undecided.is_empty() {
        s.push_str("undecided edges (interval-only, never accepted):\n");
        for u in &report.undecided {
            s.push_str(&format!(
                "undecided #{} edge ({}, {}): |p_u - p_v|^2 in [{}, {}]\n",
                u.edge_index, u.pair.0, u.pair.1, u.lower, u.upper
            ));
        }
    }
    s.push_str("--- distinctness ---\n");
    s.push_str(&format!(
        "pairs-checked {}\ncoincident-pairs {}\n",
        report.distinctness_pairs,
        report.coincident.len()
    ));
    for c in &report.coincident {
        s.push_str(&format!("coincident ({}, {})\n", c.pair.0, c.pair.1));
    }
    s.push_str("--- verdict ---\n");
    match report.verdict {
        VerdictKind::AllUnitDistance => s.push_str("verdict ALL-UNIT-DISTANCE\n"),
        VerdictKind::Rejected => s.push_str(&format!(
            "verdict REJECTED reason={}\n",
            report.rejection_reason.as_deref().unwrap_or("unspecified")
        )),
    }
    s.push_str("--- non-edge sanity subset (DATA only; not a claim about chi) ---\n");
    s.push_str(&format!("samples {}\n", report.non_edge_samples.len()));
    for e in &report.non_edge_samples {
        match &e.enclosure {
            Some((lo, hi)) => s.push_str(&format!(
                "non-edge ({}, {}): squared = {} enclosure = [{}, {}]\n",
                e.pair.0, e.pair.1, e.squared, lo, hi
            )),
            None => s.push_str(&format!(
                "non-edge ({}, {}): squared = {}\n",
                e.pair.0, e.pair.1, e.squared
            )),
        }
    }
    if let Some(cw) = &report.coloring {
        s.push_str("--- coloring witness (upper bound on chi for THIS graph only) ---\n");
        s.push_str(&format!("colors {}\n", cw.colors));
        let sizes = cw
            .class_sizes
            .iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(",");
        s.push_str(&format!("class-sizes {}\n", sizes));
        s.push_str(&format!(
            "all-edges-bichromatic {} monochromatic-edges {}\n",
            cw.all_edges_bichromatic, cw.monochromatic_edges
        ));
    }
    if let Some(f) = &report.faithful {
        s.push_str("--- faithful re-derivation (all pairs) ---\n");
        s.push_str(&format!(
            "pairs-checked {}\nunit-pairs {}\nunit-pair-list-sha256 {}\n",
            f.pairs_checked,
            f.unit_pairs,
            sha256_hex(&f.unit_pair_rendering)
        ));
    }
    s
}

/// The SHA-256 digest (64 lowercase hex) of the rendered report bytes.
pub fn digest(report: &VerdictReport) -> String {
    sha256_hex(&render(report))
}
