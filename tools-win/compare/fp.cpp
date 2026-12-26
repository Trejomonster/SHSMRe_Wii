// Compara la coma flotante en linea (cpu_fast_fp.h) con el interprete exacto, con los mismos registros.
#include <cmath>
#include <cstdio>
#include <cstring>
#include <random>
extern "C" {
#include "core/cpu.h"
}
#define OPS(X) X(fadds,3,D,A,B) X(fsubs,3,D,A,B) X(fmuls,3,D,A,C) X(fdivs,3,D,A,B) X(fadd,3,D,A,B) X(fsub,3,D,A,B) X(fmul,3,D,A,C) X(fdiv,3,D,A,B) X(frsp,2,D,B) \
 X(ps_add_op,3,D,A,B) X(ps_sub_op,3,D,A,B) X(ps_mul_op,3,D,A,C) X(ps_div_op,3,D,A,B) X(ps_muls0,3,D,A,C) X(ps_muls1,3,D,A,C) \
 X(ps_madds0,4,D,A,C,B) X(ps_madds1,4,D,A,C,B) X(ps_sum0,4,D,A,C,B) X(ps_sum1,4,D,A,C,B)
enum { D = 1, A = 2, B = 3, C = 4 };
#define EX(n, k, ...) static void exacta_##n(CPUState* c) { ppc_##n(c, __VA_ARGS__); }
OPS(EX)
static void exacta_madd(CPUState* c, bool s, bool n) { ppc_ps_madd_op(c, D, A, C, B, s, n); }
static void exacta_fma(CPUState* c, bool g, bool s, bool n) { f64 r; if (ppc_fma(c, c->ps[A].fpr, c->ps[C].fpr, c->ps[B].fpr, g, s, n, &r)) c->ps[D].fpr = r; }
static void exacta_cmp(CPUState* c) { ppc_fcmp(c, 2, c->ps[A].fpr, c->ps[B].fpr, false); }
static bool exacta_psql(CPUState* c, bool w) { return ppc_psq_load_out(c, D, 0x80000100, w, 0, false, 0); }
static bool exacta_psqst(CPUState* c, bool w) { return ppc_psq_store_out(c, A, 0x80000200, w, 0, false, 0); }
#include "core/cpu_fast_fp.h"
#define FA(n, k, ...) static void rapida_##n(CPUState* c) { ppc_##n(c, __VA_ARGS__); }
OPS(FA)
struct Op { const char* n; void (*e)(CPUState*); void (*r)(CPUState*); };
#define T(n, k, ...) {#n, exacta_##n, rapida_##n},
#define L(n, x, y) {n, [](CPUState* c) { x; }, [](CPUState* c) { y; }},
static bool igual(f64 a, f64 b) { return (std::isnan(a) && std::isnan(b)) || !memcmp(&a, &b, 8); }
int main() {
  static u8 ram[2][0x1000]; const Op ops[] = { OPS(T)
#define M(s, n) L("ps_madd " #s #n, exacta_madd(c, s, n), ppc_ps_madd_op(c, D, A, C, B, s, n)) L("fma simple " #s #n, exacta_fma(c, 1, s, n), f64 r; ppc_fma(c, c->ps[A].fpr, c->ps[C].fpr, c->ps[B].fpr, true, s, n, &r); c->ps[D].fpr = r) L("fma doble " #s #n, exacta_fma(c, 0, s, n), f64 r; ppc_fma(c, c->ps[A].fpr, c->ps[C].fpr, c->ps[B].fpr, false, s, n, &r); c->ps[D].fpr = r)
    M(0, 0) M(0, 1) M(1, 0) M(1, 1) L("fcmp", exacta_cmp(c), ppc_fcmp(c, 2, c->ps[A].fpr, c->ps[B].fpr, false))
    L("psq_l", exacta_psql(c, 0), ppc_psq_load_inline(c, D, 0x80000100, false, 0, false, 0)) L("psq_l w", exacta_psql(c, 1), ppc_psq_load_inline(c, D, 0x80000100, true, 0, false, 0))
    L("psq_st", exacta_psqst(c, 0), ppc_psq_store_inline(c, A, 0x80000200, false, 0, false, 0)) L("psq_st w", exacta_psqst(c, 1), ppc_psq_store_inline(c, A, 0x80000200, true, 0, false, 0)) };
  std::mt19937_64 g(7); int total = 0;
  for (const Op& o : ops) for (int modo = 0; modo < 2; ++modo) { int mal = 0, enorme = 0; char ej[200] = ""; const int N = 400000;
    for (int i = 0; i < N; ++i) { CPUState c[2]{}; for (int r = 1; r < 5; ++r) for (f64* p : {&c[0].ps[r].fpr, &c[0].ps[r].ps1}) {
        // Normales de precision simple; en el segundo modo, tambien ceros, infinitos, NaN y denormales.
        u32 b = (u32)g(); f32 x; if (!modo) b = (b & 0x807FFFFF) | (u32)(97 + g() % 60) << 23; else if (g() % 3 == 0) { const u32 e[] = {0, 0x80000000, 0x7F800000, 0xFF800000, 0x7FC00000, 1, 0x3F800000, 0x00400000}; b = e[g() % 8]; }
        memcpy(&x, &b, 4); *p = x; }
      for (int k = 0; k < 16; ++k) ram[0][0x100 + k] = (u8)g(); memcpy(ram[1], ram[0], sizeof ram[0]);
      c[1] = c[0]; for (int k = 0; k < 2; ++k) { c[k].ram = ram[k]; c[k].ram_size = 0x1000; c[k].hid2 = 0xA0000000; }
      o.e(&c[0]); o.r(&c[1]);
      if (!igual(c[0].ps[D].fpr, c[1].ps[D].fpr) || !igual(c[0].ps[D].ps1, c[1].ps[D].ps1) || c[0].cr != c[1].cr || memcmp(ram[0], ram[1], sizeof ram[0])) { ++mal; const f64 q = std::fabs(c[0].ps[D].fpr - c[1].ps[D].fpr); if (!(q <= std::fabs(c[0].ps[D].fpr) * 2e-7)) ++enorme;
        if (!*ej) snprintf(ej, sizeof ej, "a=%a b=%a c=%a exacta=%a/%a rapida=%a/%a", c[0].ps[A].fpr, c[0].ps[B].fpr, c[0].ps[C].fpr, c[0].ps[D].fpr, c[0].ps[D].ps1, c[1].ps[D].fpr, c[1].ps[D].ps1); } }
    if (mal) printf("%-14s modo%d distintas=%d (de mas de un ulp: %d) de %d  %s\n", o.n, modo, mal, enorme, N, ej); total += mal; }
  printf("total distintas: %d\n", total); }
