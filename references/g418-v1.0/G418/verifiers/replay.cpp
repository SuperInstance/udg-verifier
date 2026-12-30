// Certificate replay of cert.txt. Usage: replay edges cert
// Semantics: T a b c -> fixed triangle colours 0,1,2. Preorder tree; at every
// node the state is closed under unit propagation on 4-bit domains. N v: branch
// over ALL colours left in dom(v). C: claimed immediate contradiction (we check
// it). L k: leaf; k is ignored, we close the leaf ourselves by exhaustive DFS.
// Exit 0 only if every leaf is refuted and the file is consumed exactly.
#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>
using namespace std;
typedef unsigned char u8;
int n, m;
vector<vector<int>> adj;
vector<u8> dom;
vector<pair<int, u8>> tr;
struct Tok {
  char t;
  int v;
};
vector<Tok> tk;
size_t pos;
int T[3];
[[noreturn]] void rej(const char *s) {
  printf("REJECT: %s (token %zu)\n", s, pos);
  exit(1);
}
bool assign(int v, int c) {
  vector<pair<int, int>> q{{v, c}};
  while (!q.empty()) {
    auto [x, k] = q.back();
    q.pop_back();
    u8 b = 1 << k;
    if (!(dom[x] & b))
      return false;
    if (dom[x] != b) {
      tr.push_back({x, dom[x]});
      dom[x] = b;
    }
    for (int w : adj[x])
      if (dom[w] & b) {
        tr.push_back({w, dom[w]});
        dom[w] &= ~b;
        if (!dom[w])
          return false;
        if (!(dom[w] & (dom[w] - 1)))
          q.push_back({w, __builtin_ctz(dom[w])});
      }
  }
  return true;
}
void undo(size_t s) {
  while (tr.size() > s) {
    dom[tr.back().first] = tr.back().second;
    tr.pop_back();
  }
}
long long dn = 0, maxleaf = 0, cur;
void sat() {
  for (int v = 0; v < n; v++)
    for (int w : adj[v])
      if (dom[v] == dom[w]) {
        puts("BUG");
        exit(3);
      }
  puts("4-COLOURING FOUND");
  for (int v = 0; v < n; v++)
    printf("%d ", __builtin_ctz(dom[v]));
  puts("");
  exit(2);
}
void dfs() {
  dn++;
  cur++;
  int b = -1, bs = 9, bd = -1;
  for (int v = 0; v < n; v++) {
    int s = __builtin_popcount(dom[v]);
    if (s < 2 || s > bs)
      continue;
    int d = 0;
    for (int w : adj[v])
      d += (dom[w] & (dom[w] - 1)) != 0;
    if (s < bs || d > bd) {
      bs = s;
      bd = d;
      b = v;
    }
  }
  if (b < 0)
    sat();
  for (int c = 0; c < 4; c++)
    if (dom[b] >> c & 1) {
      size_t s = tr.size();
      if (assign(b, c))
        dfs();
      undo(s);
    }
}
long long cN, cC, cL, eq;
void rec(bool ok) {
  if (pos >= tk.size())
    rej("truncated");
  Tok t = tk[pos++];
  if (t.t == 'C') {
    if (ok)
      rej("C at a consistent node");
    cC++;
    return;
  }
  if (!ok)
    rej("node below a contradiction");
  if (t.t == 'L') {
    cL++;
    cur = 0;
    dfs();
    maxleaf = max(maxleaf, cur);
    eq += cur == t.v;
    return;
  }
  if (t.t != 'N' || t.v < 0 || t.v >= n)
    rej("bad token");
  cN++;
  for (int c = 0; c < 4; c++)
    if (dom[t.v] >> c & 1) {
      size_t s = tr.size();
      rec(assign(t.v, c));
      undo(s);
    }
}
int main(int a, char **g) {
  FILE *f = fopen(g[1], "r");
  if (fscanf(f, "%d %d", &n, &m) != 2)
    return 9;
  adj.resize(n);
  dom.assign(n, 15);
  vector<vector<char>> M(n, vector<char>(n));
  int u, v, k = 0;
  while (fscanf(f, "%d %d", &u, &v) == 2) {
    adj[u].push_back(v);
    adj[v].push_back(u);
    M[u][v] = M[v][u] = 1;
    k++;
  }
  if (k != m)
    rej("edge count");
  f = fopen(g[2], "r");
  if (fscanf(f, " T %d %d %d", T, T + 1, T + 2) != 3)
    rej("no T");
  char c;
  while (fscanf(f, " %c", &c) == 1) {
    int x = 0;
    if (c != 'C' && fscanf(f, "%d", &x) != 1)
      rej("parse");
    tk.push_back({c, x});
  }
  if (!M[T[0]][T[1]] || !M[T[0]][T[2]] || !M[T[1]][T[2]])
    rej("T not a triangle");
  bool ok = true;
  for (int i = 0; i < 3; i++)
    ok = ok && assign(T[i], i);
  rec(ok);
  if (pos != tk.size())
    rej("trailing tokens");
  printf("ACCEPT: complete refutation. N=%lld C=%lld L=%lld own-DFS-nodes=%lld "
         "max-leaf=%lld leaves-with-count==hint=%lld\n",
         cN, cC, cL, dn, maxleaf, eq);
}
