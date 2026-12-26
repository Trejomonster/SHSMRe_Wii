// Compara dos DLL recompiladas del mismo juego, funcion por funcion, con entradas identicas.
// Uso: comparar referencia.dll nueva.dll main.dol [intentos] [direccion_hex]
#include <windows.h>
#include <algorithm>
#include <atomic>
#include <cstdio>
#include <cstring>
#include <mutex>
#include <random>
#include <set>
#include <string>
#include <thread>
#include <vector>
#include "core/cpu.h"
#include "StaticRecompABI.h"

static const u32 kRam = 24u << 20, kEx = 64u << 20, kFin = 0x81700000u;
static u32 Be(const u8* p) { return u32(p[0]) << 24 | p[1] << 16 | p[2] << 8 | p[3]; }

// Vista plana, como la del runtime: MEM2 a 0x10000000 bytes de MEM1.
struct Vista { u8* p; u8* data() { return p; } u8& operator[](size_t i) { return p[i]; } };
static bool Hueco(u32 ea) { return (ea & 0xAC000000u) == 0x80000000u; }
struct Lado {
  CPUState c{}; Vista ram, ex; u64 ext = 0;
  Lado() { u8* b = (u8*)VirtualAlloc(nullptr, 0x20000000, MEM_RESERVE, PAGE_READWRITE);
    ram.p = (u8*)VirtualAlloc(b, 0x04001000, MEM_COMMIT, PAGE_READWRITE); ex.p = (u8*)VirtualAlloc(b + 0x10000000, 0x04001000, MEM_COMMIT, PAGE_READWRITE); }
  static u64 R(CPUState*, u32, u8) { return 0; }
  static void W(CPUState* c, u32 ea, u64 v, u8 n) { if (Hueco(ea)) return; auto* l = (Lado*)c->external_user_data; if (ver) printf("    W%u %08x = %llx pc=%08x\n", n * 8, ea, v, c->pc); if (n < 8) v &= (1ull << (n * 8)) - 1; l->ext = l->ext * 1099511628211ull + ea * 31ull + v * 7 + n; }
  static u32 R32(CPUState*, u32, u8) { return 0; }
  static void W32(CPUState*, u32, u32, u8) {}
  static void* P(CPUState*, u32, u32) { return nullptr; }
  static inline bool ver = false; static void F(CPUState* c, u32 w, u32 cia) { if (ver) printf("    interprete cia=%08x raw=%08x\n", cia, w); c->pc = cia + 4; if ((w >> 26) == 31 && ((w >> 1) & 0x3FF) == 339) c->gpr[(w >> 21) & 31] = 0; }
  static u32 SR(CPUState*, u16, u32) { return 0; }
  static void SW(CPUState*, u16, u32, u32) {}
  static void CC(CPUState*, u8, u32, u32) {}
};

int main(int argc, char** argv) {
  if (argc < 4) return 1;
  const int intentos = argc > 4 ? atoi(argv[4]) : 6;
  const u32 solo = argc > 5 ? strtoul(argv[5], nullptr, 16) : 0;
  const StaticRecompModuleDesc* m[2];
  for (int i = 0; i < 2; ++i) {
    HMODULE h = LoadLibraryA(argv[1 + i]);
    if (!h) { printf("no carga %s: %lu\n", argv[1 + i], GetLastError()); return 1; }
    m[i] = ((StaticRecompGetModuleFn)GetProcAddress(h, STATICRECOMP_GET_MODULE_SYMBOL))();
    if (m[i]->cpu_state_size != sizeof(CPUState)) { printf("CPUState distinto\n"); return 1; }
  }
  FILE* f = nullptr; fopen_s(&f, argv[3], "rb"); if (!f) return 1;
  std::vector<u8> d(8 << 20); d.resize(fread(d.data(), 1, d.size(), f)); fclose(f);
  std::vector<u8> base(kRam); std::set<u32> fs; u32 r13 = 0, r2 = 0;
  for (int i = 0; i < 18; ++i) { u32 o = Be(&d[i * 4]), a = Be(&d[72 + i * 4]), n = Be(&d[144 + i * 4]); if (n) memcpy(&base[a & 0x1FFFFFFF], &d[o], n); }
  for (int i = 0; i < 7; ++i) { u32 a = Be(&d[72 + i * 4]), n = Be(&d[144 + i * 4]);
    for (u32 p = a; p < a + n; p += 4) { u32 w = Be(&base[p & 0x1FFFFFFF]);
      if ((w >> 26) == 18 && (w & 3) == 1) { s32 k = s32(w << 6) >> 6 & ~3; u32 t = p + k; if (t >= 0x80003000 && t < 0x80400000) fs.insert(t); }
      u32 s = Be(&base[(p + 4) & 0x1FFFFFFF]);
      if (!r13 && (w >> 16) == 0x3DA0 && (s >> 16) == 0x61AD) r13 = w << 16 | (s & 0xFFFF);
      if (!r2 && (w >> 16) == 0x3C40 && (s >> 16) == 0x6042) r2 = w << 16 | (s & 0xFFFF); } }
  std::vector<u32> v(fs.begin(), fs.end()); if (solo) { v = {solo}; Lado::ver = true; } if (argc > 5 && argv[5][0] == '@') { v.clear(); FILE* q = nullptr; fopen_s(&q, argv[5] + 1, "r"); u32 a; while (q && fscanf_s(q, "%x", &a) == 1) v.push_back(a); if (q) fclose(q); }
  printf("%zu funciones, r13=%08x r2=%08x\n", v.size(), r13, r2);
  std::atomic<size_t> sig{0}; std::atomic<int> ok{0}, incompletas{0}, malas{0}; std::mutex mu;
  const ULONGLONG t0 = GetTickCount64();
  auto trabajo = [&] {
    Lado l[2];
    for (auto& x : l) memcpy(x.ram.data(), base.data(), kRam);
    for (size_t n; (n = sig++) < v.size();) {
      const u32 fn = v[n]; std::string info; int hechas = 0;
      for (int t = 0; t < intentos && info.empty(); ++t) {
        std::mt19937 g(fn * 31 + t); bool fin[2]{}; bool sucio = false;
        CPUState e{}; for (int r = 0; r < 32; ++r) {
          switch (g() % 4) { case 0: e.gpr[r] = g() % 64; break; case 1: e.gpr[r] = g(); break; default: e.gpr[r] = 0x81000000 + (g() % 0x40000) * 4; }
          e.ps[r].fpr = (double)(float)((int)(g() % 20001) - 10000) / 64.0f; e.ps[r].ps1 = (double)(float)((int)(g() % 20001) - 10000) / 128.0f; }
        e.gpr[1] = 0x816F0000; e.gpr[2] = r2; e.gpr[13] = r13; e.lr = kFin; e.pc = fn; e.msr = 0x2000 | 0x9032 & ~0x8000; e.hid2 = 0xA0000000; e.cr = g() & 0x0FFFFFFF;
        const u32 q[8] = {0, 0, 0x40004, 0x50005, 0x60006, 0x70007, 0x3D043D04, 0x3D073D07}; memcpy(e.gqr, q, sizeof q);
        const u32 sem = g();
        for (int i = 0; i < 2; ++i) { auto& x = l[i]; std::mt19937 h(sem);
          for (u32 a = 0x1000000; a < 0x1100000; a += 4) { u32 w = h(); if (w & 1) w = 0x81000000 | (w & 0xFFFFC); else if (w & 2) w &= 0x3F; x.ram[a] = w >> 24; x.ram[a + 1] = w >> 16; x.ram[a + 2] = w >> 8; x.ram[a + 3] = w; }
          x.c = e; x.ext = 0; auto& c = x.c; c.external_read = Lado::R; c.external_write = Lado::W; c.external_read32 = Lado::R32; c.external_write32 = Lado::W32; c.external_pointer = Lado::P;
          c.instruction_fallback = Lado::F; c.spr_read = Lado::SR; c.spr_write = Lado::SW; c.cache_control = Lado::CC; c.external_user_data = &x;
          c.ram = x.ram.data(); c.ram_size = kRam; c.exram = x.ex.data(); c.exram_size = kEx;
          if (m[i]->on_state_loaded) m[i]->on_state_loaded(&c);
          for (int s = 0; s < 60000; ++s) { if (c.pc == kFin) { fin[i] = true; break; } if (solo && t == 0 && s < 12) printf("  %s pc=%08x r3=%08x r4=%08x msr=%08x\n", i ? "nueva" : "ref  ", c.pc, c.gpr[3], c.gpr[4], c.msr); if (c.exception || !m[i]->dispatch(&c, c.pc)) break; c.downcount = 0; /* como el runtime */ } }
        auto &a = l[0].c, &b = l[1].c; char z[160];
        if (fin[0] && fin[1]) {
          ++hechas;
          for (int r = 0; r < 32; ++r) if ((r == 1 || r == 3 || r >= 13) && a.gpr[r] != b.gpr[r]) { sprintf_s(z, " r%d %08x/%08x", r, a.gpr[r], b.gpr[r]); info += z; }
          for (int r = 1; r < 32; ++r) if ((r == 1 || r >= 14) && memcmp(&a.ps[r].fpr, &b.ps[r].fpr, 8) && !(a.ps[r].fpr != a.ps[r].fpr && b.ps[r].fpr != b.ps[r].fpr)) { sprintf_s(z, " f%d %.9g/%.9g", r, a.ps[r].fpr, b.ps[r].fpr); info += z; }
          if (l[0].ext != l[1].ext) info += " mmio";
          if (memcmp(l[0].ram.data(), l[1].ram.data(), kRam)) { sucio = true; int k = 0;
            for (u32 p = 0; p < kRam && k < 3; p += 4) if (memcmp(&l[0].ram[p], &l[1].ram[p], 4) && !(p >= 0x16E0000 && p < 0x16F0000)) { sprintf_s(z, " [%08x] %08x/%08x", 0x80000000 + p, Be(&l[0].ram[p]), Be(&l[1].ram[p])); info += z; ++k; } }
        } else { sucio = true; if (fin[0] != fin[1]) { sprintf_s(z, " solo termina %s pc=%08x/%08x exc=%x/%x", fin[0] ? "ref" : "nueva", a.pc, b.pc, a.exception, b.exception); info += z; } }
        if (sucio || !info.empty()) for (auto& x : l) { memcpy(x.ram.data(), base.data(), kRam); }
      }
      if (!info.empty()) { ++malas; std::lock_guard<std::mutex> k(mu); printf("DIF %08x%s\n", fn, info.substr(0, 230).c_str()); fflush(stdout); }
      else if (hechas) ++ok; else ++incompletas;
    }
  };
  std::vector<std::thread> hilos; for (int i = 0; i < (solo ? 1 : 10); ++i) hilos.emplace_back(trabajo);
  for (auto& h : hilos) h.join();
  printf("iguales=%d distintas=%d sin_terminar=%d en %.1fs\n", ok.load(), malas.load(), incompletas.load(), (GetTickCount64() - t0) / 1000.0);
}
