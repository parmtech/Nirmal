// SPDX-License-Identifier: Apache-2.0
//! Native text values, hosted line I/O and freestanding linkage.
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use std::fs;
use std::path::PathBuf;
use std::process::{self, Command};

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(format!("nirmal text {label}-{}", process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn success(cmd: &mut Command) -> String {
    let result = cmd.output().unwrap_or_else(|e| panic!("{cmd:?}: {e}"));
    assert!(result.status.success(), "{cmd:?}: {result:?}");
    String::from_utf8(result.stdout).unwrap()
}

// Read twice through the same call site. Both values must survive the
// return from line(), including the old value after rebinding current.
const HOSTED: &str = r#"
ਕੰਮ copy(x: ਲਿਖਤ) -> ਲਿਖਤ { ਵਾਪਸ x; }
ਕੰਮ line() -> ਲਿਖਤ { ਵਾਪਸ copy(ਪੜ੍ਹੋ()); }
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ current: ਲਿਖਤ = line();
    ਰੱਖ old = current;
    ਜੇ ਲੰਬਾਈ(old) == 4096 && ਬਾਈਟ(old, 0) == 65 {
        // Exercise one repeated read site up to the arena boundary.
        ਬਦਲ i = 1;
        ਜਦਤੱਕ i < 16 {
            current = line();
            ਜੇ ਲੰਬਾਈ(current) != 4096 { ਵਾਪਸ 8; }
            i = i + 1;
        }
        ਜੇ line() != "" || ਬਾਈਟ(old, 0) != 65 { ਵਾਪਸ 9; }
        ਵਾਪਸ 0;
    }
    current = line();
    ਰੱਖ n = ਲੰਬਾਈ(current);
    ਜੇ (current == "") != (n == 0) { ਵਾਪਸ 1; }
    ਜੇ ਬਾਈਟ(current, -1) != -1 || ਬਾਈਟ(current, n) != -1 { ਵਾਪਸ 2; }
    ਜੇ current == "ਅ" {
        ਜੇ n != ੩ || ਬਾਈਟ(current, 0) != 0xe0 || ਬਾਈਟ(current, 2) != 0x85 { ਵਾਪਸ 3; }
    }
    ਜੇ ਲਿਖੋ(old) != ਲੰਬਾਈ(old) { ਵਾਪਸ 4; }
    ਜੇ old == current {
        ਜੇ old != current || ਲਿਖੋ("=") != 1 { ਵਾਪਸ 5; }
    } ਨਹੀਂਤਾਂ {
        ਜੇ !(old != current) || ਲਿਖੋ("!") != 1 { ਵਾਪਸ 6; }
    }
    ਜੇ ਲਿਖੋ(copy(current)) != n { ਵਾਪਸ 7; }
    ਵਾਪਸ 0;
}
"#;

#[test]
fn hosted_text_and_input_boundaries() {
    let dir = TempDir::new("hosted");
    let source = dir.0.join("lines.nirmal");
    let program = dir.0.join("lines");
    let stdin = dir.0.join("input");
    fs::write(&source, HOSTED).unwrap();
    for opt in ["-O0", "-O2"] {
        success(
            Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("build")
                .arg(&source)
                .args([opt, "-o"])
                .arg(&program),
        );
        let run = |input: &[u8]| {
            // A file also handles arbitrary bytes, EOF and full-length lines
            // without depending on pipe capacity.
            fs::write(&stdin, input).unwrap();
            Command::new(&program)
                .stdin(fs::File::open(&stdin).unwrap())
                .output()
                .unwrap()
        };
        let accept = |input: &str, expected: &str| {
            let out = run(input.as_bytes());
            assert!(
                out.status.success() && out.stderr.is_empty(),
                "{opt}: {out:?}"
            );
            assert_eq!(out.stdout, expected.as_bytes(), "{opt}");
        };
        accept("ਅ\r\nਅ\n", "ਅ=ਅ");
        accept("ਅ\nਇ", "ਅ!ਇ");
        accept("ਖ਼\nਖ਼\n", "ਖ਼!ਖ਼");
        accept("a\0b\na\0c\n", "a\0b!a\0c");
        accept("\n\n", "=");
        accept("prefix\nprefix!\n", "prefix!prefix!");
        let max = "😀".repeat(1024);
        accept(&format!("{max}\r\n{max}\n"), &format!("{max}={max}"));

        let full = format!(
            "{}\n{}",
            "A".repeat(4096),
            ("B".repeat(4096) + "\n").repeat(15)
        );
        accept(&format!("{full}\n"), "");

        let reject = |input: &[u8], reason: &str| {
            let out = run(input);
            assert_eq!(out.status.code(), Some(65), "{opt}: {out:?}");
            assert!(out.stdout.is_empty(), "{opt}: {out:?}");
            let message = String::from_utf8(out.stderr).unwrap();
            assert!(message.contains(reason), "{opt}: {message:?}");
        };
        reject(format!("{full}x\n").as_bytes(), "storage exhausted");
        reject(b"", "end of input");
        reject(b"one\n", "end of input");
        reject(b"one\n\xc0\x80\n", "invalid UTF-8");
        reject(b"\xed\xa0\x80\n", "invalid UTF-8");
        reject(b"one\n\xf4\x90\x80\x80\n", "invalid UTF-8");
        reject(b"one\n\xe0\xa8", "invalid UTF-8");
        reject(format!("one\n{max}x\n").as_bytes(), "4096");
    }
}

#[test]
fn freestanding_text_equality_needs_no_io_or_libc() {
    let dir = TempDir::new("object");
    let source = dir.0.join("pure.nirmal");
    let object = dir.0.join("pure.o");
    fs::write(
        &source,
        r#"
ਕੰਮ ਪੜ੍ਹੋ(n: ਪੂਰਨ32) -> ਲਿਖਤ {
    ਜੇ n == 0 { ਵਾਪਸ "ਅ"; }
    ਵਾਪਸ "ਇ";
}
ਕੰਮ ਲਿਖੋ(x: ਲਿਖਤ) -> ਤਰਕ { ਵਾਪਸ x == "ਅ"; }
ਕੰਮ probe(n: ਪੂਰਨ32) -> ਪੂਰਨ32 {
    ਰੱਖ s = ਪੜ੍ਹੋ(n);
    ਜੇ ਲਿਖੋ(s) { ਵਾਪਸ ਲੰਬਾਈ(s); }
    ਵਾਪਸ ਬਾਈਟ(s, n);
}
"#,
    )
    .unwrap();
    for opt in ["-O0", "-O2"] {
        success(
            Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("emit-obj")
                .arg(&source)
                .args(["--export", "probe=probe", opt, "-o"])
                .arg(&object),
        );
        let symbols = success(
            Command::new("nm")
                .args(["-g", "--defined-only"])
                .arg(&object),
        );
        assert!(symbols.contains("nirmal_export_probe"), "{opt}: {symbols}");
        let undefined = success(Command::new("nm").arg("-u").arg(&object));
        assert!(undefined.trim().is_empty(), "{opt}: {undefined}");
    }
}

// C12 strings: slice/find/prefix/suffix/char-count/ordering are
// zero-allocation views, total on invalid input, UTF-8-boundary safe.
#[test]
fn c12_string_operations_native() {
    let dir = TempDir::new("c12");
    let source = dir.0.join("c12.nirmal");
    let program = dir.0.join("c12");
    fs::write(
        &source,
        r#"
ਕੰਮ probe(n: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੱਭੋ("ਸਤਿ ਸ੍ਰੀ", "ਸ੍ਰੀ") + ਅੱਖਰਗਿਣਤੀ("ਅਕਾਲ") + n; }
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਰੱਖ s: ਲਿਖਤ = "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ";
    ਜੇ ਟੁਕੜਾ(s, 0, 9) != "ਸਤਿ" { ਵਾਪਸ 1; }
    ਜੇ ਟੁਕੜਾ(s, 1, 3) != "" { ਵਾਪਸ 2; }
    ਜੇ ਟੁਕੜਾ(s, 0, 1) != "" { ਵਾਪਸ 3; }
    ਜੇ ਟੁਕੜਾ(s, -1, 3) != "" || ਟੁਕੜਾ(s, 0, -1) != "" { ਵਾਪਸ 4; }
    ਜੇ ਟੁਕੜਾ(s, 0, 1000) != "" || ਟੁਕੜਾ(s, 1000, 0) != "" { ਵਾਪਸ 5; }
    ਜੇ ਟੁਕੜਾ("", 0, 0) != "" || ਟੁਕੜਾ(s, ਲੰਬਾਈ(s), 0) != "" { ਵਾਪਸ 6; }
    ਜੇ ਲੱਭੋ(s, "ਸ੍ਰੀ") != 10 { ਵਾਪਸ 7; }
    ਜੇ ਲੱਭੋ(s, "") != 0 || ਲੱਭੋ(s, "xyz") != -1 || ਲੱਭੋ("", "a") != -1 { ਵਾਪਸ 8; }
    ਜੇ ਲੱਭੋ("aaaa", "aa") != 0 || ਲੱਭੋ("abcabc", "bc") != 1 { ਵਾਪਸ 9; }
    ਜੇ !ਸ਼ੁਰੂ(s, "ਸਤਿ") || ਸ਼ੁਰੂ(s, "ਸ੍ਰੀ") || !ਸ਼ੁਰੂ(s, "") { ਵਾਪਸ 10; }
    ਜੇ !ਅੰਤ(s, "ਅਕਾਲ") || ਅੰਤ(s, "ਸਤਿ") || !ਅੰਤ("", "") || ਅੰਤ("a", "aa") { ਵਾਪਸ 11; }
    ਜੇ ਅੱਖਰਗਿਣਤੀ(s) != 13 || ਅੱਖਰਗਿਣਤੀ("") != 0 || ਅੱਖਰਗਿਣਤੀ("a😀b") != 3 { ਵਾਪਸ 12; }
    ਜੇ !("abc" < "abd") || !("abc" <= "abc") || !("b" > "abc") || !("abc" >= "abc") { ਵਾਪਸ 13; }
    ਜੇ "" < "a" && "ਅ" > "a" && !("a" < "") { ਵਾਪਸ 42; }
    ਵਾਪਸ 14;
}
"#,
    )
    .unwrap();
    for opt in ["-O0", "-O2"] {
        success(
            Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("build")
                .arg(&source)
                .args([opt, "-o"])
                .arg(&program),
        );
        let out = Command::new(&program).output().unwrap();
        assert_eq!(out.status.code(), Some(42), "{opt}: {out:?}");
    }
    // Freestanding: no libc/allocator dependency for string ops.
    let object = dir.0.join("c12.o");
    success(
        Command::new(env!("CARGO_BIN_EXE_nirmal"))
            .arg("emit-obj")
            .arg(&source)
            .args(["--export", "probe=probe", "-O2", "-o"])
            .arg(&object),
    );
    let undefined = success(Command::new("nm").arg("-u").arg(&object));
    assert!(undefined.trim().is_empty(), "{undefined}");
}
