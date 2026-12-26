// Perfilador por muestreo: indica en que funciones pasan el tiempo los hilos mas activos.
// Uso: muestreo PID segundos
#include <windows.h>
#include <dbghelp.h>
#include <tlhelp32.h>
#include <algorithm>
#include <cstdio>
#include <cstdlib>
#include <map>
#include <set>
#include <string>
#include <vector>
#pragma comment(lib, "dbghelp.lib")
#pragma comment(lib, "winmm.lib")
extern "C" __declspec(dllimport) unsigned __stdcall timeBeginPeriod(unsigned);

static unsigned long long Cpu(HANDLE t) {
  FILETIME c, e, k, u;
  if (!GetThreadTimes(t, &c, &e, &k, &u)) return 0;
  return ((unsigned long long)k.dwHighDateTime << 32 | k.dwLowDateTime) + ((unsigned long long)u.dwHighDateTime << 32 | u.dwLowDateTime);
}
struct Hilo { DWORD id; HANDLE h; unsigned long long t0, d; };

int main(int argc, char** argv) {
  if (argc < 3) return 1;
  const DWORD pid = atoi(argv[1]); const int seg = atoi(argv[2]);
  timeBeginPeriod(1);
  HANDLE p = OpenProcess(PROCESS_ALL_ACCESS, FALSE, pid);
  if (!p) { printf("OpenProcess %lu\n", GetLastError()); return 1; }
  SymSetOptions(SYMOPT_UNDNAME | SYMOPT_DEFERRED_LOADS);
  SymInitialize(p, nullptr, TRUE);
  std::vector<Hilo> hs;
  HANDLE s = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0); THREADENTRY32 te{sizeof(te)};
  for (BOOL ok = Thread32First(s, &te); ok; ok = Thread32Next(s, &te))
    if (te.th32OwnerProcessID == pid) { HANDLE h = OpenThread(THREAD_ALL_ACCESS, FALSE, te.th32ThreadID); if (h) hs.push_back({te.th32ThreadID, h, Cpu(h), 0}); }
  Sleep(1000);
  for (auto& h : hs) h.d = Cpu(h.h) - h.t0;
  std::sort(hs.begin(), hs.end(), [](auto& a, auto& b) { return a.d > b.d; });
  for (size_t n = 0; n < hs.size() && n < 3 && hs[n].d > 500000; ++n) {
    std::map<std::string, int> ex, in, mod; int total = 0;
    const ULONGLONG fin = GetTickCount64() + seg * 1000;
    while (GetTickCount64() < fin) {
      Sleep(1);
      if (SuspendThread(hs[n].h) == (DWORD)-1) break;
      alignas(16) CONTEXT k{}; k.ContextFlags = CONTEXT_FULL; GetThreadContext(hs[n].h, &k);
      STACKFRAME64 f{}; f.AddrPC = {k.Rip, 0, AddrModeFlat}; f.AddrStack = {k.Rsp, 0, AddrModeFlat}; f.AddrFrame = {k.Rbp, 0, AddrModeFlat};
      DWORD64 pcs[24]; int m = 0;
      while (m < 24 && StackWalk64(IMAGE_FILE_MACHINE_AMD64, p, hs[n].h, &f, &k, nullptr, SymFunctionTableAccess64, SymGetModuleBase64, nullptr) && f.AddrPC.Offset) pcs[m++] = f.AddrPC.Offset;
      ResumeThread(hs[n].h);
      if (n == 0 && argc > 3 && m > 0) { static FILE* o = fopen(argv[3], "w"); IMAGEHLP_MODULE64 mi{sizeof(mi)}; if (SymGetModuleInfo64(p, pcs[0], &mi)) fprintf(o, "%s %llx\n", mi.ModuleName, pcs[0] - mi.BaseOfImage); fflush(o); }
      std::set<std::string> vistos;
      for (int i = 0; i < m; ++i) {
        alignas(SYMBOL_INFO) char b[sizeof(SYMBOL_INFO) + 512]{}; auto* y = (SYMBOL_INFO*)b; y->SizeOfStruct = sizeof(SYMBOL_INFO); y->MaxNameLen = 500; DWORD64 d = 0;
        IMAGEHLP_MODULE64 mi{sizeof(mi)}; if (!SymGetModuleInfo64(p, pcs[i], &mi)) strcpy_s(mi.ModuleName, "(jit)");
        std::string nom = std::string(mi.ModuleName) + "!" + (SymFromAddr(p, pcs[i], &d, y) ? std::string(y->Name).substr(0, 110) : "?");
        if (i == 0) { ex[nom]++; mod[mi.ModuleName]++; }
        if (vistos.insert(nom).second) in[nom]++;
      }
      ++total;
    }
    wchar_t* desc = nullptr; GetThreadDescription(hs[n].h, &desc);
    printf("\n### hilo %lu '%ls' uso=%.0f%% muestras=%d\n", hs[n].id, desc ? desc : L"", hs[n].d / 100000.0, total);
    auto top = [&](const char* t, std::map<std::string, int>& c, size_t lim) {
      std::vector<std::pair<int, std::string>> v; for (auto& [a, b] : c) v.push_back({b, a});
      std::sort(v.rbegin(), v.rend()); printf("-- %s\n", t);
      for (size_t i = 0; i < v.size() && i < lim; ++i) printf("%5.1f%% %s\n", 100.0 * v[i].first / total, v[i].second.c_str());
    };
    top("modulos", mod, 6); top("propio", ex, 40); top("acumulado", in, 90);
  }
}
