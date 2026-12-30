#!/bin/sh
set -eu
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
python3 - <<'PY'
from pathlib import Path
import hashlib
for line in Path("SHA256SUMS").read_text().splitlines():
    expected,name=line.split("  ",1)
    if hashlib.sha256(Path(name).read_bytes()).hexdigest()!=expected:
        raise SystemExit("Checksum mismatch: "+name)
print("Checksums passed")
PY
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 verifiers/geometry.py data "$work/exact.txt"
cmp data/edges.txt "$work/exact.txt"
python3 verifiers/witnesses.py
python3 verifiers/lattice.py
case "${1:-full}" in
 quick) echo "Quick checks passed. Four-color exclusion was skipped.";;
 full)
 "${CXX:-c++}" -O3 -std=c++17 verifiers/replay.cpp -o "$work/replay"
 "$work/replay" "$work/exact.txt" data/cert.txt
 echo "Theorem 1 verified.";;
 sat|encoding)
 root=$PWD
 mkdir "$work/cubes"
 (cd verifiers && python3 cubes.py "$work/exact.txt" "$work/cubes" 4096)
 (cd "$work" && python3 "$root/verifiers/encoding.py")
 if [ "$1" = sat ]; then
   for p in cdcl rup_check; do
     "${CXX:-c++}" -O3 -std=c++17 "verifiers/$p.cpp" -o "$work/$p"
   done
   (cd "$work" && python3 "$root/verifiers/sat.py")
   echo "All SAT proofs verified."
 fi;;
 *) echo "Usage: sh verify.sh [quick|full|encoding|sat]" >&2; exit 2;;
esac
