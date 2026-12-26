// Depurador minimo: ejecuta un programa y muestra la pila si falla.
// Uso: minidbg programa.exe args...
#define UNICODE
#include <windows.h>
#include <dbghelp.h>
#include <cstdio>
#include <string>
#pragma comment(lib, "dbghelp.lib")
int wmain() {
  const wchar_t* c = GetCommandLineW();
  bool q = false;
  while (*c && (q || *c != L' ')) { if (*c == L'"') q = !q; ++c; }
  while (*c == L' ') ++c;
  std::wstring cmd = c;
  STARTUPINFOW si{sizeof(si)}; PROCESS_INFORMATION pi{};
  if (!CreateProcessW(nullptr, cmd.data(), nullptr, nullptr, TRUE, DEBUG_ONLY_THIS_PROCESS, nullptr, nullptr, &si, &pi)) { printf("CreateProcess %lu\n", GetLastError()); return 2; }
  SymSetOptions(SYMOPT_UNDNAME | SYMOPT_DEFERRED_LOADS | SYMOPT_LOAD_LINES);
  bool sym = false; DEBUG_EVENT e;
  while (WaitForDebugEvent(&e, INFINITE)) {
    DWORD cont = DBG_CONTINUE;
    if (e.dwDebugEventCode == LOAD_DLL_DEBUG_EVENT && e.u.LoadDll.hFile) CloseHandle(e.u.LoadDll.hFile);
    if (e.dwDebugEventCode == CREATE_PROCESS_DEBUG_EVENT && e.u.CreateProcessInfo.hFile) CloseHandle(e.u.CreateProcessInfo.hFile);
    if (e.dwDebugEventCode == EXCEPTION_DEBUG_EVENT) {
      auto& x = e.u.Exception; const DWORD code = x.ExceptionRecord.ExceptionCode;
      if (code != EXCEPTION_BREAKPOINT) cont = DBG_EXCEPTION_NOT_HANDLED;
      if (code != EXCEPTION_BREAKPOINT && !x.dwFirstChance) {
        printf("[dbg] excepcion %08lX hilo %lu params", code, e.dwThreadId);
        for (DWORD i = 0; i < x.ExceptionRecord.NumberParameters && i < 4; ++i) printf(" %llx", (unsigned long long)x.ExceptionRecord.ExceptionInformation[i]);
        printf("\n");
        if (!sym) sym = SymInitialize(pi.hProcess, nullptr, TRUE);
        HANDLE t = OpenThread(THREAD_ALL_ACCESS, FALSE, e.dwThreadId);
        alignas(16) CONTEXT k{}; k.ContextFlags = CONTEXT_FULL; GetThreadContext(t, &k);
        // Salto a puntero nulo: la direccion de retorno esta en la cima de la pila.
        if (!k.Rip) { SIZE_T n; ReadProcessMemory(pi.hProcess, (void*)k.Rsp, &k.Rip, 8, &n); k.Rsp += 8; }
        STACKFRAME64 f{}; f.AddrPC = {k.Rip, 0, AddrModeFlat}; f.AddrStack = {k.Rsp, 0, AddrModeFlat}; f.AddrFrame = {k.Rbp, 0, AddrModeFlat};
        for (int i = 0; i < 30 && StackWalk64(IMAGE_FILE_MACHINE_AMD64, pi.hProcess, t, &f, &k, nullptr, SymFunctionTableAccess64, SymGetModuleBase64, nullptr) && f.AddrPC.Offset; ++i) {
          alignas(SYMBOL_INFO) char b[sizeof(SYMBOL_INFO) + 1024]{}; auto* s = (SYMBOL_INFO*)b; s->SizeOfStruct = sizeof(SYMBOL_INFO); s->MaxNameLen = 1000; DWORD64 d = 0;
          IMAGEHLP_MODULE64 m{sizeof(m)}; SymGetModuleInfo64(pi.hProcess, f.AddrPC.Offset, &m);
          printf("[dbg] #%02d %s!%s+0x%llx\n", i, m.ModuleName, SymFromAddr(pi.hProcess, f.AddrPC.Offset, &d, s) ? s->Name : "?", (unsigned long long)d);
        }
        CloseHandle(t); fflush(stdout);
      }
    }
    const bool fin = e.dwDebugEventCode == EXIT_PROCESS_DEBUG_EVENT;
    if (fin) printf("[dbg] salida %08lX\n", e.u.ExitProcess.dwExitCode);
    ContinueDebugEvent(e.dwProcessId, e.dwThreadId, cont);
    if (fin) return 0;
  }
}
