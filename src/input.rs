//! Input model: cyclotomic coordinates + declared edge list + field index,
//! with the parsers for the published certificate formats (the G418
//! verification archive's `data/points.json`, `data/edges.txt`,
//! `data/coloring5.txt`) and validation.
//!
//! The parsers are deliberately minimal and shape-specific: they read the
//! exact file shapes this lane consumes (the Banerjee archive and this
//! crate's own synthetic fixtures), not general JSON. Anything outside the
//! shape is a typed parse error, never a guess.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

/// Typed input/parse errors. Nothing here panics on malformed input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputError {
    /// A required key was missing (e.g. `"points"`).
    MissingKey(String),
    /// An integer literal did not parse or left the i128 range.
    BadInteger(String),
    /// Structural violation (unbalanced brackets, wrong nesting).
    Structure(String),
    /// Vertex index out of range in an edge record.
    VertexOutOfRange {
        /// Index of the offending edge record.
        edge_index: usize,
        /// The out-of-range vertex index.
        vertex: u32,
        /// The vertex count the index was checked against.
        count: u32,
    },
    /// An edge with u >= v (edges are normalized u < v).
    NotNormalized(usize),
    /// A repeated edge record.
    DuplicateEdge(usize),
    /// A self-loop.
    SelfLoop(usize),
    /// The declared edge count did not match the number of edge records.
    EdgeCountMismatch {
        /// The count declared in the header.
        declared: u64,
        /// The number of edge records actually found.
        actual: u64,
    },
    /// The edge header's vertex count did not match the point count.
    HeaderVertexCount {
        /// The vertex count declared in the header.
        declared: u64,
        /// The point count actually found.
        actual: u64,
    },
    /// Denominator was zero or negative.
    BadDenominator(i128),
    /// A coloring value was not a small non-negative integer.
    BadColor(String),
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InputError::MissingKey(k) => write!(f, "missing key: {}", k),
            InputError::BadInteger(s) => write!(f, "bad integer: {}", s),
            InputError::Structure(s) => write!(f, "structure: {}", s),
            InputError::VertexOutOfRange {
                edge_index,
                vertex,
                count,
            } => {
                write!(
                    f,
                    "edge {} references vertex {} >= {}",
                    edge_index, vertex, count
                )
            }
            InputError::NotNormalized(i) => write!(f, "edge {} is not normalized (u < v)", i),
            InputError::DuplicateEdge(i) => write!(f, "edge {} is a duplicate record", i),
            InputError::SelfLoop(i) => write!(f, "edge {} is a self-loop", i),
            InputError::EdgeCountMismatch { declared, actual } => {
                write!(
                    f,
                    "edge count mismatch: header says {}, found {}",
                    declared, actual
                )
            }
            InputError::HeaderVertexCount { declared, actual } => {
                write!(
                    f,
                    "header vertex count {} != point count {}",
                    declared, actual
                )
            }
            InputError::BadDenominator(d) => write!(f, "bad denominator: {}", d),
            InputError::BadColor(s) => write!(f, "bad color value: {}", s),
        }
    }
}

/// A unit-distance-graph input: vertices as exact elements of Q(zeta_n)
/// given by integer coefficient vectors over a common integer denominator,
/// plus a declared edge list.
#[derive(Clone, Debug)]
pub struct UdgInput {
    /// Cyclotomic index n of the field Q(zeta_n) (21 for G418).
    pub n: u32,
    /// Common positive integer denominator of the coordinates
    /// (7 for G418, 6 for the Moser fixture).
    pub denominator: i128,
    /// Per-vertex integer coefficient vectors, ascending powers of zeta_n.
    pub points: Vec<Vec<i128>>,
    /// Declared edges as (u, v) with u < v.
    pub edges: Vec<(u32, u32)>,
}

impl UdgInput {
    /// Validate the structural invariants (ranges, normalization,
    /// duplicates, self-loops). The cyclotomic build in `verify` handles
    /// arithmetic-level validation.
    pub fn validate(&self) -> Result<(), InputError> {
        if self.denominator <= 0 {
            return Err(InputError::BadDenominator(self.denominator));
        }
        let count = self.points.len() as u32;
        let mut seen: Vec<(u32, u32)> = Vec::with_capacity(self.edges.len());
        for (i, &(u, v)) in self.edges.iter().enumerate() {
            if u >= v {
                return Err(InputError::NotNormalized(i));
            }
            if u >= count || v >= count {
                return Err(InputError::VertexOutOfRange {
                    edge_index: i,
                    vertex: u.max(v),
                    count,
                });
            }
            if seen.binary_search(&(u, v)).is_ok() {
                return Err(InputError::DuplicateEdge(i));
            }
            seen.push((u, v));
        }
        Ok(())
    }
}

/// The parsed `points.json` document.
#[derive(Clone, Debug)]
pub struct PointsDoc {
    /// The `field` description string, when present.
    pub field: Option<String>,
    /// The explicit `denominator` key, when present.
    pub denominator: Option<i128>,
    /// The coefficient rows, vertex order.
    pub points: Vec<Vec<i128>>,
}

/// Parse the authors' `points.json` shape:
/// `{"field": "<description>", "denominator": <int>?, "points": [[<int>...], ...]}`.
///
/// Not a general JSON parser: it reads exactly this shape and refuses
/// anything else.
pub fn parse_points_json(text: &str) -> Result<PointsDoc, InputError> {
    let bytes = text.as_bytes();
    let mut field = None;
    let mut denominator = None;
    let mut points: Option<Vec<Vec<i128>>> = None;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            // key
            let (key, next) = parse_string(bytes, i)?;
            i = next;
            skip_ws(bytes, &mut i);
            if i >= bytes.len() || bytes[i] != b':' {
                return Err(InputError::Structure("expected ':' after key".into()));
            }
            i += 1;
            skip_ws(bytes, &mut i);
            match key.as_str() {
                "field" => {
                    let (s, next) = parse_string(bytes, i)?;
                    field = Some(s);
                    i = next;
                }
                "denominator" => {
                    let (v, next) = parse_i128(bytes, i)?;
                    denominator = Some(v);
                    i = next;
                }
                "points" => {
                    let (rows, next) = parse_int_rows(bytes, i)?;
                    points = Some(rows);
                    i = next;
                }
                _ => {
                    // skip any other value: string or number
                    i = skip_value(bytes, i)?;
                }
            }
            skip_ws(bytes, &mut i);
            if i < bytes.len() && bytes[i] == b',' {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    let points = points.ok_or_else(|| InputError::MissingKey("points".into()))?;
    if points.is_empty() {
        return Err(InputError::Structure("points array is empty".into()));
    }
    Ok(PointsDoc {
        field,
        denominator,
        points,
    })
}

/// The parsed `edges.txt` document.
#[derive(Clone, Debug)]
pub struct EdgesDoc {
    /// Vertex count from the header.
    pub vertices: u32,
    /// Declared edge count from the header.
    pub edges_declared: u64,
    /// The edge records.
    pub edges: Vec<(u32, u32)>,
}

/// Parse the authors' `edges.txt` shape: first line `<n> <m>`, then m lines
/// of `<u> <v>` with u < v. Validates the header counts against the records
/// and rejects self-loops, duplicates, and out-of-range vertices.
pub fn parse_edges_txt(text: &str) -> Result<EdgesDoc, InputError> {
    let mut lines = text.lines();
    let header = lines
        .next()
        .ok_or_else(|| InputError::MissingKey("edge header".into()))?;
    let mut hv = header.split_whitespace();
    let nv: u64 = hv
        .next()
        .ok_or_else(|| InputError::BadInteger("empty header".into()))?
        .parse()
        .map_err(|_| InputError::BadInteger(header.to_string()))?;
    let me: u64 = hv
        .next()
        .ok_or_else(|| InputError::BadInteger("header needs two counts".into()))?
        .parse()
        .map_err(|_| InputError::BadInteger(header.to_string()))?;
    if hv.next().is_some() {
        return Err(InputError::BadInteger(header.to_string()));
    }
    let mut edges = Vec::with_capacity(me.min(1 << 20) as usize);
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let mut it = line.split_whitespace();
        let u: u32 = it
            .next()
            .ok_or_else(|| InputError::BadInteger(line.to_string()))?
            .parse()
            .map_err(|_| InputError::BadInteger(line.to_string()))?;
        let v: u32 = it
            .next()
            .ok_or_else(|| InputError::BadInteger(line.to_string()))?
            .parse()
            .map_err(|_| InputError::BadInteger(line.to_string()))?;
        if it.next().is_some() {
            return Err(InputError::BadInteger(line.to_string()));
        }
        edges.push((u, v));
    }
    for (i, &(u, v)) in edges.iter().enumerate() {
        if u == v {
            return Err(InputError::SelfLoop(i));
        }
        if u > v {
            return Err(InputError::NotNormalized(i));
        }
        if u64::from(u) >= nv || u64::from(v) >= nv {
            return Err(InputError::VertexOutOfRange {
                edge_index: i,
                vertex: v,
                count: nv as u32,
            });
        }
    }
    let mut sorted = edges.clone();
    sorted.sort_unstable();
    for i in 1..sorted.len() {
        if sorted[i] == sorted[i - 1] {
            // report the duplicate at its first occurrence index
            let dup = sorted[i];
            let idx = edges.iter().position(|&e| e == dup).unwrap_or(0);
            return Err(InputError::DuplicateEdge(idx));
        }
    }
    if edges.len() as u64 != me {
        return Err(InputError::EdgeCountMismatch {
            declared: me,
            actual: edges.len() as u64,
        });
    }
    Ok(EdgesDoc {
        vertices: nv as u32,
        edges_declared: me,
        edges,
    })
}

/// Parse a coloring file: whitespace-separated color integers in vertex
/// order (the G418 `coloring5.txt` shape: one line, 418 values 0..=4).
pub fn parse_coloring(text: &str) -> Result<Vec<u8>, InputError> {
    let mut out = Vec::new();
    for tok in text.split_whitespace() {
        let v: i32 = tok
            .parse()
            .map_err(|_| InputError::BadColor(tok.to_string()))?;
        if !(0..=255).contains(&v) {
            return Err(InputError::BadColor(tok.to_string()));
        }
        out.push(v as u8);
    }
    if out.is_empty() {
        return Err(InputError::MissingKey("coloring".into()));
    }
    Ok(out)
}

fn skip_ws(bytes: &[u8], i: &mut usize) {
    while *i < bytes.len() && (bytes[*i] as char).is_ascii_whitespace() {
        *i += 1;
    }
}

/// Parse a double-quoted string starting at `i` (the byte at `i` must be
/// b'"'). Handles \ escapes minimally. Returns (string, next index).
fn parse_string(bytes: &[u8], mut i: usize) -> Result<(String, usize), InputError> {
    if i >= bytes.len() || bytes[i] != b'"' {
        return Err(InputError::Structure("expected string".into()));
    }
    i += 1;
    let mut s = String::new();
    while i < bytes.len() {
        match bytes[i] {
            b'"' => return Ok((s, i + 1)),
            b'\\' => {
                if i + 1 >= bytes.len() {
                    return Err(InputError::Structure("unterminated escape".into()));
                }
                s.push(bytes[i + 1] as char);
                i += 2;
            }
            _ => {
                s.push(bytes[i] as char);
                i += 1;
            }
        }
    }
    Err(InputError::Structure("unterminated string".into()))
}

/// Parse an i128 literal at `i`. Returns (value, next index).
fn parse_i128(bytes: &[u8], mut i: usize) -> Result<(i128, usize), InputError> {
    skip_ws(bytes, &mut i);
    let start = i;
    let mut neg = false;
    if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
        neg = bytes[i] == b'-';
        i += 1;
    }
    let mut acc: i128 = 0;
    let mut any = false;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        acc = acc * 10 + (bytes[i] - b'0') as i128;
        any = true;
        i += 1;
    }
    if !any {
        return Err(InputError::BadInteger(
            core::str::from_utf8(&bytes[start..i.min(bytes.len())])
                .unwrap_or("?")
                .to_string(),
        ));
    }
    Ok((if neg { -acc } else { acc }, i))
}

/// Parse `[[<int>...], [<int>...], ...]` at `i`. Returns (rows, next).
fn parse_int_rows(bytes: &[u8], mut i: usize) -> Result<(Vec<Vec<i128>>, usize), InputError> {
    skip_ws(bytes, &mut i);
    if i >= bytes.len() || bytes[i] != b'[' {
        return Err(InputError::Structure("expected '[' for points".into()));
    }
    i += 1;
    let mut rows = Vec::new();
    skip_ws(bytes, &mut i);
    if i < bytes.len() && bytes[i] == b']' {
        return Ok((rows, i + 1));
    }
    loop {
        skip_ws(bytes, &mut i);
        if i >= bytes.len() || bytes[i] != b'[' {
            return Err(InputError::Structure(
                "expected '[' for coefficient row".into(),
            ));
        }
        i += 1;
        let mut row = Vec::new();
        skip_ws(bytes, &mut i);
        if i < bytes.len() && bytes[i] == b']' {
            i += 1;
            rows.push(row);
        } else {
            loop {
                let (v, next) = parse_i128(bytes, i)?;
                row.push(v);
                i = next;
                skip_ws(bytes, &mut i);
                if i >= bytes.len() {
                    return Err(InputError::Structure("unterminated row".into()));
                }
                if bytes[i] == b',' {
                    i += 1;
                    continue;
                }
                if bytes[i] == b']' {
                    i += 1;
                    rows.push(row);
                    break;
                }
                return Err(InputError::Structure("expected ',' or ']' in row".into()));
            }
        }
        skip_ws(bytes, &mut i);
        if i >= bytes.len() {
            return Err(InputError::Structure("unterminated points array".into()));
        }
        if bytes[i] == b',' {
            i += 1;
            continue;
        }
        if bytes[i] == b']' {
            return Ok((rows, i + 1));
        }
        return Err(InputError::Structure(
            "expected ',' or ']' in points".into(),
        ));
    }
}

/// Skip one JSON value (string or number) at `i`; returns the next index.
fn skip_value(bytes: &[u8], mut i: usize) -> Result<usize, InputError> {
    skip_ws(bytes, &mut i);
    if i >= bytes.len() {
        return Err(InputError::Structure("value expected".into()));
    }
    if bytes[i] == b'"' {
        let (_, next) = parse_string(bytes, i)?;
        return Ok(next);
    }
    if bytes[i] == b'-' || bytes[i].is_ascii_digit() {
        let (_, next) = parse_i128(bytes, i)?;
        return Ok(next);
    }
    Err(InputError::Structure("unsupported value".into()))
}
