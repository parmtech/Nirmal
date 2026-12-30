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
fn storage_requires_opt_in_and_distinct_export_aliases() {
    let dir = TempDir::new();
    let out = dir.0.join("unexpected");
    for action in ["check", "emit-ir", "emit-obj", "build"] {
        let mut cmd = compiler(action, "storage.nirmal");
        if action != "check" {
            cmd.args(["--entry", "ਪਰਖ"]);
        }
        if matches!(action, "emit-obj" | "build") {
            cmd.arg("-o").arg(&out);
        }
        let result = cmd.output().unwrap();
        assert_eq!(result.status.code(), Some(1), "{action}");
        assert!(String::from_utf8(result.stderr)
            .unwrap()
            .contains("--single-core"));
        assert!(result.stdout.is_empty() && !out.exists());
    }
    success(compiler("check", "storage.nirmal").arg("--single-core"));
    let emit = |second: &str| {
        let mut cmd = compiler("emit-ir", "storage.nirmal");
        cmd.args([
            "--single-core",
            "--entry",
            "ਪਰਖ",
            "--export",
            "ਪੜ੍ਹ=read",
            "--export",
            second,
        ]);
        cmd
    };
    let ir = success(&mut emit("ਲਿਖ=write"));
    assert!(ir.contains("@nirmal_export_read(") && ir.contains("@nirmal_export_write("));
    let result = emit("ਲਿਖ=read").output().unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8(result.stderr)
        .unwrap()
        .contains("duplicate export"));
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
    fn destructor_runs_exactly_once_on_every_path() {
        // v0.4-16: drop.nirmal logs destruction order into shared
        // storage (hence --single-core) and exits 42 only for the
        // exact sequence 2,1,3,4,5,6,7,8 — scope exit reverse
        // order, early return, move, overwrite, break, parameter.
        for opt in ["-O0", "-O2"] {
            let dir = TempDir::new();
            let program = dir.0.join("drop");
            success(
                compiler("build", "drop.nirmal")
                    .args(["--single-core", opt, "-o"])
                    .arg(&program),
            );
            assert_eq!(run(&program).code(), Some(42), "{opt}");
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
    fn modules_link_and_run() {
        // v0.5-11: two files, public export, qualified call, exit 42.
        let dir = TempDir::new();
        for opt in ["-O0", "-O2"] {
            let program = dir.0.join(format!("modules{opt}"));
            success(
                compiler("build", "module-main.nirmal")
                    .arg(fixture("module-math.nirmal"))
                    .args([opt, "-o"])
                    .arg(&program),
            );
            assert_eq!(run(&program).code(), Some(42), "{opt}");
        }
    }

    #[test]
    fn lib_core_slice1_exit_42() {
        // lib/core slice 1: owned text+concat, number
        // format/parse, sort/search, math/hash incl.
        // invalid-input negative cases, exit 42 O0/O2.
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        for opt in ["-O0", "-O2"] {
            let dir = TempDir::new();
            let program = dir.0.join(format!("core{opt}"));
            let built = Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("build")
                .arg(root.join("lib/core/core_test.nirmal"))
                .arg(root.join("lib/core/core.nirmal"))
                .args(["--single-core", opt, "-o"])
                .arg(&program)
                .output()
                .unwrap();
            assert!(
                built.status.success(),
                "lib/core build {opt}: {}",
                String::from_utf8_lossy(&built.stderr)
            );
            assert_eq!(run(&program).code(), Some(42), "lib/core {opt}");
        }
    }

    #[test]
    fn freestanding_asm_and_percpu_exit_42() {
        // Phase 3: constrained inline asm fixture runs hosted
        // (pause/fences/rdtsc), privileged templates are
        // emit-obj evidence only, per-CPU rows isolated.
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        for opt in ["-O0", "-O2"] {
            let dir = TempDir::new();
            let program = dir.0.join(format!("asm{opt}"));
            success(
                compiler("build", "inline-asm.nirmal")
                    .args([opt, "-o"])
                    .arg(&program),
            );
            assert_eq!(run(&program).code(), Some(42), "inline-asm {opt}");
            let percpu = dir.0.join(format!("percpu{opt}"));
            let built = Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("build")
                .arg(root.join("lib/freestanding/percpu_test.nirmal"))
                .arg(root.join("lib/freestanding/percpu.nirmal"))
                .args(["--single-core", opt, "-o"])
                .arg(&percpu)
                .output()
                .unwrap();
            assert!(
                built.status.success(),
                "percpu build {opt}: {}",
                String::from_utf8_lossy(&built.stderr)
            );
            assert_eq!(run(&percpu).code(), Some(42), "percpu {opt}");
        }
        // Privileged asm + interrupt entry: IR/object only.
        let dir = TempDir::new();
        let ir = dir.0.join("priv.ll");
        success(
            Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("emit-ir")
                .arg(root.join("lib/freestanding/privileged.nirmal"))
                .args(["-o"])
                .arg(&ir),
        );
        let text = fs::read_to_string(&ir).unwrap();
        for needle in ["x86_intrcc", "\"cli\"", "\"sti\"", "\"hlt\""] {
            assert!(text.contains(needle), "missing {needle} in IR:\n{text}");
        }
        let obj = dir.0.join("priv.o");
        success(
            Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("emit-obj")
                .arg(root.join("lib/freestanding/privileged.nirmal"))
                .args(["-O2", "-o"])
                .arg(&obj),
        );
        assert!(obj.exists());
    }

    #[test]
    fn os_slice_exit_42() {
        // NIR-OS-02/04/05 slice: page-table builder, syscall
        // ABI v1 validator and UART/GPIO/I2C/SPI register
        // libraries. Pure logic only; no MMIO, paging or
        // device claim. Each test must exit exactly 42.
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let libs = [
            "pagetable",
            "syscall_abi",
            "uart16550",
            "gpio",
            "i2c",
            "spi",
        ];
        for opt in ["-O0", "-O2"] {
            for lib in libs {
                let dir = TempDir::new();
                let program = dir.0.join(format!("{lib}{opt}"));
                let built = Command::new(env!("CARGO_BIN_EXE_nirmal"))
                    .arg("build")
                    .arg(root.join(format!("lib/freestanding/{lib}_test.nirmal")))
                    .arg(root.join(format!("lib/freestanding/{lib}.nirmal")))
                    .args(["--single-core", opt, "-o"])
                    .arg(&program)
                    .output()
                    .unwrap();
                assert!(
                    built.status.success(),
                    "{lib} build {opt}: {}",
                    String::from_utf8_lossy(&built.stderr)
                );
                assert_eq!(run(&program).code(), Some(42), "{lib} {opt}");
            }
        }
    }

    #[test]
    fn lib_alloc_and_std_exit_42() {
        // Phase 4: allocator/arena/Vec/HashMap/HashSet
        // multi-instance resize + lib/std path/args/file
        // roundtrip, exit 42 at -O0/-O2.
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        for opt in ["-O0", "-O2"] {
            let dir = TempDir::new();
            let alloc = dir.0.join(format!("alloc{opt}"));
            let built = Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("build")
                .arg(root.join("lib/alloc/alloc_test.nirmal"))
                .arg(root.join("lib/alloc/alloc.nirmal"))
                .args(["--single-core", opt, "-o"])
                .arg(&alloc)
                .output()
                .unwrap();
            assert!(
                built.status.success(),
                "lib/alloc build {opt}: {}",
                String::from_utf8_lossy(&built.stderr)
            );
            let alloc_code = run(&alloc).code();
            eprintln!("lib/alloc {opt} exit={alloc_code:?}");
            assert_eq!(alloc_code, Some(42), "lib/alloc {opt}");
            let std_prog = dir.0.join(format!("std{opt}"));
            let built = Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("build")
                .arg(root.join("lib/std/std_test.nirmal"))
                .arg(root.join("lib/std/std.nirmal"))
                .args(["--single-core", opt, "-o"])
                .arg(&std_prog)
                .output()
                .unwrap();
            assert!(
                built.status.success(),
                "lib/std build {opt}: {}",
                String::from_utf8_lossy(&built.stderr)
            );
            let data = dir.0.join("std-data.txt");
            let out = Command::new(&std_prog)
                .arg(&data)
                .env("NIRMAL_STD_TEST", "ਨਿਰਮਲ")
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(42), "lib/std {opt}");
        }
    }

    #[test]
    fn lib_net_loopback_exit_42() {
        // v0.12-13: lib/net TCP loopback roundtrip on an
        // ephemeral 127.0.0.1 port + invalid fd/port/
        // length/timeout negatives, exit 42 at -O0/-O2.
        // Runs in CI via cargo test (compiler.yml), the
        // same wiring as lib/std above.
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        for opt in ["-O0", "-O2"] {
            let dir = TempDir::new();
            let prog = dir.0.join(format!("net{opt}"));
            let built = Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("build")
                .arg(root.join("lib/net/net_test.nirmal"))
                .arg(root.join("lib/net/net.nirmal"))
                .args(["--single-core", opt, "-o"])
                .arg(&prog)
                .output()
                .unwrap();
            assert!(
                built.status.success(),
                "lib/net build {opt}: {}",
                String::from_utf8_lossy(&built.stderr)
            );
            assert_eq!(run(&prog).code(), Some(42), "lib/net {opt}");
        }
    }

    fn cabi_case(sel: &str) {
        // C ABI (docs/C-ABI-DESIGN.md): C caller -> Nirmal
        // callee for ਤਰਕ (_Bool), ਲਿਖਤ ({ptr,i32} borrowed),
        // C-layout aggregates <=16B (register classes) and
        // >16B (MEMORY), at -O0/-O2. Reverse (Nirmal caller
        // -> C callee) is cabi_reverse_c_differential below.
        let dir = TempDir::new();
        let input = dir.0.join("cabi.nirmal");
        fs::write(
            &input,
            "ਸੀਬਣਤਰ ਜੋੜੀ { x: ਪੂਰਨ੩੨, y: ਦਸ਼ਮਲਵ੬੪ }\n\
             ਸੀਬਣਤਰ ਵੱਡਾ { a: ਪੂਰਨ੬੪, b: ਪੂਰਨ੬੪, c: ਪੂਰਨ੬੪ }\n\
             ਕੰਮ ਉਲਟਾ(v: ਤਰਕ) -> ਤਰਕ { ਵਾਪਸ !v; }\n\
             ਕੰਮ ਲੰਬਾਈਜਾਂਚ(s: ਲਿਖਤ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s); }\n\
             ਕੰਮ ਸੁਨੇਹਾ() -> ਲਿਖਤ { ਵਾਪਸ \"ਨਿਰਮਲ\"; }\n\
             ਕੰਮ ਜੋੜੀਜੋੜ(p: ਜੋੜੀ) -> ਪੂਰਨ੩੨ { ਜੇ p.y > 1.5 { ਵਾਪਸ p.x + 2; } ਵਾਪਸ p.x; }\n\
             ਕੰਮ ਜੋੜੀਬਣਾਓ(x: ਪੂਰਨ੩੨) -> ਜੋੜੀ { ਵਾਪਸ ਜੋੜੀ { x: x, y: 2.5 }; }\n\
             ਕੰਮ ਵੱਡਾਜੋੜ(p: ਵੱਡਾ) -> ਪੂਰਨ੬੪ { ਵਾਪਸ p.a + p.b + p.c; }\n\
             ਕੰਮ ਵੱਡਾਬਣਾਓ(x: ਪੂਰਨ੬੪) -> ਵੱਡਾ { ਵਾਪਸ ਵੱਡਾ { a: x, b: 1, c: 1 }; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let caller = dir.0.join("caller.c");
        fs::write(
            &caller,
            r#"
#include <stdint.h>
#include <stdbool.h>
#include <string.h>
struct text { const char *ptr; int32_t len; };
struct pair { int32_t x; double y; };
struct big { int64_t a; int64_t b; int64_t c; };
extern _Bool nirmal_export_flip(_Bool);
extern int32_t nirmal_export_textlen(struct text);
extern struct text nirmal_export_msg(void);
extern int32_t nirmal_export_pairsum(struct pair);
extern struct pair nirmal_export_makepair(int32_t);
extern int64_t nirmal_export_bigsum(struct big);
extern struct big nirmal_export_makebig(int64_t);
int main(int argc, char **argv) { int sel = argc > 1 ? argv[1][0] - 48 : 0;
    if (sel == 1 && nirmal_export_flip(true) != false) return 1;
    if (sel == 1 && nirmal_export_flip(false) != true) return 2;
    struct text t = {"hello", 5};
    if (sel == 2 && nirmal_export_textlen(t) != 5) return 3;
    struct text empty = {0, 0};
    if (sel == 2 && nirmal_export_textlen(empty) != 0) return 4;
    struct text m = sel == 3 ? nirmal_export_msg() : t;
    if (sel == 3 && (m.len != 15 || memcmp(m.ptr, "\xe0\xa8\xa8\xe0\xa8\xbf\xe0\xa8\xb0\xe0\xa8\xae\xe0\xa8\xb2", 15) != 0)) return 5;
    struct pair p = {40, 2.5};
    if (sel == 4 && nirmal_export_pairsum(p) != 42) return 6;
    struct pair q = sel == 5 ? nirmal_export_makepair(40) : p;
    if (sel == 5 && (q.x != 40 || q.y != 2.5)) return 7;
    struct big bg = {40, 1, 1};
    if (sel == 6 && nirmal_export_bigsum(bg) != 42) return 8;
    struct big bo = sel == 7 ? nirmal_export_makebig(40) : bg;
    if (sel == 7 && (bo.a != 40 || bo.b != 1 || bo.c != 1)) return 9;
    return 42;
}
"#,
        )
        .unwrap();
        for opt in ["-O0", "-O2"] {
            let object = dir.0.join(format!("cabi{opt}.o"));
            success(
                Command::new(env!("CARGO_BIN_EXE_nirmal"))
                    .arg("emit-obj")
                    .arg(&input)
                    .args([
                        "--export", "ਉਲਟਾ=flip",
                        "--export", "ਲੰਬਾਈਜਾਂਚ=textlen",
                        "--export", "ਸੁਨੇਹਾ=msg",
                        "--export", "ਜੋੜੀਜੋੜ=pairsum",
                        "--export", "ਜੋੜੀਬਣਾਓ=makepair",
                        "--export", "ਵੱਡਾਜੋੜ=bigsum",
                        "--export", "ਵੱਡਾਬਣਾਓ=makebig",
                        opt, "-o",
                    ])
                    .arg(&object),
            );
            let program = dir.0.join(format!("cabi-caller{opt}"));
            success(
                Command::new("cc")
                    .arg(opt)
                    .arg(&caller)
                    .arg(&object)
                    .arg("-o")
                    .arg(&program),
            );
            let out = Command::new(&program).arg(sel).output().unwrap();
            assert_eq!(
                out.status.code(),
                Some(42),
                "cabi {opt} case {sel}: stdout={} stderr={}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
        }
        // Negative: plain ਬਣਤਰ / enum exports stay rejected.
        let bad = dir.0.join("bad.nirmal");
        fs::write(
            &bad,
            "ਬਣਤਰ ਸਾਦਾ { x: ਪੂਰਨ੬੪ }\nਕੰਮ f(p: ਸਾਦਾ) -> ਪੂਰਨ੬੪ { ਵਾਪਸ p.x; }\n",
        )
        .unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_nirmal"))
            .arg("emit-ir")
            .arg(&bad)
            .args(["--export", "f=bad", "-o"])
            .arg(dir.0.join("bad.ll"))
            .output()
            .unwrap();
        assert!(!out.status.success(), "plain struct export must reject");
        // Aggregate with raw/text field: never classifiable,
        // export rejected at any size.
        let bad2 = dir.0.join("bad2.nirmal");
        fs::write(
            &bad2,
            "ਸੀਬਣਤਰ ਕੱਚਾ { p: *ਬਦਲ ਕੁਦਰਤੀ੮, a: ਪੂਰਨ੬੪, b: ਪੂਰਨ੬੪ }\nਕੰਮ g(p: ਕੱਚਾ) -> ਪੂਰਨ੬੪ { ਵਾਪਸ p.a; }\n",
        )
        .unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_nirmal"))
            .arg("emit-ir")
            .arg(&bad2)
            .args(["--export", "g=bad2", "-o"])
            .arg(dir.0.join("bad2.ll"))
            .output()
            .unwrap();
        assert!(!out.status.success(), "raw-field aggregate export must reject");
    }

    #[test]
    fn cabi_bool_c_differential() {
        cabi_case("1");
    }
    #[test]
    fn cabi_text_in_c_differential() {
        cabi_case("2");
    }
    #[test]
    fn cabi_text_out_c_differential() {
        cabi_case("3");
    }
    #[test]
    fn cabi_pair_in_c_differential() {
        cabi_case("4");
    }
    #[test]
    fn cabi_pair_out_c_differential() {
        cabi_case("5");
    }
    #[test]
    fn cabi_big_in_c_differential() {
        cabi_case("6");
    }
    #[test]
    fn cabi_big_out_c_differential() {
        cabi_case("7");
    }

    #[test]
    fn cabi_packed_export_c_differential() {
        // Packed-shape export coercion (docs/C-ABI-DESIGN.md,
        // v0.12-20): C caller -> Nirmal callee where one
        // eightbyte holds two fields — {i32,i32} INTEGER,
        // {float,float} SSE, {float,i32} INTEGER-wins — plus
        // a 12B {i32,i32,i32} with a partial second
        // eightbyte, in both parameter and result position,
        // and a scalar after a packed parameter (register
        // sequencing). Raw LLVM struct passing would assign
        // one register per element and disagree with the C
        // compiler, which is the ABI ground truth at
        // -O0/-O2. Negative field values catch sign/padding
        // mixups between the two halves of an eightbyte.
        let dir = TempDir::new();
        let input = dir.0.join("cabi-packed.nirmal");
        fs::write(
            &input,
            "ਸੀਬਣਤਰ two { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n\
             ਸੀਬਣਤਰ floats { x: ਦਸ਼ਮਲਵ੩੨, y: ਦਸ਼ਮਲਵ੩੨ }\n\
             ਸੀਬਣਤਰ mixed { x: ਦਸ਼ਮਲਵ੩੨, y: ਪੂਰਨ੩੨ }\n\
             ਸੀਬਣਤਰ triple { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨ }\n\
             ਕੰਮ twosum(p: two) -> ਪੂਰਨ੩੨ { ਵਾਪਸ p.x + p.y; }\n\
             ਕੰਮ maketwo(x: ਪੂਰਨ੩੨) -> two { ਵਾਪਸ two { x: x, y: 62 }; }\n\
             ਕੰਮ twoadd(p: two, k: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ p.x + p.y + k; }\n\
             ਕੰਮ floatsum(p: floats) -> ਪੂਰਨ੩੨ { ਜੇ p.x + p.y > 41.5 { ਵਾਪਸ 42; } ਵਾਪਸ 0; }\n\
             ਕੰਮ makefloats(x: ਦਸ਼ਮਲਵ੩੨) -> floats { ਰੱਖ one: ਦਸ਼ਮਲਵ੩੨ = 1.0; ਵਾਪਸ floats { x: x, y: x + one }; }\n\
             ਕੰਮ mixedsum(p: mixed) -> ਪੂਰਨ੩੨ { ਜੇ p.x > 1.5 { ਵਾਪਸ p.y + 2; } ਵਾਪਸ p.y; }\n\
             ਕੰਮ makemixed(x: ਪੂਰਨ੩੨) -> mixed { ਰੱਖ fx: ਦਸ਼ਮਲਵ੩੨ = 2.5; ਵਾਪਸ mixed { x: fx, y: x }; }\n\
             ਕੰਮ triplesum(p: triple) -> ਪੂਰਨ੩੨ { ਵਾਪਸ p.x + p.y + p.z; }\n\
             ਕੰਮ maketriple(x: ਪੂਰਨ੩੨) -> triple { ਵਾਪਸ triple { x: x, y: 1, z: -1 }; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let caller = dir.0.join("packed-caller.c");
        fs::write(
            &caller,
            r#"
#include <stdint.h>
struct two { int32_t x; int32_t y; };
struct floats { float x; float y; };
struct mixed { float x; int32_t y; };
struct triple { int32_t x; int32_t y; int32_t z; };
extern int32_t nirmal_export_twosum(struct two);
extern struct two nirmal_export_maketwo(int32_t);
extern int32_t nirmal_export_twoadd(struct two, int32_t);
extern int32_t nirmal_export_floatsum(struct floats);
extern struct floats nirmal_export_makefloats(float);
extern int32_t nirmal_export_mixedsum(struct mixed);
extern struct mixed nirmal_export_makemixed(int32_t);
extern int32_t nirmal_export_triplesum(struct triple);
extern struct triple nirmal_export_maketriple(int32_t);
int main(void) {
    struct two t = {-20, 62};
    if (nirmal_export_twosum(t) != 42) return 1;
    struct two t2 = nirmal_export_maketwo(-20);
    if (t2.x != -20 || t2.y != 62) return 2;
    if (nirmal_export_twoadd(t, 0) != 42) return 3;
    struct two t3 = {20, 21};
    if (nirmal_export_twoadd(t3, 1) != 42) return 4;
    struct floats f = {20.5f, 21.5f};
    if (nirmal_export_floatsum(f) != 42) return 5;
    struct floats f2 = nirmal_export_makefloats(20.5f);
    if (f2.x != 20.5f || f2.y != 21.5f) return 6;
    struct mixed m = {2.5f, 40};
    if (nirmal_export_mixedsum(m) != 42) return 7;
    struct mixed m2 = nirmal_export_makemixed(-40);
    if (m2.x != 2.5f || m2.y != -40) return 8;
    if (nirmal_export_mixedsum(m2) != -38) return 9;
    struct triple tr = {40, 3, -1};
    if (nirmal_export_triplesum(tr) != 42) return 10;
    struct triple tr2 = nirmal_export_maketriple(42);
    if (tr2.x != 42 || tr2.y != 1 || tr2.z != -1) return 11;
    return 42;
}
"#,
        )
        .unwrap();
        for opt in ["-O0", "-O2"] {
            let object = dir.0.join(format!("cabi-packed{opt}.o"));
            success(
                Command::new(env!("CARGO_BIN_EXE_nirmal"))
                    .arg("emit-obj")
                    .arg(&input)
                    .args([
                        "--export", "twosum=twosum",
                        "--export", "maketwo=maketwo",
                        "--export", "twoadd=twoadd",
                        "--export", "floatsum=floatsum",
                        "--export", "makefloats=makefloats",
                        "--export", "mixedsum=mixedsum",
                        "--export", "makemixed=makemixed",
                        "--export", "triplesum=triplesum",
                        "--export", "maketriple=maketriple",
                        opt, "-o",
                    ])
                    .arg(&object),
            );
            let program = dir.0.join(format!("cabi-packed-caller{opt}"));
            success(
                Command::new("cc")
                    .arg(opt)
                    .arg(&caller)
                    .arg(&object)
                    .arg("-o")
                    .arg(&program),
            );
            let out = Command::new(&program).output().unwrap();
            assert_eq!(
                out.status.code(),
                Some(42),
                "cabi packed export {opt}: stdout={} stderr={}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }

    #[test]
    fn cabi_reverse_c_differential() {
        // Reverse direction (docs/C-ABI-DESIGN.md): Nirmal
        // caller -> C callee through ਬਾਹਰੀ declarations. The
        // C side defines the stable mangled symbols
        // (nirmal_x<hex-of-name>) with plain C structs, so the
        // C compiler is the ABI ground truth at -O0/-O2.
        // Shapes cover two-eightbyte INTEGER+SSE, one packed
        // INTEGER eightbyte ({i32,i32} and {float,i32}), one
        // packed SSE eightbyte ({float,float}) and >16B MEMORY
        // (byval in, sret out) — the packed shapes are where
        // raw LLVM struct passing would disagree with SysV.
        let dir = TempDir::new();
        let input = dir.0.join("cabi-reverse.nirmal");
        fs::write(
            &input,
            "ਸੀਬਣਤਰ pair { x: ਪੂਰਨ੩੨, y: ਦਸ਼ਮਲਵ੬੪ }\n\
             ਸੀਬਣਤਰ two { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n\
             ਸੀਬਣਤਰ floats { x: ਦਸ਼ਮਲਵ੩੨, y: ਦਸ਼ਮਲਵ੩੨ }\n\
             ਸੀਬਣਤਰ mixed { x: ਦਸ਼ਮਲਵ੩੨, y: ਪੂਰਨ੩੨ }\n\
             ਸੀਬਣਤਰ big { a: ਪੂਰਨ੬੪, b: ਪੂਰਨ੬੪, c: ਪੂਰਨ੬੪ }\n\
             ਬਾਹਰੀ ਕੰਮ cpairsum(p: pair) -> ਪੂਰਨ੩੨;\n\
             ਬਾਹਰੀ ਕੰਮ cmakepair(x: ਪੂਰਨ੩੨) -> pair;\n\
             ਬਾਹਰੀ ਕੰਮ cpairadd(p: pair, k: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨;\n\
             ਬਾਹਰੀ ਕੰਮ ctwosum(p: two) -> ਪੂਰਨ੩੨;\n\
             ਬਾਹਰੀ ਕੰਮ cmaketwo(x: ਪੂਰਨ੩੨) -> two;\n\
             ਬਾਹਰੀ ਕੰਮ cfloatsum(p: floats) -> ਪੂਰਨ੩੨;\n\
             ਬਾਹਰੀ ਕੰਮ cmakefloats(x: ਦਸ਼ਮਲਵ੩੨) -> floats;\n\
             ਬਾਹਰੀ ਕੰਮ cmixedsum(p: mixed) -> ਪੂਰਨ੩੨;\n\
             ਬਾਹਰੀ ਕੰਮ cmakemixed(x: ਪੂਰਨ੩੨) -> mixed;\n\
             ਬਾਹਰੀ ਕੰਮ cbigsum(p: big) -> ਪੂਰਨ੬੪;\n\
             ਬਾਹਰੀ ਕੰਮ cmakebig(x: ਪੂਰਨ੬੪) -> big;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n\
                 ਜੇ cpairsum(pair { x: 40, y: 2.5 }) != 42 { ਵਾਪਸ 1; }\n\
                 ਰੱਖ p = cmakepair(40);\n\
                 ਜੇ p.x != 40 || p.y < 2.4 || p.y > 2.6 { ਵਾਪਸ 2; }\n\
                 ਜੇ cpairadd(pair { x: 39, y: 2.5 }, 1) != 42 { ਵਾਪਸ 3; }\n\
                 ਜੇ ctwosum(two { x: 20, y: 22 }) != 42 { ਵਾਪਸ 4; }\n\
                 ਰੱਖ t = cmaketwo(20);\n\
                 ਜੇ t.x != 20 || t.y != 22 { ਵਾਪਸ 5; }\n\
                 ਰੱਖ fa: ਦਸ਼ਮਲਵ੩੨ = 20.5;\n\
                 ਰੱਖ fb: ਦਸ਼ਮਲਵ੩੨ = 21.5;\n\
                 ਜੇ cfloatsum(floats { x: fa, y: fb }) != 42 { ਵਾਪਸ 6; }\n\
                 ਰੱਖ fl = cmakefloats(fa);\n\
                 ਰੱਖ lo: ਦਸ਼ਮਲਵ੩੨ = 21.4;\n\
                 ਰੱਖ hi: ਦਸ਼ਮਲਵ੩੨ = 21.6;\n\
                 ਜੇ fl.y < lo || fl.y > hi { ਵਾਪਸ 7; }\n\
                 ਰੱਖ fx: ਦਸ਼ਮਲਵ੩੨ = 2.5;\n\
                 ਜੇ cmixedsum(mixed { x: fx, y: 40 }) != 42 { ਵਾਪਸ 8; }\n\
                 ਰੱਖ m = cmakemixed(40);\n\
                 ਜੇ m.y != 40 || cmixedsum(m) != 42 { ਵਾਪਸ 9; }\n\
                 ਜੇ cbigsum(big { a: 40, b: 1, c: 1 }) != 42 { ਵਾਪਸ 10; }\n\
                 ਰੱਖ bg = cmakebig(40);\n\
                 ਜੇ bg.a != 40 || bg.b != 1 || bg.c != 1 { ਵਾਪਸ 11; }\n\
                 ਵਾਪਸ 42;\n\
             }\n",
        )
        .unwrap();
        let callee = dir.0.join("callee.c");
        fs::write(
            &callee,
            r#"
#include <stdint.h>
struct pair { int32_t x; double y; };
struct two { int32_t x; int32_t y; };
struct floats { float x; float y; };
struct mixed { float x; int32_t y; };
struct big { int64_t a; int64_t b; int64_t c; };
/* Mangled ਬਾਹਰੀ symbols: nirmal_x<hex of the Nirmal name>. */
int32_t nirmal_x637061697273756d(struct pair p) { return p.x + (p.y > 1.5 ? 2 : 0); }
struct pair nirmal_x636d616b6570616972(int32_t x) { struct pair p = {x, 2.5}; return p; }
int32_t nirmal_x6370616972616464(struct pair p, int32_t k) { return p.x + (p.y > 1.5 ? 2 : 0) + k; }
int32_t nirmal_x6374776f73756d(struct two p) { return p.x + p.y; }
struct two nirmal_x636d616b6574776f(int32_t x) { struct two p = {x, 22}; return p; }
int32_t nirmal_x63666c6f617473756d(struct floats p) { return (int32_t)(p.x + p.y); }
struct floats nirmal_x636d616b65666c6f617473(float x) { struct floats p = {x, x + 1.0f}; return p; }
int32_t nirmal_x636d6978656473756d(struct mixed p) { return p.y + (p.x > 1.5f ? 2 : 0); }
struct mixed nirmal_x636d616b656d69786564(int32_t x) { struct mixed p = {2.5f, x}; return p; }
int64_t nirmal_x6362696773756d(struct big p) { return p.a + p.b + p.c; }
struct big nirmal_x636d616b65626967(int64_t x) { struct big p = {x, 1, 1}; return p; }
extern int nirmal_entry(void);
int main(void) { return nirmal_entry(); }
"#,
        )
        .unwrap();
        for opt in ["-O0", "-O2"] {
            let object = dir.0.join(format!("cabi-reverse{opt}.o"));
            success(
                Command::new(env!("CARGO_BIN_EXE_nirmal"))
                    .arg("emit-obj")
                    .arg(&input)
                    .args(["--entry", "ਮੁੱਖ", opt, "-o"])
                    .arg(&object),
            );
            let program = dir.0.join(format!("cabi-reverse{opt}"));
            success(
                Command::new("cc")
                    .arg(opt)
                    .arg(&callee)
                    .arg(&object)
                    .arg("-o")
                    .arg(&program),
            );
            let out = Command::new(&program).output().unwrap();
            assert_eq!(
                out.status.code(),
                Some(42),
                "cabi reverse {opt}: stdout={} stderr={}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
        }
        // Negative: ਸੀਬਣਤਰ aggregates with bool/text/raw
        // fields have no C form in this subset; the checker
        // rejects them in a ਬਾਹਰੀ signature (either position).
        for (name, source) in [
            (
                "bool",
                "ਸੀਬਣਤਰ A { x: ਤਰਕ }\nਬਾਹਰੀ ਕੰਮ f(p: A) -> ਪੂਰਨ੩੨;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
            ),
            (
                "text",
                "ਸੀਬਣਤਰ A { x: ਲਿਖਤ }\nਬਾਹਰੀ ਕੰਮ f() -> A;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
            ),
            (
                "raw",
                "ਸੀਬਣਤਰ A { p: *ਬਦਲ ਕੁਦਰਤੀ੮, a: ਪੂਰਨ੬੪, b: ਪੂਰਨ੬੪ }\nਬਾਹਰੀ ਕੰਮ f(p: A) -> ਪੂਰਨ੬੪;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
            ),
        ] {
            let bad = dir.0.join(format!("bad-{name}.nirmal"));
            fs::write(&bad, source).unwrap();
            let out = Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("emit-ir")
                .arg(&bad)
                .arg("-o")
                .arg(dir.0.join(format!("bad-{name}.ll")))
                .output()
                .unwrap();
            assert!(
                !out.status.success(),
                "extern {name}-field aggregate must reject"
            );
        }
    }

    #[test]
    fn separate_compilation_matches_whole_program() {
        // v0.5-20: compile each module to its own object (the
        // caller sees only a ਬਾਹਰੀ declaration), link with a C
        // host, and compare observable behavior with the
        // whole-program build: both exit 42.
        let dir = TempDir::new();
        for opt in ["-O0", "-O2"] {
            let math = dir.0.join(format!("math{opt}.o"));
            let main = dir.0.join(format!("main{opt}.o"));
            success(
                compiler("emit-obj", "module-math.nirmal")
                    .args([opt, "-o"])
                    .arg(&math),
            );
            success(
                compiler("emit-obj", "separate-main.nirmal")
                    .args(["--entry", "ਮੁੱਖ", opt, "-o"])
                    .arg(&main),
            );
            let host = dir.0.join("host.c");
            fs::write(
                &host,
                "int nirmal_entry(void); int main(void){ return nirmal_entry(); }",
            )
            .unwrap();
            let program = dir.0.join(format!("separate{opt}"));
            success(
                Command::new("clang")
                    .arg(opt)
                    .arg(&host)
                    .arg(&main)
                    .arg(&math)
                    .arg("-o")
                    .arg(&program),
            );
            assert_eq!(run(&program).code(), Some(42), "separate {opt}");
            let whole = dir.0.join(format!("whole{opt}"));
            success(
                compiler("build", "separate-main.nirmal")
                    .arg(fixture("module-math.nirmal"))
                    .args([opt, "-o"])
                    .arg(&whole),
            );
            assert_eq!(run(&whole).code(), Some(42), "whole {opt}");
        }
    }

    #[test]
    fn unsupported_target_and_feature_diagnosed() {
        // v0.6-03: unsupported target/feature is a diagnostic, never a
        // silently ignored flag; the supported target + feature build.
        let dir = TempDir::new();
        let out = dir.0.join("target-prog");
        for args in [
            vec!["--target", "aarch64-unknown-linux-gnu"],
            vec!["--target", "riscv64-unknown-linux-gnu"],
            vec!["--target-feature", "sve"],
            vec!["--target-feature", "avx512bw"],
            vec!["--target-feature", "avx2", "--target-feature", "avx2"],
        ] {
            let result = compiler("build", "module-math.nirmal")
                .args(&args)
                .args(["--entry", "ਜੋੜ", "-o"])
                .arg(&out)
                .output()
                .unwrap();
            assert!(!result.status.success(), "{args:?}: {result:?}");
            let message = String::from_utf8(result.stderr).unwrap();
            assert!(
                message.contains("unsupported") || message.contains("repeated"),
                "{args:?}: {message}"
            );
            assert!(!out.exists(), "{args:?} published output on failure");
        }
        success(
            compiler("build", "module-main.nirmal")
                .arg(fixture("module-math.nirmal"))
                .args([
                    "--target",
                    "x86_64-unknown-linux-gnu",
                    "--target-feature",
                    "avx2",
                    "-O2",
                    "-o",
                ])
                .arg(&out),
        );
        assert_eq!(run(&out).code(), Some(42));
    }

    #[test]
    fn linker_choice_and_link_args() {
        // C17: --linker/--link-arg reach the link step (build
        // only); a bad linker fails without publishing output,
        // and the flags are diagnosed, not ignored, elsewhere.
        let dir = TempDir::new();
        let out = dir.0.join("linked");
        success(
            compiler("build", "sum42.nirmal")
                .args([
                    "--entry",
                    "ਪਰਖ",
                    "--linker",
                    "lld",
                    "--link-arg",
                    "-Wl,--build-id=none",
                    "-O2",
                    "-o",
                ])
                .arg(&out),
        );
        assert_eq!(run(&out).code(), Some(42));
        let bad = dir.0.join("bad-linker");
        for args in [
            vec!["--linker", "nirmal-no-such-linker"],
            vec!["--linker", "-lld"],
            vec!["--link-arg", ""],
        ] {
            let result = compiler("build", "sum42.nirmal")
                .args(["--entry", "ਪਰਖ"])
                .args(&args)
                .arg("-o")
                .arg(&bad)
                .output()
                .unwrap();
            assert!(!result.status.success(), "{args:?}: {result:?}");
            assert!(!bad.exists(), "{args:?} published output on failure");
        }
        let result = compiler("emit-obj", "sum42.nirmal")
            .args(["--entry", "ਪਰਖ", "--linker", "lld", "-o"])
            .arg(dir.0.join("x.o"))
            .output()
            .unwrap();
        assert!(!result.status.success(), "emit-obj --linker: {result:?}");
    }

    #[test]
    fn sparse_tile_dataflow_exit_42_both_opt_levels() {
        // E32 brain/sparse: only the active tile computes; the
        // masked-tile bounds proof elides the storage guard.
        for opt in ["-O0", "-O2"] {
            let dir = TempDir::new();
            let program = dir.0.join("sparse-tile");
            success(
                compiler("build", "sparse-tile.nirmal")
                    .args(["--single-core", opt, "-o"])
                    .arg(&program),
            );
            assert_eq!(run(&program).code(), Some(42), "{opt}");
        }
    }

    #[test]
    fn selfhost_lexer_parser_subset_exit_42() {
        // Stage1 self-hosting subset: lexer, recursive-descent
        // parser and hash-map checker written in Nirmal, compiled
        // by stage0 Rust; driver exercises hosted argv.
        // C13 collections: 1024-slot hashmap (insert/update/
        // delete/tombstone/compaction/load-limit) + vec, Nirmal
        // vich, 700-key bulk parkh samet exit 42.
        for name in ["lexer", "parser", "ast", "checker", "collections", "intent"] {
            let dir = TempDir::new();
            let program = dir.0.join(name);
            let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("selfhost")
                .join(format!("{name}.nirmal"));
            success(
                Command::new(env!("CARGO_BIN_EXE_nirmal"))
                    .arg("build")
                    .arg(source)
                    .args(["--single-core", "-O2", "-o"])
                    .arg(&program),
            );
            assert_eq!(run(&program).code(), Some(42), "{name}");
        }
        let dir = TempDir::new();
        let program = dir.0.join("driver");
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("selfhost")
            .join("driver.nirmal");
        success(
            Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("build")
                .arg(source)
                .args(["-O2", "-o"])
                .arg(&program),
        );
        let with_arg = Command::new(&program)
            .arg("input.nirmal")
            .output()
            .unwrap();
        assert_eq!(with_arg.status.code(), Some(42));
        assert_eq!(String::from_utf8(with_arg.stdout).unwrap(), "input.nirmal\n");
        assert_eq!(run(&program).code(), Some(1), "missing argument");
        // IR emitter in Nirmal: reads a source file whole
        // (ਫਾਈਲਪੜ੍ਹੋ), emits LLVM IR for the literal-return
        // subset; clang builds that IR and it exits 42, same
        // observable behavior as the stage0 build (bootstrap
        // slice proof, not yet a complete compiler).
        let dir = TempDir::new();
        let emitter = dir.0.join("emitter");
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("selfhost")
            .join("emitter.nirmal");
        success(
            Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("build")
                .arg(source)
                .args(["--single-core", "-O2", "-o"])
                .arg(&emitter),
        );
        let input = dir.0.join("input.nirmal");
        fs::write(&input, "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ੪੨; }\n").unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        // E124: literal return sidha immediate, def nahi.
        assert!(ir.contains("ret i32 42"), "{ir}");
        // E73 dead-helper elimination: unused helpers/declares
        // emit nahi hunde, sirf set_args (main wrapper) rehnda.
        assert!(!ir.contains("@text_slice"), "{ir}");
        assert!(!ir.contains("@llvm.trap"), "{ir}");
        assert!(!ir.contains("@pthread_create"), "{ir}");
        assert!(ir.contains("@nirmal_set_args"), "{ir}");
        assert!(ir.len() < 512, "small IR {} bytes", ir.len());
        let ll = dir.0.join("out.ll");
        fs::write(&ll, &ir).unwrap();
        let built = dir.0.join("built");
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        // E74 unused user-function elimination: transitive
        // unused chain drop, ਜਨਤਕ root rakheya, fn-pointer
        // target rakheya, string/comment-only naam drop.
        fs::write(
            &input,
            "ਕੰਮ ਵਰਤਿਆ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + 1; }\n\
             ਕੰਮ ਅਣਵਰਤਿਆ੧(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x * 3 + 7; }\n\
             ਕੰਮ ਅਣਵਰਤਿਆ੨(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅਣਵਰਤਿਆ੧(x) - 2; }\n\
             ਜਨਤਕ ਕੰਮ ਜਨਤਕਕੰਮ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + 5; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਵਰਤਿਆ(41); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert_eq!(ir.matches("define internal noundef i32 @f").count(), 1, "{ir}");
        assert!(ir.contains("@pub"), "{ir}");
        assert!(ir.len() < 1300, "unused-drop IR {} bytes", ir.len());
        fs::write(&ll, &ir).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        // E76 string-constant dedup: ikko literal 7 vaar,
        // ikko @str global; distinct empty string alag.
        // 7 * ਅੱਖਰਗਿਣਤੀ("ਪੰਜਾਬੀ") + 0 = 42.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਕੁੱਲ = 0; \
             ਕੁੱਲ = ਕੁੱਲ + ਅੱਖਰਗਿਣਤੀ(\"ਪੰਜਾਬੀ\"); \
             ਕੁੱਲ = ਕੁੱਲ + ਅੱਖਰਗਿਣਤੀ(\"ਪੰਜਾਬੀ\"); \
             ਕੁੱਲ = ਕੁੱਲ + ਅੱਖਰਗਿਣਤੀ(\"ਪੰਜਾਬੀ\"); \
             ਕੁੱਲ = ਕੁੱਲ + ਅੱਖਰਗਿਣਤੀ(\"ਪੰਜਾਬੀ\"); \
             ਕੁੱਲ = ਕੁੱਲ + ਅੱਖਰਗਿਣਤੀ(\"ਪੰਜਾਬੀ\"); \
             ਕੁੱਲ = ਕੁੱਲ + ਅੱਖਰਗਿਣਤੀ(\"ਪੰਜਾਬੀ\"); \
             ਕੁੱਲ = ਕੁੱਲ + ਅੱਖਰਗਿਣਤੀ(\"ਪੰਜਾਬੀ\"); \
             ਕੁੱਲ = ਕੁੱਲ + ਅੱਖਰਗਿਣਤੀ(\"\"); ਵਾਪਸ ਕੁੱਲ; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert_eq!(ir.matches("unnamed_addr constant").count(), 2, "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        // E77 shared trap block: kai bounds/div checks, ikko
        // llvm.trap block per function; behavior barabar.
        fs::write(
            &input,
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਸੂਚੀ: [ਪੂਰਨ੩੨; 4];\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਸੂਚੀ[0] = 20; ਸੂਚੀ[1] = 22; \
             ਬਦਲ a = ਸੂਚੀ[0] + ਸੂਚੀ[1]; ਬਦਲ b = 84 / 2; \
             ਬਦਲ c = 85 % 43; \
             ਜੇ a == 42 && b == 42 && c == 42 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert_eq!(ir.matches("call void @llvm.trap()").count(), 1, "{ir}");
        // E80 align compaction: storage load/store/global te
        // @str align ABI-default barabar si, hun emit nahi
        // hunda; atomic align barkarar (E72 assert thalle).
        assert!(!ir.contains(", align"), "{ir}");
        // E82 GEP compaction: storage index-check pehlan hi
        // trap karda hai, inbounds [N x T] + i32 0 redundant
        // si; hun getelementptr T, ptr @g, i32 idx. icmp/br
        // pehlan hi direct si (1345/2010 sirf br), redundant
        // load sirf 12 (332 B) — oh slice nahi banya.
        assert!(!ir.contains("inbounds"), "{ir}");
        assert!(ir.contains("getelementptr i32,ptr @g0,i32 "), "{ir}");
        // Text can use a named type. LLVM overflow intrinsics require
        // a literal result type at the call and both field extractions.
        assert!(ir.starts_with("%x=type{ptr,i32}\n"), "{ir}");
        assert!(ir.contains("call { i32,i1 } @llvm.sadd.with.overflow.i32("), "{ir}");
        assert_eq!(ir.matches("extractvalue { i32,i1 }").count(), 2, "{ir}");
        assert!(!ir.contains("{ ptr, i32 }"), "{ir}");
        // E84 space/helper-naam compaction: call naam
        // measure — user @fN pehlan hi, intrinsic/runtime
        // alias declaration te invalid (clang reject), sirf
        // @text_* helper @h0-@h4 bane. Asal waste spaces
        // si: " = " -> "=", ", " -> "," har IR line vich.
        assert!(!ir.contains(" = load"), "{ir}");
        assert!(ir.contains("=load i32,ptr"), "{ir}");
        assert!(!ir.contains(", label"), "{ir}");
        assert!(!ir.contains("@text_"), "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        // E81 string-global compaction: printable ASCII
        // literal form vich, quote/backslash/non-ASCII hex
        // hi; naam @strN ton @sN. 13 + 29 = 42, escape 7,
        // ਪੰਜਾਬੀ 6, duplicate dedup, empty alag.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ a = ਅੱਖਰਗਿਣਤੀ(\"hello, world!\"); \
             ਬਦਲ b = ਅੱਖਰਗਿਣਤੀ(\"private unnamed_addr constant\"); \
             ਬਦਲ c = ਅੱਖਰਗਿਣਤੀ(\"a\\\"b\\\\c\\nd\"); \
             ਬਦਲ d = ਅੱਖਰਗਿਣਤੀ(\"ਪੰਜਾਬੀ\"); \
             ਬਦਲ e = ਅੱਖਰਗਿਣਤੀ(\"hello, world!\"); \
             ਬਦਲ f = ਅੱਖਰਗਿਣਤੀ(\"\"); \
             ਜੇ a + b == 42 && c == 7 && d == 6 && e == 13 && f == 0 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(ir.contains("@s0=private unnamed_addr constant [13 x i8] c\"hello, world!\""), "{ir}");
        assert!(ir.contains("c\"a\\22b\\5Cc\\0Ad\""), "{ir}");
        assert!(!ir.contains("@str"), "{ir}");
        assert_eq!(ir.matches("=private unnamed_addr constant").count(), 5, "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        // E78 base36 temp/label naam: 42-term chain >35 temps,
        // naam %tz tak jande ne, koi %tNNN decimal nahi.
        // E124 baad literal chain constant-fold ho janda hai,
        // is layi chain variable ton shuru hundi hai.
        fs::write(
            &input,
            format!(
                "ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ x + {}; }}\n\
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ f(1); }}\n",
                vec!["1"; 41].join(" + ")
            ),
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        // E124: literal temp id (%tz) print nahi hunda,
        // agla temp base36 %t10 hai.
        assert!(ir.contains("%t10"), "{ir}");
        // E79 leading-space compaction: IR machine layi hai,
        // koi line space naal shuru nahi hundi.
        assert!(!ir.lines().any(|l| l.starts_with(' ')), "{ir}");
        assert!(
            !ir.as_bytes().windows(5).any(|w| w[0] == b'%'
                && w[1] == b't'
                && w[2].is_ascii_digit()
                && w[3].is_ascii_digit()
                && w[4].is_ascii_digit()),
            "{ir}"
        );
        fs::write(&ll, &ir).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        // E85 digit-table number printing: decimal table
        // slice (1-2 call/number, pehlan har digit ik
        // call), base36 pair table. Waddi constants saare
        // raah: 5-digit recursion, 4/3/2-digit table,
        // negative. IR byte-barabar purane emitter naal
        // verify kita si (self-source input).
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ a = 12345; ਬਦਲ b = 6789; \
             ਬਦਲ c = 345; ਬਦਲ d = 67; ਬਦਲ e = 0 - 890; \
             ਜੇ a + b + c + d + e == 18656 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        for n in ["12345", "6789", "345", "67", "-890"] {
            assert!(ir.contains(n), "{n} {ir}");
        }
        fs::write(&ll, &ir).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        // E86 prefix-name printing: "%t"/"%v"/"%L"/"L" +
        // leading base36 digit ikko slice call vich (write
        // call 315,806 -> 265,583 self-emit te, -15.9%).
        // IR byte-barabar purane emitter naal verify kita
        // si (self-source input). Waddi temp ginati wala
        // program: 1400 statement, temp counter 1296 paar.
        let mut prog = String::from("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ a = 0; ");
        for _ in 0..1400 {
            prog.push_str("a = a + 1; ");
        }
        prog.push_str("ਜੇ a == 1400 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n");
        fs::write(&input, &prog).unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(ir.contains("%t"), "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        // E87 type+space ikko literal call: ਕਿਸਮਥਾਂਛਾਪੋ
        // (write call 266,831 -> 258,391 self-emit te,
        // -3.16%; space call 10,616 -> 2,176). IR
        // byte-barabar purane emitter naal verify kita si
        // (self-source input). Widths/float/bool type naam
        // saare raah.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ a: ਪੂਰਨ੬੪ = 20; \
             ਬਦਲ b: ਦਸ਼ਮਲਵ੬੪ = 22.5; ਬਦਲ c: ਪੂਰਨ੮ = 1; \
             ਜੇ a == 20 && c == 1 && b > 22.0 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(ir.contains("i64 "), "{ir}");
        assert!(ir.contains("double "), "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        // E88 type-suffix fusion: ਕਿਸਮਪੀਟੀਆਰਛਾਪੋ type+",ptr ",
        // ਕਿਸਮਨਵੀਂਛਾਪੋ type+"\n", ਲੋਡਕਿਸਮਛਾਪੋ "=load "+type+
        // ",ptr " ikko literal call (write call 259,026 ->
        // 249,221 self-emit te, -3.79%). IR byte-barabar
        // purane emitter naal verify kita si (self-source
        // input). Struct type fallback raah vi.
        fs::write(
            &input,
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ p = ਬਿੰਦੂ { x: 20, y: 22 }; \
             ਬਦਲ a: ਪੂਰਨ੬੪ = 0; \
             ਜੇ p.x + p.y == 42 && a == 0 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(ir.contains("=load i64,ptr "), "{ir}");
        assert!(ir.contains("=load { i32,i32 },ptr "), "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        // E89 br-pattern fusion: ਸ਼ਾਖਾਲੇਬਲਛਾਪੋ "br label %L",
        // ਕੌਮਾਲੇਬਲਛਾਪੋ ",label %L", ਸ਼ਰਤਸ਼ਾਖਾਛਾਪੋ "br i1 %t"
        // ikko table-slice call (write call 290,593 ->
        // 276,696 self-emit te, -4.78%). IR byte-barabar
        // purane emitter naal verify kita si (self-source
        // input). ਜੇ/ਜਦਤੱਕ/&&/|| saare br raah.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 0; \
             ਜਦਤੱਕ x < 20 { x = x + 1; } \
             ਜੇ x == 20 && x > 10 || x == 1 { ਵਾਪਸ x + 22; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(ir.contains("br i1 %t"), "{ir}");
        assert!(ir.contains(",label %L"), "{ir}");
        assert!(ir.contains("br label %L"), "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        // E90 store+icmp/fcmp literal fusion: ਸਟੋਰਕਿਸਮਛਾਪੋ
        // "\nstore i32 " ikko call, ਤੁਲਨਾਕਿਸਮਛਾਪੋ "=icmp
        // sge i32 "/"=fcmp oeq double " ikko call (write
        // call 278,204 -> 274,421 self-emit ikko input te,
        // -1.36%). IR byte-barabar purane emitter naal
        // verify kita si. NaN fcmp ordered (oeq/olt false),
        // unsigned ult/ugt, signed sge/sle, plain store.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 0; x = 40; ਬਦਲ u: ਕੁਦਰਤੀ੩੨ = 5; ਬਦਲ y: ਦਸ਼ਮਲਵ੬੪ = 0.0; ਬਦਲ z = y / y; ਜੇ z == z { ਵਾਪਸ 1; } ਜੇ z < 1.0 { ਵਾਪਸ 2; } ਜੇ u < 3 { ਵਾਪਸ 4; } ਜੇ x >= 40 && x <= 40 && x != 1 && u > 3 { ਵਾਪਸ x + 2; } ਵਾਪਸ 5; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        // E124: literal store sidha immediate.
        assert!(ir.contains("store i32 40"), "{ir}");
        assert!(ir.contains("=fcmp oeq double %t"), "{ir}");
        assert!(ir.contains("=fcmp olt double %t"), "{ir}");
        assert!(ir.contains("=icmp ult i32 %t"), "{ir}");
        assert!(ir.contains("=icmp ugt i32 %t"), "{ir}");
        assert!(ir.contains("=icmp sge i32 %t"), "{ir}");
        assert!(ir.contains("=icmp sle i32 %t"), "{ir}");
        // E91 bool materialization: comparison/&& value
        // context vich (decl/return/call-arg), bool-returning
        // function condition vich; int condition reject.
        fs::write(
            &input,
            "ਕੰਮ ਜੋੜਾ(ਅ: ਪੂਰਨ੩੨) -> ਤਰਕ { ਵਾਪਸ ਅ % 2 == 0; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ b: ਤਰਕ = 1 == 1; ਰੱਖ c = 2 < 3 && 3 < 4; ਜੇ b && c && ਜੋੜਾ(੧੦) && !ਜੋੜਾ(੭) { ਵਾਪਸ 42; } ਵਾਪਸ 0; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        fs::write(&ll, &emitted.stdout).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        fs::write(&input, "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ 1 { ਵਾਪਸ 42; } ਵਾਪਸ 0; }\n").unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(1));
        // E92 entry-select: --entry ਪਰਖ ਮੁੱਖ ton alag entry,
        // unknown entry reject, parenthesized shift comparison
        // condition nahi, negate -(MIN) checked trap path.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\n\
             ਕੰਮ ਪਰਖ() -> ਪੂਰਨ੩੨ { ਜੇ (1 << 5) != 32 { ਵਾਪਸ 2; } ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter)
            .arg(&input)
            .args(["--entry", "ਪਰਖ"])
            .output()
            .unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        fs::write(&ll, &emitted.stdout).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        let emitted = Command::new(&emitter)
            .arg(&input)
            .args(["--entry", "ਅਣਜਾਣ"])
            .output()
            .unwrap();
        assert_eq!(emitted.status.code(), Some(1));
        fs::write(&input, "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ -(-2147483648); }\n").unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(ir.contains("ssub.with.overflow"), "{ir}");
        // E93 ਪੜ੍ਹੋ builtin (parity doc yes si par emitter
        // vich hai hi nahi si) + ਸਥਿਤੀ storage shadow:
        // ਆਕਾਰ/ਸਥਿਤੀ builtin sirf '(' agge te bina
        // local/storage shadow de.
        fs::write(
            &input,
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਸਥਿਤੀ: [ਪੂਰਨ੩੨; 2];\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਸਥਿਤੀ[0] = 40; ਵਾਪਸ ਸਥਿਤੀ[0] + ਲੰਬਾਈ(ਪੜ੍ਹੋ()); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(ir.contains("declare ptr @nirmal_read(ptr)"), "{ir}");
        fs::write(&input, "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਪੜ੍ਹੋ(1); }\n").unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(1));
        // E94 argv differential: ਦਲੀਲਗਿਣਤੀ/ਦਲੀਲ emitter
        // IR vich argc/arg/set_args declare; differential.py
        // synthetic argv/stdin 13 case stage0 barabar.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਲਿਖੋ(ਦਲੀਲ(1)); ਵਾਪਸ ਦਲੀਲਗਿਣਤੀ(); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(ir.contains("declare i32 @nirmal_argc()"), "{ir}");
        assert!(ir.contains("declare ptr @nirmal_arg(i32,ptr)"), "{ir}");
        // E95 error differential: immutable assign reject
        // (ਰੱਖ local, param, struct field), ਬਦਲ accept.
        // differential.py synthetic error 24 case dono
        // raah reject exit 1.
        for src in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x = 1; x = 2; ਵਾਪਸ x; }\n",
            "ਕੰਮ f(a: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { a = 2; ਵਾਪਸ a; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ f(1); }\n",
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ p = ਬਿੰਦੂ { y: 2, x: 40 }; \
             p.x = 42; ਵਾਪਸ p.x; }\n",
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "{src}");
        }
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; x = 42; ਵਾਪਸ x; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        // E97 float edge differential: NaN != is fcmp une
        // (one si, NaN te false), -0.0 literal sign bache
        // (fadd -0 base), f32/f64 underflow literal signed
        // zero (clang underflow reject karda si).
        // differential.py synthetic float 13 case stage0
        // barabar, print-format dono-reject.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ z: ਦਸ਼ਮਲਵ੬੪ = 0.0; \
             ਰੱਖ n = z / z; ਜੇ !(n != n) { ਵਾਪਸ 1; } \
             ਰੱਖ m: ਦਸ਼ਮਲਵ੬੪ = -0.0; \
             ਜੇ !(1.0 / m < -1.0e308) { ਵਾਪਸ 2; } \
             ਰੱਖ a: ਦਸ਼ਮਲਵ੩੨ = 1.0e-46; ਜੇ a != 0.0 { ਵਾਪਸ 3; } \
             ਰੱਖ b: ਦਸ਼ਮਲਵ੬੪ = 1.0e-330; ਜੇ b != 0.0 { ਵਾਪਸ 4; } \
             ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(ir.contains("fcmp une double"), "{ir}");
        assert!(!ir.contains("fcmp one"), "{ir}");
        fs::write(&ll, ir.as_bytes()).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        // E98 string/unicode differential: text comparison
        // saare op (@h5 lexicographic byte, stage0 C12
        // barabar; pehlan emitter reject karda si), invalid
        // escape reject (u/0/q/x, stage0 lexer barabar;
        // pehlan literal byte ban janda si).
        // differential.py synthetic string 22 case.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ \"abc\" == \"abc\" { \
             ਜੇ \"abc\" < \"abd\" { ਜੇ \"abd\" > \"abc\" { \
             ਜੇ \"\" < \"a\" { ਵਾਪਸ 42; } } } } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(ir.contains("@h5(%x"), "{ir}");
        fs::write(&ll, ir.as_bytes()).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        for src in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਲਿਖੋ(\"\\u{41}\"); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਲਿਖੋ(\"\\q\"); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਲਿਖੋ(\"a\\0b\"); ਵਾਪਸ 42; }\n",
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "{src}");
        }
        // E99 integer width differential: 0x/0b literal
        // emitter vich hai hi nahi si (stage0 lowercase
        // 0x/0b dinda hai, invalid/empty/upper reject);
        // hun decimal digit array naal range-check +
        // emission, u64 max hex samet. differential.py
        // synthetic int 27 case stage0 barabar.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ 0x2A != 42 { ਵਾਪਸ 1; } \
             ਜੇ 0b101010 != 42 { ਵਾਪਸ 2; } \
             ਰੱਖ a: ਕੁਦਰਤੀ੬੪ = 0xFFFFFFFFFFFFFFFF; \
             ਜੇ a % 10 != 5 { ਵਾਪਸ 3; } \
             ਰੱਖ b: ਪੂਰਨ੮ = -0x80; ਜੇ b != -128 { ਵਾਪਸ 4; } \
             ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(ir.contains("18446744073709551615"), "{ir}");
        fs::write(&ll, ir.as_bytes()).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        for src in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0xG; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0b2; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0x; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0X2A; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a: ਕੁਦਰਤੀ੮ = 0x100; ਵਾਪਸ 42; }\n",
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "{src}");
        }
        // E100 struct/enum/match differential: nested ਮਿਲਾਨ
        // pehlan reject hunda si (seen-arm halat clobber),
        // struct/enum compare invalid IR chhapda si, text/
        // enum/recursive struct field accept hunda si; hun
        // nested match exit 42, baaki reject stage0 barabar.
        // differential.py synthetic struct-enum 39 case.
        fs::write(
            &input,
            "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨), ਅਸਫਲ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(40) { \
             ਸਫਲ(x) => { ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(2) { \
             ਸਫਲ(y) => { ਵਾਪਸ x + y; } ਅਸਫਲ(e) => { ਵਾਪਸ e; } \
             ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } } } ਅਸਫਲ(e) => { ਵਾਪਸ e; } \
             ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } } }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        fs::write(&ll, &emitted.stdout).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        for src in [
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ p = ਬਿੰਦੂ { x: 40, y: 2 }; \
             ਰੱਖ q = ਬਿੰਦੂ { x: 40, y: 2 }; ਜੇ p == q { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
            "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ ਨਤੀਜਾ::ਸਫਲ(42) != ਨਤੀਜਾ::ਕੁਝਨਹੀਂ \
             { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
            "ਬਣਤਰ ਗੰਢ { ਅਗਲਾ: ਗੰਢ, v: ਪੂਰਨ੩੨ }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
            "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨), ਅਸਫਲ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(40) { \
             ਸਫਲ(x) => { ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(2) { \
             ਸਫਲ(x) => { ਵਾਪਸ x + 40; } ਅਸਫਲ(e) => { ਵਾਪਸ e; } \
             ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } } } ਅਸਫਲ(e) => { ਵਾਪਸ e; } \
             ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } } }\n",
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "{src}");
        }
        // E101 array/storage differential: local/param
        // storage shadow reject (stage0 E107 barabar);
        // pehlan emitter accept karda si. Typed storage
        // element emitter-ahead hai (E57, upar wala test).
        // differential.py synthetic array 35 case.
        fs::write(
            &input,
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੩੨; 4];\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਖ[0] = 40; ਖ[3] = 2; \
             ਵਾਪਸ ਖ[0] + ਖ[3]; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        fs::write(&ll, &emitted.stdout).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        for src in [
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੩੨; 4];\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ ਖ = 42; ਵਾਪਸ ਖ; }\n",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੩੨; 4];\n\
             ਕੰਮ f(ਖ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਖ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ f(42); }\n",
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "{src}");
        }
        // E108 threads/atomics differential: spawn sirf
        // () -> ਖਾਲੀ/ਪੂਰਨ੩੨, threaded module vich plain
        // storage access reject (stage0 E117); pehlan
        // emitter dono accept karda si. Atomic add har
        // order + thread join counter exit 42.
        // differential.py synthetic sync 38 case.
        fs::write(
            &input,
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; 1];\n\
             ਕੰਮ ਵਧਾਓ() { ਬਦਲ i = 0; ਜਦਤੱਕ i < 1000 \
             { ਪਰਮਾਣੂਵਧਾਓ(ਗਿਣਤੀ[0], 1, ਕ੍ਰਮਬੱਧ); \
             i = i + 1; } }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(a) != 0 { ਵਾਪਸ 1; } \
             ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਗਿਣਤੀ[0], ਗ੍ਰਹਿਣ) != 1000 \
             { ਵਾਪਸ 2; } ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        fs::write(&ll, &emitted.stdout).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        for src in [
            "ਕੰਮ ਕੰਮਕਰੋ(a: ਪੂਰਨ੩੨) { }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਧਾਗਾਚਲਾਓ(ਕੰਮਕਰੋ); \
             ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਕੰਮਕਰੋ() -> ਤਰਕ { ਵਾਪਸ ਸੱਚ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਧਾਗਾਚਲਾਓ(ਕੰਮਕਰੋ); \
             ਧਾਗਾਉਡੀਕੋ(h); ਵਾਪਸ 42; }\n",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; 1];\n\
             ਕੰਮ ਵਧਾਓ() { ਗਿਣਤੀ[0] = 1; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); \
             ਧਾਗਾਉਡੀਕੋ(a); ਵਾਪਸ 42; }\n",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; 1];\n\
             ਕੰਮ ਵਧਾਓ() { ਪਰਮਾਣੂਵਧਾਓ(ਗਿਣਤੀ[0], 1, ਕ੍ਰਮਬੱਧ); }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); \
             ਧਾਗਾਉਡੀਕੋ(a); ਵਾਪਸ ਗਿਣਤੀ[0] + 41; }\n",
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "{src}");
        }
        // E109 known-gap band: alloc/quota/DMA alias
        // (ਥਾਂਛੱਡੋ, ਕੋਟਾਵੰਡ, ਯੰਤਰਸੌਂਪੋ/ਯੰਤਰਮੁਕੰਮਲ +
        // ਯੰਤਰਬਫਰ type) emitter hun stage0 barabar;
        // pehlan sirf canonical naam chalde san.
        // differential.py alloc/quota/dma-alias match.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਰੱਖ r: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> = ਕੋਟਾਵੰਡ(16, 16); \
             ਮਿਲਾਨ r { ਕੁਝ(p) => { ਬਦਲ v: ਪੂਰਨ੩੨ = 0; \
             ਅਸੁਰੱਖਿਅਤ { *p = 41; ਜੇ *p == 41 { v = 41; } \
             ਥਾਂਛੱਡੋ(p); } \
             ਬਦਲ x = v; \
             ਰੱਖ t: ਯੰਤਰਬਫਰ<ਪੂਰਨ੩੨> = ਯੰਤਰਸੌਂਪੋ(&ਬਦਲ x); \
             ਰੱਖ back = ਯੰਤਰਮੁਕੰਮਲ(t); *back = *back + 1; \
             ਵਾਪਸ x; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } } }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        fs::write(&ll, &emitted.stdout).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        // E110 differential CI vich pakka: alag parallel
        // job differential.py + bootstrap.sh chalanda hai,
        // mismatch te fail; clang env ton aanda hai.
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent().unwrap().to_path_buf();
        let workflow = fs::read_to_string(
            root.join(".github/workflows/compiler.yml")).unwrap();
        assert!(workflow.contains("differential.py"), "CI differential step");
        assert!(workflow.contains("bootstrap.sh"), "CI bootstrap step");
        let differential = fs::read_to_string(
            root.join("compiler/selfhost/differential.py")).unwrap();
        assert!(differential.contains("NIRMAL_CLANG"), "clang env");
        assert!(differential.contains("elapsed_s="), "elapsed report");
        // Expression subset: (2 + 3) * 4 + 28 = 48, same
        // observable behavior as the stage0 build.
        fs::write(&input, "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ (੨ + 3) * 4 + 28; }\n").unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        fs::write(&ll, &emitted.stdout).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(48));
        // Variables/calls/statements subset: params, ਰੱਖ/ਬਦਲ
        // locals, assignment, call statement and call
        // expression; stage0 build of the same source exits
        // 42 too (observable behavior barabar).
        fs::write(
            &input,
            "ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਰੱਖ ਜ = ਅ + ਬ; ਵਾਪਸ ਜ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਪੂਰਨ੩੨ = ਜੋੜ(10, 11); x = x + 1; ਜੋੜ(x, 0); ਵਾਪਸ x + 20; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(ir.contains("call i32 @f0"), "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        // Control-flow subset: ਜੇ/ਨਹੀਂਤਾਂ ਜੇ/ਨਹੀਂਤਾਂ, ਜਦਤੱਕ,
        // ਰੋਕ/ਜਾਰੀ, comparisons, short-circuit &&/||/! with phi,
        // ਸੱਚ/ਝੂਠ; emitter IR clang build and stage0 build both
        // exit 42 (observable behavior barabar), -O0 vi.
        fs::write(
            &input,
            "ਕੰਮ ਵਰਗੀਕਰਨ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਜੇ x < 0 { ਵਾਪਸ 1; } ਨਹੀਂਤਾਂ ਜੇ x == 0 { ਵਾਪਸ 2; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 3; } }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ s = 0; ਬਦਲ i = 0; \
             ਜਦਤੱਕ i < 10 { i = i + 1; ਜੇ i == 3 { ਜਾਰੀ; } ਜੇ i > 7 { ਰੋਕ; } s = s + i; } \
             ਜੇ ਸੱਚ && !(1 == 2) && (s >= 25 || ਝੂਠ) { s = s + 15; } ਨਹੀਂਤਾਂ { s = 0; } \
             ਵਾਪਸ s + ਵਰਗੀਕਰਨ(0); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(ir.contains("phi i1"), "{ir}");
        fs::write(&ll, &ir).unwrap();
        for opt in ["-O0", "-O2"] {
            success(Command::new("clang").arg(opt).arg(&ll).arg("-o").arg(&built));
            assert_eq!(run(&built).code(), Some(42), "{opt}");
        }
        // Nested loops: inner ਰੋਕ sirf inner loop tod da hai.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ s = 0; ਬਦਲ i = 0; \
             ਜਦਤੱਕ i < 5 { i = i + 1; ਬਦਲ j = 0; \
             ਜਦਤੱਕ ਸੱਚ { j = j + 1; ਜੇ j >= i { ਰੋਕ; } } s = s + j; } \
             ਵਾਪਸ s + 27; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42));
        fs::write(&ll, &emitted.stdout).unwrap();
        success(Command::new("clang").arg("-O2").arg(&ll).arg("-o").arg(&built));
        assert_eq!(run(&built).code(), Some(42));
        // Control-flow errors explicit exit 1, guess IR nahi:
        // integer condition, ਰੋਕ outside loop, missing return
        // fallthrough, unreachable after ਵਾਪਸ, block-local scope
        // pop, unknown in condition.
        for bad in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ 1 { ਵਾਪਸ 1; } ਵਾਪਸ 2; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੋਕ; ਵਾਪਸ 2; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ ਸੱਚ { ਵਾਪਸ 1; } }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; ਵਾਪਸ 2; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ ਸੱਚ { ਰੱਖ x = 1; } ਵਾਪਸ x; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜਦਤੱਕ ਅਣਜਾਣ < 3 { ਰੋਕ; } ਵਾਪਸ 2; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "{bad}");
        }
        // Unknown variable/call and redeclaration are explicit
        // emitter errors (exit 1), never guessed IR.
        for bad in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅਣਜਾਣ + 1; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਜੋੜ(1); }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x = 1; ਰੱਖ x = 2; ਵਾਪਸ x; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "{bad}");
        }
        // Bootstrap subset proof (E44): emitter compiles
        // selfhost/bootstrap.nirmal (storage globals, index
        // read/write, division/modulo, string ਲਿਖੋ, control
        // flow, calls — emitter de apne constructs da subset);
        // clang+host_io build stage0 barabar exit 42 + stdout.
        // Poora emitter apne aap nu compile hale nahi karda
        // (text/bool value types baaki) — subset sach.
        let boot_source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("selfhost")
            .join("bootstrap.nirmal");
        let emitted = Command::new(&emitter).arg(&boot_source).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "bootstrap emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        let host_io = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join("host_io.c");
        let include = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        let stage1 = Command::new(&built).output().unwrap();
        assert_eq!(stage1.status.code(), Some(42), "bootstrap stage1");
        let stage0_program = dir.0.join("boot-stage0");
        success(
            Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("build")
                .arg(&boot_source)
                .args(["--single-core", "-O2", "-o"])
                .arg(&stage0_program),
        );
        let stage0 = Command::new(&stage0_program).output().unwrap();
        assert_eq!(stage0.status.code(), Some(42), "bootstrap stage0");
        assert_eq!(stage1.stdout, stage0.stdout, "bootstrap stdout barabar");
        // Division-by-zero and storage out-of-bounds trap
        // (SIGILL), unknown storage explicit exit 1.
        for trap_src in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ a = 1; ਵਾਪਸ a / 0; }\n",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਸੈੱਲ: [ਪੂਰਨ੩੨; 4];\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਸੈੱਲ[4]; }\n",
        ] {
            fs::write(&input, trap_src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(42), "{trap_src}");
            fs::write(&ll, &emitted.stdout).unwrap();
            success(
                Command::new("clang")
                    .arg("-O2")
                    .arg(&ll)
                    .arg(&host_io)
                    .arg("-I")
                    .arg(&include)
                    .arg("-o")
                    .arg(&built),
            );
            assert_eq!(run(&built).signal(), Some(4), "{trap_src} SIGILL");
        }
        fs::write(&input, "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅਣਜਾਣ[0]; }\n").unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(1), "unknown storage");
        let missing = Command::new(&emitter)
            .arg(dir.0.join("nope.nirmal"))
            .output()
            .unwrap();
        assert_eq!(missing.status.code(), Some(1), "missing file explicit");
        // Typed value types E45: text/bool params, return and
        // locals, string literal value, ਲਿਖੋ(text), builtins
        // ਲੰਬਾਈ/ਬਾਈਟ; emitter IR and stage0 build both exit 42
        // with the same stdout. Type mismatch is explicit exit 1.
        fs::write(
            &input,
            "ਕੰਮ ਪਛਾਣ(x: ਲਿਖਤ) -> ਲਿਖਤ { ਵਾਪਸ x; }\n\
             ਕੰਮ ਸੱਚਮੁੱਲ(b: ਤਰਕ) -> ਤਰਕ { ਵਾਪਸ b; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ s: ਲਿਖਤ = \"ਸਤਿ\"; \
             ਰੱਖ t = ਪਛਾਣ(s); ਲਿਖੋ(t); \
             ਜੇ ਸੱਚਮੁੱਲ(ਸੱਚ) && ਲੰਬਾਈ(t) == 9 && ਬਾਈਟ(t, 0) == 224 { ਵਾਪਸ 42; } \
             ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "typed emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        let typed = Command::new(&built).output().unwrap();
        assert_eq!(typed.status.code(), Some(42), "typed run");
        assert_eq!(String::from_utf8(typed.stdout).unwrap(), "ਸਤਿ");
        for bad in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਲਿਖਤ = 1; ਵਾਪਸ 1; }\n",
            "ਕੰਮ f(b: ਤਰਕ) -> ਤਰਕ { ਵਾਪਸ b; }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ f(1); }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਤਰਕ { ਵਾਪਸ 1; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "{bad}");
        }
        // Width parity E46: signed/unsigned 8/16/64 params,
        // return, locals, context-typed range-checked literals,
        // signed/unsigned division and comparison in the
        // self-hosted emitter; stage0 exits 42 too. Out-of-range
        // and mixed signed/unsigned are explicit exit 1.
        fs::write(
            &input,
            "ਕੰਮ ਛੋਟਾ(a: ਪੂਰਨ੮) -> ਪੂਰਨ੮ { ਵਾਪਸ a + 1; }\n\
             ਕੰਮ ਵੱਡਾ(a: ਕੁਦਰਤੀ੬੪) -> ਕੁਦਰਤੀ੬੪ { ਵਾਪਸ a / 2; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਪੂਰਨ੮ = 41; \
             ਰੱਖ y: ਕੁਦਰਤੀ੮ = 200; ਰੱਖ z: ਪੂਰਨ੬੪ = 1000000; \
             ਰੱਖ n: ਪੂਰਨ੧੬ = -128; \
             ਜੇ ਛੋਟਾ(x) == 42 && y > 100 && ਵੱਡਾ(84) == 42 \
             && z / 1000 == 1000 && n < 0 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "widths emit");
        let ir = String::from_utf8(emitted.stdout.clone()).unwrap();
        assert!(ir.contains("define internal noundef signext i8 @f0(i8 noundef signext %p0)"), "{ir}");
        assert!(ir.contains("udiv i64"), "{ir}");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "widths run");
        for bad in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਪੂਰਨ੮ = 128; ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਕੁਦਰਤੀ੮ = -1; ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਪੂਰਨ੮ = 1; ਰੱਖ y: ਕੁਦਰਤੀ੮ = 2; ਜੇ x + y == 3 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "{bad}");
        }
        // Pointer-width parity C07: ਪੂਰਨਆਕਾਰ/ਕੁਦਰਤੀਆਕਾਰ are
        // distinct i64 kinds in the self-hosted emitter (not
        // ਪੂਰਨ੬੪/ਕੁਦਰਤੀ੬੪ aliases): signed/unsigned div and
        // compare, exact min/max literals, overflow-checked add.
        // Mixing with i64/u64 and out-of-range literals exit 1.
        fs::write(
            &input,
            "ਕੰਮ ਅੱਧਆਕਾਰ(a: ਪੂਰਨਆਕਾਰ) -> ਪੂਰਨਆਕਾਰ { ਵਾਪਸ a / 2; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ e: ਪੂਰਨਆਕਾਰ = -9223372036854775808; \
             ਰੱਖ f: ਕੁਦਰਤੀਆਕਾਰ = 18446744073709551615; \
             ਜੇ ਅੱਧਆਕਾਰ(84) == 42 && e < 0 && f / 10 == 1844674407370955161 \
             && f % 10 == 5 && f > 9223372036854775807 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "pointer-width emit");
        let ir = String::from_utf8(emitted.stdout.clone()).unwrap();
        assert!(ir.contains("define internal noundef i64 @f0(i64 noundef %p0)"), "{ir}");
        assert!(ir.contains("sdiv i64"), "{ir}");
        assert!(ir.contains("udiv i64"), "{ir}");
        assert!(ir.contains("icmp ugt i64"), "{ir}");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "pointer-width run");
        for bad in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਪੂਰਨਆਕਾਰ = 9223372036854775808; ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਕੁਦਰਤੀਆਕਾਰ = -1; ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਪੂਰਨਆਕਾਰ = 1; ਰੱਖ y: ਪੂਰਨ੬੪ = 2; ਜੇ x + y == 3 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਕੁਦਰਤੀਆਕਾਰ = 1; ਰੱਖ y: ਕੁਦਰਤੀ੬੪ = 2; ਜੇ x + y == 3 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "{bad}");
        }
        // Checked conversion parity E70: ਜਾਂਚਬਦਲੀ (alias
        // ਪਰਖਬਦਲੀ) int->int narrowing/widening with i128
        // round-trip range trap, float->int bounds trap,
        // int->float, float->float; target from annotation,
        // assignment, return, argument and operand context,
        // never guessed. Emitter IR and stage0 build both
        // exit 42; out-of-range traps SIGILL in both; no
        // context / wrong arity / bad pair rejected exit 1.
        // Placed before the float block so it runs while the
        // pre-existing float-emit failure blocks later blocks.
        fs::write(
            &input,
            "ਕੰਮ ਲਓ(a: ਪੂਰਨ੮) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(a); }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਵੱਡਾ: ਪੂਰਨ੬੪ = 42; \
             ਬਦਲ ਛੋਟਾ: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(ਵੱਡਾ); \
             ਬਦਲ u: ਕੁਦਰਤੀ੮ = ਪਰਖਬਦਲੀ(ਛੋਟਾ); \
             ਬਦਲ ਵਾਪਸ64: ਕੁਦਰਤੀ੬੪ = ਜਾਂਚਬਦਲੀ(u); \
             ਛੋਟਾ = ਜਾਂਚਬਦਲੀ(ਵਾਪਸ64); \
             ਜੇ ਲਓ(ਜਾਂਚਬਦਲੀ(ਵੱਡਾ)) != 42 { ਵਾਪਸ 1; } \
             ਜੇ ਛੋਟਾ + ਜਾਂਚਬਦਲੀ(u) != 84 { ਵਾਪਸ 2; } \
             ਬਦਲ ਫ: ਦਸ਼ਮਲਵ੬੪ = 42.9; \
             ਬਦਲ n: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(ਫ); \
             ਜੇ n != 42 { ਵਾਪਸ 3; } \
             ਬਦਲ ਫ2: ਦਸ਼ਮਲਵ੬੪ = ਜਾਂਚਬਦਲੀ(n); \
             ਬਦਲ ਫ3: ਦਸ਼ਮਲਵ੩੨ = ਜਾਂਚਬਦਲੀ(ਫ2); \
             ਬਦਲ ਫ4: ਦਸ਼ਮਲਵ੬੪ = ਜਾਂਚਬਦਲੀ(ਫ3); \
             ਜੇ ਫ4 != 42.0 { ਵਾਪਸ 4; } \
             ਬਦਲ ਨਕਾਰ: ਪੂਰਨ੬੪ = 0 - 5; \
             ਬਦਲ ਨ8: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(ਨਕਾਰ); \
             ਜੇ ਨ8 != 0 - 5 { ਵਾਪਸ 5; } \
             ਵਾਪਸ ਜਾਂਚਬਦਲੀ(ਵਾਪਸ64); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "conversion emit");
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(ir.contains("icmp ne i128"), "{ir}");
        assert!(ir.contains("fptosi double"), "{ir}");
        assert!(ir.contains("sitofp i32"), "{ir}");
        assert!(ir.contains("fptrunc double"), "{ir}");
        assert!(ir.contains("call void @llvm.trap()"), "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "conversion run");
        success(
            Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("build")
                .arg(&input)
                .args(["-O2", "-o"])
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "conversion stage0 run");
        for trap in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਵੱਡਾ: ਪੂਰਨ੬੪ = 1000; ਬਦਲ ਛੋਟਾ: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(ਵੱਡਾ); ਵਾਪਸ ਜਾਂਚਬਦਲੀ(ਛੋਟਾ); }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ n: ਪੂਰਨ੩੨ = 0 - 1; ਬਦਲ u: ਕੁਦਰਤੀ੩੨ = ਜਾਂਚਬਦਲੀ(n); ਵਾਪਸ ਜਾਂਚਬਦਲੀ(u); }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਫ: ਦਸ਼ਮਲਵ੬੪ = 1.0e30; ਬਦਲ n: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(ਫ); ਵਾਪਸ n; }\n",
        ] {
            fs::write(&input, trap).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(42), "conversion trap emit");
            fs::write(&ll, &emitted.stdout).unwrap();
            success(
                Command::new("clang")
                    .arg("-O2")
                    .arg(&ll)
                    .arg(&host_io)
                    .arg("-I")
                    .arg(&include)
                    .arg("-o")
                    .arg(&built),
            );
            assert_eq!(run(&built).signal(), Some(4), "conversion trap SIGILL");
            success(
                Command::new(env!("CARGO_BIN_EXE_nirmal"))
                    .arg("build")
                    .arg(&input)
                    .args(["-O2", "-o"])
                    .arg(&built),
            );
            assert_eq!(run(&built).signal(), Some(4), "conversion stage0 SIGILL");
        }
        for bad in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਵੱਡਾ: ਪੂਰਨ੬੪ = 42; ਬਦਲ x = ਜਾਂਚਬਦਲੀ(ਵੱਡਾ); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਵੱਡਾ: ਪੂਰਨ੬੪ = 42; ਜਾਂਚਬਦਲੀ(ਵੱਡਾ); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਛੋਟਾ: ਪੂਰਨ੮ = 1; ਬਦਲ ਵੱਡਾ: ਪੂਰਨ੬੪ = 42; ਜੇ ਜਾਂਚਬਦਲੀ(ਵੱਡਾ) == 42 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(1, 2); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(\"hi\"); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਤਰਕ = ਜਾਂਚਬਦਲੀ(1); ਵਾਪਸ 42; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "conversion reject: {bad}");
        }
        // Proof check-elimination parity E72: constant-temp
        // tracking in the self-hosted emitter elides identity
        // overflow checks (x+0, x*1, x-0, 0*x; stage0 checked
        // mirror), folds constant arithmetic/division only
        // when the result fits the width, elides the division
        // trap for a known-safe constant divisor (stage0 E4
        // mirror) and the bounds trap for a constant index
        // inside the storage (stage0 bounds proof mirror).
        // Unproven cases keep the trap: divisor 0/-1, index
        // at/before the edge, constant overflow at width.
        // Emitter IR and stage0 build both exit 42; traps
        // SIGILL in both; proof never bypasses type/name
        // rejection (exit 1). Placed before the float block
        // so it runs while any float-emit failure blocks
        // later blocks.
        fs::write(
            &input,
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਸੈੱਲ: [ਪੂਰਨ੩੨; 4];\n\
             ਕੰਮ ਪਛਾਣ(a: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ (a + 0) * 1 - 0; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਸੈੱਲ[0] = 40; ਸੈੱਲ[1 + 2] = 2; \
             ਬਦਲ x = ਪਛਾਣ(84) / 2; ਬਦਲ y = 0 * x + 6 * 7; \
             ਜੇ x == 42 && y == 42 && ਸੈੱਲ[0] + 0 == 40 \
             && ਸੈੱਲ[3] == 2 && 100 % 7 == 2 && 100 / 7 == 14 \
             { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "proof emit");
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(!ir.contains(".with.overflow."), "{ir}");
        assert!(!ir.contains("icmp uge i32"), "{ir}");
        assert!(!ir.contains("call void @llvm.trap()"), "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "proof run");
        success(
            Command::new(env!("CARGO_BIN_EXE_nirmal"))
                .arg("build")
                .arg(&input)
                .args(["--single-core", "-O2", "-o"])
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "proof stage0 run");
        for trap in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ a = 1; ਵਾਪਸ a / 0; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = -2147483648; ਵਾਪਸ x / -1; }\n",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਸੈੱਲ: [ਪੂਰਨ੩੨; 4];\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਸੈੱਲ[4]; }\n",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਸੈੱਲ: [ਪੂਰਨ੩੨; 4];\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਸੈੱਲ[0 - 1]; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਪੂਰਨ੮ = 100 + 100; ਜੇ x == 42 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਕੁਦਰਤੀ੮ = 200; ਬਦਲ y: ਕੁਦਰਤੀ੮ = x + 100; ਜੇ y == 42 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 999999999 * 999999999; ਵਾਪਸ x; }\n",
        ] {
            fs::write(&input, trap).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(42), "proof trap emit: {trap}");
            fs::write(&ll, &emitted.stdout).unwrap();
            success(
                Command::new("clang")
                    .arg("-O2")
                    .arg(&ll)
                    .arg(&host_io)
                    .arg("-I")
                    .arg(&include)
                    .arg("-o")
                    .arg(&built),
            );
            assert_eq!(run(&built).signal(), Some(4), "proof trap SIGILL: {trap}");
            success(
                Command::new(env!("CARGO_BIN_EXE_nirmal"))
                    .arg("build")
                    .arg(&input)
                    .args(["--single-core", "-O2", "-o"])
                    .arg(&built),
            );
            assert_eq!(run(&built).signal(), Some(4), "proof stage0 SIGILL: {trap}");
        }
        for bad in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅਣਜਾਣ + 0; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ y: ਪੂਰਨ੩੨ = 1; ਬਦਲ x: ਪੂਰਨ੮ = y + 0; ਵਾਪਸ x; }\n",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਸੈੱਲ: [ਪੂਰਨ੩੨; 4];\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਸੈੱਲ[ਅਣਜਾਣ]; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "proof reject: {bad}");
        }
        // Loop-counter/accumulator proof E75: self-hosted
        // emitter body token pre-scan naal proven s = s +/- i/k
        // (direct top-level i < bound loop, ikko literal bind,
        // hor write/borrow nahi, closed-form total fit) te
        // counter i = i +/- 1 da checked trap dead, add/sub
        // nsw (stage0 proven_accumulators/proven_loop_increment
        // mirror). Unproven (nested loop, second write, total
        // overflow) checked trap barkarar, SIGILL dono.
        for proven in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ s = 0; ਬਦਲ i = 0; ਜਦਤੱਕ i < 10 { s = s + i; i = i + 1; } ਜੇ s == 45 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ s = 100; ਬਦਲ i = 0; ਜਦਤੱਕ i <= 9 { s = s - 5; i = i + 1; } ਜੇ s == 50 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ s = 0; ਬਦਲ i = 0; ਜਦਤੱਕ i < 10 { i = i + 1; s = s + i; } ਜੇ s == 55 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ s: ਪੂਰਨ੬੪ = 0; ਬਦਲ i = 0; ਜਦਤੱਕ i < 10 { s = s + 100000000; i = i + 1; } ਜੇ s == 1000000000 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ s = 100; ਬਦਲ i = 0; ਜਦਤੱਕ i < 10 { s = s - i; i = i + 1; } ਜੇ s == 55 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        ] {
            fs::write(&input, proven).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(42), "loop proof emit: {proven}");
            let ir = String::from_utf8(emitted.stdout.clone()).unwrap();
            assert!(ir.contains("nsw"), "{ir}");
            assert!(!ir.contains(".with.overflow."), "{ir}");
            assert!(!ir.contains("=call {i64,i1}"), "{ir}");
            fs::write(&ll, &emitted.stdout).unwrap();
            success(
                Command::new("clang")
                    .arg("-O2")
                    .arg(&ll)
                    .arg(&host_io)
                    .arg("-I")
                    .arg(&include)
                    .arg("-o")
                    .arg(&built),
            );
            assert_eq!(run(&built).code(), Some(42), "loop proof run: {proven}");
            success(
                Command::new(env!("CARGO_BIN_EXE_nirmal"))
                    .arg("build")
                    .arg(&input)
                    .args(["--single-core", "-O2", "-o"])
                    .arg(&built),
            );
            assert_eq!(run(&built).code(), Some(42), "loop proof stage0: {proven}");
        }
        for trap in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ s = 0; ਬਦਲ i = 0; ਜਦਤੱਕ i < 100000 { s = s + i; i = i + 1; } ਵਾਪਸ s; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ s = 2000000000; ਬਦਲ i = 0; ਜਦਤੱਕ i < 10 { s = s + 100000000; i = i + 1; } ਵਾਪਸ s; }\n",
        ] {
            fs::write(&input, trap).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(42), "loop trap emit: {trap}");
            let ir = String::from_utf8(emitted.stdout.clone()).unwrap();
            // E120: constant-operand trap range-icmp form,
            // non-constant intrinsic form; dono trap karde ne.
            assert!(
                ir.contains("@llvm.sadd.with.overflow.i32(") || ir.contains("icmp sgt i32"),
                "{ir}"
            );
            fs::write(&ll, &emitted.stdout).unwrap();
            success(
                Command::new("clang")
                    .arg("-O2")
                    .arg(&ll)
                    .arg(&host_io)
                    .arg("-I")
                    .arg(&include)
                    .arg("-o")
                    .arg(&built),
            );
            assert_eq!(run(&built).signal(), Some(4), "loop trap SIGILL: {trap}");
            success(
                Command::new(env!("CARGO_BIN_EXE_nirmal"))
                    .arg("build")
                    .arg(&input)
                    .args(["--single-core", "-O2", "-o"])
                    .arg(&built),
            );
            assert_eq!(run(&built).signal(), Some(4), "loop trap stage0 SIGILL: {trap}");
        }
        // Float parity E47: ਦਸ਼ਮਲਵ੩੨/੬੪ params/return/locals,
        // context float literals, fadd/fdiv/frem/fneg/fcmp ordered (NaN
        // false); stage0 exits 42 too.
        fs::write(
            &input,
            "ਕੰਮ ਅੱਧਾ(a: ਦਸ਼ਮਲਵ੬੪) -> ਦਸ਼ਮਲਵ੬੪ { ਵਾਪਸ a / 2.0; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਦਸ਼ਮਲਵ੬੪ = 1.5; \
             ਰੱਖ y: ਦਸ਼ਮਲਵ੩੨ = 2.5; ਰੱਖ z = ਅੱਧਾ(84.0); \
             ਰੱਖ w: ਦਸ਼ਮਲਵ੬੪ = 0.0; \
             ਜੇ x + 1.5 == 3.0 && y > 2.0 && z == 42.0 \
             && x * 2.0 == 3.0 && 5.5 % 2.0 == 1.5 \
             && y % 2.0 == 0.5 && 1.0 / -w < 0.0 \
             && 1.5e1 == 15.0 && ੧.੫E+1 == 15.0 \
             && 25.0e-1 == 2.5 \
             { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "float emit");
        let ir = String::from_utf8(emitted.stdout.clone()).unwrap();
        assert!(ir.contains("define internal noundef double @f0(double noundef %p0)"), "{ir}");
        assert!(ir.contains("fdiv double"), "{ir}");
        assert!(ir.contains("frem double") && ir.contains("frem float"), "{ir}");
        assert!(ir.contains("fneg double"), "{ir}");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "float run");
        // Struct parity E48: ਬਣਤਰ declaration, construction
        // (any field order, exactly once), field access/assign,
        // pass by value in self-hosted emitter; stage0 exit 42.
        fs::write(
            &input,
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n\
             ਕੰਮ ਜੋੜ(p: ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ p.x + p.y; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ p = ਬਿੰਦੂ { y: 2, x: 40 }; \
             p.x = p.x + 0; ਵਾਪਸ ਜੋੜ(p); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "struct emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "struct run");
        for bad in [
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ p = ਬਿੰਦੂ { x: 1 }; ਵਾਪਸ 42; }\n",
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ p = ਬਿੰਦੂ { x: 1, x: 2, y: 3 }; ਵਾਪਸ 42; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "{bad}");
        }
        // Enum/match parity E49: ਚੋਣ tagged union, construction,
        // ਮਿਲਾਨ exhaustive arms with payload binding in the
        // self-hosted emitter; stage0 exits 42 too.
        fs::write(
            &input,
            "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨), ਅਸਫਲ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n\
             ਕੰਮ ਵੰਡ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਨਤੀਜਾ { \
             ਜੇ b == 0 { ਵਾਪਸ ਨਤੀਜਾ::ਅਸਫਲ(1); } \
             ਵਾਪਸ ਨਤੀਜਾ::ਸਫਲ(a / b); }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ r = ਵੰਡ(84, 2); \
             ਮਿਲਾਨ r { ਸਫਲ(x) => { ਵਾਪਸ x; } \
             ਅਸਫਲ(e) => { ਵਾਪਸ e; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } } }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "enum emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "enum run");
        fs::write(
            &input,
            "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ r = ਨਤੀਜਾ::ਸਫਲ(42); ਮਿਲਾਨ r { ਸਫਲ(x) => { ਵਾਪਸ x; } } }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(1), "non-exhaustive match");
        // Mixed-payload parity C09: ਚੋਣ variants carry different
        // scalar widths/kinds (i8/i64/f32/bool/u8/raw-pointer/unit)
        // in one widest-iN slot, encode sext/zext/bitcast/ptrtoint,
        // decode trunc/bitcast/inttoptr; generic ਨਤੀਜਾ<T,E> with
        // T != E and a mixed-field ਬਣਤਰ too. Stage0 exits 42 too.
        fs::write(
            &input,
            "ਬਣਤਰ ਮਿਸ਼ਰਤਬਣਤਰ { a: ਪੂਰਨ੮, b: ਪੂਰਨ੬੪, c: ਤਰਕ }\n\
             ਚੋਣ ਮਿਸ਼ਰਤ { ਛੋਟਾ(ਪੂਰਨ੮), ਵੱਡਾ(ਪੂਰਨ੬੪), ਦਸ਼ਮਲਵ(ਦਸ਼ਮਲਵ੩੨), ਹਾਂ(ਤਰਕ), ਕੁਦਰਤੀ(ਕੁਦਰਤੀ੮), ਪਤਾ(*ਪੂਰਨ੩੨), ਖਾਲੀਰੂਪ }\n\
             ਕੰਮ ਜਾਂਚ(x: ਮਿਸ਼ਰਤ) -> ਪੂਰਨ੩੨ { ਮਿਲਾਨ x { \
             ਛੋਟਾ(v) => { ਜੇ v == 0 - 2 { ਵਾਪਸ 1; } ਵਾਪਸ 0; } \
             ਵੱਡਾ(v) => { ਜੇ v == 40 { ਵਾਪਸ 2; } ਵਾਪਸ 0; } \
             ਦਸ਼ਮਲਵ(v) => { ਜੇ v > 1.0 { ਵਾਪਸ 3; } ਵਾਪਸ 0; } \
             ਹਾਂ(v) => { ਜੇ v { ਵਾਪਸ 4; } ਵਾਪਸ 0; } \
             ਕੁਦਰਤੀ(v) => { ਜੇ v == 200 { ਵਾਪਸ 5; } ਵਾਪਸ 0; } \
             ਪਤਾ(v) => { ਵਾਪਸ 6; } ਖਾਲੀਰੂਪ => { ਵਾਪਸ 7; } } }\n\
             ਕੰਮ ਵੰਡ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਨਤੀਜਾ<ਪੂਰਨ੬੪, ਪੂਰਨ੮> { \
             ਜੇ b == 0 { ਵਾਪਸ ਨਤੀਜਾ::ਅਸਫਲ(0 - 3); } ਵਾਪਸ ਨਤੀਜਾ::ਸਫਲ(42); }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਕੁੱਲ = 0; \
             ਕੁੱਲ = ਕੁੱਲ + ਜਾਂਚ(ਮਿਸ਼ਰਤ::ਛੋਟਾ(0 - 2)); \
             ਕੁੱਲ = ਕੁੱਲ + ਜਾਂਚ(ਮਿਸ਼ਰਤ::ਵੱਡਾ(40)); \
             ਕੁੱਲ = ਕੁੱਲ + ਜਾਂਚ(ਮਿਸ਼ਰਤ::ਦਸ਼ਮਲਵ(1.5)); \
             ਕੁੱਲ = ਕੁੱਲ + ਜਾਂਚ(ਮਿਸ਼ਰਤ::ਹਾਂ(ਸੱਚ)); \
             ਕੁੱਲ = ਕੁੱਲ + ਜਾਂਚ(ਮਿਸ਼ਰਤ::ਕੁਦਰਤੀ(200)); \
             ਕੁੱਲ = ਕੁੱਲ + ਜਾਂਚ(ਮਿਸ਼ਰਤ::ਪਤਾ(ਖਾਲੀਪਤਾ)); \
             ਕੁੱਲ = ਕੁੱਲ + ਜਾਂਚ(ਮਿਸ਼ਰਤ::ਖਾਲੀਰੂਪ); \
             ਜੇ ਕੁੱਲ != 28 { ਵਾਪਸ ਕੁੱਲ; } \
             ਮਿਲਾਨ ਵੰਡ(1, 0) { ਸਫਲ(v) => { ਵਾਪਸ 1; } \
             ਅਸਫਲ(e) => { ਜੇ e != 0 - 3 { ਵਾਪਸ 2; } } } \
             ਮਿਲਾਨ ਵੰਡ(84, 2) { ਸਫਲ(v) => { ਜੇ v != 42 { ਵਾਪਸ 3; } } \
             ਅਸਫਲ(e) => { ਵਾਪਸ 4; } } \
             ਬਦਲ s = ਮਿਸ਼ਰਤਬਣਤਰ { c: ਸੱਚ, b: 40, a: 2 }; \
             s.a = s.a + 0; ਜੇ s.c == ਝੂਠ { ਵਾਪਸ 5; } ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "mixed-payload emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "mixed-payload run");
        // Non-scalar payloads stay rejected, same as stage0.
        for bad in [
            "ਚੋਣ ਬੁਰਾ { s(ਲਿਖਤ) } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਚੋਣ ਬੁਰਾ { s(ਬਿੰਦੂ) } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
            "ਚੋਣ ਬੁਰਾ { s(&ਪੂਰਨ੩੨) } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "{bad}");
        }
        // Borrow parity E50: &T / &ਬਦਲ T params, deref read/write,
        // shared copyable, exclusive move-only + conflict reject
        // in the self-hosted emitter; stage0 exits 42 too.
        fs::write(
            &input,
            "ਕੰਮ ਵਧਾਓ(r: &ਬਦਲ ਪੂਰਨ੩੨) { *r = *r + 1; }\n\
             ਕੰਮ ਵੇਖੋ(r: &ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ *r; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 40; ਵਧਾਓ(&ਬਦਲ x); \
             ਜੇ ਸੱਚ { ਰੱਖ a = &x; ਰੱਖ b = &x; \
             ਜੇ ਵੇਖੋ(a) + *b != 82 { ਵਾਪਸ 1; } } \
             ਜੇ ਸੱਚ { ਰੱਖ r = &ਬਦਲ x; *r = 42; } ਵਾਪਸ x; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "borrow emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "borrow run");
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ r = &ਬਦਲ x; ਰੱਖ q = &x; ਵਾਪਸ x; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(1), "borrow conflict");
        // Modules parity E51: ਮੋਡੀਊਲ/ਵਰਤ/ਜਨਤਕ decls and
        // qualified ਮੋਡ::ਕੰਮ call in the self-hosted emitter
        // (single-file concatenation model; multi-file driver
        // loading remains stage0). Stage0 module fixture = 42.
        fs::write(
            &input,
            "ਮੋਡੀਊਲ ਗਣਿਤ;\nਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਬ; }\n\
             ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਗਣਿਤ;\n\
             ਜਨਤਕ ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 22); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "module emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "module run");
        // Modules visibility parity (C10): private/missing-import/
        // unknown-module/cyclic/duplicate/bare-cross-module calls
        // rejected by the self-hosted emitter (v0.5-12..15 subset;
        // duplicate-normalized nukta compare included).
        for (name, src) in [
            ("private", "ਮੋਡੀਊਲ ਗਣਿਤ;\nਕੰਮ ਲੁਕਿਆ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\nਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਗਣਿਤ;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਲੁਕਿਆ(); }\n"),
            ("missing-import", "ਮੋਡੀਊਲ ਗਣਿਤ;\nਜਨਤਕ ਕੰਮ ਜੋੜ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\nਮੋਡੀਊਲ ਪਰਖ;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(); }\n"),
            ("unknown-module", "ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਨਹੀਂਹੈ;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"),
            ("cyclic", "ਮੋਡੀਊਲ ਅ;\nਵਰਤ ਬ;\nਕੰਮ f() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\nਮੋਡੀਊਲ ਬ;\nਵਰਤ ਅ;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"),
            ("duplicate-module", "ਮੋਡੀਊਲ ਅ;\nਕੰਮ f() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\nਮੋਡੀਊਲ ਅ;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"),
            ("bare-cross-module", "ਮੋਡੀਊਲ ਗਣਿਤ;\nਜਨਤਕ ਕੰਮ ਜੋੜ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\nਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਗਣਿਤ;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਜੋੜ(); }\n"),
            ("duplicate-normalized", "ਮੋਡੀਊਲ \u{0a36}ਬਦ;\nਕੰਮ ਅ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\nਮੋਡੀਊਲ \u{0a38}\u{0a3c}ਬਦ;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"),
            ("wrong-module", "ਮੋਡੀਊਲ ਅ;\nਜਨਤਕ ਕੰਮ ਮੁੱਲ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\nਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਅ;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਪਰਖ::ਮੁੱਲ(); }\n"),
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "module {name} reject");
        }
        // Same function name in two modules: module-qualified
        // lookup + module-hashed public symbols, exit 42.
        fs::write(
            &input,
            "ਮੋਡੀਊਲ ਅ;\nਜਨਤਕ ਕੰਮ ਮੁੱਲ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 20; }\n\
             ਮੋਡੀਊਲ ਬ;\nਜਨਤਕ ਕੰਮ ਮੁੱਲ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 22; }\n\
             ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਅ;\nਵਰਤ ਬ;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ::ਮੁੱਲ() + ਬ::ਮੁੱਲ(); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "module same-name emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "module same-name run");
        // Multi-file driver loading (C10): emitter takes several
        // INPUT files (stage0 CLI barabar), virtual concatenated
        // source; both orders exit 42, missing file rejected.
        let math_file = dir.0.join("c10-math.nirmal");
        let main_file = dir.0.join("c10-main.nirmal");
        fs::write(&math_file, "ਮੋਡੀਊਲ ਗਣਿਤ;\nਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਬ; }\nਕੰਮ ਲੁਕਿਆ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\n").unwrap();
        fs::write(&main_file, "ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਗਣਿਤ;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 22); }\n").unwrap();
        for (first, second) in [(&main_file, &math_file), (&math_file, &main_file)] {
            let emitted = Command::new(&emitter).arg(first).arg(second).output().unwrap();
            assert_eq!(emitted.status.code(), Some(42), "module multi-file emit");
            fs::write(&ll, &emitted.stdout).unwrap();
            success(Command::new("clang").arg("-O2").arg(&ll).arg(&host_io).arg("-I").arg(&include).arg("-o").arg(&built));
            assert_eq!(run(&built).code(), Some(42), "module multi-file run");
        }
        let emitted = Command::new(&emitter).arg(&main_file).arg(dir.0.join("nope.nirmal")).output().unwrap();
        assert_eq!(emitted.status.code(), Some(1), "module multi-file missing reject");
        // Generics parity E52: ਨਤੀਜਾ<T,E> / ਚੋਣਵਾਂ<T> monomorphized
        // tagged unions (T==E subset, one instantiation per name)
        // in the self-hosted emitter; stage0 exits 42 too.
        fs::write(
            &input,
            "ਕੰਮ ਵੰਡ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਨਤੀਜਾ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨> { \
             ਜੇ b == 0 { ਵਾਪਸ ਨਤੀਜਾ::ਅਸਫਲ(1); } ਵਾਪਸ ਨਤੀਜਾ::ਸਫਲ(a / b); }\n\
             ਕੰਮ ਲੱਭੋ(x: ਪੂਰਨ੩੨) -> ਚੋਣਵਾਂ<ਪੂਰਨ੩੨> { \
             ਜੇ x > 0 { ਵਾਪਸ ਚੋਣਵਾਂ::ਕੁਝ(x); } ਵਾਪਸ ਚੋਣਵਾਂ::ਕੁਝਨਹੀਂ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਕੁੱਲ = 0; \
             ਮਿਲਾਨ ਵੰਡ(84, 2) { ਸਫਲ(x) => { ਕੁੱਲ = ਕੁੱਲ + x; } \
             ਅਸਫਲ(e) => { ਵਾਪਸ e; } } \
             ਮਿਲਾਨ ਲੱਭੋ(0) { ਕੁਝ(y) => { ਕੁੱਲ = ਕੁੱਲ + y; } \
             ਕੁਝਨਹੀਂ => { ਕੁੱਲ = ਕੁੱਲ + 0; } } ਵਾਪਸ ਕੁੱਲ; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "generics emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "generics run");
        // User generic function parity E81: ਕੰਮ ਨਾਂ<T>(...) +
        // explicit ਨਾਂ<ਕਿਸਮ>(args) in the self-hosted emitter
        // (stage0 C11 mirror, source-expansion pre-pass).
        // Fixture: two instantiations of ਵੱਡਾ (i32/f64),
        // ਪਛਾਣ<ਤਰਕ>, nested ਦੋਵਾਰ<T> -> ਪਛਾਣ<T> closure.
        let emitted = Command::new(&emitter)
            .arg(fixture("generics.nirmal"))
            .output()
            .unwrap();
        assert_eq!(emitted.status.code(), Some(42), "user generics emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "user generics run");
        // Multi-parameter + same-arguments reuse, mangled-name
        // collision bump (ਪਛਾਣ__g0 already a user function).
        fs::write(
            &input,
            "ਕੰਮ ਜੋੜ<T, U>(ਅ: T, ਬ: U) -> T { ਵਾਪਸ ਅ; }\n\
             ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
             ਕੰਮ ਪਛਾਣ__g0(ਮੁੱਲ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਮੁੱਲ + 1; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x = ਜੋੜ<ਪੂਰਨ੩੨, ਤਰਕ>(41, ਸੱਚ); \
             ਰੱਖ y = ਜੋੜ<ਪੂਰਨ੩੨, ਤਰਕ>(x, ਝੂਠ); \
             ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨>(y) + ਪਛਾਣ__g0(0); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "user generics multi emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "user generics multi run");
        // Wrong type-argument count, bare generic call (never
        // guessed) and an instantiation whose body is invalid
        // for that type (ਤਰਕ >) all reject, stage0 barabar.
        for bad in [
            "ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(42); }\n",
            "ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਪਛਾਣ(42); }\n",
            "ਕੰਮ ਵੱਡਾ<T>(ਅ: T, ਬ: T) -> T { ਜੇ ਅ > ਬ { ਵਾਪਸ ਅ; } ਵਾਪਸ ਬ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ ਵੱਡਾ<ਤਰਕ>(ਸੱਚ, ਝੂਠ) { ਵਾਪਸ 42; } ਵਾਪਸ 0; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "user generics reject");
        }
        // User generic struct parity E87: ਬਣਤਰ ਨਾਂ<T> template +
        // explicit ਨਾਂ<ਕਿਸਮ> type/construction, stage0 + emitter
        // source-expansion; two instantiations, multi-param,
        // C-layout generic, generic fn taking generic struct.
        fs::write(
            &input,
            "ਬਣਤਰ ਜੋੜਾ<T> { ਪਹਿਲਾ: T, ਦੂਜਾ: T }\n\
             ਬਣਤਰ ਡੱਬਾ<T, U> { ਮੁੱਲ: T, ਨਿਸ਼ਾਨ: U }\n\
             ਸੀਬਣਤਰ ਸੀਜੋੜਾ<T> { ਪਹਿਲਾ: T, ਦੂਜਾ: ਪੂਰਨ੬੪ }\n\
             ਕੰਮ ਪਹਿਲਾਲਓ<T>(p: ਜੋੜਾ<T>) -> T { ਵਾਪਸ p.ਪਹਿਲਾ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਰੱਖ a: ਜੋੜਾ<ਪੂਰਨ੩੨> = ਜੋੜਾ<ਪੂਰਨ੩੨> { ਪਹਿਲਾ: 40, ਦੂਜਾ: 2 }; \
             ਰੱਖ b = ਜੋੜਾ<ਤਰਕ> { ਪਹਿਲਾ: ਸੱਚ, ਦੂਜਾ: ਝੂਠ }; \
             ਰੱਖ c = ਡੱਬਾ<ਪੂਰਨ੩੨, ਤਰਕ> { ਮੁੱਲ: ਪਹਿਲਾਲਓ<ਪੂਰਨ੩੨>(a) + a.ਦੂਜਾ, ਨਿਸ਼ਾਨ: b.ਪਹਿਲਾ }; \
             ਰੱਖ d = ਸੀਜੋੜਾ<ਪੂਰਨ੩੨> { ਪਹਿਲਾ: 1, ਦੂਜਾ: 2 }; \
             ਜੇ c.ਨਿਸ਼ਾਨ && d.ਪਹਿਲਾ == 1 { ਵਾਪਸ c.ਮੁੱਲ; } ਵਾਪਸ 0; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "user generic struct emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "user generic struct run");
        // Bare use (never guessed), wrong count, field mismatch,
        // duplicate, recursive, generic ਸਫਾਈ/ਆਕਾਰ all reject.
        for bad in [
            "ਬਣਤਰ ਜੋੜਾ<T> { ਪਹਿਲਾ: T }\n\
             ਕੰਮ f(p: ਜੋੜਾ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
            "ਬਣਤਰ ਜੋੜਾ<T> { ਪਹਿਲਾ: T }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਜੋੜਾ<ਪੂਰਨ੩੨, ਤਰਕ> { ਪਹਿਲਾ: 42 }; ਵਾਪਸ a.ਪਹਿਲਾ; }\n",
            "ਬਣਤਰ ਜੋੜਾ<T> { ਪਹਿਲਾ: T }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਜੋੜਾ<ਪੂਰਨ੩੨> { ਪਹਿਲਾ: ਸੱਚ }; ਵਾਪਸ a.ਪਹਿਲਾ; }\n",
            "ਬਣਤਰ ਜੋੜਾ<T> { ਪਹਿਲਾ: T }\n\
             ਬਣਤਰ ਜੋੜਾ { ਪਹਿਲਾ: ਪੂਰਨ੩੨ }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
            "ਬਣਤਰ ਗੰਢ<T> { ਅਗਲਾ: ਗੰਢ<T>, ਮੁੱਲ: T }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a: ਗੰਢ<ਪੂਰਨ੩੨> = ਗੰਢ<ਪੂਰਨ੩੨> { ਮੁੱਲ: 42 }; ਵਾਪਸ 42; }\n",
            "ਬਣਤਰ ਜੋੜਾ<T> { ਪਹਿਲਾ: T }\n\
             ਸਫਾਈ ਜੋੜਾ<ਪੂਰਨ੩੨> { }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "user generic struct reject");
        }
        // User generic enum parity E89: ਚੋਣ ਨਾਂ<T> template +
        // explicit ਨਾਂ<ਕਿਸਮ> type and ਨਾਂ<ਕਿਸਮ>::ਰੂਪ(...)
        // construction, stage0 + emitter source-expansion;
        // two instantiations, multi-param, generic fn taking
        // generic enum.
        fs::write(
            &input,
            "ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T), ਖਾਲੀਰੂਪ }\n\
             ਚੁਣਾਅ ਜੋੜ<T, U> { ਪਹਿਲਾ(T), ਦੂਜਾ(U), ਕੋਈਨਹੀਂ }\n\
             ਕੰਮ ਖੋਲ੍ਹੋ<T>(h: ਹਾਲਤ<T>, ਡਿਫਾਲਟ: T) -> T { \
             ਮਿਲਾਨ h { ਮਿਲਿਆ(x) => { ਵਾਪਸ x; } ਖਾਲੀਰੂਪ => { ਵਾਪਸ ਡਿਫਾਲਟ; } } }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਰੱਖ a: ਹਾਲਤ<ਪੂਰਨ੩੨> = ਹਾਲਤ<ਪੂਰਨ੩੨>::ਮਿਲਿਆ(40); \
             ਰੱਖ b = ਹਾਲਤ<ਤਰਕ>::ਮਿਲਿਆ(ਸੱਚ); \
             ਰੱਖ c = ਜੋੜ<ਪੂਰਨ੩੨, ਤਰਕ>::ਦੂਜਾ(ਝੂਠ); \
             ਬਦਲ ਕੁੱਲ = ਖੋਲ੍ਹੋ<ਪੂਰਨ੩੨>(a, 0); \
             ਮਿਲਾਨ b { ਮਿਲਿਆ(v) => { ਜੇ v { ਕੁੱਲ = ਕੁੱਲ + 1; } } ਖਾਲੀਰੂਪ => { } } \
             ਮਿਲਾਨ c { ਪਹਿਲਾ(x) => { ਕੁੱਲ = ਕੁੱਲ + x; } \
             ਦੂਜਾ(v) => { ਜੇ v == ਝੂਠ { ਕੁੱਲ = ਕੁੱਲ + 1; } } ਕੋਈਨਹੀਂ => { } } \
             ਵਾਪਸ ਕੁੱਲ; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "user generic enum emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "user generic enum run");
        // Bare type/construction (never guessed), wrong count,
        // payload mismatch, duplicate, recursive, unknown-module
        // qualified use all reject (valid cross-module: E91).
        for bad in [
            "ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T) }\n\
             ਕੰਮ f(h: ਹਾਲਤ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
            "ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T), ਖਾਲੀਰੂਪ }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਹਾਲਤ::ਮਿਲਿਆ(42); ਵਾਪਸ 42; }\n",
            "ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T) }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਹਾਲਤ<ਪੂਰਨ੩੨, ਤਰਕ>::ਮਿਲਿਆ(42); ਵਾਪਸ 42; }\n",
            "ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T) }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਹਾਲਤ<ਪੂਰਨ੩੨>::ਮਿਲਿਆ(ਸੱਚ); ਵਾਪਸ 42; }\n",
            "ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T) }\n\
             ਚੋਣ ਹਾਲਤ { ਮਿਲਿਆ(ਪੂਰਨ੩੨) }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
            "ਚੋਣ ਗੰਢ<T> { ਅਗਲਾ(ਗੰਢ<T>), ਮੁੱਲ(T) }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a: ਗੰਢ<ਪੂਰਨ੩੨> = ਗੰਢ<ਪੂਰਨ੩੨>::ਮੁੱਲ(42); ਵਾਪਸ 42; }\n",
            "ਮੋਡੀਊਲ ਮ;\nਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T) }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਦੂਜਾ::ਹਾਲਤ<ਪੂਰਨ੩੨>::ਮਿਲਿਆ(42); ਵਾਪਸ 42; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "user generic enum reject");
        }
        // Type-argument inference E90: bare generic call /
        // struct / enum construction infers only from exact-
        // typed values (ਤਰਕ/ਲਿਖਤ literal, ordinary construction)
        // in a direct type-parameter position, stage0 + emitter.
        fs::write(
            &input,
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n\
             ਚੋਣ ਨਿਸ਼ਾਨ { ਹਾਂ, ਨਾਂ }\n\
             ਬਣਤਰ ਜੋੜਾ<T, U> { ਪਹਿਲਾ: T, ਦੂਜਾ: U }\n\
             ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T), ਖਾਲੀਰੂਪ }\n\
             ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
             ਕੰਮ ਪਹਿਲਾਚੁਣ<T, U>(ਅ: T, ਬ: U) -> T { ਵਾਪਸ ਅ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\
                 ਰੱਖ a = ਪਛਾਣ(ਸੱਚ);\
                 ਰੱਖ b = ਪਹਿਲਾਚੁਣ(ਸੱਚ, \"ਪਾਠ\");\
                 ਰੱਖ c = ਜੋੜਾ { ਪਹਿਲਾ: ਸੱਚ, ਦੂਜਾ: ਝੂਠ };\
                 ਰੱਖ d = ਹਾਲਤ::ਮਿਲਿਆ(ਸੱਚ);\
                 ਰੱਖ e = ਪਛਾਣ(ਬਿੰਦੂ { x: 42 });\
                 ਰੱਖ f = ਪਛਾਣ(ਨਿਸ਼ਾਨ::ਹਾਂ);\
                 ਜੇ a && b && c.ਪਹਿਲਾ && e.x == 42 { ਵਾਪਸ 42; }\
                 ਵਾਪਸ 0;\
             }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "inference emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "inference run");
        // Ambiguity/conflict/underdetermined/wrapper all reject:
        // integer literal (width guess), variable (no syntactic
        // proof), conflicting exact types, unbound parameter,
        // wrapper position, payload-less variant.
        for bad in [
            "ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਪਛਾਣ(42); }\n",
            "ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਤਰਕ = ਸੱਚ; ਜੇ ਪਛਾਣ(x) { ਵਾਪਸ 42; } ਵਾਪਸ 0; }\n",
            "ਕੰਮ ਵੱਡਾ<T>(ਅ: T, ਬ: T) -> T { ਵਾਪਸ ਅ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ ਵੱਡਾ(ਸੱਚ, \"ਪਾਠ\") { ਵਾਪਸ 42; } ਵਾਪਸ 0; }\n",
            "ਕੰਮ ਪਹਿਲਾਚੁਣ<T, U>(ਅ: T, ਬ: U) -> T { ਵਾਪਸ ਅ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ ਪਹਿਲਾਚੁਣ(ਸੱਚ, 42) { ਵਾਪਸ 42; } ਵਾਪਸ 0; }\n",
            "ਬਣਤਰ ਜੋੜਾ<T> { ਪਹਿਲਾ: T }\n\
             ਕੰਮ ਪਹਿਲਾਲਓ<T>(p: ਜੋੜਾ<T>) -> T { ਵਾਪਸ p.ਪਹਿਲਾ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ ਪਹਿਲਾਲਓ(ਜੋੜਾ<ਤਰਕ> { ਪਹਿਲਾ: ਸੱਚ }) { ਵਾਪਸ 42; } ਵਾਪਸ 0; }\n",
            "ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T), ਖਾਲੀਰੂਪ }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਹਾਲਤ::ਖਾਲੀਰੂਪ; ਵਾਪਸ 42; }\n",
            "ਬਣਤਰ ਜੋੜਾ<T> { ਪਹਿਲਾ: T }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ c = ਜੋੜਾ { ਪਹਿਲਾ: 42 }; ਵਾਪਸ 42; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "inference reject");
        }
        // Cross-module generics E91: qualified explicit +
        // bare-inferred generic fn/struct/enum, qualified
        // ordinary type, nested qualified generic inside a
        // template, qualified/generic type arguments, same
        // template name in two modules; stage0 multi-file
        // proof is modules::e91_cross_module_generics.
        fs::write(
            &input,
            "ਮੋਡੀਊਲ ਗਣਿਤ;\n\
             ਜਨਤਕ ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
             ਕੰਮ ਲੁਕਿਆ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
             ਬਣਤਰ ਜੋੜਾ<T, U> { ਪਹਿਲਾ: T, ਦੂਜਾ: U }\n\
             ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T), ਖਾਲੀਰੂਪ }\n\
             ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n\
             ਮੋਡੀਊਲ ਦੂਜਾ; ਵਰਤ ਗਣਿਤ;\n\
             ਜਨਤਕ ਕੰਮ ਦੋਵਾਰ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਗਣਿਤ::ਪਛਾਣ<T>(ਗਣਿਤ::ਪਛਾਣ<T>(ਮੁੱਲ)); }\n\
             ਜਨਤਕ ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
             ਜਨਤਕ ਕੰਮ ਡੱਬਾ<T>(ਮੁੱਲ: T) -> ਗਣਿਤ::ਜੋੜਾ<T, T> { ਵਾਪਸ ਗਣਿਤ::ਜੋੜਾ<T, T> { ਪਹਿਲਾ: ਮੁੱਲ, ਦੂਜਾ: ਮੁੱਲ }; }\n\
             ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ; ਵਰਤ ਦੂਜਾ;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\
                 ਰੱਖ a = ਦੂਜਾ::ਦੋਵਾਰ<ਪੂਰਨ੩੨>(20);\
                 ਰੱਖ b = ਦੂਜਾ::ਪਛਾਣ<ਪੂਰਨ੩੨>(10);\
                 ਰੱਖ c = ਗਣਿਤ::ਪਛਾਣ<ਗਣਿਤ::ਬਿੰਦੂ>(ਗਣਿਤ::ਬਿੰਦੂ { x: 12, y: 0 });\
                 ਰੱਖ d = ਦੂਜਾ::ਡੱਬਾ<ਪੂਰਨ੩੨>(0);\
                 ਰੱਖ e = ਗਣਿਤ::ਪਛਾਣ<ਗਣਿਤ::ਜੋੜਾ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>>(ਗਣਿਤ::ਜੋੜਾ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨> { ਪਹਿਲਾ: 0, ਦੂਜਾ: 0 });\
                 ਰੱਖ f: ਗਣਿਤ::ਜੋੜਾ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨> = ਗਣਿਤ::ਜੋੜਾ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨> { ਪਹਿਲਾ: 0, ਦੂਜਾ: 0 };\
                 ਰੱਖ g = ਗਣਿਤ::ਹਾਲਤ<ਪੂਰਨ੩੨>::ਮਿਲਿਆ(0);\
                 ਰੱਖ h = ਗਣਿਤ::ਪਛਾਣ(ਸੱਚ);\
                 ਰੱਖ i = ਗਣਿਤ::ਜੋੜਾ { ਪਹਿਲਾ: ਸੱਚ, ਦੂਜਾ: ਝੂਠ };\
                 ਰੱਖ j = ਗਣਿਤ::ਹਾਲਤ::ਮਿਲਿਆ(ਸੱਚ);\
                 ਰੱਖ k: ਗਣਿਤ::ਬਿੰਦੂ = ਗਣਿਤ::ਬਿੰਦੂ { x: 0, y: 0 };\
                 ਜੇ h && i.ਪਹਿਲਾ { ਵਾਪਸ a + b + c.x + d.ਪਹਿਲਾ + e.ਪਹਿਲਾ + f.ਪਹਿਲਾ + k.x; }\
                 ਵਾਪਸ 0;\
             }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "cross-module generic emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "cross-module generic run");
        // Private generic fn, missing import, wrong count,
        // bare inference from integer, bare generic type,
        // unknown module, bare other-module template reject.
        for bad in [
            "ਮੋਡੀਊਲ ਗਣਿਤ;\nਕੰਮ ਲੁਕਿਆ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
             ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਲੁਕਿਆ<ਪੂਰਨ੩੨>(42); }\n",
            "ਮੋਡੀਊਲ ਗਣਿਤ;\nਜਨਤਕ ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
             ਮੋਡੀਊਲ ਪਰਖ;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਪਛਾਣ<ਪੂਰਨ੩੨>(42); }\n",
            "ਮੋਡੀਊਲ ਗਣਿਤ;\nਜਨਤਕ ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
             ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਪਛਾਣ<ਪੂਰਨ੩੨, ਤਰਕ>(42); }\n",
            "ਮੋਡੀਊਲ ਗਣਿਤ;\nਜਨਤਕ ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
             ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਪਛਾਣ(42); }\n",
            "ਮੋਡੀਊਲ ਗਣਿਤ;\nਬਣਤਰ ਜੋੜਾ<T, U> { ਪਹਿਲਾ: T, ਦੂਜਾ: U }\n\
             ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਗਣਿਤ::ਜੋੜਾ = ਗਣਿਤ::ਜੋੜਾ { ਪਹਿਲਾ: ਸੱਚ, ਦੂਜਾ: ਝੂਠ }; ਵਾਪਸ 42; }\n",
            "ਮੋਡੀਊਲ ਪਰਖ;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਹੋਰ::ਪਛਾਣ<ਪੂਰਨ੩੨>(42); }\n",
            "ਮੋਡੀਊਲ ਗਣਿਤ;\nਜਨਤਕ ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
             ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨>(42); }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "cross-module generic reject");
        }
        // Threads/atomics parity E53: ਧਾਗਾਚਲਾਓ/ਧਾਗਾਉਡੀਕੋ pthread,
        // ਪਰਮਾਣੂਵਧਾਓ atomicrmw, ਪਰਮਾਣੂਪੜ੍ਹੋ load atomic in the
        // self-hosted emitter; 4x10000 no lost updates, exit 42.
        fs::write(
            &input,
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; 1];\n\
             ਕੰਮ ਵਧਾਓ() { ਬਦਲ i = 0; ਜਦਤੱਕ i < 10000 { \
             ਪਰਮਾਣੂਵਧਾਓ(ਗਿਣਤੀ[0], 1, ਕ੍ਰਮਬੱਧ); i = i + 1; } }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); \
             ਰੱਖ b = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); ਰੱਖ c = ਕੰਮਚਲਾਓ(ਵਧਾਓ); \
             ਰੱਖ d = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(a) != 0 { ਵਾਪਸ 1; } \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(b) != 0 { ਵਾਪਸ 2; } \
             ਜੇ ਧਾਗਾਉਡੀਕ(c) != 0 { ਵਾਪਸ 3; } \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(d) != 0 { ਵਾਪਸ 4; } \
             ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਗਿਣਤੀ[0], ਗ੍ਰਹਿਣ) != 40000 { ਵਾਪਸ 5; } \
             ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "thread emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg("-pthread")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "thread run");
        // Unsafe/raw-pointer parity E54: *T / *ਬਦਲ T, ਖਾਲੀਪਤਾ,
        // ਅਸੁਰੱਖਿਅਤ block, pointer arithmetic, raw-to-reference
        // in the self-hosted emitter; stage0 exits 42 too.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 40; \
             ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; \
             ਰੱਖ n: *ਪੂਰਨ੩੨ = ਖਾਲੀਪਤਾ; \
             ਜੇ p == ਖਾਲੀਪਤਾ || n != ਖਾਲੀਪਤਾ { ਵਾਪਸ 1; } \
             ਅਸੁਰੱਖਿਅਤ { *p = *p + 1; ਰੱਖ q = p + 1; \
             ਰੱਖ s = q - 1; *s = *s + 1; \
             ਰੱਖ r: &ਪੂਰਨ੩੨ = s; ਜੇ *r != 42 { ਵਾਪਸ 2; } } \
             ਵਾਪਸ x; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "unsafe emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "unsafe run");
        // Checked arithmetic E55/E120: constant-operand i32
        // add/sub/mul overflow traps via icmp range check +
        // plain op (stage0 mirror); non-constant sub keeps
        // llvm.*.with.overflow.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 2147483647; ਵਾਪਸ x + 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "checked emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(ir.contains("icmp sgt i32"), "range check: {ir}");
        assert!(!ir.contains("sadd.with.overflow"), "no intrinsic: {ir}");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_ne!(run(&built).code(), Some(42), "overflow must trap");
        // E121: range-check form hor width te vi (i16/u8/
        // u16/u32 constant-operand); u32 add bound
        // 4294967293 split-print hunda hai, intrinsic nahi.
        fs::write(
            &input,
            "ਕੰਮ fu32(x: ਕੁਦਰਤੀ੩੨) -> ਕੁਦਰਤੀ੩੨ { ਵਾਪਸ x * 5 + 2; }\n\
             ਕੰਮ f16(x: ਪੂਰਨ੧੬) -> ਪੂਰਨ੧੬ { ਵਾਪਸ x * 13 + 4; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ fu32(10) == 52 && f16(20) == 264 \
             { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "width range emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(ir.contains("icmp ugt i32"), "u32 range: {ir}");
        // E123 fused x*5+2: bound floor((MAX-2)/5).
        assert!(ir.contains(",858993458"), "u32 fused bound: {ir}");
        // E133: signed pair hun sub + ikko icmp ugt hai.
        assert!(ir.contains("icmp ugt i16"), "i16 range: {ir}");
        assert!(!ir.contains("umul.with.overflow"), "no u intrinsic: {ir}");
        assert!(!ir.contains("smul.with.overflow"), "no s intrinsic: {ir}");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "width range run");
        // E122: u64/usize add/sub constant result-compare form
        // (plain op + icmp ult/ugt result vs x, ohi trap);
        // signed i64 intrinsic barkarar (bench slow si).
        fs::write(
            &input,
            "ਕੰਮ fu(x: ਕੁਦਰਤੀ੬੪) -> ਕੁਦਰਤੀ੬੪ { ਵਾਪਸ x + 1000000 - 7; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ fu(40) == 1000033 \
             { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "u64 range emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(ir.contains("icmp ult i64"), "u64 add form: {ir}");
        assert!(ir.contains("icmp ugt i64"), "u64 sub form: {ir}");
        assert!(!ir.contains("uadd.with.overflow"), "no uadd intrinsic: {ir}");
        assert!(!ir.contains("usub.with.overflow"), "no usub intrinsic: {ir}");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "u64 range run");
        // E123: fused x*a+b ikko range-check pair (stage0
        // fused_ax_b mirror); mul plain, trap add ton pehlan.
        fs::write(
            &input,
            "ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x * 3 + 1; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ f(10) == 31 \
             { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "fused emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        // E133: pair hun sub + ikko icmp ugt hai,
        // bound farak hi-lo = 1431655764.
        assert!(ir.contains("=sub i32 "), "fused sub: {ir}");
        assert!(ir.contains(",-715827882"), "fused lo bound: {ir}");
        assert!(ir.contains("icmp ugt i32"), "fused ugt: {ir}");
        assert!(ir.contains(",1431655764"), "fused farak: {ir}");
        assert_eq!(ir.matches("icmp s").count(), 0, "fused pair nahi: {ir}");
        assert!(!ir.contains("with.overflow"), "no intrinsic: {ir}");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "fused run");
        // E124 literal operand: chhota literal (<=9 digit)
        // def emit nahi hunda, operand thaan sidha immediate
        // (stage0 mirror); wadda i64 literal def barkarar.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a: ਪੂਰਨ੮ = -128; \
             ਰੱਖ b: ਪੂਰਨ੬੪ = 9223372036854775807; \
             ਜੇ a != -128 { ਵਾਪਸ 1; } \
             ਜੇ b - 9223372036854775807 != 0 { ਵਾਪਸ 2; } \
             ਜੇ 6 * 7 != 42 { ਵਾਪਸ 3; } ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "literal emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(!ir.contains("=add i32 0,"), "no i32 lit def: {ir}");
        assert!(!ir.contains("=add i8 0,"), "no i8 lit def: {ir}");
        assert!(ir.contains("store i8 -128"), "lit store: {ir}");
        assert!(
            ir.contains("=add i64 0,9223372036854775807"),
            "big i64 def barkarar: {ir}"
        );
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "literal run");
        // E125 statement write discard: statement ਲਿਖੋ result
        // zero-use call def si (891 self-emit vich); hun bare
        // call, expression-context assigned barkarar.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਲਿਖੋ(\"x\"); \
             ਰੱਖ n = ਲਿਖੋ(\"y\"); \
             ਜੇ n < 0 { ਵਾਪਸ 1; } ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "discard emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(
            ir.contains("\ncall i32 @nirmal_write(ptr @s"),
            "statement bare call: {ir}"
        );
        assert_eq!(
            ir.matches("=call i32 @nirmal_write").count(),
            1,
            "expression assigned ikko: {ir}"
        );
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "discard run");
        // E126 statement call discard: ikko-call statement
        // (user/builtin) bare call, nested arg ate expression
        // context assigned barkarar.
        fs::write(
            &input,
            "ਕੰਮ ਸਹਾਇਕ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + 1; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਸਹਾਇਕ(ਸਹਾਇਕ(1)); \
             ਸਹਾਇਕ(1) + 1; \
             ਘੱਟੋਘੱਟ(3, 4); \
             ਦਲੀਲਗਿਣਤੀ(); \
             ਰੱਖ n = ਸਹਾਇਕ(41); \
             ਵਾਪਸ n; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "call discard emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(
            ir.contains("\ncall i32 @f0(i32 %t"),
            "statement bare user call: {ir}"
        );
        assert!(
            ir.contains("\ncall i32 @llvm.smin.i32(i32 3,i32 4)"),
            "statement bare minmax: {ir}"
        );
        assert!(
            ir.contains("\ncall i32 @nirmal_argc()"),
            "statement bare argc: {ir}"
        );
        assert_eq!(
            ir.matches("=call i32 @f0").count(),
            3,
            "nested/expression assigned teen: {ir}"
        );
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "call discard run");
        // E127 storage gep-zero: index known-0 te gep line
        // dead, ptr sidha @gN (read/write/atomic/prefetch);
        // nonzero index gep barkarar.
        fs::write(
            &input,
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; 4]; \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਗਿਣਤੀ[0] = 40; ਗਿਣਤੀ[2] = 2; \
             ਅਗਾਊਂਲਿਆਓ(ਗਿਣਤੀ[0]); \
             ਜੇ ਪਰਮਾਣੂਵਧਾਓ(ਗਿਣਤੀ[0], 2, ਕ੍ਰਮਬੱਧ) != 40 { ਵਾਪਸ 1; } \
             ਜੇ ਗਿਣਤੀ[0] != 42 { ਵਾਪਸ 2; } \
             ਵਾਪਸ ਗਿਣਤੀ[0] - ਗਿਣਤੀ[2] + 2; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "gep-zero emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(
            !ir.contains("getelementptr i32,ptr @g0,i32 0"),
            "gep const-0 dead: {ir}"
        );
        assert!(ir.contains("store i32 40,ptr @g0"), "store @g0: {ir}");
        assert!(
            ir.contains("atomicrmw add ptr @g0"),
            "atomic @g0: {ir}"
        );
        assert!(
            ir.contains("getelementptr i32,ptr @g0,i32 2"),
            "gep nonzero barkarar: {ir}"
        );
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "gep-zero run");
        // E128 if-no-else: khaali else block (label + br
        // join) emit nahi hunda, cond sidha join label te
        // janda hai; else/else-if/then-return barkarar.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਬਦਲ x = 0; \
             ਜੇ x == 0 { x = 10; } \
             ਜੇ x == 1 { x = 99; } ਨਹੀਂਤਾਂ { x = x + 20; } \
             ਜੇ x == 30 { x = x + 1; } \
             ਨਹੀਂਤਾਂ ਜੇ x == 31 { x = 99; } ਨਹੀਂਤਾਂ { x = 98; } \
             ਜੇ x != 31 { ਵਾਪਸ 1; } \
             ਲਿਖੋ(\"}\"); \
             ਜੇ x == 31 { x = x + 11; } \
             ਵਾਪਸ x; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "if-no-else emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(
            ir.contains("br i1 %t4,label %L0,label %L1\nL0:\n"),
            "cond sidha join te: {ir}"
        );
        assert!(
            !ir.contains("L1:\nbr label %L1"),
            "khaali else block nahi: {ir}"
        );
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "if-no-else run");
        // E129 else-if join reuse: andar wala ਜੇ bahar wale
        // join label hi vartda hai, khaali join chain
        // (label + br join) nahi banda.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਬਦਲ x = 2; ਬਦਲ r = 0; \
             ਜੇ x == 1 { r = 10; } ਨਹੀਂਤਾਂ ਜੇ x == 2 { r = 42; } \
             ਨਹੀਂਤਾਂ ਜੇ x == 3 { r = 30; } ਨਹੀਂਤਾਂ { r = 40; } \
             ਵਾਪਸ r; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "else-if join emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(
            !ir.contains(":\nbr label %L"),
            "khaali join chain nahi: {ir}"
        );
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "else-if join run");
        // E129 edge: all-return else-if ate loop vich
        // break/continue else-if barkarar, exit 42.
        fs::write(
            &input,
            "ਕੰਮ ਫੈਸਲਾ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { \
             ਜੇ x == 1 { ਵਾਪਸ 10; } ਨਹੀਂਤਾਂ ਜੇ x == 2 { ਵਾਪਸ 20; } \
             ਨਹੀਂਤਾਂ { ਵਾਪਸ 30; } } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਬਦਲ r = ਫੈਸਲਾ(2); \
             ਜੇ r == 20 { r = r + 1; } ਨਹੀਂਤਾਂ ਜੇ r == 21 { ਵਾਪਸ 1; } \
             ਨਹੀਂਤਾਂ { r = 0; } \
             ਬਦਲ i = 0; ਬਦਲ ਕੁੱਲ = 0; \
             ਜਦਤੱਕ i < 10 { i = i + 1; \
             ਜੇ i == 3 { ਜਾਰੀ; } ਨਹੀਂਤਾਂ ਜੇ i == 8 { ਰੋਕ; } \
             ਨਹੀਂਤਾਂ { ਕੁੱਲ = ਕੁੱਲ + 1; } } \
             ਜੇ ਕੁੱਲ == 6 { ਵਾਪਸ r + ਕੁੱਲ + 15; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "else-if edge emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "else-if edge run");
        // E130 while-end continuation: block da akhri ਜਦਤੱਕ
        // sidha continuation label te janda hai (nested
        // loop cond, if join), khaali while-end block nahi
        // banda. ਸਫਾਈ local ate unsafe block vich purana
        // raah barkarar (cleanup skip nahi, unsafe baad wala
        // statement skip nahi), break/continue sahi.
        fs::write(
            &input,
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; 8];\n\
             ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; 1];\n\
             ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\n\
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { \
             ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; \
             ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n\
             ਚੋਣ ਰੰਗ { ਲਾਲ, ਹਰਾ(ਪੂਰਨ੩੨) }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਬਦਲ ਕੁੱਲ = 0; ਬਦਲ i = 0; \
             ਜਦਤੱਕ i < 5 { ਬਦਲ j = 0; \
             ਜਦਤੱਕ j < 5 { ਜੇ j == 3 { ਰੋਕ; } \
             ਕੁੱਲ = ਕੁੱਲ + 1; j = j + 1; } i = i + 1; } \
             ਜੇ ਕੁੱਲ != 15 { ਵਾਪਸ 1; } \
             ਜੇ ਸੱਚ { ਬਦਲ k = 0; \
             ਜਦਤੱਕ k < 10 { k = k + 1; \
             ਜੇ k == 5 { ਜਾਰੀ; } ਕੁੱਲ = ਕੁੱਲ + 1; } } \
             ਨਹੀਂਤਾਂ { ਵਾਪਸ 2; } \
             ਜੇ ਕੁੱਲ != 24 { ਵਾਪਸ 3; } \
             ਰੱਖ ਰ = ਰੰਗ::ਹਰਾ(7); \
             ਮਿਲਾਨ ਰ { ਲਾਲ => { ਵਾਪਸ 4; } \
             ਹਰਾ(v) => { ਬਦਲ m = 0; \
             ਜਦਤੱਕ m < v { ਕੁੱਲ = ਕੁੱਲ + 1; m = m + 1; } } } \
             ਜੇ ਕੁੱਲ != 31 { ਵਾਪਸ 5; } \
             ਜੇ ਸੱਚ { ਰੱਖ a = ਸਾਧਨ { ਮੁੱਲ: 9 }; ਬਦਲ n = 0; \
             ਜਦਤੱਕ n < 3 { ਕੁੱਲ = ਕੁੱਲ + 1; n = n + 1; } } \
             ਜੇ ਕੁੱਲ != 34 { ਵਾਪਸ 6; } \
             ਜੇ ਗਿਣਤੀ[0] != 1 || ਲਾਗ[0] != 9 { ਵਾਪਸ 7; } \
             ਅਸੁਰੱਖਿਅਤ { ਬਦਲ p = 0; \
             ਜਦਤੱਕ p < 4 { ਕੁੱਲ = ਕੁੱਲ + 1; p = p + 1; } \
             ਕੁੱਲ = ਕੁੱਲ + 4; } \
             ਜੇ ਕੁੱਲ != 42 { ਵਾਪਸ 8; } ਵਾਪਸ ਕੁੱਲ; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "while-end emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert_eq!(
            ir.matches(":\nbr label %L").count(),
            3,
            "while-end khaali block ghat: {ir}"
        );
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "while-end run");
        // E132 bool literal constant: ਸੱਚ/ਝੂਠ known-constant
        // temp hai, icmp eq i32 1,1/0,1 def emit nahi
        // hunda; bool eq/ne constant fold identity/xor hai.
        // Decl/assign/call/if/&&/||/!/eq/ne/struct saare
        // context exit 42 stage0 barabar.
        fs::write(
            &input,
            "ਬਣਤਰ ਡੱਬਾ { ਝੰਡਾ: ਤਰਕ, ਮੁੱਲ: ਪੂਰਨ੩੨ }\n\
             ਕੰਮ ਪਛਾਣ(ਬ: ਤਰਕ) -> ਤਰਕ { ਵਾਪਸ ਬ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਕੁੱਲ = 0; \
             ਰੱਖ a = ਸੱਚ; ਰੱਖ b = ਝੂਠ; \
             ਜੇ a { ਕੁੱਲ = ਕੁੱਲ + 1; } \
             ਜੇ b { ਕੁੱਲ = ਕੁੱਲ + 100; } ਨਹੀਂਤਾਂ { ਕੁੱਲ = ਕੁੱਲ + 2; } \
             ਜੇ ਸੱਚ && !ਝੂਠ { ਕੁੱਲ = ਕੁੱਲ + 4; } \
             ਜੇ ਝੂਠ || ਸੱਚ { ਕੁੱਲ = ਕੁੱਲ + 8; } \
             ਜੇ ਪਛਾਣ(ਸੱਚ) == ਸੱਚ { ਕੁੱਲ = ਕੁੱਲ + 16; } \
             ਜੇ ਪਛਾਣ(ਝੂਠ) != ਸੱਚ { ਕੁੱਲ = ਕੁੱਲ + 32; } \
             ਰੱਖ ਡ = ਡੱਬਾ { ਝੰਡਾ: ਸੱਚ, ਮੁੱਲ: 7 }; \
             ਜੇ ਡ.ਝੰਡਾ { ਕੁੱਲ = ਕੁੱਲ + ਡ.ਮੁੱਲ; } \
             ਬਦਲ c = ਝੂਠ; c = ਸੱਚ; \
             ਜੇ c == ਝੂਠ { ਵਾਪਸ 1; } \
             ਜੇ ਸੱਚ == ਝੂਠ { ਵਾਪਸ 2; } \
             ਜੇ ਕੁੱਲ != 70 { ਵਾਪਸ 3; } ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "bool const emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(
            !ir.contains("=icmp eq i32 1,1") && !ir.contains("=icmp eq i32 0,1"),
            "bool literal icmp def nahi: {ir}"
        );
        assert!(ir.contains("=xor i1 "), "bool eq-false xor: {ir}");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "bool const run");
        // E133 range pair single-compare: signed mul ate
        // fused x*a+b da slt+sgt+or pair hun sub + ikko
        // icmp ugt hai ((x-lo) u> (hi-lo)), trap ohi.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਲ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1073741823; }\n\
             ਕੰਮ ਮੁੱਲ੨() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 715827882; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਪੂਰਨ੩੨ = ਮੁੱਲ(); \
             ਬਦਲ y: ਪੂਰਨ੩੨ = x * 2; \
             ਜੇ y != 2147483646 { ਵਾਪਸ 1; } \
             ਬਦਲ z: ਪੂਰਨ੩੨ = ਮੁੱਲ੨(); \
             ਬਦਲ w: ਪੂਰਨ੩੨ = z * 3 + 1; \
             ਜੇ w != 2147483647 { ਵਾਪਸ 2; } ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "range pair emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(
            ir.contains("=sub i32 ") && ir.contains("=icmp ugt i32 ")
                && ir.contains(",2147483647"),
            "range single-compare form: {ir}"
        );
        assert!(
            !ir.contains("=icmp slt i32 ") && !ir.contains("=icmp sgt i32 "),
            "range pair slt/sgt nahi: {ir}"
        );
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "range pair run");
        // E134 call pattern: private @fN define internal
        // linkage (clang inline/IPCP), public/entry
        // external barkarar.
        fs::write(
            &input,
            "ਕੰਮ ਮਦਦ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + 1; }\n\
             ਜਨਤਕ ਕੰਮ ਸਾਂਝਾਕੰਮ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ \
             { ਵਾਪਸ ਮਦਦ(x) * 2; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਸਾਂਝਾਕੰਮ(20); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "internal emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(
            ir.contains("define internal noundef i32 @f0(i32 noundef %")
                && ir.contains("define i32 @pub")
                && ir.contains("define i32 @nirmal_entry()"),
            "internal linkage form: {ir}"
        );
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "internal run");
        // E137 function attributes: har define stage0
        // parity noredzone nounwind, main nounwind,
        // extern declare vi noredzone nounwind.
        fs::write(
            &input,
            "ਕੰਮ ਮਦਦ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + 2; }\n\
             ਜਨਤਕ ਕੰਮ ਜਨਤਕਕੰਮ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ \
             { ਵਾਪਸ ਮਦਦ(x); }\n\
             ਬਾਹਰੀ ਕੰਮ ਗਣਿਤ::ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) \
             -> ਪੂਰਨ੩੨;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਜਨਤਕਕੰਮ(40); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "attr emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(
            ir.lines()
                .filter(|l| l.starts_with("define "))
                .all(|l| l.contains("nounwind"))
                && ir
                    .lines()
                    .filter(|l| l.starts_with("declare i32 @pub"))
                    .all(|l| l.contains("noredzone nounwind"))
                && ir.contains("declare i32 @pub"),
            "attribute form: {ir}"
        );
        assert!(
            ir.contains("@main(i32 %argc,ptr %argv) nounwind"),
            "main nounwind: {ir}"
        );
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "attr run");
        // E138 parameter/return attributes: sirf internal
        // define te noundef + narrow signext/zeroext +
        // reference nonnull dereferenceable align;
        // public/entry/main plain barkarar. E151: fn
        // naam ਸਾਂਝਾ reserved si (stage0 reject), hun
        // ਸਾਂਝਾਕੰਮ hai.
        fs::write(
            &input,
            "ਕੰਮ f8(a: ਪੂਰਨ੮) -> ਪੂਰਨ੮ { ਵਾਪਸ a; }\n\
             ਕੰਮ fu8(a: ਕੁਦਰਤੀ੮) -> ਕੁਦਰਤੀ੮ { ਵਾਪਸ a; }\n\
             ਕੰਮ ਪੜ੍ਹ(a: &ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ *a; }\n\
             ਜਨਤਕ ਕੰਮ ਸਾਂਝਾਕੰਮ(x: ਪੂਰਨ੮) -> ਪੂਰਨ੮ { ਵਾਪਸ f8(x); }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 42; \
             ਰੱਖ a: ਪੂਰਨ੮ = -5; ਰੱਖ b: ਕੁਦਰਤੀ੮ = 200; \
             ਜੇ f8(a) != -5 || fu8(b) != 200 { ਵਾਪਸ 1; } \
             ਵਾਪਸ ਪੜ੍ਹ(&x); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "paramattr emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(
            ir.contains(
                "define internal noundef signext i8 @f0(i8 noundef signext %p0)"
            ) && ir.contains(
                "define internal noundef zeroext i8 @f1(i8 noundef zeroext %p0)"
            ) && ir.contains(
                "ptr noundef nonnull dereferenceable(4) align 4 %p0"
            ) && ir
                .lines()
                .filter(|l| {
                    l.starts_with("define ") && !l.contains("internal")
                })
                .all(|l| !l.contains("noundef")),
            "paramattr form: {ir}"
        );
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "paramattr run");
        // E139 storage global align: element align stage0
        // parity (i32 align 4, i64 align 8, u8 align 1);
        // atomic load/store align pehlan ton si.
        fs::write(
            &input,
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; 2];\n\
             ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਵੱਡਾ: [ਪੂਰਨ੬੪; 2];\n\
             ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਛੋਟਾ: [ਕੁਦਰਤੀ੮; 4];\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਗਿਣਤੀ[1] = 40; \
             ਵੱਡਾ[0] = 41; ਛੋਟਾ[2] = 1; \
             ਪਰਮਾਣੂਲਿਖੋ(ਗਿਣਤੀ[0], 42, ਕ੍ਰਮਬੱਧ); \
             ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਗਿਣਤੀ[0], ਗ੍ਰਹਿਣ) != 42 { ਵਾਪਸ 1; } \
             ਜੇ ਗਿਣਤੀ[1] != 40 || ਛੋਟਾ[2] != 1 { ਵਾਪਸ 2; } \
             ਜੇ ਵੱਡਾ[0] != 41 { ਵਾਪਸ 3; } ਵਾਪਸ ਗਿਣਤੀ[0]; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "align emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(
            ir.contains("@g0=internal global [2 x i32] zeroinitializer,align 4")
                && ir.contains(
                    "@g1=internal global [2 x i64] zeroinitializer,align 8"
                )
                && ir.contains(
                    "@g2=internal global [4 x i8] zeroinitializer,align 1"
                )
                && ir.contains("store atomic i32 42,ptr @g0 seq_cst,align 4")
                && ir.contains("load atomic i32,ptr @g0 acquire,align 4"),
            "align form: {ir}"
        );
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "align run");
        // E142 conflicting borrowed arguments: ikko call
        // vich ikko owner da do temporary borrow, ik
        // exclusive hove taan emitter reject (stage0
        // v0.5-07 E111 barabar); shared+shared theek.
        // &ਬਦਲ param te noalias nahi paya (guarantee
        // adhuri + bench fayda nahi, docs E142).
        fs::write(
            &input,
            "ਕੰਮ ਜੋੜ(a: &ਬਦਲ ਪੂਰਨ੩੨, b: &ਬਦਲ ਪੂਰਨ੩੨) \
             { *a = *a + 1; *b = *b + 1; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 40; \
             ਜੋੜ(&ਬਦਲ x, &ਬਦਲ x); ਵਾਪਸ x; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_ne!(
            emitted.status.code(),
            Some(42),
            "arg-conflict reject"
        );
        fs::write(
            &input,
            "ਕੰਮ ਜੋੜ(a: &ਪੂਰਨ੩੨, b: &ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ \
             { ਵਾਪਸ *a + *b; }\n\
             ਕੰਮ ਵਧਾਓ(r: &ਬਦਲ ਪੂਰਨ੩੨) { *r = *r + 1; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; \
             ਵਧਾਓ(&ਬਦਲ x); ਵਾਪਸ ਜੋੜ(&x, &x); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "shared-shared emit");
        let ir = String::from_utf8_lossy(&emitted.stdout);
        assert!(
            !ir.contains("noalias") && !ir.contains("restrict"),
            "noalias absent: {ir}"
        );
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "shared-shared run");
        // E143 borrow gehara: held borrow wale local te
        // sidha assign ate held reborrow parent use
        // emitter reject (stage0 barabar); *(expr)
        // temporary deref accept, exit 42.
        for src in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 41; \
             ਰੱਖ a = &x; x = 42; ਵਾਪਸ *a; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 42; \
             ਰੱਖ r = &ਬਦਲ x; ਰੱਖ s = &ਬਦਲ *r; \
             ਵਾਪਸ *r + *s - 42; }\n",
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_ne!(
                emitted.status.code(),
                Some(42),
                "held-borrow reject: {src}"
            );
        }
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 21; \
             ਵਾਪਸ *(&ਬਦਲ x) + *(&x); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "deref-temp emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "deref-temp run");
        // E145 move gehara: self-assign move-only use
        // emitter reject (stage0 barabar); call-arg move
        // baad owner usable ate bare naam eval move nahi
        // karda, exit 42.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 42; \
             ਬਦਲ r = &ਬਦਲ x; r = r; ਵਾਪਸ *r; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_ne!(
            emitted.status.code(),
            Some(42),
            "self-assign move reject"
        );
        fs::write(
            &input,
            "ਕੰਮ ਵਧਾਓ(r: &ਬਦਲ ਪੂਰਨ੩੨) { *r = *r + 1; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 40; \
             ਰੱਖ r = &ਬਦਲ x; r; ਵਧਾਓ(r); \
             ਵਧਾਓ(&ਬਦਲ x); ਵਾਪਸ x; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "call-move owner emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "call-move owner run");
        // E146 drop gehara: bare droppable temp statement
        // ate galat ਸਫਾਈ signature (2 param) emitter
        // reject (stage0 barabar); temporary struct field
        // access accept, exit 42.
        for src in [
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\n\
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਸਾਧਨ{ਮੁੱਲ:1}; ਵਾਪਸ 42; }\n",
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\n\
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ, x: ਪੂਰਨ੩੨) { }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_ne!(
                emitted.status.code(),
                Some(42),
                "drop reject: {src}"
            );
        }
        fs::write(
            &input,
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n\
             ਕੰਮ ਬਣਾਓ() -> ਬਿੰਦੂ { ਵਾਪਸ ਬਿੰਦੂ{x:42}; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਬਣਾਓ().x; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "temp-field emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "temp-field run");
        // E148 bare expression statement: literal/binary/
        // field/deref/borrow statement accept exit 42
        // (stage0 barabar); empty statement reject.
        fs::write(
            &input,
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { 42; \"ਸਤਿ\"; ਸੱਚ; 1.5; \
             1 + 2; (3); ਰੱਖ p = ਬਿੰਦੂ{x:1}; p.x; \
             ਬਦਲ y = 3; ਰੱਖ r = &y; *r; &y; ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "bare-expr emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "bare-expr run");
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ; ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_ne!(emitted.status.code(), Some(42), "bare-empty reject");
        // E149 paren field assign: (p.x) = ... accept
        // exit 42 (stage0 barabar); (x) = ... reject.
        fs::write(
            &input,
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ p = ਬਿੰਦੂ{x:1,y:2}; \
             (p.x) = 40; ((p.y)) = 2; ਵਾਪਸ p.x + p.y; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "paren-field emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "paren-field run");
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; (x) = 42; ਵਾਪਸ x; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_ne!(emitted.status.code(), Some(42), "paren-var reject");
        // E151 declaration: reserved naam (ਜੇ) decl te
        // reject, &ਬਦਲ annotation & init reject;
        // aam annot decl accept exit 42 (stage0 barabar).
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ ਜੇ = 42; ਵਾਪਸ ਜੇ; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_ne!(emitted.status.code(), Some(42), "kw-decl reject");
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 42; \
             ਰੱਖ r: &ਬਦਲ ਪੂਰਨ੩੨ = &x; ਵਾਪਸ *r; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_ne!(emitted.status.code(), Some(42), "refmut-annot reject");
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਪੂਰਨ੩੨ = 40; \
             ਬਦਲ y = 2; ਰੱਖ r = &y; ਵਾਪਸ x + *r; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "decl-annot emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "decl-annot run");
        // E152 signature: default ਮੁੱਖ entry signature
        // pakka — param/void/bool return ਮੁੱਖ reject
        // (stage0 barabar); ਬਾਹਰੀ decl duplicate param
        // naam accept exit 42 (naam ignore hunde ne).
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_ne!(emitted.status.code(), Some(42), "main-param reject");
        fs::write(&input, "ਕੰਮ ਮੁੱਖ() { }\n").unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_ne!(emitted.status.code(), Some(42), "main-void reject");
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਤਰਕ { ਵਾਪਸ ਸੱਚ; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_ne!(emitted.status.code(), Some(42), "main-bool reject");
        fs::write(
            &input,
            "ਬਾਹਰੀ ਕੰਮ ਸਹਾਇਕ(x: ਪੂਰਨ੩੨, x: ਤਰਕ) -> ਪੂਰਨ੩੨;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "extern-dup-param emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "extern-dup-param run");
        // E153 call site: fnptr signature scalar <=6
        // (ਲਿਖਤ param reject, stage0 v0.5-16 barabar),
        // storage element scalar-only (ਬਣਤਰ reject),
        // fnptr call i64 literal coercion exit 42.
        fs::write(
            &input,
            "ਕੰਮ ਲੰਬਾਈ(s: ਲਿਖਤ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ f: ਕੰਮਪਤਾ(ਲਿਖਤ) -> ਪੂਰਨ੩੨ = ਲੰਬਾਈ; ਵਾਪਸ f(\"a\"); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_ne!(emitted.status.code(), Some(42), "fnptr-text-param reject");
        fs::write(
            &input,
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n\
             ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਬਿੰਦੂ; 2];\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_ne!(emitted.status.code(), Some(42), "storage-struct-elem reject");
        fs::write(
            &input,
            "ਕੰਮ ਵੇਖੋ(x: ਪੂਰਨ੬੪) -> ਪੂਰਨ੩੨ { ਜੇ x==42 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ f: ਕੰਮਪਤਾ(ਪੂਰਨ੬੪) -> ਪੂਰਨ੩੨ = ਵੇਖੋ; ਵਾਪਸ f(42); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "fnptr-i64-lit emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "fnptr-i64-lit run");
        // E156 operator precedence: eq rel ton hethaan
        // (a<b==ਸੱਚ), neg chain (- -a), block comment
        // exit 42; !a<b dono-reject (! unary hai).
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ a=1; ਬਦਲ b=2; \
             ਜੇ a<b==ਸੱਚ && - -42==42 { ਵਾਪਸ 40 /*x*/ + 2; } ਵਾਪਸ 7; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "op-prec emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "op-prec run");
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ a=1; ਬਦਲ b=2; \
             ਜੇ !a<b { ਵਾਪਸ 42; } ਵਾਪਸ 7; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_ne!(emitted.status.code(), Some(42), "op-not-int-cmp reject");
        // E157 lexer: block comment har scan vich
        // (ਕੰਮ/*c*/ਮੁੱਖ, block andar }), underscore
        // number, ੲ naam exit 42; unterminated block,
        // mixed-script naam, raw deref bahar reject.
        fs::write(
            &input,
            "ਕੰਮ/*c*/ਮੁੱਖ() -> ਪੂਰਨ੩੨ { /* } \" */ \
             ਰੱਖ ੲ: ਪੂਰਨ੩੨ = 4_2; ਵਾਪਸ ੲ; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "lex emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "lex run");
        for (src, label) in [
            (
                "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; } /* band\n",
                "lex unterminated block reject",
            ),
            (
                "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ xਨਾਮ: ਪੂਰਨ੩੨ = 42; ਵਾਪਸ xਨਾਮ; }\n",
                "lex mixed-script reject",
            ),
            (
                "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x=42; ਰੱਖ p: *ਪੂਰਨ੩੨ = &x; ਵਾਪਸ *p; }\n",
                "lex raw deref outside reject",
            ),
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_ne!(emitted.status.code(), Some(42), "{label}");
        }
        // E159 numeric literal: char '"' ikalla, f32
        // midpoint, leading-zero i8 exit 42; f32 overflow
        // ate int-to-float u64-ton-vadda reject.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ c: ਅੱਖਰ = '\"'; \
             ਰੱਖ a: ਦਸ਼ਮਲਵ੩੨ = 3.4028234663852887e38; \
             ਰੱਖ b: ਪੂਰਨ੮ = 000127; \
             ਜੇ c == '\"' && b == 127 && a == a \
             { ਵਾਪਸ 42; } ਵਾਪਸ 7; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "num emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "num run");
        for (src, label) in [
            (
                "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a: ਦਸ਼ਮਲਵ੩੨ = 3.4028235e38; ਵਾਪਸ 42; }\n",
                "num f32 overflow reject",
            ),
            (
                "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 18446744073709551616; ਵਾਪਸ 42; }\n",
                "num int-to-float over reject",
            ),
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_ne!(emitted.status.code(), Some(42), "{label}");
        }
        // E160 string literal: interpolation akhar literal,
        // NBSP, char escape DEL/C1 exit 42; C1 string ate
        // literal char DEL reject stage0 barabar.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਲਿਖੋ(\"a{x}${y}\u{a0}b\"); \
             ਰੱਖ a: ਅੱਖਰ = '\\u{7f}'; ਰੱਖ b: ਅੱਖਰ = '\\u{85}'; \
             ਜੇ ਲੰਬਾਈ(\"a{x}${y}\u{a0}b\") == 11 { ਵਾਪਸ 42; } ਵਾਪਸ 7; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "str emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "str run");
        for (src, label) in [
            (
                "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਲਿਖੋ(\"a\u{85}b\"); ਵਾਪਸ 42; }\n",
                "str C1 reject",
            ),
            (
                "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ c: ਅੱਖਰ = '\u{7f}'; ਵਾਪਸ 42; }\n",
                "str char DEL reject",
            ),
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_ne!(emitted.status.code(), Some(42), "{label}");
        }
        // E161 height/nesting limit: chain 257 ate paren
        // 256 emit ok; chain 258 ate if-block 257 reject
        // stage0 E115 barabar.
        for (src, label, ok) in [
            (
                format!(
                    "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ {}; }}\n",
                    vec!["1"; 257].join("+")
                ),
                "height chain 257 ok",
                true,
            ),
            (
                format!(
                    "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ {}42{}; }}\n",
                    "(".repeat(256),
                    ")".repeat(256)
                ),
                "height paren 256 ok",
                true,
            ),
            (
                format!(
                    "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ {}; }}\n",
                    vec!["1"; 258].join("+")
                ),
                "height chain 258 reject",
                false,
            ),
            (
                format!(
                    "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ {}ਵਾਪਸ 42;{} ਵਾਪਸ 0; }}\n",
                    "ਜੇ ਸੱਚ { ".repeat(257),
                    " }".repeat(257)
                ),
                "height if-block 257 reject",
                false,
            ),
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code() == Some(42), ok, "{label}");
        }
        // E162 resource cap: field 200, param 200 ate
        // function 1500 emit ok (pehlan cap 32/64/1024
        // reject karde san stage0 de khilaf); variant 257
        // reject stage0 i8 tag cap barabar.
        for (src, label, ok) in [
            (
                format!(
                    "ਬਣਤਰ ਬ {{ {} }}\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ 42; }}\n",
                    (0..200).map(|i| format!("f{i}: ਪੂਰਨ੩੨")).collect::<Vec<_>>().join(", ")
                ),
                "cap field 200 ok",
                true,
            ),
            (
                format!(
                    "ਕੰਮ g({}) -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ p199; }}\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ g({}, 42); }}\n",
                    (0..200).map(|i| format!("p{i}: ਪੂਰਨ੩੨")).collect::<Vec<_>>().join(", "),
                    vec!["1"; 199].join(", ")
                ),
                "cap param 200 ok",
                true,
            ),
            (
                format!(
                    "{}ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ 42; }}\n",
                    (0..1500).map(|i| format!("ਕੰਮ f{i}() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ 1; }}\n")).collect::<String>()
                ),
                "cap fn 1500 ok",
                true,
            ),
            (
                format!(
                    "ਚੋਣ ਚ {{ {} }}\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ 42; }}\n",
                    (0..257).map(|i| format!("ਵ{i}")).collect::<Vec<_>>().join(", ")
                ),
                "cap variant 257 reject",
                false,
            ),
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code() == Some(42), ok, "{label}");
        }
        // E164 generic cap: template 200, type-param 64
        // emit ok (pehlan cap 64/8 reject karde san
        // stage0 de khilaf); depth chain 64 reject
        // stage0 barabar.
        for (src, label, ok) in [
            (
                format!(
                    "{}ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਬਦਲ a = 0; {}ਵਾਪਸ a + 42; }}\n",
                    (0..200).map(|i| format!("ਕੰਮ g{i}<T>(x: T) -> T {{ ਵਾਪਸ x; }}\n")).collect::<String>(),
                    (0..200).map(|i| format!("a = g{i}<ਪੂਰਨ੩੨>(a); ")).collect::<String>()
                ),
                "gencap template 200 ok",
                true,
            ),
            (
                format!(
                    "ਕੰਮ f<{}>(x: T0) -> T0 {{ ਵਾਪਸ x; }}\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ f<{}>(42); }}\n",
                    (0..64).map(|i| format!("T{i}")).collect::<Vec<_>>().join(", "),
                    vec!["ਪੂਰਨ੩੨"; 64].join(", ")
                ),
                "gencap tparam 64 ok",
                true,
            ),
            (
                format!(
                    "{}{}ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ g0<ਪੂਰਨ੩੨>(42); }}\n",
                    (0..64).map(|i| format!("ਕੰਮ g{i}<T>(x: T) -> T {{ ਵਾਪਸ g{}<T>(x); }}\n", i + 1)).collect::<String>(),
                    "ਕੰਮ g64<T>(x: T) -> T { ਵਾਪਸ x; }\n"
                ),
                "gencap chain 64 reject",
                false,
            ),
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code() == Some(42), ok, "{label}");
        }
        // E165 module/import cap: 600 module multi-file
        // emit ok (pehlan module cap 256 + argv arena
        // ~784 file reject karde san stage0 de khilaf).
        {
            let dir = input.parent().unwrap().join("modcap600");
            fs::create_dir_all(&dir).unwrap();
            let mut args: Vec<std::path::PathBuf> = Vec::new();
            let main_path = dir.join("main.nirmal");
            fs::write(&main_path,
                "ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਮ598;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਮ598::ਮੁੱਲ598(); }\n").unwrap();
            args.push(main_path);
            for i in 0..599 {
                let path = dir.join(format!("m{i}.nirmal"));
                fs::write(&path, format!(
                    "ਮੋਡੀਊਲ ਮ{i};\nਜਨਤਕ ਕੰਮ ਮੁੱਲ{i}() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ 42; }}\n")).unwrap();
                args.push(path);
            }
            let emitted = Command::new(&emitter).args(&args).output().unwrap();
            assert_eq!(emitted.status.code(), Some(42), "modcap 600 emit");
        }
        // E166 match cap/pattern: nested match 100 emit ok
        // (pehlan ਵੇਖੇਸਟੈਕ cap 32 reject karda si stage0 de
        // khilaf); unit variant sidha scrutinee reject
        // stage0 barabar; generic unit sidha emit ok.
        for (src, label, ok) in [
            (
                {
                    let mut body = "ਵਾਪਸ 42;".to_string();
                    for i in 0..100 {
                        body = format!(
                            "ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(1) {{ ਸਫਲ(x{i}) => {{ {body} }} ਅਸਫਲ(e{i}) => {{ ਵਾਪਸ e{i}; }} ਕੁਝਨਹੀਂ => {{ ਵਾਪਸ 0; }} }}"
                        );
                    }
                    format!(
                        "ਚੋਣ ਨਤੀਜਾ {{ ਸਫਲ(ਪੂਰਨ੩੨), ਅਸਫਲ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }}\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ {body} }}\n"
                    )
                },
                "match nest 100 ok",
                true,
            ),
            (
                "ਚੋਣ ਚ { ਕ, ਖ }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਮਿਲਾਨ ਚ::ਕ { ਕ => { ਵਾਪਸ 42; } ਖ => { ਵਾਪਸ 0; } } }\n".to_string(),
                "match unit-direct reject",
                false,
            ),
            (
                "ਚੋਣ ਚੋਣਵਾਂ<T> { ਕੁਝ(T), ਕੁਝਨਹੀਂ }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਮਿਲਾਨ ਚੋਣਵਾਂ<ਪੂਰਨ੩੨>::ਕੁਝਨਹੀਂ { ਕੁਝ(x) => { ਵਾਪਸ x; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 42; } } }\n".to_string(),
                "match generic-unit ok",
                true,
            ),
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code() == Some(42), ok, "{label}");
        }
        // E168 array/storage size cap: storage size
        // exact i32 max + 0x/0b size emit ok (pehlan
        // 9-digit katauti ate radix reject si stage0 de
        // khilaf); size-over ate kul-cells-over reject
        // stage0 barabar; 1.2MB Punjabi string emit ok
        // (source buffer 1MiB -> 4MiB).
        for (src, label, ok) in [
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੩੨; 2147483647];\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n".to_string(),
                "sizecap max ok",
                true,
            ),
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੩੨; 0x10000];\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਖ[65535]=42; ਵਾਪਸ ਖ[65535]; }\n".to_string(),
                "sizecap hex ok",
                true,
            ),
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੩੨; 2147483648];\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n".to_string(),
                "sizecap over reject",
                false,
            ),
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੩੨; 1073741824];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗ: [ਪੂਰਨ੩੨; 1073741824];\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n".to_string(),
                "sizecap kul-over reject",
                false,
            ),
            (
                format!(
                    "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਰੱਖ s = \"{}\"; ਜੇ ਲੰਬਾਈ(s) == 1200000 {{ ਵਾਪਸ 42; }} ਵਾਪਸ 1; }}\n",
                    "ਪ".repeat(400000)
                ),
                "sizecap waddi string ok",
                true,
            ),
            // E169 source buffer 4MiB -> 16MiB: 8MiB
            // comment emit ok (pehlan reject si stage0
            // de khilaf); 17MiB ton uppar reject barkarar.
            (
                format!(
                    "//{}\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ 42; }}\n",
                    "a".repeat(8000000)
                ),
                "sourcebuf 8mb comment ok",
                true,
            ),
            (
                format!(
                    "//{}\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ 42; }}\n",
                    "a".repeat(17000000)
                ),
                "sourcebuf 17mb reject",
                false,
            ),
        ] {
            fs::write(&input, src).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code() == Some(42), ok, "{label}");
            if label == "sizecap max ok" {
                assert!(
                    String::from_utf8_lossy(&emitted.stdout)
                        .contains("[2147483647 x i32]"),
                    "sizecap max exact global"
                );
            }
        }
        // E172 error output: reject te emitter pehlan
        // chup si (stderr 0B, partial IR); hun rc1 naal
        // stdout akheer generic Punjabi error comment
        // line aundi hai. Valid emit vich error line
        // bilkul nahi (IR saaf barkarar).
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅਣਜਾਣ; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(1), "error output rc");
        assert!(
            String::from_utf8_lossy(&emitted.stdout).contains("; ਗ਼ਲਤੀ:"),
            "error output generic line"
        );
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "error output valid rc");
        assert!(
            !String::from_utf8_lossy(&emitted.stdout).contains("ਗ਼ਲਤੀ"),
            "error output valid IR saaf"
        );
        // E173 CLI arg: --help/-h/--version pehli
        // ਦਲੀਲ te rc0 usage/version (pehlan file samajh
        // ke rc1 si); duplicate --entry ate pehli file
        // ton baad unknown dash flag rc1 reject.
        for (args, rc, needle) in [
            (vec!["--help"], 0, "ਵਰਤੋਂ: emitter"),
            (vec!["-h"], 0, "ਵਰਤੋਂ: emitter"),
            (vec!["--version"], 0, "nirmal-emitter"),
        ] {
            let emitted = Command::new(&emitter).args(&args).output().unwrap();
            assert_eq!(emitted.status.code(), Some(rc), "cli {args:?} rc");
            assert!(
                String::from_utf8_lossy(&emitted.stdout).contains(needle),
                "cli {args:?} output"
            );
        }
        fs::write(
            &input,
            "ਕੰਮ ਹੋਰ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 7; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        for args in [
            vec!["--entry", "ਹੋਰ", "--entry", "ਮੁੱਖ"],
            vec!["--bogus"],
            vec!["-o", "out.ll"],
        ] {
            let emitted = Command::new(&emitter)
                .arg(&input)
                .args(&args)
                .output()
                .unwrap();
            assert_eq!(
                emitted.status.code(),
                Some(1),
                "cli reject {args:?} rc"
            );
        }
        // E174 float flag: --fma-contract a*b+c llvm.fma
        // (f64+f32), --float-reassoc fadd/fmul reassoc,
        // default saaf, duplicate flag rc1 reject.
        fs::write(
            &input,
            "ਕੰਮ ਕੰਮ੧(x: ਦਸ਼ਮਲਵ੬੪, y: ਦਸ਼ਮਲਵ੬੪, z: ਦਸ਼ਮਲਵ੬੪) -> ਦਸ਼ਮਲਵ੬੪ { ਵਾਪਸ x * y + z; }\n\
             ਕੰਮ ਕੰਮ੩(x: ਦਸ਼ਮਲਵ੩੨, y: ਦਸ਼ਮਲਵ੩੨) -> ਦਸ਼ਮਲਵ੩੨ { ਵਾਪਸ x * y + x; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ r = ਕੰਮ੧(2.0, 3.0, 4.0); ਰੱਖ u: ਦਸ਼ਮਲਵ੩੨ = 1.5; ਰੱਖ v = ਕੰਮ੩(u, u); ਜੇ r == 10.0 && v > 3.7 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        for (args, rc, needle, absent) in [
            (vec![], 42, "fmul", "llvm.fma"),
            (vec!["--fma-contract"], 42, "llvm.fma.f64", "reassoc"),
            (vec!["--float-reassoc"], 42, "reassoc", "llvm.fma"),
            (
                vec!["--fma-contract", "--fma-contract"],
                1,
                "",
                "llvm.fma.f64",
            ),
        ] {
            let emitted = Command::new(&emitter)
                .arg(&input)
                .args(&args)
                .output()
                .unwrap();
            assert_eq!(
                emitted.status.code(),
                Some(rc),
                "floatflag {args:?} rc"
            );
            let ir = String::from_utf8_lossy(&emitted.stdout);
            if !needle.is_empty() {
                assert!(ir.contains(needle), "floatflag {args:?} needle");
            }
            assert!(!ir.contains(absent), "floatflag {args:?} absent");
            if args == ["--fma-contract"] {
                assert!(ir.contains("llvm.fma.f32"), "floatflag f32");
            }
        }
        // i64/u64 literals E56: full-range context literals with
        // lexicographic bound check in the self-hosted emitter.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਰੱਖ x: ਪੂਰਨ੬੪ = 9223372036854775807; \
             ਰੱਖ y: ਕੁਦਰਤੀ੬੪ = 18446744073709551615; \
             ਜੇ x > 9223372036854775806 && y > 18446744073709551614 \
             { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "big literal emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "big literal run");
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਪੂਰਨ੬੪ = 9223372036854775808; ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(1), "i64 literal overflow");
        // Storage element types E57: typed storage globals in the
        // self-hosted emitter (stage0 still restricts storage to
        // ਪੂਰਨ੩੨ elements; emitter is ahead here, documented).
        fs::write(
            &input,
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਵੱਡਾ: [ਪੂਰਨ੬੪; 2];\n\
             ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਛੋਟਾ: [ਕੁਦਰਤੀ੮; 4];\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵੱਡਾ[0] = 9223372036854775807; \
             ਛੋਟਾ[1] = 200; \
             ਜੇ ਵੱਡਾ[0] > 9223372036854775806 && ਛੋਟਾ[1] == 200 \
             { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "storage type emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "storage type run");
        // Destructor parity E58: ਸਫਾਈ runs exactly once per live
        // owner (scope exit reverse, early return, move,
        // overwrite, break, parameter) in the self-hosted
        // emitter; stage0 drop fixture exits 42 too.
        fs::write(
            &input,
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; 8];\n\
             ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; 1];\n\
             ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\n\
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { \
             ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n\
             ਕੰਮ ਛੇਤੀ() -> ਪੂਰਨ੩੨ { ਰੱਖ c = ਸਾਧਨ { ਮੁੱਲ: 3 }; \
             ਜੇ ਸੱਚ { ਵਾਪਸ 0; } ਵਾਪਸ 1; }\n\
             ਕੰਮ ਖਾਓ(h: ਸਾਧਨ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ h.ਮੁੱਲ; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਜੇ ਸੱਚ { ਰੱਖ a = ਸਾਧਨ { ਮੁੱਲ: 1 }; \
             ਰੱਖ b = ਸਾਧਨ { ਮੁੱਲ: 2 }; } \
             ਜੇ ਛੇਤੀ() != 0 { ਵਾਪਸ 1; } \
             ਜੇ ਸੱਚ { ਰੱਖ d = ਸਾਧਨ { ਮੁੱਲ: 4 }; ਰੱਖ e = d; } \
             ਜੇ ਸੱਚ { ਬਦਲ f = ਸਾਧਨ { ਮੁੱਲ: 5 }; \
             f = ਸਾਧਨ { ਮੁੱਲ: 6 }; } \
             ਜਦਤੱਕ ਸੱਚ { ਰੱਖ g = ਸਾਧਨ { ਮੁੱਲ: 7 }; ਰੋਕ; } \
             ਜੇ ਖਾਓ(ਸਾਧਨ { ਮੁੱਲ: 8 }) != 8 { ਵਾਪਸ 2; } \
             ਜੇ ਗਿਣਤੀ[0] != 8 { ਵਾਪਸ 3; } \
             ਜੇ ਲਾਗ[0] != 2 || ਲਾਗ[1] != 1 || ਲਾਗ[2] != 3 \
             || ਲਾਗ[3] != 4 { ਵਾਪਸ 4; } \
             ਜੇ ਲਾਗ[4] != 5 || ਲਾਗ[5] != 6 || ਲਾਗ[6] != 7 \
             || ਲਾਗ[7] != 8 { ਵਾਪਸ 5; } ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "drop emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "drop run");
        // Function-pointer parity E59: ਕੰਮਪਤਾ exact signature,
        // indirect call, pass as argument in the self-hosted
        // emitter; stage0 fnptr fixture exits 42 too.
        fs::write(
            &input,
            "ਕੰਮ ਦੁੱਗਣਾ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x * 2; }\n\
             ਕੰਮ ਲਾਗੂ(f: ਕੰਮਪਤਾ(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨, x: ਪੂਰਨ੩੨) \
             -> ਪੂਰਨ੩੨ { ਵਾਪਸ f(x); }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਰੱਖ g: ਕੰਮਪਤਾ(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਦੁੱਗਣਾ; \
             ਵਾਪਸ ਲਾਗੂ(g, 21); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "fnptr emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "fnptr run");
        // C-layout parity E60: ਸੀਬਣਤਰ/ਸੀਢਾਂਚਾ + ਆਕਾਰ/ਮਾਪ/ਸਥਿਤੀ/ਥਾਂ
        // queries in the self-hosted emitter; stage0 exits 42.
        fs::write(
            &input,
            "ਸੀਬਣਤਰ ਰਿਕਾਰਡ { a: ਕੁਦਰਤੀ੮, b: ਪੂਰਨ੬੪, c: ਕੁਦਰਤੀ੮, \
             d: ਦਸ਼ਮਲਵ੬੪, e: ਤਰਕ }\n\
             ਸੀਢਾਂਚਾ ਜੋੜੀ { x: ਪੂਰਨ੮, y: ਪੂਰਨ੩੨ }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਜੇ ਆਕਾਰ(ਰਿਕਾਰਡ) == 40 && ਸਥਿਤੀ(ਰਿਕਾਰਡ, a) == 0 \
             && ਸਥਿਤੀ(ਰਿਕਾਰਡ, b) == 8 && ਸਥਿਤੀ(ਰਿਕਾਰਡ, c) == 16 \
             && ਸਥਿਤੀ(ਰਿਕਾਰਡ, d) == 24 && ਸਥਿਤੀ(ਰਿਕਾਰਡ, e) == 32 \
             && ਮਾਪ(ਜੋੜੀ) == 8 && ਥਾਂ(ਜੋੜੀ, y) == 4 { ਵਾਪਸ 42; } \
             ਵਾਪਸ 1; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "c-layout emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "c-layout run");
        // Interrupt ABI parity E61: ਰੁਕਾਵਟ/ਵਿਘਨ x86_intrcc in the
        // self-hosted emitter; stage0 interrupt fixture = 42.
        fs::write(
            &input,
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ ਨਿਸ਼ਾਨ: ਪੂਰਨ੩੨ = 1; }\n\
             ਵਿਘਨ ਕੰਮ ਕੁੰਜੀ() { }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "interrupt emit");
        assert_eq!(
            String::from_utf8_lossy(&emitted.stdout)
                .matches("x86_intrcc")
                .count(),
            2,
            "interrupt cc count"
        );
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "interrupt run");
        // DMA ownership parity E62: ਡੀਐਮਏ<T> move-only token,
        // ਡੀਐਮਏਸੌਂਪੋ/ਡੀਐਮਏਮੁਕੰਮਲ in the self-hosted emitter;
        // stage0 dma fixture exits 42 too.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 41; \
             ਰੱਖ t: ਡੀਐਮਏ<ਪੂਰਨ੩੨> = ਡੀਐਮਏਸੌਂਪੋ(&ਬਦਲ x); \
             ਜੇ ਸੱਚ { ਰੱਖ back = ਡੀਐਮਏਮੁਕੰਮਲ(t); \
             *back = *back + 1; } ਵਾਪਸ x; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "dma emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "dma run");
        // Separate compilation E63: ਬਾਹਰੀ interface declaration,
        // ਜਨਤਕ definition in another emitter-compiled module,
        // linked together; exit 42.
        fs::write(
            &input,
            "ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਗਣਿਤ;\n\
             ਬਾਹਰੀ ਕੰਮ ਗਣਿਤ::ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨;\n\
             ਜਨਤਕ ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 22); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "separate emit");
        fs::write(&ll, &emitted.stdout).unwrap();
        let math_input = dir.0.join("math.nirmal");
        let math_ll = dir.0.join("math.ll");
        fs::write(
            &math_input,
            "ਮੋਡੀਊਲ ਗਣਿਤ;\n\
             ਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਬ; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&math_input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "math emit");
        fs::write(&math_ll, &emitted.stdout).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&math_ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "separate run");
        // Min/max parity E66 (C06): branchless llvm.smin/smax/
        // umin/umax native width, float IEEE minimum/maximum,
        // aliases, user-declared function wins; exit 42, and
        // wrong arity / type mismatch rejected (exit 1).
        fs::write(
            &input,
            "ਕੰਮ ਛੋਟਾ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a + b; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ ਛੋਟਾ(20, 22) != 42 { ਵਾਪਸ 1; } \
             ਬਦਲ ਬ: ਕੁਦਰਤੀ੮ = 200; ਜੇ ਘੱਟੋਘੱਟ(ਬ, 255) != 200 { ਵਾਪਸ 2; } \
             ਜੇ ਵੱਡਾ(0 - 5, 2) != 2 { ਵਾਪਸ 3; } \
             ਬਦਲ ਫ: ਦਸ਼ਮਲਵ੩੨ = 1.5; ਜੇ ਵੱਧੋਵੱਧ(ਫ, 2.5) != 2.5 { ਵਾਪਸ 4; } \
             ਬਦਲ c: ਪੂਰਨ੮ = ਘੱਟੋਘੱਟ(100, 42); ਜੇ c != 42 { ਵਾਪਸ 5; } \
             ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "minmax emit");
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert!(ir.contains("call i8 @llvm.umin.i8"), "{ir}");
        assert!(ir.contains("call i32 @llvm.smax.i32"), "{ir}");
        assert!(ir.contains("call float @llvm.maximum.f32"), "{ir}");
        assert!(ir.contains("call i8 @llvm.smin.i8"), "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "minmax run");
        for bad in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਘੱਟੋਘੱਟ(1); }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਘੱਟੋਘੱਟ(1, 2, 3); }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਬ: ਕੁਦਰਤੀ੮ = 3; ਵਾਪਸ ਘੱਟੋਘੱਟ(ਬ, 1.5); }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "minmax reject: {bad}");
        }
        // FMA parity E67 (C06): explicit llvm.fma.f64, aliases
        // ਗੁਣਾਜੋੜ/ਗੁਣਾਜੋੜੋ, user-declared function wins; exit 42,
        // wrong arity / non-f64 argument rejected (exit 1).
        fs::write(
            &input,
            "ਕੰਮ ਗੁਣਾਜੋੜੋ(a: ਦਸ਼ਮਲਵ੬੪, b: ਦਸ਼ਮਲਵ੬੪, c: ਦਸ਼ਮਲਵ੬੪) -> ਦਸ਼ਮਲਵ੬੪ { ਵਾਪਸ a + b + c; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ ਫਮਾ(2.0, 3.0, 36.0) != 42.0 { ਵਾਪਸ 1; } \
             ਜੇ ਗੁਣਾਜੋੜ(1.5, 2.0, 39.0) != 42.0 { ਵਾਪਸ 2; } \
             ਜੇ ਗੁਣਾਜੋੜੋ(20.0, 20.0, 2.0) != 42.0 { ਵਾਪਸ 3; } \
             ਬਦਲ ਫ: ਦਸ਼ਮਲਵ੬੪ = 0.5; ਜੇ ਫਮਾ(ਫ, 4.0, 40.0) != 42.0 { ਵਾਪਸ 4; } \
             ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "fma emit");
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert_eq!(ir.matches("call double @llvm.fma.f64").count(), 3, "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "fma run");
        for bad in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਦਸ਼ਮਲਵ੬੪ = ਫਮਾ(1.0, 2.0); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਦਸ਼ਮਲਵ੬੪ = ਫਮਾ(1.0, 2.0, 3.0, 4.0); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਬ: ਪੂਰਨ੩੨ = 3; ਬਦਲ x: ਦਸ਼ਮਲਵ੬੪ = ਫਮਾ(ਬ, 2.0, 3.0); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਫ: ਦਸ਼ਮਲਵ੩੨ = 1.5; ਬਦਲ x: ਦਸ਼ਮਲਵ੬੪ = ਫਮਾ(ਫ, 2.0, 3.0); ਵਾਪਸ 42; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "fma reject: {bad}");
        }
        // Atomic store + fence parity E68 (C06): ਪਰਮਾਣੂਲਿਖੋ
        // store atomic, ਅੜਿੱਕਾ/ਰੁਕਾਵਟ seq_cst fence inside
        // ਅਸੁਰੱਖਿਅਤ, order aliases + validity (load cannot
        // release, store cannot acquire); exit 42.
        fs::write(
            &input,
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; 4];\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਪਰਮਾਣੂਲਿਖੋ(ਗਿਣਤੀ[1], 40, ਰਿਹਾਈ); \
             ਅਸੁਰੱਖਿਅਤ { ਅੜਿੱਕਾ(); ਰੁਕਾਵਟ(); } \
             ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਗਿਣਤੀ[1], ਗ੍ਰਹਿਣ) != 40 { ਵਾਪਸ 1; } \
             ਜੇ ਪਰਮਾਣੂਵਧਾਓ(ਗਿਣਤੀ[1], 2, ਗ੍ਰਹਿਣਛੱਡ) != 40 { ਵਾਪਸ 2; } \
             ਪਰਮਾਣੂਲਿਖ(ਗਿਣਤੀ[2], 7, ਢਿੱਲਾ); \
             ਜੇ ਪਰਮਾਣੂਪੜ੍ਹ(ਗਿਣਤੀ[2], ਪੱਕਾ) != 7 { ਵਾਪਸ 3; } \
             ਵਾਪਸ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਗਿਣਤੀ[1], ਕ੍ਰਮਬੱਧ); }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "atomic store emit");
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert_eq!(ir.matches("store atomic").count(), 2, "{ir}");
        assert_eq!(ir.matches("fence seq_cst").count(), 2, "{ir}");
        assert!(ir.contains("release"), "{ir}");
        assert!(ir.contains("acq_rel"), "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "atomic store run");
        for bad in [
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗ: [ਪੂਰਨ੩੨; 1];\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਪਰਮਾਣੂਲਿਖੋ(ਗ[0], 1, ਗ੍ਰਹਿਣ); ਵਾਪਸ 42; }\n",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗ: [ਪੂਰਨ੩੨; 1];\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਗ[0], ਰਿਹਾਈ); }\n",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗ: [ਪੂਰਨ੩੨; 1];\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਪਰਮਾਣੂਲਿਖੋ(ਗ[0], 1, ਅਣਜਾਣ); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਅੜਿੱਕਾ(); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { ਅੜਿੱਕਾ(1); } ਵਾਪਸ 42; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "atomic reject: {bad}");
        }
        // File-write + char-count parity E70 (C06):
        // ਫਾਈਲਲਿਖੋ/ਫਾਈਲਲਿਖ(path, text) -> bytes or -1 via
        // @nirmal_write_file, ਅੱਖਰਗਿਣਤੀ codepoint count via
        // internal @h0 (text_chars); exit 42, wrong arity/type
        // rejected (exit 1).
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਜੇ ਫਾਈਲਲਿਖੋ(\"c06-e69-out.txt\", \"ਪੰਜਾਬੀ\\n\") != ਲੰਬਾਈ(\"ਪੰਜਾਬੀ\\n\") { ਵਾਪਸ 1; } \
             ਜੇ ਲੰਬਾਈ(ਫਾਈਲਪੜ੍ਹੋ(\"c06-e69-out.txt\")) != ਲੰਬਾਈ(\"ਪੰਜਾਬੀ\\n\") { ਵਾਪਸ 2; } \
             ਜੇ ਫਾਈਲਲਿਖ(\"no-dir/x.txt\", \"x\") != -1 { ਵਾਪਸ 3; } \
             ਜੇ ਫਾਈਲਲਿਖੋ(\"c06-e69-out.txt\", \"\") != 0 { ਵਾਪਸ 4; } \
             ਜੇ ਅੱਖਰਗਿਣਤੀ(\"abcਪੰਜਾਬੀ\") != 9 { ਵਾਪਸ 5; } \
             ਜੇ ਅੱਖਰਾਂਦੀਗਿਣਤੀ(\"\") != 0 { ਵਾਪਸ 6; } \
             ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "filewrite emit");
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert_eq!(ir.matches("call i32 @nirmal_write_file").count(), 3, "{ir}");
        assert_eq!(ir.matches("call i32 @h0").count(), 2, "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "filewrite run");
        for bad in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਫਾਈਲਲਿਖੋ(\"x\"); }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਫਾਈਲਲਿਖੋ(1, \"x\"); }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਫਾਈਲਲਿਖੋ(\"x\", 2); }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅੱਖਰਗਿਣਤੀ(1); }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅੱਖਰਗਿਣਤੀ(\"a\", \"b\"); }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "filewrite reject: {bad}");
        }
        // File-append parity E109 (N1): ਫਾਈਲਜੋੜੋ/ਫਾਈਲਜੋੜ
        // (path, text) -> bytes or -1 via
        // @nirmal_append_file; create + append + empty,
        // bad-dir -1, exit 42, wrong arity/type exit 1.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਜੇ ਫਾਈਲਜੋੜੋ(\"n1-e109-out.txt\", \"ਪਹਿਲਾ\\n\") < 0 { ਵਾਪਸ 1; } \
             ਜੇ ਫਾਈਲਜੋੜ(\"n1-e109-out.txt\", \"ਦੂਜਾ\\n\") < 0 { ਵਾਪਸ 2; } \
             ਜੇ ਫਾਈਲਪੜ੍ਹੋ(\"n1-e109-out.txt\") != \"ਪਹਿਲਾ\\nਦੂਜਾ\\n\" { ਵਾਪਸ 3; } \
             ਜੇ ਫਾਈਲਜੋੜੋ(\"n1-e109-out.txt\", \"\") != 0 { ਵਾਪਸ 4; } \
             ਜੇ ਫਾਈਲਜੋੜੋ(\"no-dir/x.txt\", \"x\") != -1 { ਵਾਪਸ 5; } \
             ਵਾਪਸ 42; }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "fileappend emit");
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert_eq!(ir.matches("call i32 @nirmal_append_file").count(), 4, "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "fileappend run");
        for bad in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਫਾਈਲਜੋੜੋ(\"x\"); }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਫਾਈਲਜੋੜੋ(1, \"x\"); }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਫਾਈਲਜੋੜ(\"x\", 2); }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "fileappend reject: {bad}");
        }
        // Atomic raw-pointer operand parity E72 (C06):
        // ਪਰਮਾਣੂਪੜ੍ਹੋ/ਲਿਖੋ/ਵਧਾਓ on *T / *ਬਦਲ T inside
        // ਅਸੁਰੱਖਿਅਤ, integer width + natural alignment,
        // store/add need *ਬਦਲ, order validity stage0
        // v0.6-09/10/11; stage0 barabar exit 42.
        fs::write(
            &input,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n \
                 ਬਦਲ x = 40;\n \
                 ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x;\n \
                 ਰੱਖ y = 42;\n \
                 ਰੱਖ q: *ਪੂਰਨ੩੨ = &y;\n \
                 ਬਦਲ z: ਪੂਰਨ੬੪ = 40;\n \
                 ਰੱਖ r: *ਬਦਲ ਪੂਰਨ੬੪ = &ਬਦਲ z;\n \
                 ਅਸੁਰੱਖਿਅਤ {\n \
                     ਪਰਮਾਣੂਲਿਖੋ(p, 41, ਰਿਹਾਈ);\n \
                     ਜੇ ਪਰਮਾਣੂਵਧਾਓ(p, 1, ਗ੍ਰਹਿਣਛੱਡ) != 41 { ਵਾਪਸ 1; }\n \
                     ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(q, ਗ੍ਰਹਿਣ) != 42 { ਵਾਪਸ 2; }\n \
                     ਪਰਮਾਣੂਲਿਖ(r, 42, ਕ੍ਰਮਬੱਧ);\n \
                     ਜੇ ਪਰਮਾਣੂਪੜ੍ਹ(r, ਪੱਕਾ) != 42 { ਵਾਪਸ 3; }\n \
                     ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਢਿੱਲਾ) != 42 { ਵਾਪਸ 4; }\n \
                 }\n \
                 ਵਾਪਸ x;\n \
             }\n",
        )
        .unwrap();
        let emitted = Command::new(&emitter).arg(&input).output().unwrap();
        assert_eq!(emitted.status.code(), Some(42), "atomic raw emit");
        let ir = String::from_utf8(emitted.stdout).unwrap();
        assert_eq!(ir.matches("store atomic").count(), 2, "{ir}");
        assert_eq!(ir.matches("load atomic").count(), 3, "{ir}");
        assert_eq!(ir.matches("atomicrmw add").count(), 1, "{ir}");
        assert!(ir.contains("align 8"), "{ir}");
        fs::write(&ll, &ir).unwrap();
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&built),
        );
        assert_eq!(run(&built).code(), Some(42), "atomic raw run");
        for bad in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਪਰਮਾਣੂਲਿਖੋ(p, 2, ਕ੍ਰਮਬੱਧ); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ y = 1; ਰੱਖ q: *ਪੂਰਨ੩੨ = &y; ਅਸੁਰੱਖਿਅਤ { ਪਰਮਾਣੂਲਿਖੋ(q, 2, ਕ੍ਰਮਬੱਧ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ y = 1; ਰੱਖ q: *ਪੂਰਨ੩੨ = &y; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਵਧਾਓ(q, 2, ਕ੍ਰਮਬੱਧ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ y = 1; ਰੱਖ q: *ਪੂਰਨ੩੨ = &y; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਬਦਲੋ(q, 2, ਕ੍ਰਮਬੱਧ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਰੱਖ v = ਪਰਮਾਣੂਬਦਲੋ(p, 2, ਕ੍ਰਮਬੱਧ); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਬਦਲੋ(p, 2, ਅਣਜਾਣ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ y = 1; ਰੱਖ q: *ਪੂਰਨ੩੨ = &y; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਘਟਾਓ(q, 2, ਕ੍ਰਮਬੱਧ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਰੱਖ v = ਪਰਮਾਣੂਬਿੱਟਜਾਂ(p, 2, ਕ੍ਰਮਬੱਧ); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਬਿੱਟਵੱਖ(p, 2, ਅਣਜਾਣ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ y = 1; ਰੱਖ q: *ਪੂਰਨ੩੨ = &y; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਤੁਲਨਾਬਦਲੋ(q, 1, 2, ਕ੍ਰਮਬੱਧ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਰੱਖ v = ਪਰਮਾਣੂਤੁਲਨਾਬਦਲੋ(p, 1, 2, ਕ੍ਰਮਬੱਧ); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਤੁਲਨਾਬਦਲੋ(p, 1, 2, ਅਣਜਾਣ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਤੁਲਨਾਬਦਲੋ(p, 1, ਕ੍ਰਮਬੱਧ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ y = 1; ਰੱਖ q: *ਪੂਰਨ੩੨ = &y; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਕਮਜ਼ੋਰਤੁਲਨਾਬਦਲੋ(q, 1, 2, ਕ੍ਰਮਬੱਧ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਰੱਖ v = ਪਰਮਾਣੂਕਮਜ਼ੋਰਤੁਲਨਾਬਦਲੋ(p, 1, 2, ਕ੍ਰਮਬੱਧ); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਕਮਜ਼ੋਰਤੁਲਨਾਬਦਲੋ(p, 1, 2, ਅਣਜਾਣ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਕਮਜ਼ੋਰਤੁਲਨਾਬਦਲੋ(p, 1, ਕ੍ਰਮਬੱਧ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ y = 1; ਰੱਖ q: *ਪੂਰਨ੩੨ = &y; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਘੱਟੋਘੱਟ(q, 2, ਕ੍ਰਮਬੱਧ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਰੱਖ v = ਪਰਮਾਣੂਵੱਧੋਵੱਧ(p, 2, ਕ੍ਰਮਬੱਧ); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਘੱਟੋਘੱਟ(p, 2, ਅਣਜਾਣ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ y = 1; ਰੱਖ q: *ਪੂਰਨ੩੨ = &y; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਬਿੱਟਨਾਂ(q, 2, ਕ੍ਰਮਬੱਧ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਰੱਖ v = ਪਰਮਾਣੂਬਿੱਟਨਾਂ(p, 2, ਕ੍ਰਮਬੱਧ); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਬਿੱਟਨਾਂ(p, 2, ਅਣਜਾਣ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਰਿਹਾਈ); } }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਪਰਮਾਣੂਲਿਖੋ(p, 2, ਗ੍ਰਹਿਣ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ f: ਦਸ਼ਮਲਵ੬੪ = 1.5; ਰੱਖ p: *ਬਦਲ ਦਸ਼ਮਲਵ੬੪ = &ਬਦਲ f; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਕ੍ਰਮਬੱਧ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਪਰਮਾਣੂਪੜ੍ਹੋ(42, ਕ੍ਰਮਬੱਧ); } }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਅਣਜਾਣ); } }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ y = 1; ਰੱਖ q: &ਪੂਰਨ੩੨ = &y; ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਪਰਮਾਣੂਪੜ੍ਹੋ(q, ਕ੍ਰਮਬੱਧ); } }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "atomic raw reject: {bad}");
        }
        // E92 differential known-gaps closed: alloc/quota,
        // partition+prefetch, volatile, register, reborrow,
        // char literal/type, mixed-digit reject, float-literal
        // width flexibility. Fixtures emit+run 42 via stage1;
        // KNOWN_GAPS in differential.py is now empty.
        // v0.12-22 owned-capture spawn (value-spawn),
        // v0.12-27 two-capture pair-spawn, v0.12-32
        // three/four-capture box-spawn and v0.12-37
        // owned-text text-spawn emitter parity join
        // the same list.
        for fixture in [
            "alloc", "quota", "partition", "hardware", "sync", "exchange", "atomic-rmw",
            "atomic-cas", "atomic-minmax", "atomic-weak-cas", "atomic-nand", "ordered-fence", "spin-hint",
            "register", "reborrow", "float", "value-spawn", "pair-spawn", "box-spawn", "text-spawn",
        ] {
            let src = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(format!("{fixture}.nirmal"));
            let emitted = Command::new(&emitter).arg(&src).output().unwrap();
            assert_eq!(emitted.status.code(), Some(42), "E92 emit {fixture}");
            fs::write(&ll, &emitted.stdout).unwrap();
            success(
                Command::new("clang")
                    .arg("-O2")
                    .arg("-pthread")
                    .arg(&ll)
                    .arg(&host_io)
                    .arg("-I")
                    .arg(&include)
                    .arg("-o")
                    .arg(&built),
            );
            assert_eq!(run(&built).code(), Some(42), "E92 run {fixture}");
        }
        for bad in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 4੨; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਘੁੰਮਸੰਕੇਤ(1); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ c: ਅੱਖਰ = '\\u{D800}'; ਵਾਪਸ 42; }\n",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 4096];\nਕੰਮ ਭਰੋ(ਹਿੱਸਾ: ਪੂਰਨ੩੨) { ਟਾਇਲ[(ਹਿੱਸਾ << 10) + (0 & 1023)] = 1; }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਵੰਡਚਲਾਓ(ਭਰੋ, 1); ਰੱਖ b = ਵੰਡਚਲਾਓ(ਭਰੋ, 1); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ r = ਰਜਿਸਟਰਪੜ੍ਹੋ(\"rsp\"); ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ p: *ਪੂਰਨ੩੨ = &x; ਅਸੁਰੱਖਿਅਤ { ਅਸਥਿਰਲਿਖੋ(p, 2); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { ਅੜਿੱਕਾ(ਢਿੱਲਾ); } ਵਾਪਸ 42; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਅੜਿੱਕਾ(ਗ੍ਰਹਿਣ); ਵਾਪਸ 42; }\n",
            // v0.12-27 pair-spawn emitter rejects, stage0
            // barabar: arity both ways, one-param worker,
            // text second capture.
            "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) { }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1); ਵਾਪਸ 42; }\n",
            "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) { }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2, 3); ਵਾਪਸ 42; }\n",
            "ਕੰਮ w(a: ਪੂਰਨ੩੨) { }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42; }\n",
            "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) { }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਮੁੱਲਚਲਾਓ੨(w, 1, \"x\"); ਵਾਪਸ 42; }\n",
            // v0.12-32 box-spawn emitter rejects, stage0
            // barabar: arity both ways, wrong-param
            // worker, text capture either width.
            "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) { }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2); ਵਾਪਸ 42; }\n",
            "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) { }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3, 4); ਵਾਪਸ 42; }\n",
            "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) { }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); ਵਾਪਸ 42; }\n",
            "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) { }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੪(w, 1, 2, 3); ਵਾਪਸ 42; }\n",
            "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) { }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਮੁੱਲਚਲਾਓ੪(w, 1, 2, 3, \"x\"); ਵਾਪਸ 42; }\n",
            // v0.12-37 text-spawn emitter rejects, stage0
            // barabar: arity both ways, i32/text-result
            // worker, non-text capture, plain storage
            // write in the worker (threaded rule).
            "ਕੰਮ w(s: ਲਿਖਤ) { }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w); ਵਾਪਸ 42; }\n",
            "ਕੰਮ w(s: ਲਿਖਤ) { }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\", \"y\"); ਵਾਪਸ 42; }\n",
            "ਕੰਮ w(v: ਪੂਰਨ੩੨) { }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ 42; }\n",
            "ਕੰਮ w(s: ਲਿਖਤ) -> ਲਿਖਤ { ਵਾਪਸ s; }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਮੁੱਲਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ 42; }\n",
            "ਕੰਮ w(s: ਲਿਖਤ) { }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਮੁੱਲਚਲਾਓਲਿਖਤ(w, 1); ਵਾਪਸ 42; }\n",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਲਿਖਤ; 1];\nਕੰਮ w(s: ਲਿਖਤ) { a[0] = s; }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { ਅੜਿੱਕਾ(ਅਣਜਾਣ); } ਵਾਪਸ 42; }\n",
        ] {
            fs::write(&input, bad).unwrap();
            let emitted = Command::new(&emitter).arg(&input).output().unwrap();
            assert_eq!(emitted.status.code(), Some(1), "E92 reject: {bad}");
        }
        // Bootstrap proof E45: stage1 emitter (built by stage0
        // Rust compiler) compiles its own source; clang+host_io
        // builds stage2; stage2 emits byte-identical IR for the
        // same source. Subset sach: the self-hosted compiler
        // covers the language subset its own source uses, not
        // yet full stage0 feature parity.
        let emitter_source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("selfhost")
            .join("emitter.nirmal");
        let stage1_ir = Command::new(&emitter)
            .arg(&emitter_source)
            .output()
            .unwrap();
        assert_eq!(stage1_ir.status.code(), Some(42), "stage1 self emit");
        fs::write(&ll, &stage1_ir.stdout).unwrap();
        let stage2 = dir.0.join("emitter-stage2");
        success(
            Command::new("clang")
                .arg("-O2")
                .arg(&ll)
                .arg(&host_io)
                .arg("-I")
                .arg(&include)
                .arg("-o")
                .arg(&stage2),
        );
        let stage2_ir = Command::new(&stage2)
            .arg(&emitter_source)
            .output()
            .unwrap();
        assert_eq!(stage2_ir.status.code(), Some(42), "stage2 self emit");
        assert_eq!(
            stage1_ir.stdout, stage2_ir.stdout,
            "bootstrap IR byte-identical"
        );
    }

    #[test]
    fn sync_and_volatile_effects_same_at_both_opt_levels() {
        // v0.6-20 subset E111: seq_cst fetch-add, fence, acquire
        // load, read-back volatile writes, mock MMIO sequence and
        // release/acquire message passing give exit 42 at
        // -O0/-O2/-O3, repeatedly (thread scheduling varies).
        // Real device MMIO is not claimed; conformance stays partial.
        for opt in ["-O0", "-O2", "-O3"] {
            for fixture in ["sync.nirmal", "mmio-mock.nirmal", "sync-mp.nirmal", "exchange.nirmal", "atomic-rmw.nirmal", "atomic-cas.nirmal", "atomic-minmax.nirmal", "atomic-weak-cas.nirmal", "atomic-nand.nirmal", "ordered-fence.nirmal", "spin-hint.nirmal", "lock.nirmal"] {
                let dir = TempDir::new();
                let program = dir.0.join("sync");
                success(compiler("build", fixture).args([opt, "-o"]).arg(&program));
                for _ in 0..5 {
                    assert_eq!(run(&program).code(), Some(42), "{fixture} {opt}");
                }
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

    #[test]
    fn storage_effects_and_bounds_in_both_build_modes() {
        let dir = TempDir::new();
        for opt in ["-O0", "-O2"] {
            for entry in [
                "ਪਰਖ",
                "read_negative",
                "read_length",
                "write_negative",
                "write_length",
            ] {
                let program = dir.0.join(entry);
                success(
                    compiler("build", "storage.nirmal")
                        .args(["--single-core", "--entry", entry, opt, "-o"])
                        .arg(&program),
                );
                let status = run(&program);
                eprintln!("storage.nirmal {entry} {opt} => {status}");
                if entry == "ਪਰਖ" {
                    assert_eq!(status.code(), Some(42), "{entry} {opt}");
                } else {
                    assert_eq!(status.signal(), Some(4), "{entry} {opt} expected SIGILL");
                }
            }
        }
    }

    #[test]
    fn utf8_bytes_and_end_markers_at_both_optimization_levels() {
        let dir = TempDir::new();
        let object = dir.0.join("text.o");
        let caller = dir.0.join("caller.c");
        let program = dir.0.join("program");
        fs::write(
            &caller,
            r#"
#include <stdint.h>
extern int32_t nirmal_export_read(int32_t);
int main(int argc, char **argv) { int sel = argc > 1 ? argv[1][0] - 48 : 0;
    const unsigned char expected[] = "ਨਿਰਮਲ ੧\nਖ਼ ਖ਼ 😀 // /* \\ \" \t\r";
    for (unsigned i = 0; i < sizeof expected - 1; ++i)
        if (nirmal_export_read(i) != expected[i]) return 1;
    const int32_t invalid[] = {INT32_MIN, -1, sizeof expected - 1, sizeof expected, INT32_MAX};
    for (unsigned i = 0; i < sizeof invalid / sizeof *invalid; ++i)
        if (nirmal_export_read(invalid[i]) != -1) return 2;
    return 0;
}
"#,
        )
        .unwrap();
        for opt in ["-O0", "-O2"] {
            success(
                compiler("emit-obj", "text.nirmal")
                    .args(["--export", "ਪੜ੍ਹ=read", opt, "-o"])
                    .arg(&object),
            );
            assert!(success(Command::new("nm").arg("-u").arg(&object))
                .trim()
                .is_empty());
            success(
                Command::new("cc")
                    .arg("-no-pie")
                    .arg(&caller)
                    .arg(&object)
                    .arg("-o")
                    .arg(&program),
            );
            assert_eq!(run(&program).code(), Some(0), "{opt}");
        }
    }

    #[test]
    fn byte_indices_run_once_including_empty_text() {
        let dir = TempDir::new();
        let source = dir.0.join("index.nirmal");
        let program = dir.0.join("effect");
        fs::write(
            &source,
            r#"
ਅਸੁਰੱਖਿਅਤ ਬਦਲ count: [ਪੂਰਨ32; 1];
ਕੰਮ next() -> ਪੂਰਨ32 {
    count[0] = count[0] + 1;
    ਵਾਪਸ count[0];
}
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ32 {
    ਜੇ ਬਾਈਟ("", next()) != -1 || count[0] != 1 { ਵਾਪਸ 1; }
    ਜੇ ਬਾਈਟ("ਅ", next()) != 0x85 || count[0] != 2 { ਵਾਪਸ 2; }
    ਜੇ ਬਾਈਟ("ਅ", next()) != -1 || count[0] != 3 { ਵਾਪਸ 13; }
    ਜੇ ਸੱਚ || ਬਾਈਟ("ਅ", next()) == 1 { ਵਾਪਸ count[0]; }
    ਵਾਪਸ -1;
}
"#,
        )
        .unwrap();
        for opt in ["-O0", "-O2"] {
            success(
                Command::new(env!("CARGO_BIN_EXE_nirmal"))
                    .arg("build")
                    .arg(&source)
                    .args(["--single-core", opt, "-o"])
                    .arg(&program),
            );
            assert_eq!(run(&program).code(), Some(3), "{opt}");
        }
    }

    #[test]
    fn c_export_preserves_signed_values_and_source_order_independence() {
        let dir = TempDir::new();
        let input = dir.0.join("api.nirmal");
        let caller = dir.0.join("caller.c");
        fs::write(
            &caller,
            r#"
#include <stdint.h>
extern int32_t nirmal_export_boot_byte(int32_t);
int main(int argc, char **argv) { int sel = argc > 1 ? argv[1][0] - 48 : 0;
    const int32_t values[] = {INT32_MIN, -70000, -1, 0, 1, 70000, INT32_MAX};
    for (unsigned i = 0; i < sizeof values / sizeof *values; ++i) {
        if (nirmal_export_boot_byte(values[i]) != -1 - values[i]) return i + 1;
    }
    return 0;
}
"#,
        )
        .unwrap();

        // The decoy has the same signature, so picking by position would link but fail at runtime.
        let api = "ਕੰਮ ਸੁਨੇਹਾ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ -1 - ਅ; }";
        let decoy = "ਕੰਮ ਹੋਰ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ; }";
        for (id, pair) in [[api, decoy], [decoy, api]].iter().enumerate() {
            fs::write(&input, pair.join("\n")).unwrap();
            let object = dir.0.join(format!("api-{id}.o"));
            let program = dir.0.join(format!("caller-{id}"));
            success(
                Command::new(env!("CARGO_BIN_EXE_nirmal"))
                    .arg("emit-obj")
                    .arg(&input)
                    .args(["--export", "ਸੁਨੇਹਾ=boot_byte", "-o"])
                    .arg(&object)
                    .arg("-O2"),
            );
            let undefined = success(Command::new("nm").arg("-u").arg(&object));
            assert!(undefined.trim().is_empty(), "{undefined}");
            let symbols = success(
                Command::new("nm")
                    .args(["-g", "--defined-only"])
                    .arg(&object),
            );
            let names: Vec<_> = symbols
                .lines()
                .filter_map(|line| line.split_whitespace().last())
                .collect();
            assert_eq!(
                names,
                ["nirmal_export_boot_byte"],
                "unexpected hosted or internal symbols"
            );
            success(
                Command::new("cc")
                    .arg(&caller)
                    .arg(&object)
                    .arg("-o")
                    .arg(&program),
            );
            assert_eq!(run(&program).code(), Some(0), "source order {id}");
        }
    }
}

#[test]
fn export_validates_signatures_labels_and_flags_before_emission() {
    let dir = TempDir::new();
    let out = dir.0.join("unexpected");
    let source = dir.0.join("exports.nirmal");
    fs::write(
        &source,
        "
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }
ਕੰਮ ਸੁਨੇਹਾ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ; }
ਕੰਮ pair(x: ਪੂਰਨ32, y: ਪੂਰਨ32) -> ਪੂਰਨ32 { ਵਾਪਸ x + y; }
ਕੰਮ flag(x: ਤਰਕ) -> ਪੂਰਨ32 { ਵਾਪਸ 1; }
ਕੰਮ result(x: ਪੂਰਨ32) -> ਤਰਕ { ਵਾਪਸ ਸੱਚ; }
ਕੰਮ unit(x: ਪੂਰਨ32) {}
ਕੰਮ wide(x: ਪੂਰਨ੬੪, y: ਕੁਦਰਤੀ੮) -> ਪੂਰਨ੬੪ { ਵਾਪਸ x; }
ਕੰਮ scaled(x: ਦਸ਼ਮਲਵ੬੪) -> ਦਸ਼ਮਲਵ੬੪ { ਵਾਪਸ x; }
",
    )
    .unwrap();
    let compile = |action: &str| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_nirmal"));
        cmd.arg(action).arg(&source);
        if matches!(action, "emit-obj" | "build") {
            cmd.arg("-o").arg(&out);
        }
        cmd
    };
    let ir = success(compile("emit-ir").args(["--export", "ਸੁਨੇਹਾ=_Ok2", "--entry", "ਮੁੱਖ"]));
    assert!(ir.contains("@nirmal_export__Ok2(i32") && ir.contains("@nirmal_entry()"));
    // Phase 2 exports beyond i32->i32: multi-param, wide/unsigned,
    // float, zero-param and unit-result scalar signatures export at
    // native LLVM width.
    let ir = success(compile("emit-ir").args([
        "--export", "pair=pair", "--export", "wide=wide",
        "--export", "scaled=scaled", "--export", "ਮੁੱਖ=main_fn",
        "--export", "unit=unit",
    ]));
    assert!(ir.contains("define i32 @nirmal_export_pair(i32 %arg0, i32 %arg1)"), "{ir}");
    assert!(ir.contains("define i64 @nirmal_export_wide(i64 %arg0, i8 %arg1)"), "{ir}");
    assert!(ir.contains("define double @nirmal_export_scaled(double %arg0)"), "{ir}");
    assert!(ir.contains("define i32 @nirmal_export_main_fn()"), "{ir}");
    assert!(ir.contains("define void @nirmal_export_unit(i32 %arg0)"), "{ir}");
    // C ABI: ਤਰਕ exports as C _Bool (i8), never i1.
    let ir = success(compile("emit-ir").args([
        "--export", "flag=flag", "--export", "result=result",
    ]));
    assert!(ir.contains("define i32 @nirmal_export_flag(i8 %arg0)"), "{ir}");
    assert!(ir.contains("define i8 @nirmal_export_result(i32 %arg0)"), "{ir}");
    assert!(ir.contains("ret void"), "{ir}");
    let reject = |action: &str, args: &[&str]| {
        let result = compile(action).args(args).output().unwrap();
        assert!(
            matches!(result.status.code(), Some(n) if n != 0)
                && !result.stderr.is_empty()
                && result.stdout.is_empty()
                && !out.exists(),
            "{action} {args:?}: {result:?}"
        );
    };
    for spec in [
        "missing=x",
        "ਸੁਨੇਹਾ",
        "=x",
        "ਸੁਨੇਹਾ=",
        "ਸੁਨੇਹਾ=x=y",
        "ਸੁਨੇਹਾ=0start",
        "ਸੁਨੇਹਾ=ਕ",
        "ਸੁਨੇਹਾ=x-y",
        "ਸੁਨੇਹਾ=a b",
        "ਸੁਨੇਹਾ=x\t",
        "ਸੁਨੇਹਾ=x\n",
        "ਸੁਨੇਹਾ=x(i32)\ndeclare i32 @injected",
    ] {
        reject("emit-ir", &["--export", spec]);
    }
    for action in ["emit-ir", "emit-obj"] {
        reject(action, &["--export"]);
        reject(action, &["--export", "ਸੁਨੇਹਾ=x", "--export", "ਸੁਨੇਹਾ=y"]);
        reject(action, &["--export", "ਸੁਨੇਹਾ=x", "--unknown"]);
    }
    for action in ["check", "build"] {
        reject(action, &["--export", "ਸੁਨੇਹਾ=x"]);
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
