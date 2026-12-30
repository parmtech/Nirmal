// SPDX-License-Identifier: Apache-2.0
//! Offline driver. Only native object generation and linking require Clang.
use nirmal::diagnostic::Diagnostic;
use nirmal::diagnostic::format_warning;
use nirmal::{check, fmt, lint, llvm, lsp, modules, normalize_name, parser, pkg};
use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{self, Command, ExitCode, Stdio};
#[cfg(test)]
use nirmal::diagnostic::{byte_position, locate, punjabi_diagnostic, render_caret};

const USAGE: &str = "Nirmal • ਨਿਰਮਲ
  nirmal check INPUT...
  nirmal fmt [--check] [--diff] INPUT...
  nirmal lint INPUT... [--entry NAME]
  nirmal lsp
  nirmal new DIR
  nirmal pkg check [DIR]
  nirmal pkg tree [DIR]
  nirmal pkg build [DIR] [-o FILE] [-O0|-O2|-O3]
  nirmal pkg run [DIR] [-O0|-O2|-O3] [-- ARGS...]
  nirmal emit-ir INPUT... [--entry NAME] [--export NAME=ALIAS]... [-o FILE]
  nirmal emit-obj INPUT... [--entry NAME] [--export NAME=ALIAS]... [-O0|-O2|-O3] [--target TRIPLE] [--target-feature FEATURE]... -o FILE
  nirmal build INPUT... [--entry NAME] [-O0|-O2|-O3] [--target TRIPLE] [--target-feature FEATURE]... [--linker NAME|PATH] [--link-arg ARG]... -o FILE

Several INPUT files are linked as modules (ਮੋਡੀਊਲ/ਵਰਤ/ਜਨਤਕ, v0.5);
--entry may be qualified as ਮੋਡੀਊਲ::ਕੰਮ.

Add --fma-contract / --float-reassoc (opt-in float rounding-order changes; default exact IEEE).
Add --single-core to permit explicit shared storage in a serialized program.
build defaults to ਮੁੱਖ. Native builds use clang or NIRMAL_CLANG;
--linker (or NIRMAL_LINKER) selects the linker via -fuse-ld, and
--link-arg passes one extra argument to the link step (build only).
emit-ir writes unoptimized LLVM IR to stdout unless given -o.
lsp speaks stdio JSON-RPC, with diagnostics, hover, definition, completion,
document symbols and same-document references.
new scaffolds a package (nirmal.toml, src/main.nirmal, .gitignore);
fmt --check fails if a file is not formatted; --diff also prints
the unified diff (and never writes). lint prints W001-W004 warnings
(unused local/function, self-comparison, self-assignment) and
fails if any warning is found.
pkg check validates the manifest, resolves local path dependencies
offline (no registry, no network) and writes nirmal.lock.
pkg tree prints the resolved dependency graph, read-only.
pkg build verifies nirmal.lock (a stale lock fails closed; run
pkg check to re-lock), links the root entry module with every
dependency entry module and builds target/<name> (or -o FILE);
pkg run builds, then runs the program, forwarding ARGS after --
and exiting with the program's exit code. With dependencies,
every package entry source declares ਮੋਡੀਊਲ ਨਾਂ; and imports
dependency modules with ਵਰਤ ਨਾਂ;.
Supported target: x86_64-unknown-linux-gnu only (v0.6-03); unsupported
targets/features are diagnosed, never silently ignored. Features:
sse2, sse4.2, avx, avx2, avx512f, bmi2, popcnt, lzcnt, fma.";
const MAIN: &str = "
define i32 @main() nounwind {
  %result = call i32 @nirmal_entry()
  ret i32 %result
}
";
// Only programs using ਦਲੀਲਗਿਣਤੀ/ਦਲੀਲ get the argv wrapper; host_io.c
// is linked for exactly those (needs_host_io), so the strong
// nirmal_set_args definition is always present. A weak_odr stub
// was tried and clang -O2 kept the stub over the strong symbol.
const MAIN_ARGS: &str = "
declare void @nirmal_set_args(i32, ptr)
define i32 @main(i32 %argc, ptr %argv) nounwind {
  call void @nirmal_set_args(i32 %argc, ptr %argv)
  %result = call i32 @nirmal_entry()
  ret i32 %result
}
";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Check,
    Fmt,
    Lint,
    Lsp,
    New,
    Pkg,
    Ir,
    Object,
    Build,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PkgCmd {
    Check,
    Tree,
    Build,
    Run,
}

struct Options {
    action: Action,
    inputs: Vec<PathBuf>,
    output: Option<PathBuf>,
    entry: Option<String>,
    exports: Vec<(String, String)>,
    single_core: bool,
    fmt_check: bool,
    fmt_diff: bool,
    fma_contract: bool,
    float_reassoc: bool,
    optimization: &'static str,
    features: Vec<&'static str>,
    linker: Option<String>,
    link_args: Vec<String>,
    pkg_cmd: PkgCmd,
    run_args: Vec<std::ffi::OsString>,
}

/// v0.6-03: unsupported target/feature diagnosed, never silently ignored.
/// Only x86_64-unknown-linux-gnu is implemented; AArch64/RISC-V are spec
/// targets, not compiler targets yet — saying so is the honest diagnostic.
const SUPPORTED_TARGET: &str = "x86_64-unknown-linux-gnu";
const SUPPORTED_FEATURES: &[&str] = &[
    "sse2", "sse4.2", "avx", "avx2", "avx512f", "bmi2", "popcnt", "lzcnt", "fma",
];

fn check_target(triple: &str) -> Result<(), String> {
    if triple == SUPPORTED_TARGET {
        Ok(())
    } else {
        Err(format!(
            "unsupported target {triple:?}: only {SUPPORTED_TARGET} is implemented (v0.6-03)"
        ))
    }
}

fn check_feature(name: &str) -> Result<&'static str, String> {
    SUPPORTED_FEATURES
        .iter()
        .copied()
        .find(|f| *f == name)
        .ok_or_else(|| {
            format!(
                "unsupported target feature {name:?} for {SUPPORTED_TARGET}: supported features are {} (v0.6-03)",
                SUPPORTED_FEATURES.join(", ")
            )
        })
}

/// C17 linker selection: a name (lld, bfd, gold, mold) or a path.
/// Empty or option-like values are diagnosed here, never passed on
/// to clang where they would fail with a confusing message.
fn check_linker(name: &str) -> Result<String, String> {
    if name.is_empty() || name.starts_with('-') || name.contains(char::is_whitespace) {
        Err(format!(
            "invalid linker {name:?}: expected a linker name or path, e.g. lld"
        ))
    } else {
        Ok(name.to_owned())
    }
}

fn options() -> Result<Option<Options>, String> {
    let mut args = env::args_os().skip(1);
    let action = match args.next().as_deref().and_then(|v| v.to_str()) {
        Some("--help" | "-h") => {
            println!("{USAGE}");
            return Ok(None);
        }
        Some("--version") => {
            println!("nirmal {}", env!("CARGO_PKG_VERSION"));
            return Ok(None);
        }
        Some("check") => Action::Check,
        Some("fmt") => Action::Fmt,
        Some("lint") => Action::Lint,
        Some("lsp") => Action::Lsp,
        Some("new") => Action::New,
        Some("pkg") => Action::Pkg,
        Some("emit-ir") => Action::Ir,
        Some("emit-obj") => Action::Object,
        Some("build") => Action::Build,
        _ => return Err(USAGE.to_owned()),
    };
    if matches!(action, Action::New | Action::Pkg) {
        // Package commands take a directory, not source
        // inputs: `new DIR`, `pkg check [DIR]`,
        // `pkg build [DIR] [-o FILE] [-O0|-O2|-O3]`,
        // `pkg run [DIR] [-O0|-O2|-O3] [-- ARGS...]`.
        // Unknown or repeated options fail closed.
        if action == Action::New {
            let dir = PathBuf::from(args.next().ok_or("missing package directory")?);
            if let Some(extra) = args.next() {
                return Err(format!("unexpected argument {extra:?}\n{USAGE}"));
            }
            return Ok(Some(Options {
                action,
                inputs: vec![dir],
                output: None,
                entry: None,
                exports: Vec::new(),
                single_core: false,
                fmt_check: false,
                fmt_diff: false,
                fma_contract: false,
                float_reassoc: false,
                optimization: "-O0",
                features: Vec::new(),
                linker: None,
                link_args: Vec::new(),
                pkg_cmd: PkgCmd::Check,
                run_args: Vec::new(),
            }));
        }
        let pkg_cmd = match args.next().as_deref().and_then(|v| v.to_str()) {
            Some("check") => PkgCmd::Check,
            Some("tree") => PkgCmd::Tree,
            Some("build") => PkgCmd::Build,
            Some("run") => PkgCmd::Run,
            _ => {
                return Err(format!(
                    "expected `nirmal pkg check|tree|build|run [DIR]`\n{USAGE}"
                ))
            }
        };
        let mut dir: Option<PathBuf> = None;
        let mut output = None;
        let mut opt = None;
        let mut run_args = Vec::new();
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--") if pkg_cmd == PkgCmd::Run => {
                    run_args.extend(args.by_ref());
                    break;
                }
                Some("-o") if pkg_cmd == PkgCmd::Build && output.is_none() => {
                    output =
                        Some(PathBuf::from(args.next().ok_or("missing output file")?));
                }
                Some("-O0" | "-O2" | "-O3")
                    if !matches!(pkg_cmd, PkgCmd::Check | PkgCmd::Tree) && opt.is_none() =>
                {
                    opt = Some(match arg.to_str().unwrap() {
                        "-O2" => "-O2",
                        "-O3" => "-O3",
                        _ => "-O0",
                    });
                }
                Some(path) if !path.starts_with('-') && dir.is_none() => {
                    dir = Some(PathBuf::from(path));
                }
                _ => {
                    return Err(format!(
                        "unexpected or repeated option {arg:?}\n{USAGE}"
                    ))
                }
            }
        }
        return Ok(Some(Options {
            action,
            inputs: vec![dir.unwrap_or_else(|| ".".into())],
            output,
            entry: None,
            exports: Vec::new(),
            single_core: false,
            fmt_check: false,
                fmt_diff: false,
            fma_contract: false,
            float_reassoc: false,
            optimization: opt.unwrap_or("-O0"),
            features: Vec::new(),
            linker: None,
            link_args: Vec::new(),
            pkg_cmd,
            run_args,
        }));
    }
    if action == Action::Lsp {
        // stdio server: no input files, no options. Anything
        // extra is a usage error, never silently ignored.
        if args.next().is_some() {
            return Err(USAGE.to_owned());
        }
        return Ok(Some(Options {
            action,
            inputs: Vec::new(),
            output: None,
            entry: None,
            exports: Vec::new(),
            single_core: false,
            fmt_check: false,
                fmt_diff: false,
            fma_contract: false,
            float_reassoc: false,
            optimization: "-O0",
            features: Vec::new(),
            linker: None,
            link_args: Vec::new(),
            pkg_cmd: PkgCmd::Check,
            run_args: Vec::new(),
        }));
    }
    // `nirmal fmt --check|--diff INPUT...`: the documented flag-first
    // order must work, not just INPUT-first.
    let mut fmt_check = false;
    let mut fmt_diff = false;
    let mut first = args.next().ok_or("missing input file")?;
    if action == Action::Fmt {
        loop {
            match first.to_str() {
                Some("--check") if !fmt_check => fmt_check = true,
                Some("--diff") if !fmt_diff => fmt_diff = true,
                _ => break,
            }
            first = args.next().ok_or("missing input file")?;
        }
    }
    let mut inputs = vec![PathBuf::from(first)];
    let native = matches!(action, Action::Object | Action::Build);
    let mut output = None;
    let mut entry = None;
    let mut exports = Vec::new();
    let mut single_core = false;
    let mut fma_contract = false;
    let mut float_reassoc = false;
    let mut opt = None;
    let mut target_seen = false;
    let mut features: Vec<&'static str> = Vec::new();
    let mut linker = None;
    let mut link_args: Vec<String> = Vec::new();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("-o") if output.is_none() && action != Action::Check => {
                output = Some(PathBuf::from(args.next().ok_or("missing output file")?));
            }
            Some("--entry") if entry.is_none() && action != Action::Check => {
                let name = args.next().ok_or("missing entry name")?;
                entry = Some(normalize_name(
                    name.to_str().ok_or("expected UTF-8 entry name")?,
                ));
            }
            Some("--export") if matches!(action, Action::Object | Action::Ir) => {
                let arg = args.next().ok_or("missing NAME=ALIAS")?;
                let (name, alias) = arg
                    .to_str()
                    .and_then(|s| s.split_once('='))
                    .ok_or("expected --export NAME=ALIAS")?;
                exports.push((normalize_name(name), alias.to_owned()));
            }
            Some("--single-core") if !single_core => single_core = true,
            Some("--check") if action == Action::Fmt && !fmt_check => fmt_check = true,
            Some("--diff") if action == Action::Fmt && !fmt_diff => fmt_diff = true,
            // Opt-in: a*b+c rounding ik vaari (llvm.fma). Default
            // exact IEEE mul+add; --target-feature fma naal varton.
            Some("--fma-contract") if !fma_contract && action != Action::Check => {
                fma_contract = true
            }
            // Opt-in: float add/mul reassociation (vector reduction).
            // Default exact IEEE order; NaN/Inf semantics barkarar.
            Some("--float-reassoc") if !float_reassoc && action != Action::Check => {
                float_reassoc = true
            }
            Some("--target") if native && !target_seen => {
                target_seen = true;
                let triple = args.next().ok_or("missing target triple")?;
                check_target(triple.to_str().ok_or("expected UTF-8 target triple")?)?;
            }
            Some("--target-feature") if native => {
                let name = args.next().ok_or("missing target feature")?;
                let feature =
                    check_feature(name.to_str().ok_or("expected UTF-8 target feature")?)?;
                if features.contains(&feature) {
                    return Err(format!("repeated target feature {feature:?}"));
                }
                features.push(feature);
            }
            Some("--linker") if linker.is_none() && action == Action::Build => {
                let name = args.next().ok_or("missing linker name")?;
                linker = Some(check_linker(
                    name.to_str().ok_or("expected UTF-8 linker name")?,
                )?);
            }
            Some("--link-arg") if action == Action::Build => {
                let arg = args.next().ok_or("missing link argument")?;
                let arg = arg.to_str().ok_or("expected UTF-8 link argument")?;
                if arg.is_empty() {
                    return Err("empty --link-arg".into());
                }
                link_args.push(arg.to_owned());
            }
            Some(path) if !path.starts_with('-') => inputs.push(PathBuf::from(path)),
            Some("-O0") if opt.is_none() && native => opt = Some("-O0"),
            Some("-O2") if opt.is_none() && native => opt = Some("-O2"),
            Some("-O3") if opt.is_none() && native => opt = Some("-O3"),
            _ => return Err(format!("unexpected or repeated option {arg:?}\n{USAGE}")),
        }
    }
    if native && output.is_none() {
        return Err("native output requires -o FILE".into());
    }
    if action == Action::Build && entry.is_none() {
        entry = Some("ਮੁੱਖ".into());
    }
    Ok(Some(Options {
        action,
        inputs,
        output,
        entry,
        exports,
        single_core,
        fmt_check,
        fmt_diff,
        fma_contract,
        float_reassoc,
        optimization: opt.unwrap_or("-O0"),
        features,
        linker,
        link_args,
        pkg_cmd: PkgCmd::Check,
        run_args: Vec::new(),
    }))
}

// A PID can be reused or shared across namespaces. Only a successful
// atomic mkdir grants ownership. Never clean up a colliding path.
const STAGE_ATTEMPTS: usize = 128;

fn create_stage(parent: &Path, output: &Path) -> Result<PathBuf, String> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    for sequence in 0..STAGE_ATTEMPTS {
        let dir = parent.join(format!(".nirmal-{}-{sequence}", process::id()));
        if dir.file_name() == output.file_name() {
            continue;
        }
        match builder.create(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("{dir:?}: {e}")),
        }
    }
    Err(format!("no free staging directory in {parent:?}"))
}

// Stage in the destination's filesystem and rename only after success.
// A failing compiler or linker must never truncate an earlier build.
fn publish(
    inputs: &[PathBuf],
    path: &Path,
    write: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if !metadata.is_file() {
                return Err(format!("refusing to overwrite {path:?}"));
            }
            let destination = path.canonicalize().map_err(|e| e.to_string())?;
            for input in inputs {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    let source = fs::metadata(input).map_err(|e| e.to_string())?;
                    if (metadata.dev(), metadata.ino()) == (source.dev(), source.ino()) {
                        return Err(format!("refusing to overwrite {path:?}"));
                    }
                }
                if destination == input.canonicalize().map_err(|e| e.to_string())? {
                    return Err(format!("refusing to overwrite {path:?}"));
                }
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("{path:?}: {e}")),
    }
    staged_replace(path, write)
}

fn staged_replace(
    path: &Path,
    write: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let parent = path.parent().ok_or("invalid output path")?;
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    let parent = parent
        .canonicalize()
        .map_err(|e| format!("{parent:?}: {e}"))?;
    let dir = create_stage(&parent, path)?;
    let tmp = dir.join("output");
    let result =
        write(&tmp).and_then(|()| fs::rename(&tmp, path).map_err(|e| format!("{path:?}: {e}")));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    let _ = fs::remove_dir(&dir);
    result
}

// Only replace an ordinary, singly linked file. Preserve permission bits
// and reject a changed source before committing the staged bytes.
fn write_formatted(input: &Path, original: &[u8], formatted: &str) -> Result<(), String> {
    let info = fs::symlink_metadata(input).map_err(|e| e.to_string())?;
    if !info.is_file() || info.permissions().readonly() {
        return Err(format!("fmt: expected a writable regular file {input:?}"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if info.nlink() != 1 || info.mode() & 0o7000 != 0 {
            return Err(format!("fmt: refusing linked or special file {input:?}"));
        }
    }
    fs::OpenOptions::new().write(true).open(input).map_err(|e| e.to_string())?;
    staged_replace(input, |tmp| {
        fs::write(tmp, formatted).map_err(|e| e.to_string())?;
        fs::set_permissions(tmp, info.permissions()).map_err(|e| e.to_string())?;
        if fs::read(input).map_err(|e| e.to_string())? != original {
            return Err(format!("fmt: source changed during formatting {input:?}"));
        }
        Ok(())
    })
}

fn needs_host_io(action: Action, ir: &str) -> bool {
    action == Action::Build
        && ir.lines().any(|line| {
            line.starts_with("declare i32 @nirmal_write(")
                || line.starts_with("declare ptr @nirmal_read(")
                || line.starts_with("declare ptr @nirmal_read_file(")
                || line.starts_with("declare i32 @nirmal_write_file(")
                || line.starts_with("declare i32 @nirmal_append_file(")
                || line.starts_with("declare i32 @nirmal_argc(")
                || line.starts_with("declare ptr @nirmal_env(")
                || line.starts_with("declare i32 @nirmal_env_has(")
                || line.starts_with("declare i64 @nirmal_time_unix(")
                || line.starts_with("declare i64 @nirmal_time_mono_ns(")
                || line.starts_with("declare i32 @nirmal_sleep_ms(")
                || line.starts_with("declare i32 @nirmal_random_byte(")
                || line.starts_with("declare i32 @nirmal_pid(")
                || line.starts_with("declare i32 @nirmal_process_run(")
                || line.starts_with("declare i32 @nirmal_process_run4(")
                || line.starts_with("declare i32 @nirmal_net_listen(")
                || line.starts_with("declare i32 @nirmal_net_port(")
                || line.starts_with("declare i32 @nirmal_net_accept(")
                || line.starts_with("declare i32 @nirmal_net_connect(")
                || line.starts_with("declare i32 @nirmal_net_send(")
                || line.starts_with("declare i32 @nirmal_net_recv(")
                || line.starts_with("declare i32 @nirmal_net_byte(")
                || line.starts_with("declare i32 @nirmal_net_close(")
        })
}

// Keep the installed compiler self-contained. Only a hosted program using
// the I/O ABI needs this second Clang input. Stage beside the temporary
// output and unlink on both compilation success and failure.
fn with_host_io(out: &Path, build: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    let source =
        include_str!("host_io.c").replacen("#include \"utf8.h\"", include_str!("utf8.h"), 1);
    let path = out.with_file_name("host_io.c");
    let mut file = fs::File::create_new(&path).map_err(|e| format!("{path:?}: {e}"))?;
    let saved = file
        .write_all(source.as_bytes())
        .map_err(|e| format!("{path:?}: {e}"));
    drop(file);
    let result = saved.and_then(|()| build(&path));
    result.and(fs::remove_file(&path).map_err(|e| format!("{path:?}: {e}")))
}

fn native(ir: &str, opts: &Options, out: &Path, runtime: Option<&Path>) -> Result<(), String> {
    let clang = env::var_os("NIRMAL_CLANG").unwrap_or_else(|| "clang".into());
    let mut cmd = Command::new(&clang);
    cmd.args([
        "--target=x86_64-unknown-linux-gnu",
        opts.optimization,
    ]);
    for feature in &opts.features {
        cmd.arg(format!("-m{feature}"));
    }
    cmd.args([
        "-x",
        "ir",
        "-",
    ]);
    if opts.action == Action::Object {
        cmd.arg("-c");
    }
    if let Some(path) = runtime {
        cmd.args(["-x", "c"]).arg(path);
    }
    if ir.contains("@pthread_create") {
        cmd.arg("-pthread");
    }
    if ir.contains("@llvm.fma") {
        cmd.arg("-lm");
    }
    if opts.action == Action::Build {
        // C17: explicit linker choice wins over NIRMAL_LINKER;
        // neither set keeps clang's default linker.
        let linker = match &opts.linker {
            Some(name) => Some(name.clone()),
            None => env::var("NIRMAL_LINKER")
                .ok()
                .map(|name| check_linker(&name))
                .transpose()?,
        };
        if let Some(name) = linker {
            cmd.arg(format!("-fuse-ld={name}"));
        }
        for arg in &opts.link_args {
            cmd.arg(arg);
        }
    }
    let mut child = cmd
        .arg("-o")
        .arg(out)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run {clang:?}: {e}"))?;
    let sent = child.stdin.take().unwrap().write_all(ir.as_bytes());
    let status = child.wait().map_err(|e| e.to_string())?;
    if !status.success() {
        return Err(format!("{clang:?} failed ({status})"));
    }
    sent.map_err(|e| format!("could not send LLVM IR: {e}"))?;

    // Check the target, endianness and ELF type before publishing the file.
    let mut header = [0u8; 20];
    fs::File::open(out)
        .and_then(|mut f| f.read_exact(&mut header))
        .map_err(|e| format!("cannot read generated ELF: {e}"))?;
    let expected_type = match opts.action {
        Action::Object => header[16..18] == [1, 0],
        _ => matches!(&header[16..18], [2 | 3, 0]),
    };
    if &header[..7] != b"\x7fELF\x02\x01\x01" || header[18..] != [62, 0] || !expected_type {
        return Err("expected x86-64 Linux ELF output".into());
    }
    Ok(())
}

fn compile(opts: &Options) -> Result<ExitCode, String> {
    if opts.action == Action::Lsp {
        // Diagnostics-only LSP over stdio (compiler/src/lsp.rs).
        // Clean shutdown+exit succeeds; exit without shutdown
        // is an error exit, per the LSP lifecycle.
        let stdin = io::stdin();
        let stdout = io::stdout();
        return match lsp::serve(stdin.lock(), stdout.lock())? {
            true => Ok(ExitCode::SUCCESS),
            false => Err("lsp: exit without shutdown".into()),
        };
    }
    if opts.action == Action::New {
        // Package slice 1: scaffold only; nothing overwritten.
        let name = pkg::new_package(&opts.inputs[0])?;
        println!(
            "created package '{name}' in {:?} (nirmal.toml, src/main.nirmal, .gitignore)",
            opts.inputs[0]
        );
        return Ok(ExitCode::SUCCESS);
    }
    if opts.action == Action::Pkg {
        if opts.pkg_cmd == PkgCmd::Tree {
            // Slice 3: read-only graph; no lockfile write.
            print!("{}", pkg::tree_package(&opts.inputs[0])?);
            return Ok(ExitCode::SUCCESS);
        }
        if opts.pkg_cmd == PkgCmd::Check {
            // Offline local-path resolution + deterministic
            // lockfile.
            let report = pkg::check_package(&opts.inputs[0])?;
            println!(
                "pkg check ok: '{}' ({} package(s) resolved, lockfile {:?})",
                report.name, report.packages, report.lockfile
            );
            return Ok(ExitCode::SUCCESS);
        }
        // Slice 2 (v0.12-40): resolve and verify the lock
        // offline, then hand the root entry module and every
        // dependency entry module to the existing
        // whole-program build pipeline. No registry, no
        // network, no shell; `pkg run` executes the built
        // program directly and propagates its exit code.
        let plan = pkg::prepare_build(&opts.inputs[0])?;
        let output = opts.output.clone().unwrap_or_else(|| plan.output.clone());
        if let Ok(canonical) = output.canonicalize() {
            for input in &plan.inputs {
                if input.canonicalize().ok().as_ref() == Some(&canonical) {
                    return Err(format!(
                        "refusing to overwrite package source {input:?} with the built program"
                    ));
                }
            }
        }
        let build = Options {
            action: Action::Build,
            inputs: plan.inputs.clone(),
            output: Some(output.clone()),
            entry: Some("ਮੁੱਖ".into()),
            exports: Vec::new(),
            single_core: false,
            fmt_check: false,
                fmt_diff: false,
            fma_contract: false,
            float_reassoc: false,
            optimization: opts.optimization,
            features: Vec::new(),
            linker: None,
            link_args: Vec::new(),
            pkg_cmd: PkgCmd::Check,
            run_args: Vec::new(),
        };
        compile(&build)?;
        // stderr, so `pkg run` program output stays clean.
        eprintln!(
            "pkg build ok: '{}' ({} package(s), program {:?})",
            plan.name, plan.packages, output
        );
        if opts.pkg_cmd == PkgCmd::Build {
            return Ok(ExitCode::SUCCESS);
        }
        let status = Command::new(&output)
            .args(&opts.run_args)
            .status()
            .map_err(|e| format!("cannot run {output:?}: {e}"))?;
        return match status.code() {
            Some(code) => Ok(ExitCode::from(code as u8)),
            None => Err(format!("pkg run: {output:?} terminated by a signal")),
        };
    }
    if opts.action == Action::Fmt {
        // Formatter slice 1: whitespace normalization,
        // in place, or --check to fail on any difference.
        let mut dirty = Vec::new();
        for input in &opts.inputs {
            let bytes = fs::read(input).map_err(|e| e.to_string())?;
            let source = std::str::from_utf8(&bytes)
                .map_err(|e| format!("invalid UTF-8 at byte {}", e.valid_up_to()))?;
            let formatted = fmt::format_source(source);
            if formatted != source {
                if opts.fmt_diff {
                    print!(
                        "{}",
                        fmt::unified_diff(source, &formatted, &input.display().to_string())
                    );
                }
                if opts.fmt_check || opts.fmt_diff {
                    dirty.push(input.display().to_string());
                } else {
                    write_formatted(input, &bytes, &formatted)?;
                }
            }
        }
        if dirty.is_empty() {
            return Ok(ExitCode::SUCCESS);
        }
        return Err(format!("fmt: not formatted: {}", dirty.join(", ")));
    }
    if opts.action == Action::Lint {
        // Linter slice 1: check first (a broken program gets the
        // error, not warnings about broken code), then warn.
        // W004 (dead private function) only when one file with no
        // imports is the whole program; otherwise a sibling file
        // could call it and the warning would be a false positive.
        let mut sources = Vec::new();
        let mut parsed = Vec::new();
        for input in &opts.inputs {
            let bytes = fs::read(input).map_err(|e| e.to_string())?;
            let source = std::str::from_utf8(&bytes)
                .map_err(|e| format!("invalid UTF-8 at byte {}", e.valid_up_to()))?
                .to_owned();
            parsed.push(parser::parse_module(&source)?);
            sources.push(source);
        }
        let whole_program = parsed.len() == 1
            && parsed[0].imports.is_empty()
            && parsed[0].name.is_none()
            && !parsed[0].qualified_uses;
        let checked = if whole_program {
            parsed[0].clone()
        } else {
            modules::link(parsed.clone())?
        };
        if !checked.storage.is_empty()
            && !opts.single_core
            && !check::module_is_threaded(&checked.functions)
        {
            return Err("shared storage requires --single-core and serialized calls".into());
        }
        check::check_module(
            &checked.functions,
            &checked.storage,
            &checked.structs,
            &checked.enums,
        )?;
        let mut warnings = 0usize;
        for (input, (source, module)) in opts.inputs.iter().zip(sources.iter().zip(&parsed)) {
            for warning in lint::lint_module(module, source, whole_program, opts.entry.as_deref()) {
                warnings += 1;
                eprint!(
                    "{}",
                    format_warning(
                        input,
                        source,
                        warning.code,
                        warning.byte,
                        &warning.message,
                        warning.hint,
                    )
                );
            }
        }
        if warnings == 0 {
            eprintln!("lint: ਸਾਫ਼ (no warnings)");
            return Ok(ExitCode::SUCCESS);
        }
        eprintln!("lint: {warnings} ਚੇਤਾਵਨੀ (warnings)");
        return Ok(ExitCode::FAILURE);
    }
    let mut parsed = Vec::new();
    for input in &opts.inputs {
        let bytes = fs::read(input).map_err(|e| e.to_string())?;
        let source = std::str::from_utf8(&bytes)
            .map_err(|e| format!("invalid UTF-8 at byte {}", e.valid_up_to()))?;
        parsed.push(parser::parse_module(source)?);
    }
    // Several files, or one file with imports, link as modules.
    let module = if parsed.len() > 1
        || !parsed[0].imports.is_empty()
        || parsed[0].name.is_some()
        || parsed[0].qualified_uses
    {
        modules::link(parsed)?
    } else {
        parsed.pop().unwrap()
    };
    // An unqualified entry resolves to the unique ਮੋਡੀਊਲ::entry.
    let entry = match &opts.entry {
        Some(name) if !name.contains("::") => {
            let suffix = format!("::{name}");
            let mut found = module
                .functions
                .iter()
                .filter(|f| f.name == *name || f.name.ends_with(&suffix));
            match (found.next(), found.next()) {
                (Some(f), None) => Some(f.name.clone()),
                (Some(_), Some(_)) => {
                    return Err(format!(
                        "entry '{name}' is ambiguous across modules; qualify it as ਮੋਡੀਊਲ::{name}"
                    ))
                }
                _ => Some(name.clone()),
            }
        }
        other => other.clone(),
    };
    // Threaded modules synchronize storage through atomics
    // (checker-enforced, v0.4-19); plain storage still needs
    // the explicit --single-core serialization promise.
    if !module.storage.is_empty()
        && !opts.single_core
        && !check::module_is_threaded(&module.functions)
    {
        return Err("shared storage requires --single-core and serialized calls".into());
    }
    if opts.action == Action::Check {
        return check::check_module(
            &module.functions,
            &module.storage,
            &module.structs,
            &module.enums,
        )
        .map(|()| ExitCode::SUCCESS);
    }
    let exports: Vec<_> = opts
        .exports
        .iter()
        .map(|(name, alias)| (name.as_str(), alias.as_str()))
        .collect();
    let mut ir = llvm::emit_module_with_options(
        &module.functions,
        &module.storage,
        &module.structs,
        &module.enums,
        entry.as_deref(),
        &exports,
        llvm::CodegenOptions {
            fma_contract: opts.fma_contract,
            float_reassoc: opts.float_reassoc,
        },
    )?;
    if opts.action == Action::Build {
        ir.push_str(if ir.contains("declare i32 @nirmal_argc(") {
            MAIN_ARGS
        } else {
            MAIN
        });
    }
    let result = if let Some(out) = &opts.output {
        publish(&opts.inputs, out, |tmp| {
            if opts.action == Action::Ir {
                fs::write(tmp, &ir).map_err(|e| e.to_string())
            } else if needs_host_io(opts.action, &ir) {
                with_host_io(tmp, |runtime| native(&ir, opts, tmp, Some(runtime)))
            } else {
                native(&ir, opts, tmp, None)
            }
        })
    } else {
        io::stdout()
            .lock()
            .write_all(ir.as_bytes())
            .map_err(|e| e.to_string())
    };
    result.map(|()| ExitCode::SUCCESS)
}


fn main() -> ExitCode {
    // Hardware is the only limit: run on a large-stack thread so
    // deep (but bounded) nesting is bounded by memory, not by the
    // default 8 MiB main-thread stack.
    std::thread::Builder::new()
        .stack_size(256 * 1024 * 1024)
        .spawn(run)
        .expect("spawn compiler thread")
        .join()
        .unwrap_or(ExitCode::FAILURE)
}


fn run() -> ExitCode {
    match options() {
        Ok(None) => return ExitCode::SUCCESS,
        Ok(Some(opts)) => match compile(&opts) {
            Ok(code) => return code,
            Err(e) => match opts.inputs.first() {
                Some(input) => {
                    let source = fs::read_to_string(input).unwrap_or_default();
                    eprint!("{}", Diagnostic::from_error(&e).format(input, &source));
                }
                None => eprintln!("nirmal: {e}"),
            },
        },
        Err(e) => eprintln!("nirmal: {e}"),
    }
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_source(test: impl FnOnce(&Path, &Path)) {
        let root = create_stage(&env::temp_dir(), Path::new("input")).unwrap();
        let input = root.join("input");
        fs::write(&input, "source").unwrap();
        test(&root, &input);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn punjabi_hints_cover_common_errors() {
        for error in [
            "unknown local 'x'",
            "duplicate function 'f'",
            "call to 'f': argument count",
            "type mismatch",
            "missing return",
            "unterminated text at byte 3",
            "integer literal 9 out of range for ਪੂਰਨ੩੨",
            "expected identifier",
            "borrow of 'x' conflicts with an active exclusive borrow",
            "raw pointer dereference outside unsafe",
            "non-exhaustive match",
            "missing import: module 'a' imports unknown module 'b'",
        ] {
            let (code, hint) = punjabi_diagnostic(error).expect(error);
            assert!(code.starts_with('E') && code.len() == 4, "{code}");
            assert!(hint.chars().any(|c| ('\u{0a00}'..='\u{0a7f}').contains(&c)));
        }
        assert_eq!(punjabi_diagnostic("clang failed"), None);
        assert_eq!(
            punjabi_diagnostic("mixed identifier scripts").unwrap().0,
            "E001"
        );
        assert_eq!(punjabi_diagnostic("moved value 'x'").unwrap().0, "E111");
        assert_eq!(
            punjabi_diagnostic("mutation through shared pointer 'x'")
                .unwrap()
                .0,
            "E112"
        );
        assert_eq!(
            punjabi_diagnostic("enum 'E' has no variant 'V'").unwrap().0,
            "E113"
        );
        assert_eq!(
            punjabi_diagnostic("unknown function 'f' in module 'm'")
                .unwrap()
                .0,
            "E114"
        );
        assert_eq!(
            punjabi_diagnostic("mixed numeral scripts").unwrap().0,
            "E002"
        );
        assert_eq!(
            punjabi_diagnostic("cannot assign to immutable").unwrap().0,
            "E103"
        );
        // C15: codes E115-E118 + generic unknown, order-guarded so
        // specific codes (storage E110, module E114, borrow E111)
        // still win over the generic branches.
        for (error, code) in [
            ("enum declaration limit (256, u8 type index)", "E115"),
            ("expression height limit", "E115"),
            ("invalid text escape at byte 4", "E116"),
            ("empty char literal at byte 4", "E116"),
            ("expected a digit at byte 4", "E116"),
            ("unsynchronized storage access to 'x' is prohibited in safe code", "E117"),
            ("unknown atomic order", "E117"),
            ("needs a target type from context; the type is never guessed", "E118"),
            ("unknown struct 'Foo'", "E106"),
            ("unknown storage 'x' at byte 1", "E110"),
            ("unknown function 'f' in module 'm'", "E114"),
            ("conflicting borrowed arguments: 'x' is borrowed more than once", "E111"),
            ("ਮਿਲਾਨ arm 'V' given more than once", "E113"),
        ] {
            assert_eq!(punjabi_diagnostic(error).unwrap().0, code, "{error}");
        }
    }

    #[test]
    fn diagnostic_corpus_covers_every_documented_code() {
        // Phase 2 diagnostics corpus: every stable code in
        // docs/DIAGNOSTICS.md (E001-E004, E101-E119) must be
        // reachable from a representative compiler message and
        // carry a Punjabi hint. A code that no message can reach,
        // or a hint that disappears, fails here — never silently.
        let corpus: [(&str, &str); 23] = [
            ("unsupported character at byte 1", "E001"),
            ("mixed numeral scripts at byte 1", "E002"),
            ("unterminated text at byte 1", "E003"),
            ("integer literal out of range", "E004"),
            ("type mismatch", "E101"),
            ("missing return", "E102"),
            ("cannot assign to immutable 'x'", "E103"),
            ("break outside loop", "E104"),
            ("entry must have signature", "E105"),
            ("unknown local 'x'", "E106"),
            ("duplicate function 'f'", "E107"),
            ("call to 'f': argument count", "E108"),
            ("expected identifier", "E109"),
            ("unknown storage 'x' at byte 1", "E110"),
            ("moved value 'x'", "E111"),
            ("raw pointer dereference outside unsafe", "E112"),
            ("non-exhaustive match", "E113"),
            ("missing import: module 'a' imports unknown module 'b'", "E114"),
            ("expression height limit", "E115"),
            ("invalid text escape at byte 4", "E116"),
            ("unknown atomic order", "E117"),
            ("needs a target type from context; never guessed", "E118"),
            ("unreachable statement at byte 1", "E119"),
        ];
        let mut seen = std::collections::BTreeSet::new();
        for (error, code) in corpus {
            let (got, hint) = punjabi_diagnostic(error)
                .unwrap_or_else(|| panic!("no diagnostic for {error:?}"));
            assert_eq!(got, code, "{error}");
            assert!(
                hint.chars().any(|c| ('\u{0a00}'..='\u{0a7f}').contains(&c)),
                "{code} hint must be Punjabi: {hint}"
            );
            assert!(seen.insert(code), "duplicate corpus code {code}");
        }
        assert_eq!(seen.len(), 23);
    }

    #[test]
    fn caret_underlines_token_and_expands_tabs() {
        // Whole name underlined, akhar-counted (ਸਿ = one akhar).
        let source = "ਰੱਖ ਸਿ = ਅਣਜਾਣਨਾਂ + 1;";
        let byte = source.find("ਅਣਜਾਣਨਾਂ").unwrap();
        let (text, caret) = render_caret(source, byte);
        assert_eq!(text, source);
        assert_eq!(caret, "       ^^^^^");
        // Tab expands identically in both lines; single caret on '@'.
        let source = "\tਰੱਖ x = @;";
        let byte = source.find('@').unwrap();
        let (text, caret) = render_caret(source, byte);
        assert_eq!(text, "    ਰੱਖ x = @;");
        assert_eq!(caret, "           ^");
        // Byte position survives trailing text after the number.
        assert_eq!(
            byte_position("cannot assign to immutable 'x' at byte 9। ਮੁੱਲ"),
            Some(9)
        );
        // CRLF line text carries no stray carriage return.
        assert_eq!(locate("ਅ\r\nਬ", 0).2, "ਅ");
    }

    #[test]
    fn locate_counts_akhar_not_bytes() {
        // ਸਿ is one akhar (ਸ + sihari), then space, then bad char at byte 10.
        let source = "ਕੰਮ ਮੁੱਖ() {\n    ਰੱਖ ਸਿ = @;\n}";
        let byte = source.find('@').unwrap();
        let (line, col, text) = locate(source, byte);
        assert_eq!((line, col), (2, 12));
        assert!(text.contains("ਸਿ"));
        assert_eq!(byte_position("unsupported character at byte 42"), Some(42));
        assert_eq!(byte_position("unknown local 'x'"), None);
        assert_eq!(locate("ਅ", 99), (1, 2, "ਅ"));
    }

    #[test]
    fn linker_names_are_validated() {
        for ok in ["lld", "bfd", "/usr/bin/ld.lld"] {
            assert_eq!(check_linker(ok).unwrap(), ok);
        }
        for bad in ["", "-lld", "ld lld", " lld"] {
            assert!(check_linker(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn diagnostic_format_is_exact() {
        // C15 slice 2: exact-format manifest (docs/DIAGNOSTICS.md
        // step 4) — line:column:code + source + caret + sujhaav.
        let source = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਰੱਖ ਨਤੀਜਾ = ਅਣਜਾਣ;\n}";
        let byte = source.find("ਅਣਜਾਣ").unwrap();
        let error = format!("unknown local 'ਅਣਜਾਣ' at byte {byte}");
        assert_eq!(
            Diagnostic::from_error(&error).format(Path::new("sum.nirmal"), source),
            "sum.nirmal:2:14: ਗ਼ਲਤੀ[E106]: unknown local 'ਅਣਜਾਣ' at byte 81\n      ਰੱਖ ਨਤੀਜਾ = ਅਣਜਾਣ;\n               ^^^^\nਸੁਝਾਅ: ਇਹ ਨਾਂ ਪਹਿਲਾਂ ਬਣਾਇਆ ਨਹੀਂ ਗਿਆ — ਸਪੈਲਿੰਗ ਵੇਖੋ, ਜਾਂ ਪਹਿਲਾਂ ਰੱਖ/ਕੰਮ ਨਾਲ ਬਣਾਓ।\n"
        );
        // No stable code yet: location + caret still show, no hint.
        let error = format!("weird internal state at byte {byte}");
        let shown = Diagnostic::from_error(&error).format(Path::new("sum.nirmal"), source);
        assert!(shown.starts_with("sum.nirmal:2:14: ਗ਼ਲਤੀ: weird"), "{shown}");
        assert!(shown.contains("^^^^") && !shown.contains("ਸੁਝਾਅ"), "{shown}");
        // No byte span: code + hint, no invented location.
        assert_eq!(
            Diagnostic::from_error("missing return").format(Path::new("sum.nirmal"), source),
            "sum.nirmal: ਗ਼ਲਤੀ[E102]: missing return\nਸੁਝਾਅ: ਕੰਮ ਦੇ ਅੰਤ ਵਿੱਚ ਵਾਪਸ ਨਾਲ ਜਵਾਬ ਦੇਣਾ ਰਹਿ ਗਿਆ ਹੈ।\n"
        );
        // Neither code nor span: plain, nothing fabricated.
        assert_eq!(
            Diagnostic::from_error("clang failed").format(Path::new("sum.nirmal"), ""),
            "sum.nirmal: ਗ਼ਲਤੀ: clang failed\n"
        );
    }

    #[test]
    fn only_io_builds_link_the_host_runtime() {
        for ir in [
            "declare ptr @nirmal_read(ptr)\n",
            "\ndeclare i32 @nirmal_write(ptr, i32)\n",
        ] {
            assert!(needs_host_io(Action::Build, ir));
            for action in [Action::Object, Action::Ir, Action::Check] {
                assert!(!needs_host_io(action, ir));
            }
        }
        assert!(!needs_host_io(Action::Build, "declare void @llvm.trap()\n"));
    }

    #[test]
    fn staged_runtime_is_self_contained_and_cleaned_after_build() {
        with_source(|root, _| {
            let output = root.join("output");
            for build in [Ok(()), Err("link failed".to_owned())] {
                let actual = with_host_io(&output, |path| {
                    let source = fs::read_to_string(path).unwrap();
                    assert!(!source.contains("#include \"utf8.h\""));
                    assert!(source.contains("static inline int nirmal_utf8("));
                    build.clone()
                });
                assert_eq!(actual, build);
                assert_eq!(fs::read_dir(root).unwrap().count(), 1);
            }
            let occupied = root.join("host_io.c");
            fs::write(&occupied, "other").unwrap();
            assert!(with_host_io(&output, |_| panic!("collision")).is_err());
            assert_eq!(fs::read_to_string(occupied).unwrap(), "other");
        });
    }

    #[test]
    fn occupied_stage_files_and_directories_are_untouched() {
        with_source(|root, input| {
            let file = root.join(format!(".nirmal-{}-0", process::id()));
            let dir = root.join(format!(".nirmal-{}-1", process::id()));
            fs::write(&file, "keep").unwrap();
            fs::create_dir(&dir).unwrap();
            fs::write(dir.join("output"), "also keep").unwrap();
            let out = root.join("program");
            publish(&[input.to_owned()], &out, |tmp| {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let mode = fs::metadata(tmp.parent().unwrap())
                        .unwrap()
                        .permissions()
                        .mode();
                    assert_eq!(mode & 0o077, 0);
                }
                fs::write(tmp, "new").map_err(|e| e.to_string())
            })
            .unwrap();
            assert_eq!(fs::read_to_string(out).unwrap(), "new");
            assert_eq!(fs::read_to_string(file).unwrap(), "keep");
            assert_eq!(fs::read_to_string(dir.join("output")).unwrap(), "also keep");
            assert_eq!(fs::read_dir(root).unwrap().count(), 4);
        });
    }

    #[test]
    fn concurrent_publishers_use_distinct_private_directories() {
        with_source(|root, input| {
            let a = root.join("a");
            let b = root.join("b");
            publish(&[input.to_owned()], &a, |first| {
                fs::write(first, "first").unwrap();
                // Keep both staged outputs alive at once without timing assumptions.
                std::thread::scope(|scope| {
                    scope
                        .spawn(|| {
                            publish(&[input.to_owned()], &b, |second| {
                                assert_ne!(first.parent(), second.parent());
                                fs::write(second, "second").map_err(|e| e.to_string())
                            })
                        })
                        .join()
                        .unwrap()
                        .unwrap();
                });
                assert!(!a.exists());
                assert_eq!(fs::read_to_string(&b).unwrap(), "second");
                Ok(())
            })
            .unwrap();
            assert_eq!(fs::read_to_string(a).unwrap(), "first");
            assert_eq!(fs::read_dir(root).unwrap().count(), 3);
        });
    }

    #[test]
    fn later_module_cannot_be_an_output() {
        with_source(|root, input| {
            let second = root.join("second");
            fs::write(&second, "module").unwrap();
            let sources = [input.to_owned(), second.clone()];
            assert!(publish(&sources, &second, |_| panic!("overwrote module")).is_err());
            #[cfg(unix)]
            {
                let alias = root.join("alias");
                fs::hard_link(&second, &alias).unwrap();
                assert!(publish(&sources, &alias, |_| panic!("overwrote alias")).is_err());
            }
            assert_eq!(fs::read_to_string(second).unwrap(), "module");
        });
    }

    #[test]
    fn formatting_preserves_edits_and_cleans_staging() {
        with_source(|root, input| {
            assert!(write_formatted(input, b"stale", "lost").is_err());
            assert_eq!(fs::read_to_string(input).unwrap(), "source");
            let mode = fs::metadata(input).unwrap().permissions();
            write_formatted(input, b"source", "clean").unwrap();
            assert_eq!(fs::metadata(input).unwrap().permissions(), mode);
            assert_eq!(fs::read_to_string(input).unwrap(), "clean");
            assert_eq!(fs::read_dir(root).unwrap().count(), 1);
            #[cfg(unix)]
            {
                let alias = root.join("alias");
                fs::hard_link(input, &alias).unwrap();
                assert!(write_formatted(input, b"clean", "split").is_err());
                assert_eq!(fs::read_to_string(alias).unwrap(), "clean");
            }
        });
    }

    #[test]
    fn failed_publish_preserves_source_and_prior_output() {
        with_source(|root, input| {
            let out = root.join("program");
            fs::write(&out, "old").unwrap();
            assert!(publish(&[input.to_owned()], input, |_| panic!("source overwrite")).is_err());
            assert!(publish(&[input.to_owned()], &out, |tmp| {
                fs::write(tmp, "incomplete").unwrap();
                Err("failed write".into())
            })
            .is_err());
            assert_eq!(fs::read_to_string(input).unwrap(), "source");
            assert_eq!(fs::read_to_string(out).unwrap(), "old");
            assert_eq!(fs::read_dir(root).unwrap().count(), 2);
        });
    }

    #[test]
    fn stage_exhaustion_does_not_delete_foreign_files() {
        with_source(|root, input| {
            for seq in 0..STAGE_ATTEMPTS {
                fs::write(
                    root.join(format!(".nirmal-{}-{seq}", process::id())),
                    "keep",
                )
                .unwrap();
            }
            let out = root.join("program");
            let err = publish(&[input.to_owned()], &out, |_| panic!("no free directory")).unwrap_err();
            assert!(err.contains("no free staging directory"));
            assert_eq!(fs::read_dir(root).unwrap().count(), 1 + STAGE_ATTEMPTS);
        });
    }
}
