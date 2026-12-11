# SPDX-License-Identifier: Apache-2.0
"""Exercise the reader against a real volume written by the K5.1 shell."""
import os
import subprocess
import sys
import tempfile
from pathlib import Path

from console_test import boot, bye, ok, out, old, new
from volume_init import initialize

names = ["ਕੰਮ", "ਨੋਟ", "ਕੰਮ/ਚਿੱਠੀ", "ਖਾਲੀ", "A  B"]
sample = out / "reader-demo.img"
reader = Path("compiler/target/release/examples/nirmal-reader")
listing = 'ਫੋਲਡਰ  "ਕੰਮ/"\n1  "ਨੋਟ"\n2  "ਕੰਮ/ਚਿੱਠੀ"\n3  "ਖਾਲੀ"\n4  "A  B"'
which = listing + "\nਕਿਹੜੀ ਫ਼ਾਈਲ? ਨੰਬਰ ਜਾਂ ਦੋਹਰੇ ਹਵਾਲਾ ਚਿੰਨ੍ਹਾਂ ਵਿੱਚ ਨਾਂ ਲਿਖੋ।"
unknown = "ਗੱਲ ਸਾਫ਼ ਨਹੀਂ ਹੋਈ। ਫ਼ਾਈਲਾਂ ਵਿਖਾਉਣ ਜਾਂ ਪੜ੍ਹਨ ਲਈ ਕਹੋ।"
note = f'"ਨੋਟ" → "{old}"'
letter = f'"ਕੰਮ/ਚਿੱਠੀ" → "{new}"'
ask_note = '"ਨੋਟ" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ।'
ask_letter = '"ਕੰਮ/ਚਿੱਠੀ" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ।'
turns = [
    ("ਮੈਨੂੰ ਸਾਰੀਆਂ ਫ਼ਾਈਲਾਂ ਵਿਖਾ ਦੇ", listing),
    ('ਫਾਈਲ "ਨੋਟ" ਪੜ੍ਹੋ', note),
    ('file "ਕੰਮ/ਚਿੱਠੀ" open kar de', letter),
    ("ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ", ask_note),
    ("ਨਹੀਂ", "ਠੀਕ ਏ, ਫ਼ਾਈਲ ਨਹੀਂ ਪੜ੍ਹੀ।"),
    ("ਹਾਂ", unknown),
    ("ਏਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", ask_letter),
    ("ਹਾਂ ਜੀ", letter),
    ("ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ", ask_note),
    ("haan", note),
    ("ਸੰਦਰਭ ਭੁੱਲ ਜਾਓ", "ਪਿਛਲੀ ਗੱਲ ਭੁੱਲ ਗਈ ਹਾਂ।"),
    ("ਉਹਦੇ ਅੰਦਰ ਕੀ ਲਿਖਿਆ ਏ?", which),
    ("ਦੂਜੀ ਵਾਲੀ", ask_letter),
    ("ہاں", letter),
    ('ਫਾਈਲ "ਨੋਟ" ਦੇ ਅੰਦਰ ਕੀ ਲਿਖਿਆ ਏ?', ask_note),
    ("files dikhao", listing),
    ("ਹਾਂ", unknown),
    ('"ਨੋਟ" ਨਾ ਮਿਟਾਈਂ', "ਕੁਝ ਵੀ ਨਹੀਂ ਮਿਟਾਇਆ।"),
    ('ਮਿਟਾਓ "ਨੋਟ"', unknown),
    ('"ਕੰਮ" ਖੋਲ੍ਹੋ', "ਇਹ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।"),
    ('"A B" ਵਿਖਾ', "ਇਹ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।"),
    ('"A  B" ਪੜ੍ਹ ਕੇ ਵਿਖਾ', '"A  B" → "ਮਿਟਾ ਦੇ"'),
    ('فائل "ਖਾਲੀ" پڑھو', '"ਖਾਲੀ" → ""'),
    ('"ਨੋਟ" ਖੋਲ੍ਹੋ', note),
]


def protocol(opt, disk):
    count = "".join(f"{'D' if i == 0 else 'F'}{i:02}:{name.encode().hex()}\n"
                    for i, name in enumerate(names)) + "END\n"
    text = "T:" + old.encode().hex() + "\n"
    malformed = ["", "R", "R0", "R00", "R05", "R16", "R-1", "R001", "R01 ", "Qx", "L ",
                 "R01" + " "*256, b"R01\0", b"R0X\x081", b"R01\x7f", b"R01\xff",
                 'rm "ਨੋਟ"', 'write "ਨੋਟ" "x"', 'run "greet"']
    boot(opt, "reader-wire", disk, [
        ("L", count), ("R01", text), ("R03", "T:\n"),
        *((line, "ERR\n") for line in malformed),
        ("L", count), ("R01", text), ("Q", "")
    ], 0, 0, reader=True)


def launch(opt, disk, refused=False):
    args = [reader, "--opt", opt, "--disk", disk]
    if os.getenv("GITHUB_ACTIONS") and opt == "O2":
        # Exercise the actual artifact layout, including the default image.
        args = [Path("results/nirmal-reader")]
        if refused:
            args.extend(["--disk", disk])
    source = "".join(line + "\n" for line, _ in turns) + '/quit\n"ਨੋਟ" ਪੜ੍ਹੋ\n'
    result = subprocess.run(args, input=source.encode(), capture_output=True, timeout=30)
    if refused:
        if result.returncode != 1 or result.stdout or b"NIRMAL_VOLUME_REJECTED" not in result.stderr:
            raise ValueError(f"expected volume rejection, got {result.returncode} {result.stderr!r}")
        return
    expected = "".join(reply + "\n" for _, reply in turns).encode()
    (out / f"dialogue-{opt}.input").write_text(source, encoding="utf-8")
    (out / f"dialogue-{opt}.txt").write_bytes(result.stdout)
    (out / f"dialogue-{opt}.expected").write_bytes(expected)
    if result.returncode or result.stderr or result.stdout != expected:
        print(result.stdout.decode(errors="replace"), flush=True)
        raise ValueError(f"reader {opt} exit {result.returncode}, stderr {result.stderr!r}")
    if opt == "O2" and result.stdout != (out / "dialogue-O0.txt").read_bytes():
        raise ValueError("reader output differs between O0 and O2")


def test(opt):
    with tempfile.TemporaryDirectory() as tmp:
        disk = Path(tmp) / "fixture,copy.img"
        initialize(disk)
        boot(opt, "reader-seed", disk, [
            ('ਫੋਲਡਰ ਬਣਾਓ "ਕੰਮ"', ok),
            ('ਬਣਾਓ "ਨੋਟ"', ok), (f'ਲਿਖੋ "ਨੋਟ" "{old}"', ok),
            ('ਬਣਾਓ "ਕੰਮ/ਚਿੱਠੀ"', ok), (f'ਲਿਖੋ "ਕੰਮ/ਚਿੱਠੀ" "{new}"', ok),
            ('ਬਣਾਓ "ਖਾਲੀ"', ok), ('ਬਣਾਓ "A  B"', ok),
            ('ਲਿਖੋ "A  B" "ਮਿਟਾ ਦੇ"', ok), ("exit", bye)
        ], 8, 0)
        snapshot = disk.read_bytes()
        if opt == "O0":
            sample.write_bytes(snapshot)
        elif sample.read_bytes() != snapshot:
            raise ValueError("demo volumes differ")
        protocol(opt, disk)
        if disk.read_bytes() != snapshot:
            raise ValueError("raw protocol changed disk")
        launch(opt, disk)
        if disk.read_bytes() != snapshot or sample.read_bytes() != snapshot:
            raise ValueError("reader changed input")
        disk.write_bytes(bytes(1 << 20))
        launch(opt, disk, refused=True)
        if disk.read_bytes() != bytes(1 << 20):
            raise ValueError("unmarked disk changed")
    notice = f"::notice title=Punjabi reader {opt}::" if os.getenv("GITHUB_ACTIONS") else ""
    print(f"{notice}4 boots passed, {len(turns)} dialogue turns matched, malformed commands rejected, "
          "unmarked disk refused, volumes byte-identical", flush=True)


if __name__ == "__main__":
    test(sys.argv[1])
