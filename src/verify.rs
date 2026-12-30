//! The verification engine: per-edge exact unit-distance decisions, exact
//! vertex distinctness, faithful full-pairwise re-derivation, and the
//! sampled non-edge sanity subset (DATA only).
//!
//! Every decision routes through `cyclotomic_exact`: an edge is accepted
//! iff `|p_u - p_v| = 1` is proven by the norm-to-real-subfield route
//! (`d * sigma_{-1}(d) = 1`). An `IntervalOnly` verdict (i128 overflow in
//! the exact route) is NEVER accepted — it is reported as undecided, with
//! the proven enclosure, and the overall verdict is rejected.

use crate::input::{InputError, UdgInput};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use cyclotomic_exact::cyclo::{CycloElem, ZetaField};
use cyclotomic_exact::embed;
use cyclotomic_exact::rat::Rat;

/// Options for one verification run.
#[derive(Clone, Debug)]
pub struct VerifyOptions {
    /// Number of non-edges to sample for the DATA-only sanity subset
    /// (0 disables the subset).
    pub non_edge_samples: usize,
    /// Fixed seed for the non-edge sampling (house determinism law).
    pub non_edge_seed: u64,
    /// Attach the proven rational enclosure of each sampled non-edge's
    /// squared distance (from the kernel's strict-interval core) as DATA.
    pub with_enclosure: bool,
}

impl Default for VerifyOptions {
    fn default() -> Self {
        Self {
            non_edge_samples: 64,
            non_edge_seed: 0x0D6A5EED,
            with_enclosure: true,
        }
    }
}

/// Errors from a verification run. Kernel errors are rendered to strings
/// (the kernel's error type is a no_std Display-only enum).
#[derive(Debug)]
pub enum VerifyError {
    /// Input validation failed.
    Input(InputError),
    /// The cyclotomic kernel refused an operation (overflow, bad field, ...).
    Kernel(String),
}

impl core::fmt::Display for VerifyError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            VerifyError::Input(e) => write!(f, "input: {}", e),
            VerifyError::Kernel(e) => write!(f, "kernel: {}", e),
        }
    }
}

impl std::error::Error for VerifyError {}

impl From<InputError> for VerifyError {
    fn from(e: InputError) -> Self {
        VerifyError::Input(e)
    }
}

/// A declared edge that is NOT at unit distance: the exact certificate.
#[derive(Clone, Debug)]
pub struct Violation {
    /// Index of the edge in the declared list.
    pub edge_index: usize,
    /// The edge endpoints.
    pub pair: (u32, u32),
    /// Canonical rendering of the exact |p_u - p_v|^2 (real-subfield
    /// element): `coeffs=[...]/den`. It is not 1 — that is the violation.
    pub squared: String,
    /// Canonical rendering of the exact difference p_u - p_v.
    pub difference: String,
}

/// A declared edge whose decision overflowed i128 in the exact route: the
/// proven rational enclosure, never a verdict. Never accepted.
#[derive(Clone, Debug)]
pub struct UndecidedEdge {
    /// Index of the edge in the declared list.
    pub edge_index: usize,
    /// The edge endpoints.
    pub pair: (u32, u32),
    /// Lower bound of the proven enclosure of |p_u - p_v|^2.
    pub lower: String,
    /// Upper bound of the proven enclosure of |p_u - p_v|^2.
    pub upper: String,
}

/// A coincident vertex pair: exact squared distance 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoincidentPair {
    /// The two endpoints.
    pub pair: (u32, u32),
}

/// One sampled non-edge, reported as DATA: the exact squared distance as a
/// real-subfield element, plus (optionally) its proven rational enclosure.
/// Never a claim about the chromatic number.
#[derive(Clone, Debug)]
pub struct NonEdgeSample {
    /// The non-edge endpoints.
    pub pair: (u32, u32),
    /// Canonical rendering of the exact |p_u - p_v|^2.
    pub squared: String,
    /// Proven rational enclosure of the squared distance, when requested.
    pub enclosure: Option<(String, String)>,
}

/// The faithful full-pairwise re-derivation: every pair tested, the exact
/// unit-pair count, and the sorted unit-pair list rendered byte-comparable
/// with the published edges.txt body.
#[derive(Clone, Debug)]
pub struct FaithfulResult {
    /// C(vertices, 2) pairs tested.
    pub pairs_checked: usize,
    /// Number of pairs with |p_u - p_v| = 1 exactly.
    pub unit_pairs: usize,
    /// Sorted "u v" lines (u < v), LF-terminated — byte-comparable with the
    /// published edge-list body.
    pub unit_pair_rendering: String,
}

/// A coloring witness: a proper k-coloring of the declared edge set. This
/// is an UPPER bound witness on the chromatic number (chi <= k for this
/// graph), never a claim about chi of the plane or of any other graph.
#[derive(Clone, Debug)]
pub struct ColoringWitness {
    /// Number of colors used.
    pub colors: usize,
    /// Class sizes, indexed by color.
    pub class_sizes: Vec<usize>,
    /// True iff every declared edge has differently colored endpoints.
    pub all_edges_bichromatic: bool,
    /// Number of monochromatic declared edges (0 for a witness).
    pub monochromatic_edges: usize,
}

/// Check a coloring against the declared edge set: every edge must have
/// differently colored endpoints. Deterministic; no search, no claims.
pub fn check_coloring(
    edges: &[(u32, u32)],
    coloring: &[u8],
) -> Result<ColoringWitness, InputError> {
    if coloring.is_empty() {
        return Err(InputError::MissingKey("coloring".into()));
    }
    let mut colors = 0usize;
    for &c in coloring {
        colors = colors.max(c as usize + 1);
    }
    let mut class_sizes = alloc::vec![0usize; colors];
    for &c in coloring {
        class_sizes[c as usize] += 1;
    }
    let mut mono = 0usize;
    for &(u, v) in edges {
        if u as usize >= coloring.len() || v as usize >= coloring.len() {
            return Err(InputError::VertexOutOfRange {
                edge_index: 0,
                vertex: u.max(v),
                count: coloring.len() as u32,
            });
        }
        if coloring[u as usize] == coloring[v as usize] {
            mono += 1;
        }
    }
    Ok(ColoringWitness {
        colors,
        class_sizes,
        all_edges_bichromatic: mono == 0,
        monochromatic_edges: mono,
    })
}

/// The overall verdict kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerdictKind {
    /// Every declared edge is exactly unit distance, no coincident
    /// vertices, no undecided edges.
    AllUnitDistance,
    /// Rejected; the reason names the first failure class.
    Rejected,
}

/// The full verdict report of one run.
#[derive(Clone, Debug)]
pub struct VerdictReport {
    /// Cyclotomic index n.
    pub n: u32,
    /// Coordinate denominator.
    pub denominator: i128,
    /// Vertex count.
    pub vertices: usize,
    /// Declared edge count.
    pub declared_edges: usize,
    /// Edges proven exactly unit.
    pub edges_unit: usize,
    /// Declared edges that are not unit (exact certificates).
    pub violations: Vec<Violation>,
    /// Declared edges undecided (interval-only); never accepted.
    pub undecided: Vec<UndecidedEdge>,
    /// Pairs tested for distinctness.
    pub distinctness_pairs: usize,
    /// Coincident vertex pairs (exact distance 0).
    pub coincident: Vec<CoincidentPair>,
    /// The overall verdict.
    pub verdict: VerdictKind,
    /// Rejection reason, when rejected.
    pub rejection_reason: Option<String>,
    /// Sampled non-edges (DATA only).
    pub non_edge_samples: Vec<NonEdgeSample>,
    /// Faithful re-derivation, when requested.
    pub faithful: Option<FaithfulResult>,
    /// Coloring witness, when a coloring was supplied.
    pub coloring: Option<ColoringWitness>,
}

/// Canonical rendering of a cyclotomic element: ascending coefficients over
/// a positive denominator. Structural equality is mathematical equality
/// (the kernel keeps canonical form), so this rendering is deterministic.
pub fn render_elem(e: &CycloElem<'_>) -> String {
    let mut s = String::from("coeffs=[");
    for (i, c) in e.coeffs().iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&c.to_string());
    }
    s.push_str("]/");
    s.push_str(&e.den().to_string());
    s
}

/// Canonical rendering of an exact rational: num/den.
pub fn render_rat(r: &Rat) -> String {
    format!("{}/{}", r.num(), r.den())
}

/// Verify a UDG input.
///
/// - every declared edge is decided exactly (accepted only on `ExactEqual`);
/// - every vertex pair is tested for distinctness (exact distance > 0);
/// - `faithful` additionally re-derives ALL unit pairs pairwise and renders
///   the sorted unit-pair list for byte comparison with a published edge
///   list;
/// - `options.non_edge_samples` non-edges are sampled deterministically and
///   reported with their exact squared distances as DATA.
pub fn verify(
    input: &UdgInput,
    options: &VerifyOptions,
    faithful: bool,
) -> Result<VerdictReport, VerifyError> {
    input.validate()?;
    // Build the field and the point elements. The elements borrow the field,
    // so both live in this scope (no self-referential struct needed).
    let field = ZetaField::new(input.n).map_err(|e| VerifyError::Kernel(e.to_string()))?;
    let inv = Rat::new(1, input.denominator)
        .map_err(|_| VerifyError::Kernel("coordinate denominator not representable".into()))?;
    let inv_elem = field
        .from_rat(&inv)
        .map_err(|e| VerifyError::Kernel(e.to_string()))?;
    let mut pts: Vec<CycloElem<'_>> = Vec::with_capacity(input.points.len());
    for row in &input.points {
        let el = field
            .from_int_vec(row.clone())
            .map_err(|e| VerifyError::Kernel(e.to_string()))?;
        let scaled = el
            .mul(&inv_elem)
            .map_err(|e| VerifyError::Kernel(e.to_string()))?;
        pts.push(scaled);
    }
    let vertices = pts.len();

    let mut edges_unit = 0usize;
    let mut violations: Vec<Violation> = Vec::new();
    let mut undecided: Vec<UndecidedEdge> = Vec::new();

    // Edge decisions.
    for (i, &(u, v)) in input.edges.iter().enumerate() {
        let verdict = field
            .unit_distance(&pts[u as usize], &pts[v as usize])
            .map_err(|e| VerifyError::Kernel(e.to_string()))?;
        match verdict.decided() {
            Some(true) => edges_unit += 1,
            Some(false) => {
                let squared = verdict
                    .squared_if_exact()
                    .map(|s| render_elem(s))
                    .unwrap_or_else(|| "undecided".into());
                let difference = pts[u as usize]
                    .sub(&pts[v as usize])
                    .map(|d| render_elem(&d))
                    .unwrap_or_else(|_| "overflow".into());
                violations.push(Violation {
                    edge_index: i,
                    pair: (u, v),
                    squared,
                    difference,
                });
            }
            None => {
                let (lo, hi) = verdict.interval().unwrap();
                undecided.push(UndecidedEdge {
                    edge_index: i,
                    pair: (u, v),
                    lower: render_rat(&lo),
                    upper: render_rat(&hi),
                });
            }
        }
    }

    // Distinctness over all pairs + optional faithful re-derivation.
    // One pass: unit_distance per pair decides both questions.
    let mut distinctness_pairs = 0usize;
    let mut coincident: Vec<CoincidentPair> = Vec::new();
    let mut unit_pairs = 0usize;
    let mut rendering = String::new();
    for u in 0..vertices as u32 {
        for v in (u + 1)..vertices as u32 {
            distinctness_pairs += 1;
            let verdict = field
                .unit_distance(&pts[u as usize], &pts[v as usize])
                .map_err(|e| VerifyError::Kernel(e.to_string()))?;
            if let Some(false) = verdict.decided() {
                if let Some(s) = verdict.squared_if_exact() {
                    if s.is_zero() {
                        coincident.push(CoincidentPair { pair: (u, v) });
                    }
                }
            }
            if faithful && verdict.is_unit() {
                unit_pairs += 1;
                rendering.push_str(&format!("{} {}\n", u, v));
            }
        }
    }

    // Verdict assembly.
    let mut rejection_reason = None;
    let verdict = if !violations.is_empty() {
        rejection_reason = Some(format!("edge violations: {}", violations.len()));
        VerdictKind::Rejected
    } else if !undecided.is_empty() {
        rejection_reason = Some(format!("undecided edges: {}", undecided.len()));
        VerdictKind::Rejected
    } else if !coincident.is_empty() {
        rejection_reason = Some(format!("coincident vertices: {}", coincident.len()));
        VerdictKind::Rejected
    } else {
        VerdictKind::AllUnitDistance
    };

    // Non-edge sanity subset (DATA only).
    let mut non_edge_samples = Vec::new();
    if options.non_edge_samples > 0 && vertices >= 2 {
        let edge_set: Vec<(u32, u32)> = input.edges.clone();
        let mut rng = Rng::new(options.non_edge_seed);
        let total = pair_count(vertices as u32);
        let mut seen: Vec<(u32, u32)> = Vec::new();
        let mut attempts = 0usize;
        let max_attempts = options.non_edge_samples * 64 + 1024;
        while non_edge_samples.len() < options.non_edge_samples && attempts < max_attempts {
            attempts += 1;
            let k = (rng.next_u64() % total as u64) as usize;
            let (u, v) = index_to_pair(k, vertices as u32);
            if u == v || edge_set.contains(&(u, v)) {
                continue;
            }
            if seen.contains(&(u, v)) {
                continue;
            }
            seen.push((u, v));
            let squared = field
                .distance_squared(&pts[u as usize], &pts[v as usize])
                .map_err(|e| VerifyError::Kernel(e.to_string()))?;
            let enclosure = if options.with_enclosure {
                let d = pts[u as usize]
                    .sub(&pts[v as usize])
                    .map_err(|e| VerifyError::Kernel(e.to_string()))?;
                let table =
                    embed::trig_table(input.n).map_err(|e| VerifyError::Kernel(e.to_string()))?;
                let (lo, hi) = embed::distance_squared_interval(&d, &table)
                    .map_err(|e| VerifyError::Kernel(e.to_string()))?;
                Some((render_rat(&lo), render_rat(&hi)))
            } else {
                None
            };
            non_edge_samples.push(NonEdgeSample {
                pair: (u, v),
                squared: render_elem(&squared),
                enclosure,
            });
        }
    }

    let faithful_result = if faithful {
        Some(FaithfulResult {
            pairs_checked: distinctness_pairs,
            unit_pairs,
            unit_pair_rendering: rendering,
        })
    } else {
        None
    };

    Ok(VerdictReport {
        n: input.n,
        denominator: input.denominator,
        vertices,
        declared_edges: input.edges.len(),
        edges_unit,
        violations,
        undecided,
        distinctness_pairs,
        coincident,
        verdict,
        rejection_reason,
        non_edge_samples,
        faithful: faithful_result,
        coloring: None,
    })
}

/// C(n, 2) as a usize.
pub fn pair_count(n: u32) -> usize {
    (n as usize) * (n as usize - 1) / 2
}

/// Map a pair index k (row-major over u < v) to the pair (u, v).
fn index_to_pair(k: usize, n: u32) -> (u32, u32) {
    // Row u holds (n - 1 - u) pairs; find the row by binary search on the
    // row offsets offset(u) = u * (n - 1) - u * (u - 1) / 2.
    let nf = n as i64;
    let mut lo = 0i64;
    let mut hi = nf - 1;
    while lo < hi {
        let mid = (lo + hi) / 2;
        let off = mid * (nf - 1) - mid * (mid - 1) / 2;
        if off + (nf - 1 - mid) <= k as i64 {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    let u = lo as u32;
    let off = (u as i64) * (nf - 1) - (u as i64) * ((u as i64) - 1) / 2;
    let v = u + 1 + (k as i64 - off) as u32;
    (u, v)
}

/// splitmix64 — the house seeded RNG (same stream as the sibling crates).
pub struct Rng(u64);

impl Rng {
    /// Create from a fixed seed.
    pub fn new(seed: u64) -> Rng {
        Rng(seed)
    }
    /// Next u64 in the stream.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
}
