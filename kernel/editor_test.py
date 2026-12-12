# SPDX-License-Identifier: Apache-2.0
"""Check a V3 export independently using CRCs, generations and a read-only reboot."""
import os
import stat
import struct
import subprocess
import sys
import tempfile
import zlib
from pathlib import Path

from console_test import boot, out
from reader_test import reader, sample, listing, note, empty_memory, reset

saved = out / "editor-demo.img"
unknown = "ਗੱਲ ਸਾਫ਼ ਨਹੀਂ ਹੋਈ। ਫ਼ਾਈਲ ਦਾ ਨਾਂ ਤੇ ਕੰਮ ਸਾਫ਼ ਦੱਸੋ ਜੀ।"
cancel = "ਠੀਕ ਏ, ਕੋਈ ਤਬਦੀਲੀ ਨਹੀਂ ਕੀਤੀ।"
need = "ਕਿਹੜੀ ਫ਼ਾਈਲ? ਪੂਰੇ ਹੁਕਮ ਵਿੱਚ ਨਾਂ ਵੀ ਲਿਖੋ।"
missing = "ਇਸ ਨਾਂ ਦੀ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।"
exists = "ਇਹ ਨਾਂ ਪਹਿਲਾਂ ਹੀ ਵਰਤਿਆ ਹੋਇਆ ਏ।"
exported = "ਡਿਸਕ ਦੀ ਨਵੀਂ ਕਾਪੀ ਸੰਭਾਲ ਲਈ।"
suffix = " ਹਾਂ ਜਾਂ ਨਹੀਂ।"
updated = listing + '\nਫੋਲਡਰ  "ਘਰ/"\n5  "ਘਰ/ਚਿੱਠੀ"\n6  "ਕੰਮ/ਦੂਜੀ"'
original = '"ਘਰ/ਚਿੱਠੀ" → "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ"'
copy = '"ਕੰਮ/ਦੂਜੀ" → "ਮਿਟਾ ਦੇ"'
search_greeting = ('ਲਿਖਤ ਵਿੱਚ "ਸਤਿ" ਲੱਭੋ', 'ਲਿਖਤ ਮਿਲੀ (ਫ਼ਾਈਲਾਂ):\n1  "ਨੋਟ"\n2  "ਘਰ/ਚਿੱਠੀ"\n3  "ਕੰਮ/ਦੂਜੀ"')
search_copy = ('ਲਿਖਤ ਵਿੱਚ "ਮਿਟਾ ਦੇ" ਲੱਭੋ', 'ਲਿਖਤ ਮਿਲੀ (ਫ਼ਾਈਲਾਂ):\n1  "A  B"\n2  "ਕੰਮ/ਦੂਜੀ"')
turns = [
    ("ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ", listing),
    ('ਇਹਦੇ ਵਿੱਚ "hello" ਲਿਖ ਦੇ', need),
    ('"ਘਰ" ਨਾਂ ਦਾ ਫੋਲਡਰ ਬਣਾ ਦੇ', 'ਫੋਲਡਰ "ਘਰ" ਬਣਾਵਾਂ?' + suffix),
    ("ਹਾਂ", 'ਫੋਲਡਰ "ਘਰ" ਬਣਾ ਦਿੱਤਾ।'),
    ('"ਘਰ/ਡਾਕ" ਨਾਂ ਦੀ ਫ਼ਾਈਲ ਬਣਾ ਦੇ', 'ਖਾਲੀ ਫ਼ਾਈਲ "ਘਰ/ਡਾਕ" ਬਣਾਵਾਂ?' + suffix),
    ('ਨਹੀਂ, ਨਾਂ "ਘਰ/ਚਿੱਠੀ"', 'ਖਾਲੀ ਫ਼ਾਈਲ "ਘਰ/ਚਿੱਠੀ" ਬਣਾਵਾਂ?' + suffix),
    ("ਹਾਂ ਜੀ", 'ਫ਼ਾਈਲ "ਘਰ/ਚਿੱਠੀ" ਬਣਾ ਦਿੱਤੀ।'),
    ('ਇਹਦੇ ਵਿੱਚ "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ" ਲਿਖ ਦੇ', '"ਘਰ/ਚਿੱਠੀ" ਦੀ ਸਾਰੀ ਲਿਖਤ ਦੀ ਥਾਂ "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ" ਲਿਖਾਂ?' + suffix),
    ("haan", '"ਘਰ/ਚਿੱਠੀ" ਵਿੱਚ ਲਿਖ ਦਿੱਤਾ।'),
    ("ਇਹਦੇ ਅੰਦਰ ਕੀ ਲਿਖਿਆ ਏ?", '"ਘਰ/ਚਿੱਠੀ" ਪੜ੍ਹਾਂ?' + suffix),
    ("ਹਾਂ", original),
    ('ਇਹਦੀ ਕਾਪੀ "ਨਕਲ" ਬਣਾ ਦੇ', '"ਘਰ/ਚਿੱਠੀ" ਦੀ ਕਾਪੀ "ਨਕਲ" ਬਣਾਵਾਂ?' + suffix),
    ("ਹਾਂ", 'ਕਾਪੀ "ਨਕਲ" ਬਣਾ ਦਿੱਤੀ।'),
    ("ਹਿਸਟਰੀ ਵਿਖਾ", empty_memory),
    ('ਇਹਦਾ ਨਾਂ "ਕੰਮ/ਦੂਜੀ" ਰੱਖ ਦੇ', '"ਨਕਲ" ਦਾ ਨਵਾਂ ਨਾਂ "ਕੰਮ/ਦੂਜੀ" ਰੱਖਾਂ?' + suffix),
    ("ہاں", 'ਨਵਾਂ ਨਾਂ "ਕੰਮ/ਦੂਜੀ" ਰੱਖ ਦਿੱਤਾ।'),
    ('ਫਾਈਲ "ਕੰਮ/ਦੂਜੀ" ਪੜ੍ਹੋ', '"ਕੰਮ/ਦੂਜੀ" → "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ"'),
    ('find related "hello" in files', 'ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਸਬੰਧਤ ਫ਼ਾਈਲਾਂ:\n1  "ਨੋਟ"\n2  "ਘਰ/ਚਿੱਠੀ"\n3  "ਕੰਮ/ਦੂਜੀ"'),
    ("ਦੂਜੀ ਵਾਲੀ", '"ਘਰ/ਚਿੱਠੀ" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ।'),
    ('ਇਹਦੇ ਵਿੱਚ "ਮਨਜ਼ੂਰ ਨਹੀਂ" ਲਿਖ ਦੇ', '"ਘਰ/ਚਿੱਠੀ" ਦੀ ਸਾਰੀ ਲਿਖਤ ਦੀ ਥਾਂ "ਮਨਜ਼ੂਰ ਨਹੀਂ" ਲਿਖਾਂ?' + suffix),
    ('ਅਰਥ ਤੋਂ "ਹਾਰ" ਲੱਭੋ', '"ਹਾਰ" ਦਾ ਕਿਹੜਾ ਅਰਥ? "ਗਲ ਦਾ ਹਾਰ" ਜਾਂ "ਹਾਰ ਜਾਣਾ"। ਸਿਰਫ਼ ਸਹੀ ਅਰਥ ਦੱਸੋ।'),
    ("ਹਾਂ", unknown),
    ('ਅਰਥ ਤੋਂ "ਸਲਾਮ" ਲੱਭੋ', 'ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਸਬੰਧਤ ਫ਼ਾਈਲਾਂ:\n1  "ਨੋਟ"\n2  "ਘਰ/ਚਿੱਠੀ"\n3  "ਕੰਮ/ਦੂਜੀ"'),
    search_greeting,
    ("ਤੀਜੀ ਵਾਲੀ", '"ਕੰਮ/ਦੂਜੀ" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ।'),
    ('ehde vich "draft" likh de', '"ਕੰਮ/ਦੂਜੀ" ਦੀ ਸਾਰੀ ਲਿਖਤ ਦੀ ਥਾਂ "draft" ਲਿਖਾਂ?' + suffix),
    ('ਨਹੀਂ, ਲਿਖਤ "ਮਿਟਾ ਦੇ"', '"ਕੰਮ/ਦੂਜੀ" ਦੀ ਸਾਰੀ ਲਿਖਤ ਦੀ ਥਾਂ "ਮਿਟਾ ਦੇ" ਲਿਖਾਂ?' + suffix),
    ("हाँ जी", '"ਕੰਮ/ਦੂਜੀ" ਵਿੱਚ ਲਿਖ ਦਿੱਤਾ।'),
    ("ਹਾਂ", unknown),
    search_copy,
    ("repeat search", 'ਲਿਖਤ ਮਿਲੀ (ਫ਼ਾਈਲਾਂ):\n1  "A  B"\n2  "ਕੰਮ/ਦੂਜੀ"'),
    ("ਹਿਸਟਰੀ ਵਿਖਾ", 'ਪੜ੍ਹੀਆਂ ਫ਼ਾਈਲਾਂ (ਆਖ਼ਰੀ ਵਾਰ ਪੜ੍ਹੀ ਫ਼ਾਈਲ ਸਭ ਤੋਂ ਉੱਪਰ)\n1  "ਕੰਮ/ਦੂਜੀ"'),
    ("ਪਹਿਲੀ ਵਾਲੀ", '"ਕੰਮ/ਦੂਜੀ" ਪੜ੍ਹਾਂ?' + suffix),
    ("ਹਾਂ", copy),
    ('एहदे विच "" लिख दे', '"ਕੰਮ/ਦੂਜੀ" ਦੀ ਸਾਰੀ ਲਿਖਤ ਹਟਾਵਾਂ?' + suffix),
    ("ਨਹੀਂ", cancel),
    ("ਹਾਂ", unknown),
    ('ਲਿਖੋ "ਨੋਟ" "ਨਵਾਂ"', '"ਨੋਟ" ਦੀ ਸਾਰੀ ਲਿਖਤ ਦੀ ਥਾਂ "ਨਵਾਂ" ਲਿਖਾਂ?' + suffix),
    ("ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ", updated),
    ("ਹਾਂ", unknown),
    ('ਕਾਪੀ ਕਰੋ "ਘਰ/ਚਿੱਠੀ" "ਨੋਟ"', exists),
    ('ਬਣਾਓ "ਨੋਟ"', exists),
    ('ਨਾਂ ਬਦਲੋ "ਘਰ" "ਦਫ਼ਤਰ"', missing),
    ('ਮਿਟਾਓ "ਨੋਟ"', unknown),
    ('ਬਣਾਓ "a" ਤੇ ਬਣਾਓ "b"', unknown),
    ('ਫਾਈਲ "ਹੋਰ" ਨਾ ਬਣਾਓ', unknown),
    ('ਬਣਾਓ "ਟੈਸਟ"', 'ਖਾਲੀ ਫ਼ਾਈਲ "ਟੈਸਟ" ਬਣਾਵਾਂ?' + suffix),
    ("ਹਾਂ, ਪਰ ਰੁਕੋ", unknown),
    ("ਹਾਂ", unknown),
    ('ਫਾਈਲ "ਨੋਟ" ਪੜ੍ਹੋ', note),
    ("ਸੰਦਰਭ ਭੁੱਲ ਜਾਓ", reset),
    ('ਇਸ ਵਿੱਚ "ਗਲਤ" ਲਿਖੋ', need),
    ('"ਘਰ/ਚਿੱਠੀ" ਪੜ੍ਹੋ', original),
    ('"ਕੰਮ/ਦੂਜੀ" ਪੜ੍ਹੋ', copy),
    ('file "never" bna de', 'ਖਾਲੀ ਫ਼ਾਈਲ "never" ਬਣਾਵਾਂ?' + suffix),
]
reopen = [
    ('find related "hello" in files', 'ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਸਬੰਧਤ ਫ਼ਾਈਲਾਂ:\n1  "ਨੋਟ"\n2  "ਘਰ/ਚਿੱਠੀ"'),
    search_copy,
    ("ਹਿਸਟਰੀ ਵਿਖਾ", empty_memory),
    ("ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ", updated),
    ('"ਨੋਟ" ਪੜ੍ਹੋ', note),
    ('"ਘਰ/ਚਿੱਠੀ" ਪੜ੍ਹੋ', original),
    ('"ਕੰਮ/ਦੂਜੀ" ਪੜ੍ਹੋ', copy),
    ('"ਨਕਲ" ਪੜ੍ਹੋ', "ਇਹ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।"),
    ('"never" ਪੜ੍ਹੋ', "ਇਹ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।"),
]


def generations(image):
    numbers = []
    for bank in (0, 1):
        offset = (1 + 9 * bank) * 512
        header = image[offset:offset+512]
        data = image[offset+512:offset+4608]
        magic, index, crc, generation = struct.unpack_from("<8sIIQ", header)
        if (magic != b"NK5BANK1" or index != bank or zlib.crc32(data) != crc or
                zlib.crc32(header[:508]) != struct.unpack_from("<I", header, 508)[0]):
            raise ValueError(f"bad bank {bank}")
        numbers.append(generation)
    return sorted(numbers)


def frame(op, path, payload=""):
    return f"{op}{len(path.encode()):02}{path}{payload}"


def protocol(opt, disk):
    ok, error = "OK\n", "ERR\n"
    name = "ਘਰ/ੳ"
    text = "  ਕੱਲ੍ਹ ਮਿਲਾਂਗੇ  "
    data = "T:" + text.encode().hex() + "\n"
    bad = ["N00x", "N02a", "W01ਕ", "C01a", "M01a", "N01..", "N02..", "M00", "D01a ",
           "X01a", "W01a"+"x"*129, b"N01\xff", b"N01x\x00", b"N01x\x7f", b"N01x\x08",
           frame("W", name, "x"*129), frame("C", "ਘਰ", "k"), frame("M", "ਘਰ", "z"),
           frame("C", name, "ਨੋਟ"), frame("M", name, "ਨੋਟ"), 'rm "ਨੋਟ"', 'run "calc"']
    boot(opt, "editor-wire", disk, [
        ("H", "H:\n"), (frame("D", "ਘਰ"), ok), (frame("N", name), ok),
        (frame("W", name, text), ok), ("R06", data), ("H", "H:06\n"),
        *((line, error) for line in bad), ("H", "H:06\n"), ("R06", data),
        (frame("C", name, "b"), ok), ("H", "H:\n"), ("R07", data),
        (frame("M", "b", "c"), ok), ("H", "H:\n"), ("R07", data),
        (frame("W", "c"), ok), ("H", "H:07\n"), ("R07", "T:\n"), ("R06", data), ("Q", "")
    ], 6, 0, editor=True)


def run(args, dialogue, opt, label, tail=""):
    source = "".join(line+"\n" for line, _ in dialogue) + '/quit\nਹਾਂ\n'
    expected = "".join(reply+"\n" for _, reply in dialogue) + tail
    result = subprocess.run(args, input=source.encode(), capture_output=True, timeout=30)
    for ext, body in (("input", source.encode()), ("expected", expected.encode()), ("txt", result.stdout)):
        (out/f"{label}-{opt}.{ext}").write_bytes(body)
    if result.returncode or result.stderr or result.stdout != expected.encode():
        a, b = result.stdout.splitlines(), expected.encode().splitlines()
        i = next((i for i, pair in enumerate(zip(a,b)) if pair[0] != pair[1]), min(len(a),len(b)))
        print(f"{label} line {i+1}", b"".join(a[i:i+1]).decode(errors="replace"), "expected",
              b"".join(b[i:i+1]).decode(errors="replace"), flush=True)
        raise ValueError(f"{label} {opt} exit {result.returncode} stderr {result.stderr!r}")
    if opt == "O2" and result.stdout != (out/f"{label}-O0.txt").read_bytes():
        raise ValueError("optimization-dependent reply")


def test(opt):
    snapshot = sample.read_bytes()
    exe = Path("results/nirmal-reader") if os.getenv("GITHUB_ACTIONS") else reader
    with tempfile.TemporaryDirectory() as temp:
        disk = Path(temp)/"raw.img"
        disk.write_bytes(snapshot)
        protocol(opt, disk)
        output = Path(temp)/"ਮੇਰੀ,ਕਾਪੀ.img"
        args = [exe, "--opt", opt]
        run([*args, "--edit", "--disk", sample, "--save-as", output], turns, opt, "editor-dialogue", exported+"\n")
        image = output.read_bytes()
        if len(image)!=len(snapshot) or image[:512]!=snapshot[:512] or image[19*512:]!=snapshot[19*512:]:
            raise ValueError("export boundaries changed")
        if stat.S_IMODE(output.stat().st_mode)!=0o600 or generations(image)!=[g+6 for g in generations(snapshot)]:
            raise ValueError("expected exactly six new generations and private export")
        if opt=="O0":
            saved.write_bytes(image)
        elif saved.read_bytes()!=image:
            raise ValueError("export differs by optimization level")
        run([*args, "--disk", output], reopen, opt, "editor-reopen")
        # Both collisions must fail before another guest can start.
        for destination in [output, sample]:
            trial = subprocess.run([*args,"--edit","--disk",sample,"--save-as",destination],
                                   input=b"/quit\n", capture_output=True, timeout=10)
            if trial.returncode==0 or b"AlreadyExists" not in trial.stderr:
                raise ValueError("pre-existing destination was accepted")
        disk.write_bytes(bytes(1<<20))
        refused = Path(temp)/"refused.img"
        trial = subprocess.run([*args,"--edit","--disk",disk,"--save-as",refused],
                               input=b"/quit\n",capture_output=True,timeout=25)
        if trial.returncode==0 or b"NIRMAL_VOLUME_REJECTED" not in trial.stderr or refused.exists():
            raise ValueError("unmarked volume was published")
        if disk.read_bytes()!=bytes(1<<20) or output.read_bytes()!=image or sample.read_bytes()!=snapshot:
            raise ValueError("source or saved volume was modified unexpectedly")
    evidence = (f"{opt} editor V3 passed 4 boots, {len(turns)} edit turns, "
                f"6 commits, {len(reopen)} read-only reboot turns, CRCs and generations valid, "
                "original preserved, collisions and unmarked disk rejected")
    (out/f"editor-{opt}.log").write_text(evidence+"\n", encoding="utf-8")
    print(evidence,flush=True)


if __name__ == "__main__":
    test(sys.argv[1])
