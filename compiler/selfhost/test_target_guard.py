import unittest
from target_guard import UnsupportedRetarget, require_portable_ir, PROBE_TARGETS


class TargetGuardTests(unittest.TestCase):
    def test_portable(self):
        ir = b'declare i64 @llvm.read_register.i64(metadata)\ndefine i32 @main() { ret i32 42 }\n'
        for target in PROBE_TARGETS:
            require_portable_ir(ir, target)

    def test_x86_constructs_rejected(self):
        examples = (
            b'define x86_intrcc void @irq() { ret void }',
            b'  %r = call i64 @llvm.read_register.i64(metadata !{!"rsp"})',
            b'  call void @llvm.x86.sse2.pause()',
            b'  %r = call i64 asm sideeffect "mov %rsp, $0", "=r"()',
            b'module asm "nop"',
        )
        for target in PROBE_TARGETS:
            for ir in examples:
                with self.subTest(target=target, ir=ir):
                    with self.assertRaises(UnsupportedRetarget):
                        require_portable_ir(ir, target)

    def test_unknown_target_rejected(self):
        with self.assertRaises(UnsupportedRetarget):
            require_portable_ir(b'define i32 @main() { ret i32 42 }', 'unknown')

    def test_empty_ir_rejected(self):
        with self.assertRaises(ValueError):
            require_portable_ir(b'  ', 'aarch64-linux-gnu')


if __name__ == '__main__':
    unittest.main()
