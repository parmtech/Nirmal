#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Compare matched Dreamer workloads on one Linux runner."""
import argparse
import fcntl
import hashlib
import json
import os
from pathlib import Path
import platform
import random
from statistics import median
import subprocess
import tempfile
from time import perf_counter_ns

from fixtures import models, packed_models, shared_models

HERE = Path(__file__).resolve().parent


def checked(command, expected, inherited, *, peak=False):
    start = perf_counter_ns()
    result = subprocess.run(command, capture_output=True, pass_fds=inherited, timeout=30)
    elapsed_ms = (perf_counter_ns() - start) / 1e6
    if result.returncode or result.stdout != expected:
        raise SystemExit(f'Wrong status or output from {command!r}: {result.returncode}')
    if peak:
        lines = result.stderr.decode().splitlines()
        if len(lines) != 3 or not lines[1].startswith('peak exit '):
            raise SystemExit(f'Peak RSS probe failed for {command!r}')
        return int(lines[1].split()[-1])
    if result.stderr:
        raise SystemExit(f'Unexpected stderr from {command!r}: {result.stderr!r}')
    return elapsed_ms


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--dreamer', required=True, type=Path)
    parser.add_argument('--baseline', type=Path)
    parser.add_argument('--previous-candidate', type=Path)
    parser.add_argument('--zig', default='zig')
    parser.add_argument('--clang', default='clang')
    parser.add_argument('--out', required=True, type=Path)
    parser.add_argument('--runs', type=int, default=21)
    parser.add_argument('--seed', type=int, default=173296)
    args = parser.parse_args()
    if args.runs < 1:
        parser.error('--runs must be at least 1')
    rng = random.Random(args.seed)
    versions = {
        name: subprocess.check_output([cc, flag], text=True).splitlines()[0]
        for name, cc, flag in (
            ('GCC', 'gcc', '--version'), ('Clang', args.clang, '--version'),
            ('Rust', 'rustc', '--version'), ('Zig', args.zig, 'version'),
        )
    }
    report = {
        'system': platform.platform(), 'cpu_affinity': sorted(os.sched_getaffinity(0)),
        'toolchains': versions, 'runs': args.runs, 'seed': args.seed, 'workloads': {},
    }
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        binaries = {}
        for kind, stem in (('rules', 'rules'), ('packed', 'chains'), ('shared', 'jobs')):
            peers = {name: root / f'{name}-{kind}' for name in versions}
            for name, cc in (('GCC', 'gcc'), ('Clang', args.clang)):
                subprocess.run([cc, '-std=c11', '-O2', HERE / f'{stem}.c', '-o', peers[name]], check=True)
            subprocess.run(['rustc', '--edition=2021', '-O', HERE / f'{stem}.rs', '-o', peers['Rust']], check=True)
            subprocess.run([args.zig, 'build-exe', '-O', 'ReleaseFast', HERE / f'{stem}.zig',
                            '--cache-dir', root / f'zig-cache-{kind}', f'-femit-bin={peers["Zig"]}'], check=True)
            for path in peers.values():
                subprocess.run(['strip', '--strip-all', '--remove-section=.comment', path], check=True)
            peers['Dreamer'] = args.dreamer.resolve()
            if args.baseline:
                peers['Previous Dreamer'] = args.baseline.resolve()
            if args.previous_candidate:
                peers['Previous compact Dreamer'] = args.previous_candidate.resolve()
            binaries[kind] = peers
        probe = root / 'peak-probe'
        subprocess.run(['gcc', '-std=c11', '-O2', HERE / 'peak_probe.c', '-o', probe], check=True)
        report['artifacts'] = {
            kind: {
                name: {'stripped_bytes': p.stat().st_size, 'sha256': hashlib.sha256(p.read_bytes()).hexdigest()}
                for name, p in peers.items()
            } for kind, peers in binaries.items()
        }
        # Keep timing the stock executables as built. For size, also
        # measure copies with the same section-header removal as Dreamer.
        compact = root / 'peer-without-sections'
        for kind, peers in binaries.items():
            for name in versions:
                subprocess.run(['strip', '--strip-section-headers',
                                '-o', compact, peers[name]], check=True)
                report['artifacts'][kind][name]['without_section_headers_bytes'] = compact.stat().st_size
        input_path = root / 'input'
        cases = [(n, 'rules', payload, want) for n, (payload, want) in models().items()]
        cases.extend((n, 'packed', payload, want) for n, payload, want in packed_models())
        cases.extend((n, 'shared', payload, want) for n, payload, want in shared_models())
        for fixture, kind, payload, expected in cases:
            for mode in ('ordinary', 'sealed'):
                fd = None
                inherited = ()
                if mode == 'ordinary':
                    input_path.write_bytes(payload)
                    path = input_path
                else:
                    fd = os.memfd_create('dreamer-benchmark', os.MFD_ALLOW_SEALING)
                    assert os.write(fd, payload) == len(payload)
                    fcntl.fcntl(fd, getattr(fcntl, 'F_ADD_SEALS', 1033), 0x0e)
                    path = f'/proc/self/fd/{fd}'
                    inherited = (fd,)
                try:
                    mode_args = {
                        'rules': ['--batch'],
                        'packed': ['--chain-stream', HERE / 'reverse.dream'],
                        'shared': ['--shared', HERE / 'shared.dream'],
                    }[kind]
                    commands = {n: [p, *mode_args, path] if 'Dreamer' in n else [p, path]
                                for n, p in binaries[kind].items()}
                    timings = {n: [] for n in commands}
                    peaks = {n: [] for n in commands}
                    for _ in range(args.runs):
                        for name in rng.sample(list(commands), len(commands)):
                            timings[name].append(checked(commands[name], expected, inherited))
                    for _ in range(5):
                        for name in rng.sample(list(commands), len(commands)):
                            peaks[name].append(checked([probe, *commands[name]], expected, inherited, peak=True))
                    report['workloads'][f'{fixture}-{mode}'] = {
                        name: {
                            'complete_ms': timings[name], 'median_ms': median(timings[name]),
                            'max_ms': max(timings[name]), 'peak_rss_kib': peaks[name],
                            'max_peak_rss_kib': max(peaks[name]),
                        } for name in commands
                    }
                finally:
                    if fd is not None:
                        os.close(fd)
    args.out.write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    main()
