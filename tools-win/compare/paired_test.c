#include "core/cpu.h"
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
static u64 s = 88172645463325252ull; static u64 rnd(void) { s ^= s << 13; s ^= s >> 7; s ^= s << 17; return s; }
static f64 val(void) { static const u64 e[] = {0,0x8000000000000000ull,0x7FF0000000000000ull,0xFFF0000000000000ull,0x7FF8000000000001ull,0x7FF0000000000123ull,0x0000000000000001ull,0x000FFFFFFFFFFFFFull,0x3810000000000000ull,0x380FFFFFFFFFFFFFull,0x47EFFFFFE0000000ull,0x47EFFFFFF0000000ull,0x36A0000000000000ull,0x3FF0000010000000ull,0x7FEFFFFFFFFFFFFFull};
  switch (rnd() % 8) { case 0: return f64_value(e[rnd() % 15]); case 1: return f64_value(rnd()); case 2: return (f64)(s32)(rnd() % 4096) - 2048; case 3: return f64_value((rnd() & 0x801FFFFFFFFFFFFFull) | 0x3800000000000000ull); default: { u32 b = (u32)rnd(); b = (b & 0x807FFFFF) | ((100 + rnd() % 56) << 23); f32 f; memcpy(&f, &b, 4); return f; } } }
int main(int c, char** v) { FILE* o = fopen(v[1], "wb"); static u8 ram[64]; u64 lento = 0; (void)c; (void)lento;
  for (int i = 0; i < 6000000; ++i) { CPUState k; memset(&k, 0, sizeof k); k.ram = ram; k.ram_size = 64; k.hid2 = 0xA0000000;
    for (int r = 0; r < 4; ++r) { k.ps[r].fpr = val(); k.ps[r].ps1 = val(); } k.fpscr = (rnd() & 7) | (rnd() % 4 ? 0 : 0x80) | ((u32)rnd() & 0x60000); ppc_fpscr_control_updated(&k);
    u8 d = rnd() % 4; bool x = rnd() & 1, y = rnd() & 1; int op = rnd() % 11; for (int q = 0; q < 8; ++q) ram[q] = (u8)rnd(); k.gqr[1] = (u32)rnd() & 0x3F073F07; 
    switch (op) { case 0: ppc_ps_add_op(&k,d,1,2); break; case 1: ppc_ps_sub_op(&k,d,1,2); break; case 2: ppc_ps_mul_op(&k,d,1,2); break; case 3: ppc_ps_muls0(&k,d,1,2); break; case 4: ppc_ps_muls1(&k,d,1,2); break; case 5: case 6: ppc_ps_madd_op(&k,d,1,2,3,x,y); break; case 7: ppc_ps_madds0(&k,d,1,2,3); break; case 8: ppc_ps_madds1(&k,d,1,2,3); break; case 9: ppc_psq_load(&k,d,0x80000000,x,1,false,0); break; case 10: ppc_psq_store(&k,d,0x80000000,x,1,false,0); }
    u32 t[8] = {op, k.fpscr}; memcpy(t + 2, &k.ps[d].fpr, 8); memcpy(t + 4, &k.ps[d].ps1, 8); memcpy(t + 6, ram, 8); fwrite(t, 1, 32, o); }
  fclose(o); return 0; }
