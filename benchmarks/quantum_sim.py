#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Quantum-simulation experiments on classical hardware (owner rule:
test karo, wadhiya perform kare taan rakho, nahi taan sach likho).

1. Grover statevector simulation vs classical scan: simulation is
   140x-1600x SLOWER (measured 2026-12-12). Quantum speedup needs
   quantum hardware; the classical copy is for learning, not speed.
2. MPS (matrix product state, tensor network) vs statevector for a
   product/GHZ-style low-entanglement state: MPS memory is O(n*chi^2)
   instead of O(2^n), so it wins when entanglement is low and loses
   when entanglement is volume-law (chi must grow exponentially).

Pure stdlib. Usage: python3 benchmarks/quantum_sim.py
"""
import math
import time


def grover_sim(n):
    N = 1 << n
    target = N // 3
    amp = [1 / math.sqrt(N)] * N
    for _ in range(int(math.pi / 4 * math.sqrt(N))):
        amp[target] = -amp[target]
        mean = sum(amp) / N
        amp = [2 * mean - a for a in amp]
    return amp[target] ** 2


def classical_scan(n):
    N = 1 << n
    target = N // 3
    return next(i for i in range(N) if i == target)


def mps_ghz_memory(n, chi=2):
    """Bytes for an MPS with bond dimension chi: n sites, each a
    chi x 2 x chi tensor of float64. GHZ needs only chi=2 exactly."""
    return n * chi * 2 * chi * 8


def statevector_memory(n):
    return (1 << n) * 16  # complex128 amplitudes


def main():
    print("Grover simulation vs classical scan (jawab sahi, speed nahi):")
    for n in (12, 16):
        t = time.perf_counter(); classical_scan(n); ct = time.perf_counter() - t
        t = time.perf_counter(); p = grover_sim(n); gt = time.perf_counter() - t
        print(f"  N=2^{n}: scan {ct*1000:.1f}ms, sim {gt*1000:.1f}ms "
              f"({gt/max(ct,1e-9):.0f}x holi), p_target={p:.3f}")
    print("MPS (chi=2, GHZ exact) vs statevector memory:")
    for n in (20, 30, 50, 100):
        print(f"  n={n}: MPS {mps_ghz_memory(n)} B, "
              f"statevector {statevector_memory(n)/1e9:.3g} GB")
    print("Faisla: Grover nakal speed layi nahi; MPS/tensor-network "
          "low-entanglement layi rakho, volume-law te haar janda hai.")


if __name__ == "__main__":
    main()
