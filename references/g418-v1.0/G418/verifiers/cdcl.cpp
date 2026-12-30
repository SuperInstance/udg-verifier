// CDCL SAT solver: 2-watched literals, 1-UIP + recursive minimisation, VSIDS
// heap, phase saving, Luby restarts, LBD clause-DB reduction, DRAT (text) proof
// output. usage: cdcl in.cnf [proof.drat|-] [seed] ; exit 10 SAT (prints "v"
// model), 20 UNSAT
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>
using namespace std;
typedef vector<int> VI;
static int nv;
static FILE *pf = nullptr;
static inline int L(int d) { return d > 0 ? 2 * (d - 1) : 2 * (-d - 1) + 1; }
static inline int ext(int l) { return l & 1 ? -(l / 2 + 1) : l / 2 + 1; }
struct Cl {
  VI l;
  int lbd;
  bool learnt, dead;
};
static vector<Cl> cs;
struct W {
  int c, b;
};
static vector<vector<W>> wt;
static vector<signed char> val;
static VI lev, rea, trail, tl;
static size_t qh = 0;
static vector<double> act;
static double inc_ = 1;
static vector<char> phase, seen;
static VI heap, hp;
static void up(int i) {
  int x = heap[i];
  while (i) {
    int p = (i - 1) / 2;
    if (act[heap[p]] >= act[x])
      break;
    heap[i] = heap[p];
    hp[heap[i]] = i;
    i = p;
  }
  heap[i] = x;
  hp[x] = i;
}
static void down(int i) {
  int x = heap[i], n = heap.size();
  for (;;) {
    int c = 2 * i + 1;
    if (c >= n)
      break;
    if (c + 1 < n && act[heap[c + 1]] > act[heap[c]])
      c++;
    if (act[heap[c]] <= act[x])
      break;
    heap[i] = heap[c];
    hp[heap[i]] = i;
    i = c;
  }
  heap[i] = x;
  hp[x] = i;
}
static void ins(int v) {
  if (hp[v] >= 0)
    return;
  heap.push_back(v);
  hp[v] = heap.size() - 1;
  up(hp[v]);
}
static int popv() {
  int v = heap[0];
  hp[v] = -1;
  int b = heap.back();
  heap.pop_back();
  if (!heap.empty() && b != v) {
    heap[0] = b;
    hp[b] = 0;
    down(0);
  }
  return v;
}
static void bump(int v) {
  if ((act[v] += inc_) > 1e100) {
    for (auto &a : act)
      a *= 1e-100;
    inc_ *= 1e-100;
  }
  if (hp[v] >= 0)
    up(hp[v]);
}
static void enq(int l, int r) {
  val[l] = 1;
  val[l ^ 1] = -1;
  lev[l / 2] = tl.size();
  rea[l / 2] = r;
  trail.push_back(l);
}
static void out(const VI &c, bool del) {
  if (!pf)
    return;
  if (del)
    fputs("d ", pf);
  for (int l : c)
    fprintf(pf, "%d ", ext(l));
  fputs("0\n", pf);
}
static int prop() {
  while (qh < trail.size()) {
    int f = trail[qh++] ^ 1;
    auto &w = wt[f];
    size_t i = 0, j = 0;
    while (i < w.size()) {
      W x = w[i++];
      if (val[x.b] > 0) {
        w[j++] = x;
        continue;
      }
      Cl &c = cs[x.c];
      if (c.dead)
        continue;
      VI &l = c.l;
      if (l[0] == f)
        swap(l[0], l[1]);
      if (val[l[0]] > 0) {
        w[j++] = {x.c, l[0]};
        continue;
      }
      bool ok = false;
      for (size_t k = 2; k < l.size(); k++)
        if (val[l[k]] >= 0) {
          swap(l[1], l[k]);
          wt[l[1]].push_back({x.c, l[0]});
          ok = true;
          break;
        }
      if (ok)
        continue;
      w[j++] = {x.c, l[0]};
      if (val[l[0]] < 0) {
        while (i < w.size())
          w[j++] = w[i++];
        w.resize(j);
        qh = trail.size();
        return x.c;
      }
      enq(l[0], x.c);
    }
    w.resize(j);
  }
  return -1;
}
static void back(int d) {
  if ((int)tl.size() <= d)
    return;
  for (int i = trail.size() - 1; i >= tl[d]; i--) {
    int l = trail[i];
    val[l] = val[l ^ 1] = 0;
    phase[l / 2] = !(l & 1);
    ins(l / 2);
  }
  trail.resize(tl[d]);
  tl.resize(d);
  qh = trail.size();
}
static VI clr;
static bool redundant(int l0) {
  VI st{l0};
  size_t top = clr.size();
  while (!st.empty()) {
    int l = st.back();
    st.pop_back();
    int r = rea[l / 2];
    for (int q : cs[r].l) {
      int v = q / 2;
      if (v == l / 2 || seen[v] || lev[v] == 0)
        continue;
      if (rea[v] < 0) {
        for (size_t k = top; k < clr.size(); k++)
          seen[clr[k]] = 0;
        clr.resize(top);
        return false;
      }
      seen[v] = 1;
      clr.push_back(v);
      st.push_back(q);
    }
  }
  return true;
}
static int addc(const VI &c, bool lr, int lbd) {
  cs.push_back({c, lbd, lr, false});
  int id = cs.size() - 1;
  wt[c[0]].push_back({id, c[1]});
  wt[c[1]].push_back({id, c[0]});
  return id;
}
static double luby(int i) {
  int k = 1;
  while ((1 << k) - 1 < i + 1)
    k++;
  while ((1 << k) - 1 != i + 1) {
    i -= (1 << (k - 1)) - 1;
    k = 1;
    while ((1 << k) - 1 < i + 1)
      k++;
  }
  return 1 << (k - 1);
}
int main(int ac, char **av) {
  FILE *f = fopen(av[1], "r");
  if (!f)
    return 1;
  if (ac > 2 && strcmp(av[2], "-"))
    pf = fopen(av[2], "w");
  unsigned seed = ac > 3 ? atoi(av[3]) : 1;
  srand(seed);
  char ln[256];
  int nc = 0;
  while (fgets(ln, 256, f)) {
    if (ln[0] == 'p') {
      if (sscanf(ln, "p cnf %d %d", &nv, &nc) != 2)
        return 1;
      break;
    }
  }
  wt.resize(2 * nv);
  val.assign(2 * nv, 0);
  lev.assign(nv, 0);
  rea.assign(nv, -1);
  act.assign(nv, 0);
  phase.assign(nv, 0);
  seen.assign(nv, 0);
  hp.assign(nv, -1);
  VI c, units;
  int x;
  int rd = 0;
  while (fscanf(f, "%d", &x) == 1) {
    if (x)
      c.push_back(L(x));
    else {
      rd++;
      if (c.size() == 1)
        units.push_back(c[0]);
      else if (c.empty())
        return 1;
      else
        addc(c, false, 0);
      c.clear();
    }
  }
  if (rd != nc) {
    fprintf(stderr, "clause count mismatch\n");
    return 1;
  }
  for (int v = 0; v < nv; v++) {
    act[v] = 1e-3 * (rand() / (double)RAND_MAX);
    phase[v] = (rand() % 4 == 0);
  }
  for (int v = 0; v < nv; v++)
    ins(v);
  long conf = 0, dec = 0;
  auto fin = [&](const char *s, int r) {
    printf("s %s\nc conflicts %ld decisions %ld seed %u\n", s, conf,
           dec, seed);
    if (pf)
      fclose(pf);
    return r;
  };
  for (int u : units) {
    if (val[u] < 0) {
      out({}, false);
      return fin("UNSATISFIABLE", 20);
    }
    if (!val[u])
      enq(u, -1);
  }
  int rs = 0;
  long lim = 100 * luby(0), cr = 0, nextred = 4000, redinc = 4000;
  for (;;) {
    int k = prop();
    if (k >= 0) {
      conf++;
      cr++;
      if (tl.empty()) {
        out({}, false);
        return fin("UNSATISFIABLE", 20);
      }
      VI lr{0};
      clr.clear();
      int cnt = 0, p = -1, idx = trail.size() - 1;
      do {
        for (int q : cs[k].l) {
          if (q == p)
            continue;
          int v = q / 2;
          if (!seen[v] && lev[v] > 0) {
            seen[v] = 1;
            clr.push_back(v);
            bump(v);
            if (lev[v] == (int)tl.size())
              cnt++;
            else
              lr.push_back(q);
          }
        }
        while (!seen[trail[idx] / 2])
          idx--;
        p = trail[idx--];
        k = rea[p / 2];
        seen[p / 2] = 0;
        cnt--;
      } while (cnt > 0);
      lr[0] = p ^ 1;
      seen[p / 2] = 1;
      size_t j = 1;
      for (size_t i = 1; i < lr.size(); i++)
        if (rea[lr[i] / 2] < 0 || !redundant(lr[i]))
          lr[j++] = lr[i];
      lr.resize(j);
      for (int v : clr)
        seen[v] = 0;
      seen[p / 2] = 0;
      int bl = 0;
      if (lr.size() > 1) {
        size_t m = 1;
        for (size_t i = 2; i < lr.size(); i++)
          if (lev[lr[i] / 2] > lev[lr[m] / 2])
            m = i;
        swap(lr[1], lr[m]);
        bl = lev[lr[1] / 2];
      }
      VI ls;
      for (int l : lr)
        ls.push_back(lev[l / 2]);
      sort(ls.begin(), ls.end());
      int lbd = unique(ls.begin(), ls.end()) - ls.begin();
      out(lr, false);
      back(bl);
      if (lr.size() == 1)
        enq(lr[0], -1);
      else
        enq(lr[0], addc(lr, true, lbd));
      inc_ /= 0.95;
      if (conf % 100000 == 0)
        fprintf(stderr, "c conf %ld level0 %zu clauses %zu\n", conf,
                tl.empty() ? trail.size() : (size_t)tl[0], cs.size());
    } else if (cr >= lim) {
      cr = 0;
      lim = 100 * luby(++rs);
      back(0);
      if (conf >= nextred) {
        nextred = conf + (redinc += 600);
        VI cand;
        for (size_t i = 0; i < cs.size(); i++)
          if (cs[i].learnt && cs[i].lbd > 2)
            cand.push_back(i);
        // level 0: reasons never dereferenced (lev==0 skipped), so any clause
        // may be deleted
        sort(cand.begin(), cand.end(), [](int a, int b) {
          return cs[a].lbd != cs[b].lbd ? cs[a].lbd > cs[b].lbd
                                        : cs[a].l.size() > cs[b].l.size();
        });
        cand.resize(cand.size() / 2);
        for (int i : cand) {
          bool reason = false;
          for (int l : cs[i].l)
            if (val[l] > 0 && rea[l / 2] == i)
              reason = true;
          if (reason)
            continue; // keep level-0 reasons for checkers
          out(cs[i].l, true);
          cs[i].dead = true;
        }
        VI mp(cs.size(), -1);
        size_t j = 0;
        for (size_t i = 0; i < cs.size(); i++)
          if (!cs[i].dead) {
            mp[i] = j;
            if (i != j)
              cs[j] = std::move(cs[i]);
            j++;
          }
        cs.resize(j);
        for (int l : trail)
          if (rea[l / 2] >= 0)
            rea[l / 2] = mp[rea[l / 2]];
        for (auto &w : wt)
          w.clear();
        for (size_t i = 0; i < cs.size(); i++) {
          auto &l = cs[i].l; // put non-false literals first
          for (int s = 0; s < 2; s++)
            for (size_t q = s; q < l.size(); q++)
              if (val[l[q]] >= 0) {
                swap(l[s], l[q]);
                break;
              }
          wt[l[0]].push_back({(int)i, l[1]});
          wt[l[1]].push_back({(int)i, l[0]});
        }
      }
    } else {
      int v = -1;
      while (!heap.empty()) {
        int u = popv();
        if (!val[2 * u]) {
          v = u;
          break;
        }
      }
      if (v < 0) {
        int r = fin("SATISFIABLE", 10);
        printf("v");
        for (int i = 0; i < nv; i++)
          printf(" %d", val[2 * i] > 0 ? i + 1 : -(i + 1));
        puts(" 0");
        return r;
      }
      dec++;
      tl.push_back(trail.size());
      enq(phase[v] ? 2 * v : 2 * v + 1, -1);
    }
  }
}
