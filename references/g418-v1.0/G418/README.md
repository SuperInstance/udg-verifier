# A faithful five-chromatic unit-distance graph on 418 points

Abhimanyu Banerjee · abhimanyusid@gmail.com  
28 December 2026 · Version 1.0

To our knowledge, as of 28 December 2026 this is the smallest known
five-chromatic unit-distance graph in the Euclidean plane. It uses 21 fewer
vertices than [Joshua Wicoff's 439-point construction](https://hexagonmath.org/2612.09079v1).

The 418 points define exactly 2,072 unit pairs. Their graph has chromatic
number five. Deleting any vertex reduces it to four. The result establishes
an upper bound of 418 on the minimum order.

## Verify the paper

Extract the whole archive. From the directory containing this README run

    sh verify.sh

Use a POSIX shell, Python 3.10 or later with assertions enabled, and a C++17
compiler (default c++, selectable with CXX). No third-party Python packages,
external solvers or network access are needed. The main replay runs on a single computer and uses one search thread.

The script checks SHA256SUMS, derives all edges, verifies the witnesses,
checks the lattice proposition, compiles the replay program, and exhausts
the branching tree. Success ends with "Theorem 1 verified." and exit status zero.

    sh verify.sh quick

This shorter run omits four-color exclusion. It cannot establish the lower
bound alone. The main replay can also be run separately after verifying
the edge file.

    c++ -O3 -std=c++17 verifiers/replay.cpp -o replay
    ./replay data/edges.txt data/cert.txt

The replay checks 35,011 splits, 168 immediate contradictions and 51,475
residual searches. It ignores the numerical hints in L records. Only a
complete refutation is accepted. These tools target this specific dataset.

## File conventions

All vertex and color indices start at zero.

- paper/G418.pdf is the paper. To rebuild, enter paper and run
  pdflatex G418.tex three times with a standard TeX Live installation.
  Keep figures/G418.pdf in the adjacent figures directory.
- data/points.json holds twelve integers per point in ascending powers
  of exp(2 pi i / 21), with common denominator seven. raw.json duplicates
  the coordinate rows for comparison.
- data/edges.txt starts with vertex and edge counts, followed by sorted
  endpoint pairs. coloring5.txt gives one color per vertex.
- data/criticality_table.txt gives the deleted vertex, a historical search
  count and the coloring with a dash at the deleted position. Only the
  coloring and deleted index enter the proof.
- data/edge_witness.txt gives the endpoints of the unique conflicting edge
  followed by a four-color assignment. data/cert.txt is the preorder tree
  defined in Section 3.
- verifiers/geometry.py uses exact cyclotomic division. Finite-field and
  decimal checks are supplementary. witnesses.py independently reconstructs
  edges in a tensor basis and checks the colorings and graph invariants.
  lattice.py checks the finite enumeration and parities in Section 4.

## Optional direct searches

The following are separate runs. Execute each search individually.
Exit 20 and "UNSAT (tree exhausted)" indicate a completed refutation.
Exit 10 reports a coloring, and exit 3 indicates an incomplete search.
The self-test compares results with brute force on 3,000 small graphs.

    c++ -O3 -std=c++17 verifiers/dfs4.cpp -o dfs4
    python3 verifiers/selftest_dfs.py ./dfs4
    ./dfs4 data/edges.txt 127 307 384 -hub 17 -wc 0
    ./dfs4 data/edges.txt 50 107 156 -hub 17
    ./dfs4 data/edges.txt 210 260 388 -hub 17 -look 8

The three searches exhausted 80,637,505, 48,842,232 and 21,418,874
nodes respectively. Heuristic search order can vary. The self-test
found 1,099 colorable cases and 1,901 noncolorable cases.

## Optional SAT proof regeneration

    sh verify.sh encoding
    sh verify.sh sat

The first command checks the complete CNF encoding and cover without
solving. The second also generates and verifies every proof, one at a
time by default. Set G418_JOBS to a positive integer to change concurrency.
Each case must return UNSAT and pass every reverse unit propagation check.
Temporary proofs are discarded after verification. Require exit status
zero and "All SAT proofs verified." The 4,096 cases used 157,494,930
conflicts and the cover used 3,656 in the reference calculation. These
counts can vary and are not used to verify the theorem.

## Research contributions

Abhimanyu Banerjee directed the research. Multiple independent Claude Opus 5.6 agents conducted the research and verified the results. Astra 6.3 performed a second, independent verification.
