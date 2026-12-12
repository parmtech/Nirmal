# SPDX-License-Identifier: Apache-2.0
"""Boot-time experiment: QEMU start to first shell prompt, O0 vs O2.

Optional tool; run after kernel/smoke.sh --build-only. QEMU TCG on a
shared-CPU VM, so numbers compare O0/O2 on one machine only.
"""
import select
import statistics
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from terminal import qemu_command

PROMPT = "ਨਿਰਮਲ> ".encode()


def boot_once(opt):
    start = time.monotonic()
    proc = subprocess.Popen(qemu_command(opt), stdin=subprocess.PIPE,
                            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    data = b""
    try:
        while PROMPT not in data:
            if time.monotonic() - start > 15:
                raise TimeoutError(opt)
            ready, _, _ = select.select([proc.stdout], [], [], 0.1)
            if ready:
                chunk = proc.stdout.read1(4096)
                if not chunk:
                    break
                data += chunk
        elapsed = time.monotonic() - start
        proc.stdin.write("ਬੰਦ ਕਰੋ\n".encode())
        proc.stdin.flush()
        proc.wait(timeout=10)
        return elapsed
    finally:
        if proc.poll() is None:
            proc.kill()


for opt in ("O0", "O2"):
    times = [boot_once(opt) for _ in range(5)]
    print(f"{opt} boot-to-prompt median {statistics.median(times)*1000:.0f}ms "
          f"range {min(times)*1000:.0f}-{max(times)*1000:.0f}ms (5 boots)")
