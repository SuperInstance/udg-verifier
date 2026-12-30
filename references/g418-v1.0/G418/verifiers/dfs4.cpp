// Proof A: exhaustive 4-colouring search, plain chronological backtracking (NO
// learning, NO backjumping). usage: dfs4 EDGES a b c [-del v] [-drop k] [-seed
// s] [-max nodes] [-look K] [-hub D] [-wc w] [-dec f] [-t sec] hub phase:
// vertices of degree >= D are branched before all others; then smallest domain
// first. Soundness: triangle a,b,c gets colours 0,1,2 WLOG. A node branches on
// an uncoloured vertex v over EVERY colour still in its domain; domains only
// lose colours used by an already coloured neighbour. First-use symmetry: only
// colour 3 is unused after the triangle, so no further symmetry is broken.
// Heuristic weights only influence WHICH vertex is branched, never which
// colours are tried.
#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <random>
#include <string>
#include <utility>
#include <vector>
#include <signal.h>
#include <unistd.h>
using namespace std;
typedef uint64_t u64;
static const int W = 7;
struct BS {
  u64 w[W];
};
int n;
vector<vector<int>> nb;
vector<BS> adj;
vector<double> wt;
vector<int> col;
struct St {
  BS allow[4];
  BS un;
}; // allow[c]: uncoloured or coloured vertices that may take c; un: uncoloured
u64 nodes = 0, leaves = 0, assigns = 0, maxn = 0;
int maxdepth = 0;
double inc = 1;
int LOOK = 0;
int HUB = 99;
double WC = 1, DEC = 1.0005;
double prog = 0;
int knuth = 0;
vector<int> deg;
static volatile sig_atomic_t stopf = 0;
static inline bool tst(const BS &b, int i) {
  return b.w[i >> 6] >> (i & 63) & 1;
}
static inline void clr(BS &b, int i) { b.w[i >> 6] &= ~(1ull << (i & 63)); }
void bump(int v) {
  wt[v] += inc;
  inc *= DEC;
  if (inc > 1e100) {
    for (auto &x : wt)
      x *= 1e-100;
    inc *= 1e-100;
  }
}
// colour v:=c then propagate forced vertices to fixpoint. returns false on an
// empty domain
bool assign(St &s, int v, int c, vector<int> &tr, bool real) {
  auto put = [&](int v, int c) {
    assigns++;
    col[v] = c;
    tr.push_back(v);
    clr(s.un, v);
    for (int k = 0; k < W; k++)
      s.allow[c].w[k] &= ~adj[v].w[k];
  };
  if (!tst(s.allow[c], v) || !tst(s.un, v))
    abort();
  put(v, c);
  for (;;) {
    int fv = -1, fc = -1;
    for (int k = 0; k < W; k++) {
      u64 a = s.allow[0].w[k], b = s.allow[1].w[k], d = s.allow[2].w[k],
          e = s.allow[3].w[k], u = s.un.w[k];
      u64 z = u & ~(a | b | d | e);
      if (z) {
        if (real)
          bump(k * 64 + __builtin_ctzll(z));
        return false;
      }
      u64 two = (a & b) | (d & e) | ((a | b) & (d | e));
      u64 one = u & ~two;
      if (one && fv < 0) {
        int i = __builtin_ctzll(one);
        fv = k * 64 + i;
        fc = (a >> i & 1) ? 0 : (b >> i & 1) ? 1 : (d >> i & 1) ? 2 : 3;
      }
    }
    if (fv < 0)
      return true;
    put(fv, fc);
  }
}
void undo(vector<int> &tr) {
  for (int v : tr)
    col[v] = -1;
  tr.clear();
}
bool rec(const St &s, int depth,
         double share) { // true = colouring found (left in col)
  nodes++;
  maxdepth = max(maxdepth, depth);
  if ((maxn && nodes > maxn) || stopf) {
    printf("INCOMPLETE progress=%.4g nodes=%llu est_total=%.3g\n", prog,
           (unsigned long long)nodes, nodes / max(prog, 1e-300));
    exit(3);
  }
  // choose branch vertex: smallest domain, then weight/uncoloured degree
  vector<pair<double, int>> cand;
  int bd = 9;
  for (int k = 0; k < W; k++)
    for (u64 u = s.un.w[k]; u; u &= u - 1) {
      int v = k * 64 + __builtin_ctzll(u);
      int d = 0;
      for (int c = 0; c < 4; c++)
        d += tst(s.allow[c], v);
      double q = 0;
      for (int k2 = 0; k2 < W; k2++)
        q += __builtin_popcountll(adj[v].w[k2] & s.un.w[k2]);
      double sc = WC * wt[v] / inc + q;
      bool hub = deg[v] >= HUB;
      if (hub)
        d -= 4; // hub phase first
      if (d < bd) {
        bd = d;
        cand.clear();
      }
      if (d == bd)
        cand.push_back({-sc, v});
    }
  if (cand.empty())
    return true;
  int v = cand[0].second;
  if (LOOK) {
    sort(cand.begin(), cand.end());
    int K = min<int>(LOOK, cand.size());
    double best = -1;
    vector<int> tr;
    for (int i = 0; i < K; i++) {
      int x = cand[i].second;
      double pr = 1;
      for (int c = 0; c < 4; c++)
        if (tst(s.allow[c], x)) {
          St t = s;
          bool ok = assign(t, x, c, tr, false);
          double g = ok ? tr.size() : 60;
          if (ok) {
            int two = 0;
            for (int k = 0; k < W; k++) {
              u64 a = t.allow[0].w[k], b = t.allow[1].w[k], d = t.allow[2].w[k],
                  e = t.allow[3].w[k];
              u64 al = (a & b & (d | e)) | (d & e & (a | b));
              two += __builtin_popcountll(t.un.w[k] & ~al);
            }
            int two0 = 0;
            for (int k = 0; k < W; k++) {
              u64 a = s.allow[0].w[k], b = s.allow[1].w[k], d = s.allow[2].w[k],
                  e = s.allow[3].w[k];
              u64 al = (a & b & (d | e)) | (d & e & (a | b));
              two0 += __builtin_popcountll(s.un.w[k] & ~al);
            }
            g += 0.5 * max(0, two - two0);
          } else
            g = 120;
          undo(tr);
          pr *= g + 0.1;
        }
      if (pr > best) {
        best = pr;
        v = x;
      }
    }
  } else
    v = min_element(cand.begin(), cand.end())->second;
  vector<int> tr;
  int kids = 0;
  for (int c = 0; c < 4; c++)
    kids += tst(s.allow[c], v);
  for (int c = 0; c < 4; c++)
    if (tst(s.allow[c], v)) {
      St t = s;
      if (!assign(t, v, c, tr, true)) {
        leaves++;
        prog += share / kids;
        undo(tr);
        continue;
      }
      if (rec(t, depth + 1, share / kids))
        return true;
      undo(tr);
    }
  return false;
}
int main(int ac, char **av) {
  ifstream f(av[1]);
  int m;
  f >> n >> m;
  if (n > W * 64)
    return 9;
  vector<pair<int, int>> E;
  int a, b;
  while (f >> a >> b)
    E.push_back({a, b});
  if ((int)E.size() != m)
    return 9;
  int T[3] = {atoi(av[2]), atoi(av[3]), atoi(av[4])};
  int del = -1, drop = -1;
  unsigned seed = 0;
  for (int i = 5; i + 1 < ac; i += 2) {
    string o = av[i];
    long x = atol(av[i + 1]);
    if (o == "-del")
      del = x;
    else if (o == "-drop")
      drop = x;
    else if (o == "-seed")
      seed = x;
    else if (o == "-max")
      maxn = x;
    else if (o == "-look")
      LOOK = x;
    else if (o == "-hub")
      HUB = x;
    else if (o == "-wc")
      WC = atof(av[i + 1]);
    else if (o == "-dec")
      DEC = atof(av[i + 1]);
    else if (o == "-t") {
      signal(SIGALRM, [](int) { stopf = 1; });
      alarm(x);
    } else
      return 9;
  }
  nb.resize(n);
  adj.assign(n, BS{});
  wt.assign(n, 0);
  col.assign(n, -1);
  if (drop >= 0) {
    printf("dropping edge %d %d\n", E[drop].first, E[drop].second);
    E.erase(E.begin() + drop);
  }
  for (auto &e : E) {
    if (e.first == del || e.second == del)
      continue;
    nb[e.first].push_back(e.second);
    nb[e.second].push_back(e.first);
    adj[e.first].w[e.second >> 6] |= 1ull << (e.second & 63);
    adj[e.second].w[e.first >> 6] |= 1ull << (e.first & 63);
  }
  for (int i = 0; i < 3; i++)
    for (int j = 0; j < i; j++)
      if (!tst(adj[T[i]], T[j])) {
        puts("root is not a triangle");
        return 9;
      }
  deg.resize(n);
  for (int i = 0; i < n; i++)
    deg[i] = nb[i].size();
  mt19937 rng(seed);
  if (seed)
    for (auto &x : wt)
      x = (rng() % 1000) / 1000.0;
  St s;
  memset(&s, 0, sizeof s);
  for (int v = 0; v < n; v++)
    if (v != del) {
      s.un.w[v >> 6] |= 1ull << (v & 63);
      for (int c = 0; c < 4; c++)
        s.allow[c].w[v >> 6] |= 1ull << (v & 63);
    }
  vector<int> tr;
  bool ok = true;
  for (int i = 0; i < 3 && ok; i++) {
    if (col[T[i]] >= 0) {
      if (col[T[i]] != i) { // forced by propagation; cannot happen before 2
                            // colours, then colour in {2,3}
        puts("unexpected");
        return 9;
      }
      continue;
    }
    ok = assign(s, T[i], i, tr, true);
  }
  bool sat = ok && rec(s, 0, 1.0);
  if (sat) {
    int bad = 0, unc = 0;
    for (auto &e : E)
      if (e.first != del && e.second != del)
        bad += col[e.first] == col[e.second];
    for (int v = 0; v < n; v++)
      if (v != del)
        unc += col[v] < 0 || col[v] > 3;
    printf("SAT bad_edges=%d uncoloured=%d ", bad, unc);
    if (bad || unc)
      return 8;
  } else
    printf("UNSAT (tree exhausted) ");
  printf("nodes=%llu conflict_leaves=%llu assigns=%llu maxdepth=%d "
         "root=%d,%d,%d del=%d\n",
         (unsigned long long)nodes, (unsigned long long)leaves,
         (unsigned long long)assigns, maxdepth, T[0], T[1], T[2], del);
  if (sat) {
    printf("COL");
    for (int v = 0; v < n; v++)
      printf(" %d", col[v]);
    puts("");
  }
  return sat ? 10 : 20;
}
