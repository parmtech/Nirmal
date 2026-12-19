// SPDX-License-Identifier: Apache-2.0
//! lib/concurrency acceptance (Phase B).
use std::path::PathBuf;
use std::process::{self, Command};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

struct TempDir(PathBuf);
impl TempDir {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("nirmal conc {}-{id}", process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn run(program: &PathBuf) -> process::ExitStatus {
    let mut child = Command::new(program).spawn().unwrap();
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if start.elapsed() > Duration::from_secs(10) {
            let _ = child.kill();
            panic!("concurrency program timed out");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn lib_concurrency_exit_42() {
    // Phase B: bounded channels + mutexes, threaded
    // producer/consumer handoff, exit 42 at -O0/-O2.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    for opt in ["-O0", "-O2"] {
        let dir = TempDir::new();
        let prog = dir.0.join(format!("conc{opt}"));
        let built = Command::new(env!("CARGO_BIN_EXE_nirmal"))
            .arg("build")
            .arg(root.join("lib/concurrency/concurrency_test.nirmal"))
            .arg(root.join("lib/concurrency/concurrency.nirmal"))
            .args([opt, "-o"])
            .arg(&prog)
            .output()
            .unwrap();
        assert!(
            built.status.success(),
            "lib/concurrency build {opt}: {}",
            String::from_utf8_lossy(&built.stderr)
        );
        let code = run(&prog).code();
        assert_eq!(code, Some(42), "lib/concurrency {opt} exit {code:?}");
    }
}

