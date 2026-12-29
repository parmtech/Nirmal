// SPDX-License-Identifier: Apache-2.0
//! v0.12-40 package build integration: `nirmal pkg build`
//! and `nirmal pkg run` over offline local path
//! dependencies. The root entry module imports the
//! dependency entry module (v0.5 modules); resolution and
//! the lockfile stay local-only, a stale lock fails closed,
//! and `pkg run` propagates the program's exit code.
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "nirmal-pkg-build-{tag}-{}-{id}",
            process::id()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn nirmal(args: &[OsString]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_nirmal"))
        .args(args)
        .output()
        .unwrap()
}

fn pkg(cmd: &str, dir: &Path) -> Output {
    nirmal(&[
        OsString::from("pkg"),
        OsString::from(cmd),
        dir.as_os_str().to_owned(),
    ])
}

fn write(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

/// app (ਮੋਡੀਊਲ ਪਰਖ) depends on liba (ਮੋਡੀਊਲ ਗਣਿਤ) by local
/// path; the program exits 42 only if the dependency module
/// is really linked in.
fn write_app_and_liba(root: &Path) {
    write(
        &root.join("liba/nirmal.toml"),
        "[package]\nname = \"liba\"\nversion = \"0.1.0\"\n\n[dependencies]\n",
    );
    write(
        &root.join("liba/src/lib.nirmal"),
        "ਮੋਡੀਊਲ ਗਣਿਤ;\nਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\n    ਵਾਪਸ ਅ + ਬ;\n}\n",
    );
    write(
        &root.join("app/nirmal.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.nirmal\"\n\n[dependencies]\nliba = { path = \"../liba\" }\n",
    );
    write(
        &root.join("app/src/main.nirmal"),
        "ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਗਣਿਤ;\nਜਨਤਕ ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 22);\n}\n",
    );
}

#[test]
fn pkg_build_links_local_dependency_then_stale_lock_fails() {
    let root = TempDir::new("build");
    write_app_and_liba(&root.0);
    let app = root.0.join("app");

    // First build writes the lockfile and target/app.
    let out = pkg("build", &app);
    assert!(out.status.success(), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("pkg build ok: 'app' (2 package(s)"),
        "{out:?}"
    );
    assert!(app.join("nirmal.lock").is_file());
    let program = app.join("target/app");
    assert!(program.is_file());
    let run = Command::new(&program).output().unwrap();
    assert_eq!(run.status.code(), Some(42), "{run:?}");

    // -o chooses the output; the parent must already exist.
    let custom = root.0.join("custom-app");
    let out = nirmal(&[
        OsString::from("pkg"),
        OsString::from("build"),
        app.as_os_str().to_owned(),
        OsString::from("-o"),
        custom.as_os_str().to_owned(),
    ]);
    assert!(out.status.success(), "{out:?}");
    let run = Command::new(&custom).output().unwrap();
    assert_eq!(run.status.code(), Some(42), "{run:?}");

    // Dependency changed since locking: stale lock, fail
    // closed, no silent re-lock.
    write(
        &root.0.join("liba/src/lib.nirmal"),
        "ਮੋਡੀਊਲ ਗਣਿਤ;\nਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\n    ਵਾਪਸ ਅ + ਬ + 0;\n}\n",
    );
    let out = pkg("build", &app);
    assert!(!out.status.success(), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("stale lockfile"),
        "{out:?}"
    );
    // Explicit re-lock, then the build succeeds again.
    let out = pkg("check", &app);
    assert!(out.status.success(), "{out:?}");
    let out = pkg("build", &app);
    assert!(out.status.success(), "{out:?}");
    let run = Command::new(&program).output().unwrap();
    assert_eq!(run.status.code(), Some(42), "{run:?}");
}

#[test]
fn pkg_run_propagates_exit_code_and_missing_dep_fails() {
    let root = TempDir::new("run");
    write_app_and_liba(&root.0);
    let app = root.0.join("app");

    // The program's exit code is the command's exit code,
    // with and without forwarded arguments after --.
    let out = pkg("run", &app);
    assert_eq!(out.status.code(), Some(42), "{out:?}");
    let out = nirmal(&[
        OsString::from("pkg"),
        OsString::from("run"),
        app.as_os_str().to_owned(),
        OsString::from("--"),
        OsString::from("hello world"),
    ]);
    assert_eq!(out.status.code(), Some(42), "{out:?}");

    // Missing local dependency: clear error, nothing built.
    write(
        &root.0.join("broken/nirmal.toml"),
        "[package]\nname = \"broken\"\nversion = \"0.1.0\"\nentry = \"src/main.nirmal\"\n\n[dependencies]\nnope = { path = \"../nope\" }\n",
    );
    write(
        &root.0.join("broken/src/main.nirmal"),
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਵਾਪਸ 42;\n}\n",
    );
    let broken = root.0.join("broken");
    let out = pkg("build", &broken);
    assert!(!out.status.success(), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("missing dependency 'nope'"),
        "{out:?}"
    );
    assert!(!broken.join("target").exists());
    assert!(!broken.join("nirmal.lock").exists());
}
