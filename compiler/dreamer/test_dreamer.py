# SPDX-License-Identifier: Apache-2.0
"""Exercise subtraction in all directions and preserve checked failure behavior."""
from pathlib import Path
import random
import subprocess
import sys
import tempfile

image = Path(sys.argv[1]).resolve()
here = Path(__file__).resolve().parent
limit = 2**31

def run(*args, **kwargs):
    return subprocess.run([image, *args], capture_output=True, timeout=15, **kwargs)

example = run(here / 'examples/difference.dream')
assert (example.returncode, example.stdout, example.stderr) == (0, b'42\n', b''), example

rng = random.Random(30649)
edges = [-limit, -limit + 1, -1, 0, 1, limit - 2, limit - 1]
pairs = [(a, b) for a in edges for b in edges]
pairs.extend((rng.randrange(-limit, limit), rng.randrange(-limit, limit)) for _ in range(256))
models = []
expected = []
for keyword in ('minus', 'ਘਟਾਓ'):
    for a, b in pairs:
        cases = (
            (f'remember v0 {a}; remember v1 {b};', 'v2', a - b),
            (f'remember v2 {a}; remember v1 {b};', 'v0', a + b),
            (f'remember v0 {a}; remember v2 {b};', 'v1', a - b),
        )
        for facts, goal, value in cases:
            models.append(f'{facts} {keyword} v2 v0 v1; dream {goal};')
            expected.append(str(value) if -limit <= value < limit else '!3')

syntax = [
    'minusv2 v0 v1; dream v2;',
    'ਘਟਾਓv2 v0 v1; dream v2;',
    'ਘਟਾਟ v2 v0 v1; dream v2;',
    'minus v2 v0 v0; dream v2;',
    'minus v2 v0; dream v2;',
    'minus v2 v0 v64; dream v2;',
]
shared = 'column v0; column v1; ਘਟਾਓ v2 v0 v1; dream v2;'
cases = [
    ('remember v0 52; remember v1 10; together v0 v1 v2; dream v2;', b'42\n'),
    ('remember v0 52; remember v1 10; minus v2 v0 v1; remember v2 41; dream v2;', b'!3\n'),
    ('remember v0 52; either v1 10 11; minus v2 v0 v1; dream v2;', b'!4\n'),
    ('remember v0 52; either v1 10 11; remember v2 42; minus v2 v0 v1; dream v1;', b'10\n'),
    ('minus v2 v0 v1; dream v2;', b'!4\n'),
]
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder) / 'rules.dream'
    path.write_text('\n'.join(models + syntax + [model for model, _ in cases]) + '\n', encoding='utf-8')
    out = ''.join(f'{value}\n' for value in expected + ['!2'] * len(syntax)).encode()
    out += b''.join(value for _, value in cases)
    batch = run('--batch', path)
    assert (batch.returncode, batch.stdout, batch.stderr) == (0, out, b''), batch

    # Consecutive models with the same rule suffix may reuse its normalized
    # relation words, but each model must still solve with its own facts.
    suffix = ' '.join(f'ਘਟਾਓ v{i} v{0 if i == 2 else i - 1} v1;' for i in range(2, 11))
    path.write_text(''.join(f'dream v10; remember v0 {n}; remember v1 1; {suffix}\n'
                            for n in (52, 51, -1)), encoding='utf-8')
    cached = run('--batch', path)
    assert (cached.returncode, cached.stdout, cached.stderr) == (0, b'43\n42\n-10\n', b''), cached

    path.write_text(
        'dream v2; remember v0 40; remember v1 2; together v2 v0 v1;\n'
        'dream v2; remember v0 41; remember v1 2; together v2 v0 v1;\n'
        'dream v2; remember v0 2147483647; remember v1 2; together v2 v0 v1;\n'
        'dream v2; remember v0 41; remember v1 2; minus v2 v0 v1;\n'
        'dream v2; remember v0 41; remember v1 2; minus v2 v0;\n'
        'dream v2; remember v0 42; remember v1 2; minus v2 v0 v1;\n',
        encoding='utf-8')
    cached_short = run('--batch', path)
    assert (cached_short.returncode, cached_short.stdout, cached_short.stderr) == (
        0, b'42\n43\n!3\n39\n!2\n40\n', b''), cached_short

    facts = Path(folder) / 'facts'
    path.write_text(shared, encoding='utf-8')
    facts.write_bytes(b'52 10\n10 52\n-2147483648 1\n')
    result = run('--shared', path, facts)
    assert (result.returncode, result.stdout, result.stderr) == (0, b'42\n-42\n!3\n', b''), result

    for model, status, stdout in (
        (shared, 2, b''),
        ('remember v0 52; together v0 v1 v2; dream v2;', 4, b''),
        ('remember v0 52; either v1 10 11; minus v2 v0 v1; dream v2;', 4, b''),
        ('remember v0 52; remember v1 10; minus v2 v0 v1; remember v2 41; dream v2;', 3, b''),
        ('remember v0 -2147483648; remember v1 1; minus v2 v0 v1; dream v2;', 3, b''),
        ('remember v63 52; remember v1 10; minus v2 v63 v1; dream v2;', 0, b'42\n'),
    ):
        path.write_text(model, encoding='utf-8')
        verified = run('--verify', path)
        plain = run(path)
        expected_run = (status, stdout, b'')
        for result in (verified, plain):
            assert (result.returncode, result.stdout, result.stderr) == expected_run, result

    # A longer graph exercises the optimized propagation path. Shuffling all
    # statements preserves the outcome, including checked unrepresentability.
    checked_orders = 0
    for anchor, delta in ((52, 1), (52, -1), (-limit, 1), (limit - 1, -1)):
        for length in (18, 60):
            links = [f'minus v{i} v{0 if i == 2 else i - 1} v1;'
                     for i in range(2, length + 2)]
            target = anchor - length * delta
            status = 0 if -limit <= target < limit else 3
            stdout = f'{target}\n'.encode() if status == 0 else b''
            lines = [f'dream v{length + 1};', f'remember v0 {anchor};',
                     f'remember v1 {delta};', *links]
            for _ in range(12):
                rng.shuffle(lines)
                path.write_text(' '.join(lines), encoding='utf-8')
                for result in (run('--verify', path), run(path)):
                    assert (result.returncode, result.stdout, result.stderr) == (status, stdout, b''), result
                checked_orders += 1

    path.write_bytes(b'remember v0 52; remember v1 10; minus v2 v0 v1; dream v2;\n\xff')
    invalid_utf8 = run('--batch', path)
    assert (invalid_utf8.returncode, invalid_utf8.stdout) == (2, b''), invalid_utf8
    with open('/dev/full', 'wb') as full:
        failed_write = subprocess.run([image, here / 'examples/difference.dream'],
                                      stdout=full, capture_output=False, timeout=5)
    assert failed_write.returncode == 74, failed_write
    with open('/dev/full', 'wb') as full:
        verified_write = subprocess.run([image, '--verify', here / 'examples/difference.dream'],
                                        stdout=full, timeout=5)
    assert verified_write.returncode == 74, verified_write

print(f'Dreamer passed {len(models) + len(syntax) + len(cases)} batch cases, {checked_orders} verified rule orders, and all I/O checks.')
