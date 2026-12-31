# SPDX-License-Identifier: Apache-2.0
"""Build and execute integrated library slices, each in an isolated process."""
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
CASES = """
lib/freestanding/hash32
lib/freestanding/base64
lib/freestanding/varint
lib/freestanding/glob_match
lib/freestanding/ipv4
kernel/volume_image
compiler/native/aarch64
compiler/selfhost/target_guard
kernel/handle_table
kernel/ipc_endpoint
lib/compress/rle_lz
lib/freestanding/arena
lib/freestanding/audio_mixer
lib/freestanding/bits
lib/freestanding/block_allocator
lib/freestanding/byte_ring
lib/freestanding/byte_slice
lib/freestanding/checksum16
lib/freestanding/crypto_chain
lib/freestanding/dynamic_array
lib/freestanding/fixed_buffer
lib/freestanding/framebuffer
lib/freestanding/game_loop
lib/freestanding/gdt
lib/freestanding/gpio
lib/freestanding/hash_map_set
lib/freestanding/i2c
lib/freestanding/idt_gate
lib/freestanding/math_ext
lib/freestanding/memory_align
lib/freestanding/pagetable
lib/freestanding/random
lib/freestanding/result_code
lib/freestanding/spi
lib/freestanding/syscall_abi
lib/freestanding/task_queue
lib/freestanding/tensor
lib/freestanding/text_ascii
lib/freestanding/text_search
lib/freestanding/time_date
lib/freestanding/uart16550
lib/freestanding/utf8_validator
lib/json/json_builder
lib/net/dns_parse
lib/net/http_parse
lib/path/path_norm
lib/quantum/quantum
lib/storage/kv
lib/storage/page
mobile/mobile
samples/cli/kv_cli
samples/web/web_core
""".split()
DEMOS = {
    "mobile/examples/notes_app": "mobile/mobile.nirmal",
    "mobile/appkit_test": "mobile/ui.nirmal",
    "mobile/examples/hello_mobile": "mobile/mobile.nirmal",
    "lib/freestanding/tiny_inference_demo": "lib/freestanding/tensor.nirmal",
}
MOBILE = ["mobile/input.nirmal", "mobile/storage.nirmal", "mobile/network.nirmal", "mobile/sensors.nirmal"]
EXTRA = {
    "mobile/appkit_test": MOBILE,
    "mobile/examples/notes_app": ["mobile/ui.nirmal", *MOBILE],
    "lib/freestanding/game_loop": ["lib/freestanding/framebuffer.nirmal",
                                   "lib/freestanding/audio_mixer.nirmal"],
    "samples/cli/kv_cli": ["lib/storage/kv.nirmal"],
}


def main(compiler, check_only=False):
    failed = []
    with tempfile.TemporaryDirectory() as tmp:
        for stem in [*CASES, *DEMOS]:
            inputs = [stem + "_test.nirmal", stem + ".nirmal", *EXTRA.get(stem, [])]
            if stem in DEMOS:
                inputs = [stem + ".nirmal", DEMOS[stem], *EXTRA.get(stem, [])]
            for opt in (["check"] if check_only else ["-O0", "-O2"]):
                out = Path(tmp) / (Path(stem).name + opt)
                cmd = [compiler, "check" if check_only else "build", *inputs, "--single-core"]
                if not check_only:
                    cmd.extend([opt, "-o", out])
                try:
                    subprocess.run(cmd, cwd=ROOT, timeout=45, check=True)
                    if not check_only:
                        status = subprocess.run([out], timeout=10).returncode
                        if status != 42:
                            raise ValueError(f"exit {status}, expected 42")
                except (subprocess.SubprocessError, ValueError) as exc:
                    print(f"FAIL {stem} {opt}: {exc}", flush=True)
                    failed.append((stem, opt))
    print(f"{len(CASES)} slices and {len(DEMOS)} demos, failures {failed}", flush=True)
    return int(bool(failed))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2:] == ["--check"]))
