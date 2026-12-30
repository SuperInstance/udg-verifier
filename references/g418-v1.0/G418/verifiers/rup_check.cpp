// Independent forward RUP checker (shares no code with cdcl.cpp). Accepts text
// DRAT where every lemma is RUP. usage: rup_check in.cnf proof [k K]  -> lemmas
// with index%K==k are checked, others are assumed. Running all k=0..K-1
// successfully is a complete check (induction on lemma index). Deletions:
// matched by sorted-literal hash + full compare; literals already on the root
// trail stay (sound: every accepted clause is implied by the CNF, RAT is NOT
// used, so root literals are consequences of the CNF).
#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <string>
#include <unordered_map>
#include <vector>
using std::vector;
struct Ref {
  uint32_t off;
}; // arena: [len][lits...]
static vector<int32_t> arena;
static vector<vector<uint32_t>> occ;
static vector<vector<int32_t>> bin_;
static vector<uint8_t> isTrue;
static vector<int32_t> stack_;
static size_t head = 0;
static int N;
static std::unordered_multimap<uint64_t, uint32_t> table;
static inline int idx(int l) { return l > 0 ? l : N - l; } // 1..N, N+1..2N
static uint64_t hsh(const vector<int32_t> &s) {
  uint64_t h = 1469598103934665603ull;
  for (int x : s) {
    h ^= (uint32_t)x;
    h *= 1099511628211ull;
    h ^= h >> 29;
  }
  return h;
}
static inline bool T(int l) { return isTrue[idx(l)]; }
static inline void set_(int l) {
  isTrue[idx(l)] = 1;
  stack_.push_back(l);
}
// returns true if conflict
static bool propagate() {
  size_t h2 = head; // binaries first
  while (head < stack_.size()) {
    while (h2 < stack_.size()) {
      int l = stack_[h2++];
      for (int o : bin_[idx(l)]) {
        if (T(o))
          continue;
        if (T(-o))
          return true;
        set_(o);
      }
    }
    int f = -stack_[head++];
    auto &O = occ[idx(f)];
    size_t w = 0;
    for (size_t r = 0; r < O.size(); r++) {
      uint32_t c = O[r];
      int32_t len = arena[c];
      if (len < 0)
        continue; /*deleted*/
      int32_t *q = &arena[c + 1];
      int other = q[0] == f ? q[1] : q[0];
      if (T(other)) {
        O[w++] = c;
        continue;
      }
      int k = 2;
      while (k < len && T(-q[k]))
        k++;
      if (k < len) {
        int g = q[k];
        q[k] = f;
        q[0] = other;
        q[1] = g;
        occ[idx(g)].push_back(c);
        continue;
      }
      O[w++] = c;
      if (T(-other)) {
        for (r++; r < O.size(); r++)
          O[w++] = O[r];
        O.resize(w);
        return true;
      }
      set_(other);
    }
    O.resize(w);
  }
  return false;
}
static bool rootConflict = false;
static long nAdd = 0, nDel = 0, nDelMiss = 0, nChk = 0;
static void
addClause(vector<int32_t> &c) { // assumes root trail fully propagated
  vector<int32_t> s = c;
  std::sort(s.begin(), s.end());
  // move non-false literals to front
  size_t nf = 0;
  for (size_t i = 0; i < c.size(); i++)
    if (!T(-c[i]))
      std::swap(c[nf++], c[i]);
  if (c.size() >= 2) {
    if (c.size() == 2) {
      bin_[idx(-c[0])].push_back(c[1]);
      bin_[idx(-c[1])].push_back(c[0]);
    } // binaries are never deleted (sound)
    else {
      uint32_t o = arena.size();
      arena.push_back(c.size());
      arena.insert(arena.end(), c.begin(), c.end());
      occ[idx(c[0])].push_back(o);
      occ[idx(c[1])].push_back(o);
      table.emplace(hsh(s), o);
    }
  }
  if (nf == 0) {
    rootConflict = true;
    return;
  }
  if (nf == 1 && !T(c[0])) {
    set_(c[0]);
    if (propagate())
      rootConflict = true;
  }
}
static void delClause(vector<int32_t> &c) {
  if (c.size() < 3)
    return;
  std::sort(c.begin(), c.end());
  auto r = table.equal_range(hsh(c));
  for (auto it = r.first; it != r.second; ++it) {
    uint32_t o = it->second;
    if (arena[o] != (int)c.size())
      continue;
    vector<int32_t> s(&arena[o + 1], &arena[o + 1] + c.size());
    std::sort(s.begin(), s.end());
    if (s == c) {
      arena[o] = -arena[o];
      table.erase(it);
      nDel++;
      return;
    }
  }
  nDelMiss++;
}
static void compact() {
  static size_t lastDel = 0;
  if (nDel - (long)lastDel < 200000)
    return;
  lastDel = nDel;
  vector<int32_t> na;
  std::unordered_map<uint32_t, uint32_t> mp;
  for (size_t i = 0; i < arena.size();) {
    int len = arena[i];
    int a = len < 0 ? -len : len;
    if (len > 0) {
      mp[i] = na.size();
      na.insert(na.end(), arena.begin() + i, arena.begin() + i + a + 1);
    }
    i += a + 1;
  }
  arena.swap(na);
  for (auto &O : occ) {
    size_t w = 0;
    for (auto o : O) {
      auto it = mp.find(o);
      if (it != mp.end())
        O[w++] = it->second;
    }
    O.resize(w);
  }
  for (auto &e : table)
    e.second = mp.at(e.second);
}
static bool rup(const vector<int32_t> &c) {
  size_t base = stack_.size();
  bool ok = false;
  for (int l : c) {
    if (T(l)) {
      ok = true;
      break;
    }
    if (!T(-l))
      set_(-l);
  }
  if (!ok)
    ok = propagate();
  while (stack_.size() > base) {
    isTrue[idx(stack_.back())] = 0;
    stack_.pop_back();
  }
  head = base;
  return ok;
}
int main(int ac, char **av) {
  if (ac < 3)
    return 2;
  FILE *f = fopen(av[1], "r");
  FILE *p = fopen(av[2], "r");
  if (!f || !p)
    return 2;
  long k = 0, K = 1;
  if (ac > 4) {
    k = atol(av[3]);
    K = atol(av[4]);
  }
  int ch;
  while ((ch = fgetc(f)) == 'c')
    while ((ch = fgetc(f)) != '\n')
      ;
  ungetc(ch, f);
  int M;
  if (fscanf(f, " p cnf %d %d", &N, &M) != 2)
    return 2;
  occ.resize(2 * N + 1);
  bin_.resize(2 * N + 1);
  isTrue.assign(2 * N + 1, 0);
  vector<int32_t> c;
  int x, rd = 0;
  while (fscanf(f, "%d", &x) == 1) {
    if (abs(x) > N)
      return 2;
    if (x)
      c.push_back(x);
    else {
      rd++;
      if (!rootConflict)
        addClause(c);
      c.clear();
    }
  }
  if (rd != M) {
    puts("BAD CNF");
    return 2;
  }
  std::string tok;
  auto rdint = [&](int &v) -> int {
    int c;
    while ((c = getc_unlocked(p)) == ' ' || c == '\n')
      ;
    if (c == EOF)
      return 0;
    if (c == 'd')
      return 2;
    int s = 1;
    if (c == '-') {
      s = -1;
      c = getc_unlocked(p);
    }
    if (c < '0' || c > '9') {
      puts("BAD PROOF");
      exit(2);
    }
    v = 0;
    while (c >= '0' && c <= '9') {
      v = v * 10 + c - '0';
      c = getc_unlocked(p);
    }
    v *= s;
    return 1;
  };
  bool del = false, empty = false;
  int st;
  while ((st = rdint(x))) {
    if (st == 2) {
      del = true;
      continue;
    }
    if (abs(x) > N)
      return 2;
    if (x) {
      c.push_back(x);
      continue;
    }
    if (del) {
      delClause(c);
      del = false;
      c.clear();
      compact();
      continue;
    }
    if (c.empty()) {
      nChk++;
      if (rootConflict)
        empty = true;
      break;
    }
    if (!rootConflict) {
      if (nAdd % K == k) {
        nChk++;
        if (!rup(c)) {
          printf("LEMMA %ld NOT RUP\nREJECTED\n", nAdd);
          return 1;
        }
      }
      addClause(c);
    }
    nAdd++;
    c.clear();
  }
  // empty clause must follow by unit propagation from the root
  printf("lemmas %ld checked %ld (k=%ld K=%ld) deleted %ld delmiss %ld "
         "emptyclause %d\n%s\n",
         nAdd, nChk, k, K, nDel, nDelMiss, (int)empty,
         empty ? "VERIFIED" : "REJECTED");
  return empty ? 0 : 1;
}
