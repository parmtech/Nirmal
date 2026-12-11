// SPDX-License-Identifier: Apache-2.0
//! The first ten manifest rows follow docs/examples/EXAMPLES-AND-RULES-v0.2.md.
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::process::{self, Command};
use std::sync::atomic::{AtomicUsize, Ordering};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("nirmal test {}-{id}", process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn compiler(action: &str, file: &str) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_nirmal"));
    cmd.arg(action).arg(fixture(file));
    cmd
}

fn success(cmd: &mut Command) -> String {
    let result = cmd.output().unwrap_or_else(|e| panic!("{cmd:?}: {e}"));
    assert!(result.status.success(), "{cmd:?}: {result:?}");
    String::from_utf8(result.stdout).unwrap()
}

fn cases() -> impl Iterator<Item = [&'static str; 4]> {
    let mut seen = HashSet::new();
    include_str!("fixtures/manifest.tsv")
        .lines()
        .skip(1)
        .map(move |row| {
            let fields: [&str; 4] = row
                .split('\t')
                .collect::<Vec<_>>()
                .try_into()
                .expect("four columns");
            let [file, entry, outcome, _] = fields;
            assert!(seen.insert((file, entry)), "duplicate fixture {row}");
            assert!(matches!(outcome, "error" | "exit" | "signal"), "{row}");
            fields
        })
}

#[test]
fn diagnostics_and_valid_programs() {
    for [file, _, outcome, expected] in cases() {
        if outcome == "error" {
            let result = compiler("check", file).output().unwrap();
            assert!(
                matches!(result.status.code(), Some(code) if code != 0),
                "{file}: {result:?}"
            );
            let message = String::from_utf8(result.stderr).unwrap();
            assert!(
                message.contains(expected),
                "{file}: expected {expected:?} in {message:?}"
            );
        } else {
            success(&mut compiler("check", file));
        }
    }
}

#[test]
fn explicit_entry_must_be_a_no_argument_i32_function() {
    let ir = success(compiler("emit-ir", "sum42.nirmal").args(["--entry", "ਪਰਖ"]));
    assert!(ir.contains("@nirmal_entry()"));
    for (file, entry) in [
        ("sum42.nirmal", "missing"),
        ("sum42.nirmal", "ਜੋੜ"),
        ("functions.nirmal", "ਖਾਲੀਕੰਮ"),
    ] {
        let result = compiler("emit-ir", file)
            .args(["--entry", entry])
            .output()
            .unwrap();
        assert!(
            !result.status.success() && !result.stderr.is_empty() && result.stdout.is_empty(),
            "{file}: {entry}: {result:?}"
        );
    }
}

#[test]
fn failed_compilation_preserves_the_previous_output() {
    let dir = TempDir::new();
    let out = dir.0.join("previous");
    fs::write(&out, b"keep").unwrap();
    for file in ["immutable.nirmal", "functions.nirmal"] {
        let result = compiler("build", file)
            .env("NIRMAL_CLANG", dir.0.join("missing-clang"))
            .arg("-o")
            .arg(&out)
            .output()
            .unwrap();
        assert!(
            !result.status.success() && !result.stderr.is_empty(),
            "{file}: {result:?}"
        );
        assert_eq!(fs::read(&out).unwrap(), b"keep");
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod linux {
    use super::*;
    use std::os::unix::process::ExitStatusExt;
    use std::path::Path;
    use std::time::{Duration, Instant};

    // A broken lowering of continue could otherwise hang the entire suite.
    fn run(program: &Path) -> process::ExitStatus {
        let mut child = Command::new(program)
            .current_dir(program.parent().unwrap())
            .spawn()
            .unwrap();
        let start = Instant::now();
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                return status;
            }
            if start.elapsed() > Duration::from_secs(5) {
                let _ = child.kill();
                let _ = child.wait();
                panic!("fixture timed out");
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn object_has_machine_code_and_no_host_dependencies() {
        let dir = TempDir::new();
        let object = dir.0.join("example.o");
        success(
            compiler("emit-obj", "sum42.nirmal")
                .args(["--entry", "ਪਰਖ", "-O2", "-o"])
                .arg(&object),
        );
        let disassembly = success(Command::new("objdump").arg("-d").arg(&object));
        assert!(
            disassembly.contains("elf64-x86-64") && disassembly.contains("<nirmal_entry>:"),
            "{disassembly}"
        );
        let undefined = success(Command::new("nm").arg("-u").arg(&object));
        assert!(undefined.trim().is_empty(), "{undefined}");
    }

    fn exercise(opt: &str) {
        let dir = TempDir::new();
        for (id, [file, entry, outcome, expected]) in cases().enumerate() {
            if outcome == "error" {
                continue;
            }
            let program = dir.0.join(format!("program-{id}"));
            let mut build = compiler("build", file);
            if entry != "ਮੁੱਖ" {
                build.args(["--entry", entry]);
            }
            success(build.args([opt, "-o"]).arg(&program));
            let status = run(&program);
            eprintln!("{file} {entry} {opt} => {status}");
            match (outcome, expected) {
                ("exit", code) => assert_eq!(
                    status.code(),
                    Some(code.parse::<i32>().unwrap()),
                    "{file} {entry} {opt}"
                ),
                // On Linux x86-64, llvm.trap lowers to ud2. SIGFPE or a generic failure is a regression.
                ("signal", "SIGILL") => {
                    assert_eq!(status.signal(), Some(4), "{file} {entry} {opt}")
                }
                _ => panic!("unexpected outcome {outcome} {expected}"),
            }
        }
    }

    #[test]
    fn native_unoptimized() {
        exercise("-O0");
    }

    #[test]
    fn native_optimized() {
        exercise("-O2");
    }
}

#[test]
fn invalid_encoding_and_normalized_duplicates() {
    let dir = TempDir::new();
    let input = dir.0.join("example.nirmal");
    for (source, msg) in [
        (&b"// \xff"[..], "invalid UTF-8 at byte 3"),
        ("ਕੰਮ ਖ਼() {} ਕੰਮ ਖ਼() {}".as_bytes(), "duplicate function"),
    ] {
        fs::write(&input, source).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_nirmal"))
            .arg("check")
            .arg(&input)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8(output.stderr).unwrap().contains(msg));
    }
}

#[test]
fn output_cannot_replace_source_and_entry_normalizes() {
    let dir = TempDir::new();
    let source = "ਕੰਮ ਖ਼() -> ਪੂਰਨ32 { ਵਾਪਸ ੪੨; }";
    let input = dir.0.join("source.nirmal");
    fs::write(&input, source).unwrap();
    let mut emit = Command::new(env!("CARGO_BIN_EXE_nirmal"));
    emit.arg("emit-ir").arg(&input).args(["--entry", "ਖ਼"]);
    assert!(success(&mut emit).contains("@nirmal_entry()"));
    let result = emit.arg("-o").arg(&input).output().unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(fs::read_to_string(input).unwrap(), source);
}
