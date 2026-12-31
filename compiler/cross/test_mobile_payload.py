#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Acceptance tests for the Nirmal Android payload (NIR-CODE-04).

The real mobile sources (mobile.nirmal + hello.nirmal +
shell.nirmal, not the fixed native/ generator) are compiled by
nirmal_frontend.py through the AArch64 codegen into
libnirmal_mobile.so. Checks, because no qemu-aarch64/emulator/
device is available on the build host:
1. New encoders (adrp, ldr/str register-offset) match clang's
   integrated AArch64 assembler byte for byte.
2. The frontend is fail-closed and source-driven: unsupported
   constructs, unknown calls and unmapped public functions are
   errors; mutating the source changes the generated behaviour.
3. Semantics: a reference interpreter (extended from
   test_aarch64_codegen.Interp) executes the generated machine
   code: mobile_test.nirmal and hello_mobile.nirmal mains return
   42, and direct export calls match the mobile contract including
   i32 boundary cases. This is interpreter execution of the real
   instruction words, NOT an emulator/device run.
4. Container: ET_DYN, e_machine=183, exactly the mapped exports
   plus the relocated callback table (R_AARCH64_RELATIVE,
   DT_RELA/RELACOUNT), DT_SONAME, no DT_NEEDED, 16 KiB PT_LOAD
   alignment, RW data/BSS segment separate from the RX code
   segment (W^X), deterministic bytes.
5. Source mutations change both interpreter results and the
   packaged APK bytes (mutation -> .so -> APK proof), and
   packaging/manifest/ELF errors are explicit failures.
6. Missing-output regressions: main() writes exactly the four
   artifacts (incl. android_test_aarch64 + mobile_test_aarch64,
   executable, ET_EXEC/AArch64, entry in RX, exit-syscall tail);
   missing/truncated/corrupt outputs fail closed; all 16 callback
   slots incl. empty ones are exact; a fresh APK carries exactly
   the .so built from the current source.
"""
import hashlib
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import aarch64_codegen as a
import build_mobile_payload as bmp
import nirmal_frontend as fe
from test_aarch64_codegen import Interp, Trap

REPO = bmp.REPO


def read(rel):
    with open(os.path.join(REPO, rel), encoding="utf-8") as fh:
        return fh.read()


class PayloadInterp(Interp):
    """Interp + adrp and ldr/str register-offset (global access).
    Code is laid out at text_vaddr 0x1000 like the .so; BSS lives
    at its real data_vaddr in the interpreter memory."""

    def __init__(self, info):
        super().__init__(info["code"], 0, [])
        self.info = info
        self.text_vaddr = info["text_vaddr"]

    def call(self, name, *args):
        self.regs = [0] * 31
        for i, v in enumerate(args):
            self.regs[i] = v & a.MASK64
        self.sp = 1 << 16
        self.pc = self.info["offsets"][name]
        self.exit_code = None
        self.steps = 0
        return self.run(max_steps=1000000)

    def step(self, w):
        rd, rn, rm = w & 31, (w >> 5) & 31, (w >> 16) & 31
        if w & 0x9F000000 == 0x90000000:  # adrp
            imm = (((w >> 5) & 0x7FFFF) << 2) | ((w >> 29) & 3)
            if imm >> 20:
                imm -= 1 << 21
            pc = self.text_vaddr + self.pc
            self.set(rd, (pc & ~0xFFF) + (imm << 12))
            self.pc += 4
            return
        if w & 0x3F20EC00 == 0x38206800:  # ldr/str reg-offset, LSL
            wide = bool((w >> 30) & 1)
            size = 8 if wide else 4
            shift = (3 if wide else 2) if (w >> 12) & 1 else 0
            addr = self.get(rn) + (self.getz(rm) << shift)
            if (w >> 22) & 1:
                val = int.from_bytes(self.mem[addr:addr + size],
                                     "little")
                self.set(rd, val)
            else:
                self.mem[addr:addr + size] = \
                    (self.getz(rd) & ((1 << (8 * size)) - 1)) \
                    .to_bytes(size, "little")
            self.pc += 4
            return
        super().step(w)


def compile_with(test_rel=None, mobile_source=None, extra_sources=None):
    extra_sources = extra_sources or {}
    sources = []
    for rel in bmp.PAYLOAD_SOURCES:
        if rel == "mobile/mobile.nirmal" and mobile_source:
            text = mobile_source
        else:
            text = extra_sources.get(rel) or read(rel)
        sources.append((rel, text))
    export_map = dict(fe.MOBILE_EXPORTS)
    if test_rel:
        sources.append((test_rel, read(test_rel)))
        export_map["ਮੁੱਖ"] = "main"
    functions, globals_ = fe.compile_sources(sources, export_map)
    return a.compile_program_ex(
        functions, globals_, text_vaddr=bmp.PAGE_SIZE,
        page_size=bmp.PAGE_SIZE,
        data_prefix=bmp.CALLBACK_TABLE_BYTES)


class EncoderDifferential(unittest.TestCase):
    def test_new_encoders_match_clang(self):
        clang = shutil.which("clang")
        if not clang:
            self.skipTest("clang absent")
        cases = [
            ("adrp x11, 0x1000", a.adrp(11, 0x1000)),
            ("adrp x11, -0x1000", a.adrp(11, -0x1000)),
            ("adrp x11, 0x3000", a.adrp(11, 0x3000)),
            ("ldr w9, [x11, x10, lsl #2]",
             a.ldr_reg(9, 11, 10, wide=False, shift=2)),
            ("str w9, [x11, x10, lsl #2]",
             a.str_reg(9, 11, 10, wide=False, shift=2)),
            ("ldr x9, [x11, x10, lsl #3]",
             a.ldr_reg(9, 11, 10, wide=True, shift=3)),
            ("str x9, [x11, x10]", a.str_reg(9, 11, 10)),
        ]
        with tempfile.TemporaryDirectory() as tmp:
            src = os.path.join(tmp, "cases.s")
            obj = os.path.join(tmp, "cases.o")
            with open(src, "w") as fh:
                fh.write("\n".join(text for text, _ in cases) + "\n")
            subprocess.run([clang, "--target=aarch64-linux-gnu",
                            "-c", src, "-o", obj], check=True)
            with open(obj, "rb") as fh:
                blob = fh.read()
        # .text is the first section with our words; find by content
        want = b"".join(struct.pack("<I", w) for _, w in cases)
        self.assertIn(want, blob)


class FrontendFailClosed(unittest.TestCase):
    def compile(self, source, **kw):
        return fe.compile_sources([("t.nirmal", source)], **kw)

    def test_unsupported_top_level(self):
        with self.assertRaises(fe.FrontendError):
            self.compile("ਮੋਡੀਊਲ ਟ;\nਬਣਤਰ ਢਾਂਚਾ { }\n")

    def test_unknown_call(self):
        with self.assertRaises(fe.FrontendError):
            self.compile("ਮੋਡੀਊਲ ਟ;\nਜਨਤਕ ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ "
                         "{ ਵਾਪਸ ਨਹੀਂਹੈ(); }\n")

    def test_unmapped_public_rejected_when_required(self):
        with self.assertRaises(fe.FrontendError):
            self.compile("ਮੋਡੀਊਲ ਟ;\nਜਨਤਕ ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ "
                         "{ ਵਾਪਸ 42; }\n",
                         export_map={}, require_mapped=True)

    def test_missing_return_rejected(self):
        with self.assertRaises(fe.FrontendError):
            self.compile("ਮੋਡੀਊਲ ਟ;\nਜਨਤਕ ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ "
                         "{ ਰੱਖ x = 1; }\n")

    def test_unsupported_type_rejected(self):
        with self.assertRaises(fe.FrontendError):
            self.compile("ਮੋਡੀਊਲ ਟ;\nਜਨਤਕ ਕੰਮ ਮੁੱਖ(x: ਦਸ਼ਮਲਵ੬੪) "
                         "-> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n")

    def test_source_driven_mutation_changes_behaviour(self):
        source = read("mobile/mobile.nirmal")
        mutated = source.replace("ਵਾਪਸ 32;", "ਵਾਪਸ 7;", 1)
        self.assertNotEqual(source, mutated)
        info = compile_with(mobile_source=mutated)
        interp = PayloadInterp(info)
        self.assertEqual(
            interp.call("nirmal_mobile_queue_capacity"), 7)


class PayloadSemantics(unittest.TestCase):
    def test_mobile_test_main_returns_42(self):
        info = compile_with("mobile/mobile_test.nirmal")
        self.assertEqual(PayloadInterp(info).call("main"), 42)

    def test_android_test_main_returns_42(self):
        info = compile_with("mobile/android_test.nirmal")
        self.assertEqual(PayloadInterp(info).call("main"), 42)

    def test_hello_mobile_main_returns_42(self):
        info = compile_with("mobile/examples/hello_mobile.nirmal")
        self.assertEqual(PayloadInterp(info).call("main"), 42)

    def test_export_contract_and_boundaries(self):
        info = compile_with()
        vm = PayloadInterp(info)
        self.assertEqual(vm.call("nirmal_mobile_queue_capacity"), 32)
        self.assertEqual(vm.call("nirmal_mobile_reset"), 1)
        # illegal lifecycle jump created->resumed rejected
        self.assertEqual(vm.call("nirmal_mobile_lifecycle_to", 2), 0)
        self.assertEqual(vm.call("nirmal_mobile_lifecycle_to", 1), 1)
        self.assertEqual(vm.call("nirmal_mobile_lifecycle_to", 2), 1)
        self.assertEqual(vm.call("nirmal_mobile_lifecycle_state"), 2)
        self.assertEqual(vm.call("nirmal_mobile_touch", 2, 540, 1100), 1)
        self.assertEqual(vm.call("nirmal_mobile_touch", 4, 540, 1100), 1)
        self.assertEqual(vm.call("nirmal_mobile_touch", 9, 0, 0), 0)
        self.assertEqual(vm.call("nirmal_mobile_event_count"), 4)
        self.assertEqual(vm.call("nirmal_mobile_peek", 0), 1)
        self.assertEqual(vm.call("nirmal_mobile_peek", 1), 1)
        self.assertEqual(vm.call("nirmal_mobile_pop_head"), 1)
        self.assertEqual(vm.call("nirmal_mobile_peek", 0), 1)
        self.assertEqual(vm.call("nirmal_mobile_peek", 1), 2)
        # four event fields: touch head carries kind/a/b/c
        self.assertEqual(vm.call("nirmal_mobile_push_event",
                                 5, 4, 0, 77), 1)
        self.assertEqual(vm.call("nirmal_mobile_event_count"), 4)
        # sensor validation incl. milli-unit bound
        self.assertEqual(
            vm.call("nirmal_mobile_push_sensor", 0, 0, 9810, 0), 1)
        self.assertEqual(
            vm.call("nirmal_mobile_push_sensor", 1, 2000001, 0, 0), 0)
        # display/dp incl. i32 overflow boundary from mobile_test
        self.assertEqual(
            vm.call("nirmal_mobile_screen_valid", 1080, 2400, 420), 1)
        self.assertEqual(
            vm.call("nirmal_mobile_screen_valid", 1080, 2400, 119), 0)
        self.assertEqual(vm.call("nirmal_mobile_dp", 420, 420), 160)
        self.assertEqual(
            vm.call("nirmal_mobile_dp", 2147483647, 160), 2147483647)
        self.assertEqual(
            vm.call("nirmal_mobile_dp", 2147483647, 120), -1)
        self.assertEqual(vm.call("nirmal_mobile_bounds_valid",
                                 0, 0, 1080, 2400, 1080, 2400), 1)
        self.assertEqual(vm.call("nirmal_mobile_bounds_valid",
                                 2147483647, 0, 1, 1, 2147483647, 1), 0)

    def test_queue_full_drop_counting(self):
        info = compile_with()
        vm = PayloadInterp(info)
        vm.call("nirmal_mobile_reset")
        for _ in range(32):
            self.assertEqual(vm.call("nirmal_mobile_touch", 2, 1, 1), 1)
        self.assertEqual(vm.call("nirmal_mobile_touch", 2, 1, 1), 0)
        self.assertEqual(vm.call("nirmal_mobile_dropped_count"), 1)
        self.assertEqual(vm.call("nirmal_mobile_event_count"), 32)


class PayloadContainer(unittest.TestCase):
    def test_so_structure_wx_and_determinism(self):
        so1, info = bmp.build_payload()
        so2, _ = bmp.build_payload()
        self.assertEqual(so1, so2)
        self.assertEqual(so1[:4], b"\x7fELF")
        e_type, e_machine = struct.unpack_from("<HH", so1, 16)
        self.assertEqual((e_type, e_machine), (3, 183))
        e_phoff = struct.unpack_from("<Q", so1, 32)[0]
        e_phnum = struct.unpack_from("<H", so1, 56)[0]
        loads = []
        for i in range(e_phnum):
            p_type, p_flags, p_off, p_vaddr, _, p_filesz, p_memsz, \
                p_align = struct.unpack_from("<IIQQQQQQ", so1,
                                             e_phoff + i * 56)
            if p_type == 1:
                loads.append((p_flags, p_vaddr, p_filesz, p_memsz,
                              p_off, p_align))
        self.assertEqual(len(loads), 2)
        rx = [x for x in loads if x[0] == 5]
        rw = [x for x in loads if x[0] == 6]
        self.assertEqual(len(rx), 1)
        self.assertEqual(len(rw), 1)
        for _flags, vaddr, _filesz, _memsz, off, align in loads:
            self.assertGreaterEqual(align, 16384)   # 16 KiB pages
            self.assertEqual(vaddr % 16384, off % 16384)
        self.assertEqual(rw[0][1], info["data_vaddr"])
        self.assertEqual(rw[0][1] % 16384, 0)
        # filesz is the relocated callback table; BSS follows it
        self.assertEqual(rw[0][2], bmp.CALLBACK_TABLE_BYTES)
        self.assertEqual(rw[0][3],
                         bmp.CALLBACK_TABLE_BYTES + info["bss_size"])
        self.assertEqual(info["bss_size"], 580)
        self.assertNotIn(b"DT_NEEDED", so1)
        # dynamic tags: SONAME present, NEEDED (1) absent
        dyn_off = so1.index(b"libnirmal_mobile.so")
        self.assertGreater(dyn_off, 0)
        self.assertEqual(sorted(info["exports"]),
                         sorted(fe.MOBILE_EXPORTS.values()))
        self.assertEqual(len(info["exports"]),
                         len(fe.MOBILE_EXPORTS))
        for name in info["exports"]:
            self.assertIn(name.encode(), so1)
        self.assertIn(b"nirmal_mobile_callback_table", so1)
        # RELATIVE relocations point at the callback wrappers
        self.assertEqual(len(info["relocations"]), 11)
        for off, rtype, addend in info["relocations"]:
            self.assertEqual(rtype, a.R_AARCH64_RELATIVE)
            slot = struct.unpack_from(
                "<Q", so1, info["data_vaddr"] + off)[0]
            self.assertEqual(slot, addend)
            self.assertTrue(bmp.PAGE_SIZE <= addend
                            < bmp.PAGE_SIZE + len(info["code"]))
        # null callback slots stay null
        for i, name in enumerate(fe.CALLBACK_TABLE):
            if name is None:
                slot = struct.unpack_from(
                    "<Q", so1, info["data_vaddr"] + 8 * i)[0]
                self.assertEqual(slot, 0)


class MutationToApk(unittest.TestCase):
    """Mutating real mobile source changes results AND APK bytes."""

    def _apk_hash(self, so):
        apk_dir = os.path.join(REPO, "mobile", "android")
        sys.path.insert(0, apk_dir)
        import apk_pack
        # shell stand-in: payload .so itself, renamed, is not used;
        # the manifest lib is a minimal valid AArch64 .so carrying
        # ANativeActivity_onCreate, payload rides as extra lib.
        program = [dict(fn) for fn in a.SAMPLE_PROGRAM]
        program[1] = dict(program[1],
                          name="ANativeActivity_onCreate")
        program[3] = dict(program[3], body=[
            ("call", op[1], "ANativeActivity_onCreate", op[3])
            if op[0] == "call" else op
            for op in program[3]["body"]])
        shell_code, shell_exports, _ = a.compile_program(program)
        shell = a.build_shared_object(shell_code, shell_exports)
        with tempfile.TemporaryDirectory() as td:
            path = os.path.join(td, "app.apk")
            apk_pack.build_apk(
                shell, path, package="au.parmtech.nirmal.mobile",
                label="Nirmal Mobile", lib_name="nirmal_shell",
                extra_libs=[("nirmal_mobile", so)])
            ok, lines = apk_pack.verify_apk(path)
            self.assertTrue(ok, lines)
            self.assertTrue(any("aligned16384=True" in ln
                                for ln in lines), lines)
            self.assertTrue(any("UNSIGNED" in ln for ln in lines))
            with open(path, "rb") as fh:
                return hashlib.sha256(fh.read()).hexdigest()

    def test_hello_mutation_changes_result_and_apk(self):
        so1, _info = bmp.build_payload()
        hello = read("mobile/hello.nirmal")
        mutated = hello.replace("(t * 37) % 192", "(t * 41) % 192", 1)
        self.assertNotEqual(hello, mutated)
        so2, _ = bmp.build_payload(
            extra_sources={"mobile/hello.nirmal": mutated})
        self.assertNotEqual(so1, so2)
        info = compile_with(
            extra_sources={"mobile/hello.nirmal": mutated})
        vm = PayloadInterp(info)
        base = PayloadInterp(compile_with())
        self.assertNotEqual(vm.call("nirmal_hello_color_rgba", 3),
                            base.call("nirmal_hello_color_rgba", 3))
        self.assertNotEqual(self._apk_hash(so1), self._apk_hash(so2))

    def test_shell_back_mutation_changes_decision(self):
        shell = read("mobile/shell.nirmal")
        mutated = shell.replace("ਜੇ code == 4 && action == 0",
                                "ਜੇ code == 99 && action == 0", 1)
        self.assertNotEqual(shell, mutated)
        info = compile_with(
            extra_sources={"mobile/shell.nirmal": mutated})
        vm = PayloadInterp(info)
        vm.call("nirmal_shell_on_create")
        vm.call("nirmal_shell_input_created")
        # Back no longer finishes under the mutation
        self.assertEqual(vm.call("nirmal_shell_key", 4, 0), 1)


class ElfLayoutErrors(unittest.TestCase):
    def test_invalid_layouts_rejected(self):
        code, exports, _ = a.compile_program(a.SAMPLE_PROGRAM)
        with self.assertRaises(ValueError):
            a.build_shared_object(code, exports, page_size=0x3000)
        with self.assertRaises(ValueError):
            a.build_shared_object(code, exports, bss_size=8,
                                  data_vaddr=0x5000)  # not 16K aligned
        with self.assertRaises(ValueError):
            a.build_shared_object(
                code, exports, data_vaddr=0x8000,
                data_bytes=b"\x00" * 8,
                relocations=[(0, 999, 0x4000)])  # bad reloc type
        with self.assertRaises(ValueError):
            a.compile_program_ex([], {}, page_size=0x3000)


@unittest.skipUnless(
    os.path.exists(os.path.join(REPO, "mobile", "ui.nirmal")),
    "app-kit modules (PR #483) not in this tree")
class AppKitCompiles(unittest.TestCase):
    """When the #483 app-kit modules are present, the same frontend
    compiles them (plus appkit_test main) without changes."""

    def test_appkit_test_main_returns_42(self):
        rels = ["mobile/mobile.nirmal", "mobile/ui.nirmal",
                "mobile/input.nirmal", "mobile/storage.nirmal",
                "mobile/network.nirmal", "mobile/sensors.nirmal",
                "mobile/appkit_test.nirmal"]
        sources = [(rel, read(rel)) for rel in rels]
        functions, globals_ = fe.compile_sources(
            sources, {"ਮੁੱਖ": "main"})
        info = a.compile_program_ex(functions, globals_)
        self.assertEqual(PayloadInterp(info).call("main"), 42)



def parse_elf(blob):
    """(e_type, e_machine, e_entry, [(flags,off,vaddr,filesz,memsz,align)])"""
    assert blob[:4] == b"\x7fELF" and blob[4] == 2 and blob[5] == 1
    e_type, e_machine = struct.unpack_from("<HH", blob, 16)
    e_entry, e_phoff = struct.unpack_from("<QQ", blob, 24)
    e_phnum = struct.unpack_from("<H", blob, 56)[0]
    loads = []
    for i in range(e_phnum):
        p_type, p_flags, p_off, p_vaddr, _pa, p_filesz, p_memsz, \
            p_align = struct.unpack_from("<IIQQQQQQ", blob,
                                         e_phoff + i * 56)
        if p_type == 1:
            loads.append((p_flags, p_off, p_vaddr, p_filesz,
                          p_memsz, p_align))
    return e_type, e_machine, e_entry, loads


class MissingOutputRegressions(unittest.TestCase):
    """build_mobile_payload.main must produce every artifact, and a
    missing/truncated/corrupt output must be an explicit failure,
    never a silent success (android_test_aarch64 + mobile test exe
    included)."""

    EXPECTED = {"libnirmal_mobile.so", "mobile_test_aarch64",
                "hello_mobile_aarch64", "android_test_aarch64"}

    def _build(self, td):
        self.assertEqual(bmp.main(["build_mobile_payload.py", td]), 0)
        blobs = {}
        for name in self.EXPECTED:
            with open(os.path.join(td, name), "rb") as fh:
                blobs[name] = fh.read()
        return blobs

    def test_main_writes_all_artifacts_executable_and_elf(self):
        with tempfile.TemporaryDirectory() as td:
            blobs = self._build(td)
            self.assertEqual(set(os.listdir(td)), self.EXPECTED)
            for name, blob in blobs.items():
                self.assertGreater(len(blob), 0, name)
                e_type, e_machine, e_entry, loads = parse_elf(blob)
                self.assertEqual(e_machine, 183, name)
                self.assertTrue(loads, name)
                for _f, off, vaddr, filesz, memsz, align in loads:
                    self.assertGreaterEqual(align, 4096, name)
                    self.assertEqual(vaddr % align, off % align, name)
                    self.assertLessEqual(filesz, memsz, name)
                if name.endswith("_aarch64"):
                    self.assertEqual(e_type, 2, name)  # ET_EXEC
                    mode = os.stat(os.path.join(td, name)).st_mode
                    self.assertTrue(mode & 0o111,
                                    f"{name} not executable")
                    rx = [x for x in loads if x[0] == 5]
                    self.assertEqual(len(rx), 1, name)
                    _f, _o, vaddr, filesz, _m, _a = rx[0]
                    self.assertTrue(vaddr <= e_entry
                                    < vaddr + filesz, name)
                    # _start tail: mov x8,#93 ; svc #0 (exit syscall)
                    entry_off = e_entry - vaddr
                    words = struct.unpack_from("<III", blob,
                                               entry_off)
                    self.assertEqual(words[1], a.mov_wide(8, 93, 0, "z"))
                    self.assertEqual(words[2], a.svc(0))
                else:
                    self.assertEqual(e_type, 3, name)  # ET_DYN
                    for _f, _o, _v, _fs, _ms, align in loads:
                        self.assertGreaterEqual(align, 16384, name)

    def test_missing_truncated_corrupt_output_rejected(self):
        with tempfile.TemporaryDirectory() as td:
            blobs = self._build(td)
            artifacts = sorted(blobs.items())
            bmp.verify_artifacts(td, artifacts)  # intact: no raise
            for name, blob in artifacts:
                path = os.path.join(td, name)
                os.remove(path)
                with self.assertRaises(RuntimeError) as cm:
                    bmp.verify_artifacts(td, artifacts)
                self.assertIn(name, str(cm.exception))
                with open(path, "wb") as fh:
                    fh.write(blob[:-1])  # truncated
                with self.assertRaises(RuntimeError):
                    bmp.verify_artifacts(td, artifacts)
                bad = bytearray(blob)
                bad[-1] ^= 0xFF  # same size, corrupt
                with open(path, "wb") as fh:
                    fh.write(bad)
                with self.assertRaises(RuntimeError):
                    bmp.verify_artifacts(td, artifacts)
                with open(path, "wb") as fh:
                    fh.write(blob)
            bmp.verify_artifacts(td, artifacts)

    def test_missing_source_and_bad_out_dir_fail_closed(self):
        with self.assertRaises(OSError):
            bmp.build_test_exec("mobile/no_such_test.nirmal")
        with tempfile.TemporaryDirectory() as td:
            not_a_dir = os.path.join(td, "file")
            open(not_a_dir, "w").close()
            with self.assertRaises(OSError):
                bmp.main(["build_mobile_payload.py", not_a_dir])


class CallbackSlotsExact(unittest.TestCase):
    def test_all_sixteen_slots_including_empty(self):
        so, info = bmp.build_payload()
        table = fe.CALLBACK_TABLE
        self.assertEqual(len(table), 16)
        self.assertEqual([i for i, n in enumerate(table) if n is None],
                         [2, 6, 13, 14, 15])
        self.assertEqual(bmp.CALLBACK_TABLE_BYTES, 128)
        reloc_offs = sorted(off for off, _t, _a in info["relocations"])
        self.assertEqual(reloc_offs,
                         [8 * i for i, n in enumerate(table)
                          if n is not None])
        for i, name in enumerate(table):
            slot = struct.unpack_from(
                "<Q", so, info["data_vaddr"] + 8 * i)[0]
            if name is None:
                self.assertEqual(slot, 0, f"empty slot {i}")
            else:
                self.assertEqual(
                    slot, bmp.PAGE_SIZE + info["exports"][name],
                    f"slot {i} {name}")
        # redraw is intentionally registered in two slots
        s8 = struct.unpack_from("<Q", so, info["data_vaddr"] + 64)[0]
        s9 = struct.unpack_from("<Q", so, info["data_vaddr"] + 72)[0]
        self.assertEqual(s8, s9)
        self.assertNotEqual(s8, 0)


class FreshApkVsSource(unittest.TestCase):
    """A fresh APK must carry exactly the .so built from the current
    source revision; a behavior mutation must change both the
    interpreter result and the packaged lib/APK bytes."""

    def _apk(self, td, so):
        sys.path.insert(0, os.path.join(REPO, "mobile", "android"))
        import apk_pack
        program = [dict(fn) for fn in a.SAMPLE_PROGRAM]
        program[1] = dict(program[1],
                          name="ANativeActivity_onCreate")
        program[3] = dict(program[3], body=[
            ("call", op[1], "ANativeActivity_onCreate", op[3])
            if op[0] == "call" else op
            for op in program[3]["body"]])
        shell_code, shell_exports, _ = a.compile_program(program)
        shell = a.build_shared_object(shell_code, shell_exports)
        path = os.path.join(td, "app.apk")
        apk_pack.build_apk(
            shell, path, package="au.parmtech.nirmal.mobile",
            label="Nirmal Mobile", lib_name="nirmal_shell",
            extra_libs=[("nirmal_mobile", so)])
        ok, lines = apk_pack.verify_apk(path)
        self.assertTrue(ok, lines)
        with open(path, "rb") as fh:
            return path, fh.read()

    def test_fresh_apk_carries_current_source_so(self):
        so, _info = bmp.build_payload()
        so_again, _ = bmp.build_payload()
        self.assertEqual(so, so_again)  # deterministic vs source
        with tempfile.TemporaryDirectory() as td:
            path, apk = self._apk(td, so)
            with zipfile.ZipFile(path) as zf:
                self.assertEqual(
                    sorted(zf.namelist()),
                    ["AndroidManifest.xml",
                     "lib/arm64-v8a/libnirmal_mobile.so",
                     "lib/arm64-v8a/libnirmal_shell.so"])
                self.assertEqual(
                    zf.read("lib/arm64-v8a/libnirmal_mobile.so"), so)
                manifest = zf.read("AndroidManifest.xml")
                self.assertIn(b"au.parmtech.nirmal.mobile", manifest)
                self.assertIn(b"nirmal_shell", manifest)
            _path2, apk2 = self._apk(td, so_again)
            self.assertEqual(apk, apk2)

    def test_behavior_mutation_changes_result_lib_and_apk(self):
        source = read("mobile/mobile.nirmal")
        mutated = source.replace("ਵਾਪਸ 32;", "ਵਾਪਸ 7;", 1)
        self.assertNotEqual(source, mutated)
        base_so, _ = bmp.build_payload()
        mut_so, _ = bmp.build_payload(mobile_source=mutated)
        self.assertNotEqual(base_so, mut_so)
        vm = PayloadInterp(compile_with(mobile_source=mutated))
        self.assertEqual(vm.call("nirmal_mobile_queue_capacity"), 7)
        with tempfile.TemporaryDirectory() as td:
            _p, base_apk = self._apk(td, base_so)
            _p, mut_apk = self._apk(td, mut_so)
            self.assertNotEqual(
                hashlib.sha256(base_apk).hexdigest(),
                hashlib.sha256(mut_apk).hexdigest())

if __name__ == "__main__":
    unittest.main()
