# lib/quantum (slice 1)

Module `ਕੁਆਂਟਮ` (spellings PROPOSED), `lib/quantum/`.
Classical statevector quantum-circuit simulator in
Nirmal, with OpenQASM 2.0 export and a Bell-pair demo
app (`quantum_demo.nirmal`).

## Honest limits (read first)

- This is a **simulator on classical hardware**, not a
  quantum computer. It gives no quantum speedup (see
  `benchmarks/quantum_sim.py`: Grover simulation measured
  140x-1600x slower than classical scan), talks to no
  quantum hardware, and models no noise, decoherence,
  gate error or readout error.
- State is 2^n complex amplitudes (f64 real + imaginary).
  Memory and per-gate time grow exponentially, so qubits
  are hard-capped at **10** (1024 amplitudes, 16 KiB).
  `ਸ਼ੁਰੂ(n)` refuses n outside 1..10.
- Single instance, shared storage: build with
  `--single-core`, like `lib/core`. Not thread-safe.
- Recorded circuit cap is 256 operations. When full, a
  gate/measurement returns `ਝੂਠ`/`-1` and applies
  nothing, so the OpenQASM export is never silently
  incomplete. `ਸ਼ੁਰੂ` clears the record.
- Rotation angles are radians, `|theta| <= 100`, NaN
  refused. sin/cos are Taylor series after range
  reduction (no libm in the language surface), error
  below 1e-12 in that range.
- Measurement randomness is a seeded classical LCG
  (`ਬੀਜਰੱਖੋ`, default seed 12345) for reproducible
  tests/demos. It is not quantum randomness and not
  cryptographic.
- OpenQASM angles are exported with 6 decimal places;
  the simulator itself keeps full f64.

## API

Qubit 0 is the least significant bit of the basis-state
index. Invalid input returns `ਝੂਠ` / `-1` / `-1.0` and
changes nothing.

| Nirmal | Meaning |
|---|---|
| `ਸ਼ੁਰੂ(n)` | reset to \|0...0>, n = 1..10 qubits |
| `ਵੱਧਕਿਊਬਿਟ()` / `ਕਿਊਬਿਟਗਿਣਤੀ()` / `ਗੇਟਗਿਣਤੀ()` | cap 10 / current qubits / recorded ops |
| `ਐਕਸ(q)` `ਵਾਈ(q)` `ਜ਼ੈੱਡ(q)` `ਐਚ(q)` `ਐਸ(q)` `ਟੀ(q)` | X Y Z H S T gates |
| `ਸੀਐਕਸ(c,t)` `ਸੀਜ਼ੈੱਡ(c,t)` `ਸਵੈਪ(a,b)` | CX (CNOT), CZ, SWAP |
| `ਆਰਐਕਸ(q,theta)` `ਆਰਵਾਈ(q,theta)` `ਆਰਜ਼ੈੱਡ(q,theta)` | RX RY RZ rotations |
| `ਸੰਭਾਵਨਾ(q)` | P(qubit q measures 1) |
| `ਅਵਸਥਾਸੰਭਾਵਨਾ(s)` | P(basis state s) |
| `ਕੁੱਲਸੰਭਾਵਨਾ()` | sum of all probabilities (1.0 if valid) |
| `ਬੀਜਰੱਖੋ(seed)` | seed measurement PRNG |
| `ਮਾਪ(q)` | measure: collapse + renormalize, 0/1 |
| `ਕਯੂਏਐਸਐਮਬਣਾਓ()` | build OpenQASM 2.0 text in owned buffer |
| `ਕਯੂਏਐਸਐਮਲੰਬਾਈ()` / `ਕਯੂਏਐਸਐਮਬਾਈਟ(i)` / `ਕਯੂਏਐਸਐਮਬਰਾਬਰ(s)` | export length / byte / exact compare |

Example export (Bell pair, from the demo):

```qasm
OPENQASM 2.0;
include "qelib1.inc";
qreg q[2];
creg c[2];
h q[0];
cx q[0],q[1];
```

## Not claimed

Quantum speedup, quantum hardware access, noise models,
>10 qubits, density matrices, MPS/tensor-network
simulation, OpenQASM import/parsing, mid-circuit
classical feedback, multi-instance/thread-safe state,
pure native-kit build (the pure kit's native backend
does not yet support f64-array globals; existing
`lib/core`/`lib/json` also do not build on it — stage0
is the proof path for this slice).

## Evidence

- `lib/quantum/quantum_test.nirmal` exit 42 at -O0/-O2
  (stage0): X/Y/Z/S/T/H, Bell, GHZ-3, GHZ-10, SWAP, CZ
  interference, RX/RY/RZ, seeded measurement collapse,
  exact OpenQASM text (Bell + rotation/measure),
  invalid-input and 256-record-cap refusal.
- `lib/quantum/quantum_demo.nirmal` exit 42 at -O0/-O2,
  prints verified Bell probabilities + OpenQASM.
- CI harness: `compiler/tests/quantum_lib.rs`.
