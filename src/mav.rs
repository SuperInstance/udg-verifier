//! MAV2 manifest emission (format per `manifest-audit-verifier` 0.1.1,
//! `docs/manifest-format.md`). This crate emits manifests pinning its own
//! report artifacts; it does not verify manifests. The emitted bytes follow
//! the MAV2 grammar: magic line, `manifest`, `schema`, comments, `provides`
//! records with 64-hex digests, mandatory trailing newline.
//!
//! Deliberate deviation, stated plainly: MAV2 allows a `generated_ms`
//! directive; this crate omits it, because the digest-pinned report must be
//! byte-stable across runs (the determinism property test enforces it). The
//! cyclotomic-exact dependency is pinned by version in Cargo.toml; there is
//! no local artifact to pin as a `requires` edge.

use alloc::string::String;
use core::fmt;

/// MAV2 rendering error (bad digest shape, unsafe path, bad subject).
#[derive(Debug)]
pub struct MavError(
    /// Human-readable description of the invalid manifest input.
    pub String,
);

impl fmt::Display for MavError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MAV2 error: {}", self.0)
    }
}

impl std::error::Error for MavError {}

/// One `provides` record: a pinned artifact this crate produced.
#[derive(Clone, Debug)]
pub struct Provides {
    /// Artifact path relative to the manifest root.
    pub path: String,
    /// Artifact digest, 64 lowercase hex.
    pub sha256: String,
    /// Artifact schema id.
    pub schema: String,
}

/// Render a MAV2 manifest. Ends with a newline (MAV2 requirement).
///
/// Returns `MavError` when a path violates MAV2 path safety or a digest is
/// not 64 lowercase hex — an unverifiable manifest is never emitted.
pub fn render(
    subject: &str,
    schema: &str,
    comments: &[String],
    provides: &[Provides],
) -> Result<String, MavError> {
    if !valid_subject(subject) {
        return Err(MavError(format!("bad subject: {}", subject)));
    }
    if !valid_id(schema) {
        return Err(MavError(format!("bad schema id: {}", schema)));
    }
    let mut out = String::from("MAV2\n");
    for c in comments {
        let line = c.replace('\n', " ");
        if line.starts_with('#') {
            out.push_str(&line);
        } else {
            out.push_str("# ");
            out.push_str(&line);
        }
        out.push('\n');
    }
    out.push_str(&format!("manifest {}\n", subject));
    out.push_str(&format!("schema {}\n", schema));
    for p in provides {
        if !path_is_safe(&p.path) {
            return Err(MavError(format!(
                "artifact path is not MAV2-safe: {}",
                p.path
            )));
        }
        if !is_hex64(&p.sha256) {
            return Err(MavError(format!(
                "artifact digest is not 64 hex: {}",
                p.sha256
            )));
        }
        if !valid_id(&p.schema) {
            return Err(MavError(format!(
                "artifact schema id is invalid: {}",
                p.schema
            )));
        }
        out.push_str(&format!(
            "provides {} artifact {} sha256 {} schema {}\n",
            subject, p.path, p.sha256, p.schema
        ));
    }
    Ok(out)
}

fn valid_subject(s: &str) -> bool {
    match s.split_once('@') {
        Some((name, version)) => valid_id(name) && version_valid(version),
        None => false,
    }
}

fn version_valid(v: &str) -> bool {
    !v.is_empty()
        && v.bytes()
            .all(|b| b.is_ascii_digit() || b == b'.' || b == b'-' || b == b'+')
}

/// Identifiers: namespace/name segments with dots, slashes, alnum, dash, underscore.
fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 256
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'/' || b == b'_' || b == b'-')
}

fn path_is_safe(p: &str) -> bool {
    !p.is_empty()
        && !p.starts_with('/')
        && !p.contains("..")
        && p.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'/' || b == b'_' || b == b'-')
}

fn is_hex64(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}
