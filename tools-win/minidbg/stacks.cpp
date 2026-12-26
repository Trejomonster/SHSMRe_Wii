// Vuelca la pila de todos los hilos de un proceso, tambien los dormidos. Uso: pilas PID
#include <windows.h>
#include <dbghelp.h>
#include <tlhelp32.h>
#include <cstdio>
#include <cstdlib>
#pragma comment(lib, "dbghelp.lib")
static BOOL CALLBACK Ventana(HWND w, LPARAM pid) {
  DWORD q = 0; GetWindowThreadProcessId(w, &q);
  if (q == (DWORD)pid && IsWindowVisible(w)) { char c[80]{}, t[300]{}; GetClassNameA(w, c, 80); GetWindowTextA(w, t, 300); printf("ventana [%s] %s\n", c, t);
    EnumChildWindows(w, [](HWND h, LPARAM) -> BOOL { char x[600]{}; GetWindowTextA(h, x, 600); if (x[0]) printf("   hijo: %s\n", x); return TRUE; }, 0); }
  return TRUE;
}
int main(int argc, char** argv) {
  if (argc < 2) return 1;
  const DWORD pid = atoi(argv[1]);
  EnumWindows(Ventana, pid);
  HANDLE p = OpenProcess(PROCESS_ALL_ACCESS, FALSE, pid); if (!p) return 2;
  SymSetOptions(SYMOPT_UNDNAME | SYMOPT_DEFERRED_LOADS); SymInitialize(p, nullptr, TRUE);
  HANDLE s = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0); THREADENTRY32 te{sizeof(te)};
  for (BOOL ok = Thread32First(s, &te); ok; ok = Thread32Next(s, &te)) {
    if (te.th32OwnerProcessID != pid) continue;
    HANDLE h = OpenThread(THREAD_ALL_ACCESS, FALSE, te.th32ThreadID); if (!h) continue;
    wchar_t* d = nullptr; GetThreadDescription(h, &d);
    printf("\n### %lu '%ls'\n", te.th32ThreadID, d ? d : L"");
    SuspendThread(h);
    alignas(16) CONTEXT k{}; k.ContextFlags = CONTEXT_FULL; GetThreadContext(h, &k);
    STACKFRAME64 f{}; f.AddrPC = {k.Rip, 0, AddrModeFlat}; f.AddrStack = {k.Rsp, 0, AddrModeFlat}; f.AddrFrame = {k.Rbp, 0, AddrModeFlat};
    for (int m = 0; m < 22 && StackWalk64(IMAGE_FILE_MACHINE_AMD64, p, h, &f, &k, nullptr, SymFunctionTableAccess64, SymGetModuleBase64, nullptr) && f.AddrPC.Offset; ++m) {
      alignas(SYMBOL_INFO) char b[sizeof(SYMBOL_INFO) + 512]{}; auto* y = (SYMBOL_INFO*)b; y->SizeOfStruct = sizeof(SYMBOL_INFO); y->MaxNameLen = 500; DWORD64 o = 0;
      IMAGEHLP_MODULE64 mi{sizeof(mi)}; SymGetModuleInfo64(p, f.AddrPC.Offset, &mi);
      printf("  %s!%.120s\n", mi.ModuleName, SymFromAddr(p, f.AddrPC.Offset, &o, y) ? y->Name : "?");
    }
    ResumeThread(h);
  }
}
