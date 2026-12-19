#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Summarize repeatable performance changes without substituting median for max."""
import argparse
import json
from pathlib import Path
from statistics import median

BASELINE = 'Previous Dreamer'
CANDIDATE = 'Dreamer'
PEERS = ('GCC', 'Clang', 'Rust', 'Zig')


def read(path):
    return json.loads(path.read_text())


def classify(reports, fixture):
    regressions = []
    fields = (
        ('median_ms', 'median runtime', 0.05),
        ('max_peak_rss_kib', 'peak RSS', 0.0),
    )
    for field, label, margin in fields:
        pairs = []
        peer_wins = []
        for report in reports:
            values = report['workloads'][fixture]
            before, after = values[BASELINE][field], values[CANDIDATE][field]
            pairs.append((before, after))
            best = min(values[name][field] for name in PEERS)
            peer_wins.append(before <= best and after > best)
        if all(after > before * (1 + margin) for before, after in pairs):
            regressions.append(f'{label} regressed in every repeat')
        if all(peer_wins):
            regressions.append(f'{label} lost a stock-peer lead in every repeat')
    maxima = [r['workloads'][fixture] for r in reports]
    if all(r[CANDIDATE]['max_ms'] > r[BASELINE]['max_ms'] * 1.05 for r in maxima):
        regressions.append('maximum runtime regressed in every repeat')
    return regressions


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('reports', nargs='+', type=Path)
    parser.add_argument('--out', required=True, type=Path)
    args = parser.parse_args()
    reports = [read(p) for p in args.reports]
    if len(reports) < 2 or len({r['seed'] for r in reports}) != len(reports):
        parser.error('provide at least two reports from different run orders')
    first = reports[0]
    for report in reports[1:]:
        for key in ('system', 'cpu_affinity', 'toolchains', 'artifacts', 'runs'):
            if report[key] != first[key]:
                parser.error(f'reports differ in {key}')
        if report['workloads'].keys() != first['workloads'].keys():
            parser.error('reports contain different workloads')

    sizes = first['artifacts']['rules']
    before, after = sizes[BASELINE]['stripped_bytes'], sizes[CANDIDATE]['stripped_bytes']
    best_size = min(sizes[n]['stripped_bytes'] for n in PEERS)
    matched_sizes = [
        details[name]['without_section_headers_bytes']
        for details in first['artifacts'].values() for name in PEERS
        if 'without_section_headers_bytes' in details[name]
    ]
    rows = []
    holds = 0
    stock_losses = []
    for fixture in first['workloads']:
        notes = classify(reports, fixture)
        holds += bool(notes)
        data = [r['workloads'][fixture] for r in reports]
        if not all(
            run[CANDIDATE]['median_ms'] < min(run[name]['median_ms'] for name in PEERS)
            for run in data
        ):
            stock_losses.append(fixture)
        old_runtime = median(r[BASELINE]['median_ms'] for r in data)
        new_runtime = median(r[CANDIDATE]['median_ms'] for r in data)
        fastest = min(PEERS, key=lambda n: median(r[n]['median_ms'] for r in data))
        peer_runtime = median(r[fastest]['median_ms'] for r in data)
        peak = max(r[CANDIDATE]['max_peak_rss_kib'] for r in data)
        worst = max(r[CANDIDATE]['max_ms'] for r in data)
        rows.append(f'| {fixture} | {old_runtime:.3f} | {new_runtime:.3f} | '
                    f'{fastest} {peer_runtime:.3f} | {worst:.3f} | {peak} | '
                    + (' · '.join(notes) or 'No repeatable regression flagged') + ' |')

    steady = [r['workloads']['steady-8000-ordinary'][CANDIDATE] for r in reports]
    max_time = max(row['max_ms'] for row in steady)
    max_rss = max(row['max_peak_rss_kib'] for row in steady)
    ceilings = after < 10000 and max_time < 1.5 and max_rss < 150
    verdict = 'HOLD' if holds or stock_losses or after > before or not ceilings else 'Ready for review'
    summary = [
        '# Dreamer comparison', '',
        f'**{verdict}.** {holds} workloads have a repeatable regression flag.',
        f'Beat every stock peer in every run order on {len(rows) - len(stock_losses)}/{len(rows)} workloads.',
        *(['Workloads without a repeated stock lead: ' + ', '.join(stock_losses) + '.']
          if stock_losses else []),
        '',
        f'Executable size {before:,} → {after:,} bytes. Smallest stock rules peer {best_size:,} bytes.',
        *([f'Smallest peer after applying the same section-header removal: {min(matched_sizes):,} bytes.']
          if matched_sizes else []),
        f'Ordinary 8,000-model maxima {max_time:.3f} ms and {max_rss} KiB.',
        f'Strict ceilings (<10,000 bytes, <1.5 ms, <150 KiB): {"passed" if ceilings else "pending"}.',
        '',
        '| Workload | Baseline median ms | Candidate median ms | Best stock median ms | '
        'Candidate max ms | Candidate peak KiB | Repeat check |',
        '| --- | ---: | ---: | ---: | ---: | ---: | --- |',
        *rows, '',
        'Runtime regressions above 5% must repeat in all run orders to be flagged. '
        'RSS and stock-lead checks use the same repeat rule. '
        'Raw measurements include one-off outliers. This report does not merge a candidate.',
    ]
    args.out.write_text('\n'.join(summary) + '\n')


if __name__ == '__main__':
    main()
