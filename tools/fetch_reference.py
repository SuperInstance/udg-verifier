#!/usr/bin/env python3
"""fetch_reference.py - fetch the G418 reference sources this lane verifies against.

The sources are fetched, never vendored: nothing from them is copied into the
crate's tracked files. What this lane keeps is PROVENANCE.md + the digests
recorded here, so any reader can re-run the fetch and check they got the same
bytes (the bvh-canon fixtures discipline).

Every HTTP outcome is recorded — status, bytes, sha256 — including the
failures and the licence checks (the GitHub repo has NO LICENSE file; that is
recorded here as a gap, not hidden). The verifier crate consumes the archive
via UDG_G418_DIR / references/g418-v1.0/G418 and pins the three data files it
uses against the publisher's SHA256SUMS before verifying anything.

Licence summary (evidence in PROVENANCE.md):
  - The paper (hexagonmath:2612.11008v1) is CC0 1.0 per its landing page.
  - The GitHub repository/archive carries no licence statement (license API
    404, no LICENSE file, README silent). The lane therefore does not
    redistribute the archive data; it fetches + digest-pins it.

Usage
    python3 tools/fetch_reference.py            fetch + verify + write provenance
    python3 tools/fetch_reference.py --offline  check what is already on disk

Stdlib only. No cargo, no git remotes, no publishing, no /tmp.
"""

import argparse
import datetime
import hashlib
import json
import os
import sys
import urllib.error
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
LANE = os.path.dirname(HERE)
REFS = os.path.join(LANE, "references")

USER_AGENT = "udg-verifier-lane/0.1 (research fetch)"
TIMEOUT = 120

# Binary sources downloaded to references/ with their publisher-pinned digests.
BIN_SOURCES = [
    {
        "id": "g418_paper_pdf",
        "url": "https://hexagonmath.org/pdf/2612.11008v1",
        "dest": "2612.11008v1.pdf",
        "sha256": "edaafc88772481546a026cbc99e3ebf925ec4a683258cbdf6579cd239bd2189f",
        "bytes": 292462,
        "licence": "CC0 1.0 (paper, per landing page https://hexagonmath.org/abs/2612.11008v1)",
    },
    {
        "id": "g418_source_zip",
        "url": "https://hexagonmath.org/src/2612.11008v1",
        "dest": "g418-src.bin",
        "sha256": "0877115f761b278379c714b6419e577a59056423f85d6e4f18545a219922c2a0",
        "bytes": 14485,
        "licence": "CC0 1.0 (paper source, per landing page)",
    },
    {
        "id": "g418_release_zip",
        "url": "https://github.com/manyu90/unit-distance-418/releases/download/v1.0/G418-v1.0.zip",
        "dest": "G418-v1.0.zip",
        "sha256": "ee0c4f3a74a24f8ec29dd50a22a819052536807bca97b157125afe937f4b334c",
        "bytes": 768792,
        "licence": "NO licence statement (repo license API 404; README silent) - fetched, not redistributed",
    },
    {
        "id": "g418_release_sha256",
        "url": "https://github.com/manyu90/unit-distance-418/releases/download/v1.0/G418-v1.0.zip.sha256",
        "dest": "G418-v1.0.zip.sha256",
        "sha256": None,  # publisher pin for the zip; content is the pin itself
        "bytes": 80,
        "licence": "n/a (checksum asset)",
    },
]

# Page sources: fetched for the record (status + digest), not stored.
PAGE_SOURCES = [
    {"id": "hexagon_landing", "url": "https://hexagonmath.org/abs/2612.11008v1",
     "note": "licence evidence: CC0 1.0; author comment points at the GitHub release archive"},
    {"id": "hexagon_files_listing", "url": "https://hexagonmath.org/src/2612.11008v1/files",
     "note": "main.tex downloadable; graph.pdf raw download withheld by file policy"},
    {"id": "github_repo", "url": "https://api.github.com/repos/manyu90/unit-distance-418",
     "note": "repo exists; license field null (no LICENSE file)"},
    {"id": "github_license_api", "url": "https://api.github.com/repos/manyu90/unit-distance-418/license",
     "note": "HTTP 404 expected: no licence file"},
    {"id": "mathworld_banerjee_graph", "url": "https://mathworld.wolfram.com/BanerjeeGraph.html",
     "note": "418 vertices, 2072 edges, chi=5, vertex-critical, zeta_21 representation"},
    {"id": "mathworld_hn", "url": "https://mathworld.wolfram.com/Hadwiger-NelsonProblem.html",
     "note": "state of the art 5 <= chi <= 7"},
    {"id": "wikipedia_hn", "url": "https://en.wikipedia.org/wiki/Hadwiger%E2%80%93Nelson_problem",
     "note": "state of the art; OpenAI chi>=6 claim listed as unverified"},
    {"id": "arxiv_2611_28518", "url": "https://arxiv.org/abs/2611.28518",
     "note": "Heule-Przybocki 449-vertex graph"},
    {"id": "hexagon_wicoff_pdf", "url": "https://hexagonmath.org/pdf/2612.09079v2",
     "note": "Wicoff 439-point construction (predecessor record)"},
    {"id": "wikipedia_golomb_graph", "url": "https://en.wikipedia.org/wiki/Golomb_graph",
     "note": "10 vertices, 18 edges, chi=4, coordinates in Q[sqrt(33)]; NO explicit coordinates given"},
    {"id": "wikipedia_moser_spindle", "url": "https://en.wikipedia.org/wiki/Moser_spindle",
     "note": "construction: two 60/120 rhombi sharing an acute vertex; 11 edges"},
    {"id": "mathworld_moser_spindle", "url": "https://mathworld.wolfram.com/MoserSpindle.html",
     "note": "chi=4 (Read and Wilson 1998 p.187); NO explicit coordinates given"},
    {"id": "wolfram_demo_root33", "url": "https://demonstrations.wolfram.com/MoserSpindlesGolombGraphsAndRoot33/",
     "note": "FETCH GAP: HTTP 503 'Scheduled Upgrade' (JS-gated app); web.archive.org returns the JS shell only"},
    {"id": "cratesio_cyclotomic_exact", "url": "https://crates.io/api/v1/crates/cyclotomic-exact",
     "note": "kernel dependency exists at 0.1.0"},
]

# SHA256SUMS entries (repo, tag v1.0) for the archive files the lane consumes.
ARCHIVE_PINS = {
    "data/points.json": "cb7125fdf5eb7e50188bf4c7a215fb1d0086ed2878aeed76c0ac1c12e312bc64",
    "data/edges.txt": "e55cee824926b3f407f45996b7e7a0e06c7ebbab387b39231da6cdf24725e7b2",
    "data/coloring5.txt": "180dc99fb46176fbda9ba373aeac9bdc4b53dd47946cd1476115562a1bb3f38d",
    "data/cert.txt": "9779282efd058afb8f2d392a7f82944dc7387aec119e0475c29fcbc50df24a84",
    "data/raw.json": "26da3d4ca26001649c82d4e6da47647fa854570ad00775eb184ff38051fa983d",
}


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def http_get(url):
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    try:
        with urllib.request.urlopen(req, timeout=TIMEOUT) as resp:
            body = resp.read()
            return {"status": resp.status, "bytes": len(body),
                    "sha256": hashlib.sha256(body).hexdigest(), "body": body}
    except urllib.error.HTTPError as e:
        return {"status": e.code, "bytes": 0, "sha256": None, "body": b"", "error": str(e)}
    except Exception as e:  # noqa: BLE001 - record everything
        return {"status": None, "bytes": 0, "sha256": None, "body": b"", "error": str(e)}


def fetch_binaries(outcomes):
    os.makedirs(REFS, exist_ok=True)
    for src in BIN_SOURCES:
        dest = os.path.join(REFS, src["dest"])
        if os.path.exists(dest) and sha256_file(dest) == src["sha256"]:
            outcomes.append({"id": src["id"], "url": src["url"], "status": "on-disk (verified, not re-fetched)",
                             "sha256": src["sha256"], "bytes": os.path.getsize(dest)})
            continue
        r = http_get(src["url"])
        ok = r["status"] == 200 and (src["sha256"] is None or r["sha256"] == src["sha256"])
        if ok:
            with open(dest, "wb") as f:
                f.write(r["body"])
        outcomes.append({"id": src["id"], "url": src["url"], "status": r["status"],
                         "bytes": r["bytes"], "sha256": r["sha256"],
                         "digest_matches_pin": (None if src["sha256"] is None else r["sha256"] == src["sha256"]),
                         "licence": src["licence"], "stored": ok})


def fetch_pages(outcomes):
    for src in PAGE_SOURCES:
        r = http_get(src["url"])
        outcomes.append({"id": src["id"], "url": src["url"], "status": r["status"],
                         "bytes": r["bytes"], "sha256": r["sha256"], "note": src["note"],
                         "error": r.get("error")})


def check_archive(outcomes):
    """Verify the extracted archive against the publisher's SHA256SUMS pins."""
    root = os.path.join(REFS, "g418-v1.0", "G418")
    results = {}
    for rel, pin in ARCHIVE_PINS.items():
        path = os.path.join(root, rel)
        if os.path.exists(path):
            actual = sha256_file(path)
            results[rel] = {"pin": pin, "actual": actual, "match": actual == pin}
        else:
            results[rel] = {"pin": pin, "actual": None, "match": False}
    outcomes.append({"id": "archive_pin_check", "files": results})


def write_provenance(outcomes):
    doc = {
        "fetched": datetime.date.today().isoformat(),
        "user_agent": USER_AGENT,
        "discipline": "fetched, never vendored; references/ is gitignored; digests pinned here",
        "outcomes": outcomes,
    }
    path = os.path.join(REFS, "PROVENANCE.json")
    with open(path, "w") as f:
        json.dump(doc, f, indent=2, sort_keys=True)
    print("wrote", path)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--offline", action="store_true", help="check what is already on disk")
    args = ap.parse_args()
    outcomes = []
    if args.offline:
        for src in BIN_SOURCES:
            dest = os.path.join(REFS, src["dest"])
            if os.path.exists(dest):
                actual = sha256_file(dest)
                outcomes.append({"id": src["id"], "status": "on-disk",
                                 "sha256": actual,
                                 "digest_matches_pin": (None if src["sha256"] is None else actual == src["sha256"])})
            else:
                outcomes.append({"id": src["id"], "status": "missing", "sha256": None})
        check_archive(outcomes)
    else:
        fetch_binaries(outcomes)
        fetch_pages(outcomes)
        check_archive(outcomes)
    write_provenance(outcomes)
    bad = [o for o in outcomes if o.get("status") not in (200, "on-disk", "on-disk (verified, not re-fetched)")
           and o.get("digest_matches_pin") is not False]
    for o in outcomes:
        print(o.get("id"), o.get("status"), o.get("bytes", ""), (o.get("sha256") or "")[:16])
    return 0 if not bad else 1


if __name__ == "__main__":
    sys.exit(main())
