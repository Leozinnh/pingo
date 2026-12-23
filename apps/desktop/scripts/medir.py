"""Mede CPU, memória e fluidez do Pingo aberto, separando por ação.

Uso: python scripts/medir.py [segundos]
"""
import ctypes, statistics, sys, time
from ctypes import wintypes as w

sys.stdout.reconfigure(encoding="utf-8")
u, k, ps = ctypes.windll.user32, ctypes.windll.kernel32, ctypes.windll.psapi
u.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
k.OpenProcess.restype = w.HANDLE
k.GetProcessTimes.argtypes = [w.HANDLE] + [ctypes.POINTER(ctypes.c_uint64)] * 4
u.FindWindowW.restype = w.HWND


class Memoria(ctypes.Structure):
    _fields_ = [("cb", w.DWORD), ("faltas", w.DWORD)] + [
        (n, ctypes.c_size_t) for n in (
            "pico", "trabalho", "a", "b", "c", "d", "pagefile", "pico_pagefile", "privada")]


hwnd = u.FindWindowW("PingoMascote", None)
if not hwnd:
    sys.exit("O Pingo não está aberto.")
pid = w.DWORD()
u.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
proc = k.OpenProcess(0x0410, False, pid.value)
ps.GetProcessMemoryInfo.argtypes = [w.HANDLE, ctypes.POINTER(Memoria), w.DWORD]


def cpu():
    t = [ctypes.c_uint64() for _ in range(4)]
    k.GetProcessTimes(proc, *t)
    return (t[2].value + t[3].value) / 1e7


def memoria():
    m = Memoria(cb=ctypes.sizeof(Memoria))
    ps.GetProcessMemoryInfo(proc, ctypes.byref(m), m.cb)
    return m


def x_da_janela():
    r = w.RECT()
    u.GetWindowRect(hwnd, ctypes.byref(r))
    return r.left


duracao = float(sys.argv[1]) if len(sys.argv) > 1 else 55
total = {"parado": [0, 0], "andando": [0, 0]}
passos = []  # (segundos desde o passo anterior, pixels)
ctypes.windll.winmm.timeBeginPeriod(1)
fim = time.time() + duracao
maior = 0
while time.time() < fim:
    t0, c0, x0 = time.time(), cpu(), x_da_janela()
    x, quando = x0, None
    while time.time() < t0 + 1:
        time.sleep(0.001)
        novo, agora = x_da_janela(), time.perf_counter()
        if novo != x:
            if quando and agora - quando < 0.2:
                passos.append((agora - quando, abs(novo - x)))
            x, quando = novo, agora
    dt, dc = time.time() - t0, cpu() - c0
    acao = "andando" if abs(x_da_janela() - x0) > 20 else "parado"
    total[acao][0] += dt
    total[acao][1] += dc
    maior = max(maior, memoria().privada)

m = memoria()
nucleos = k.GetActiveProcessorCount(0xFFFF)
for acao, (t, c) in total.items():
    if t:
        print(f"{acao}: {c / t * 100:.2f}% de um núcleo, {c / t * 100 / nucleos:.3f}% do PC ({t:.0f} s)")
print(f"memória privada: {m.privada / 2**20:.1f} MB (maior no período {maior / 2**20:.1f}); "
      f"em uso com partes compartilhadas: {m.trabalho / 2**20:.1f} MB; pico {m.pico / 2**20:.1f} MB")

if len(passos) > 100:
    tempos = sorted(t * 1000 for t, _ in passos)
    comum = statistics.mode(p for _, p in passos)
    iguais = sum(p == comum for _, p in passos) / len(passos)
    meio = statistics.median(tempos)
    atrasos = sum(t > 2 * meio for t in tempos) / len(tempos)
    print(f"fluidez: um passo a cada {meio:.1f} ms ({1000 / meio:.0f} por segundo), 99% em até "
          f"{tempos[int(len(tempos) * .99)]:.1f} ms; {iguais:.1%} dos passos com {comum} px; "
          f"{atrasos:.2%} atrasados ({len(passos)} passos)")
