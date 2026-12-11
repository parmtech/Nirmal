// SPDX-License-Identifier: Apache-2.0
//! Offline driver. Only native object generation and linking require Clang.
use nirmal::{check, llvm, normalize_name, parser};
use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{self, Command, ExitCode, Stdio};

const USAGE: &str = "Nirmal • ਨਿਰਮਲ
  nirmal check INPUT
  nirmal emit-ir INPUT [--entry NAME] [--export NAME=ALIAS]... [-o FILE]
  nirmal emit-obj INPUT [--entry NAME] [--export NAME=ALIAS]... [-O0|-O2] -o FILE
  nirmal build INPUT [--entry NAME] [-O0|-O2] -o FILE

Add --single-core to permit explicit shared storage in a serialized program.
build defaults to ਮੁੱਖ. Native builds use clang or NIRMAL_CLANG.
emit-ir writes unoptimized LLVM IR to stdout unless given -o.";
const MAIN: &str = "
define i32 @main() nounwind {
  %result = call i32 @nirmal_entry()
  ret i32 %result
}
";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Check,
    Ir,
    Object,
    Build,
}

struct Options {
    action: Action,
    input: PathBuf,
    output: Option<PathBuf>,
    entry: Option<String>,
    exports: Vec<(String, String)>,
    single_core: bool,
    optimization: &'static str,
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
        Some("emit-ir") => Action::Ir,
        Some("emit-obj") => Action::Object,
        Some("build") => Action::Build,
        _ => return Err(USAGE.to_owned()),
    };
    let input = PathBuf::from(args.next().ok_or("missing input file")?);
    let native = matches!(action, Action::Object | Action::Build);
    let mut output = None;
    let mut entry = None;
    let mut exports = Vec::new();
    let mut single_core = false;
    let mut opt = None;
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
            Some("-O0") if opt.is_none() && native => opt = Some("-O0"),
            Some("-O2") if opt.is_none() && native => opt = Some("-O2"),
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
        input,
        output,
        entry,
        exports,
        single_core,
        optimization: opt.unwrap_or("-O0"),
    }))
}

// Stage in the destination's filesystem and rename only after success.
// A failing compiler or linker must never truncate an earlier build.
fn publish(
    input: &Path,
    path: &Path,
    write: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    if let Ok(metadata) = fs::symlink_metadata(path) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let source = fs::metadata(input).map_err(|e| e.to_string())?;
            if (metadata.dev(), metadata.ino()) == (source.dev(), source.ino()) {
                return Err(format!("refusing to overwrite {path:?}"));
            }
        }
        if !metadata.is_file()
            || path.canonicalize().map_err(|e| e.to_string())?
                == input.canonicalize().map_err(|e| e.to_string())?
        {
            return Err(format!("refusing to overwrite {path:?}"));
        }
    }
    let parent = path.parent().ok_or("invalid output path")?;
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    let parent = parent
        .canonicalize()
        .map_err(|e| format!("{parent:?}: {e}"))?;
    let dir = parent.join(format!(".nirmal-{}", process::id()));
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&dir).map_err(|e| format!("{dir:?}: {e}"))?;
    let tmp = dir.join("output");
    let result =
        write(&tmp).and_then(|()| fs::rename(&tmp, path).map_err(|e| format!("{path:?}: {e}")));
    let _ = fs::remove_dir_all(&dir);
    result
}

fn native(ir: &str, opts: &Options, out: &Path) -> Result<(), String> {
    let clang = env::var_os("NIRMAL_CLANG").unwrap_or_else(|| "clang".into());
    let mut cmd = Command::new(&clang);
    cmd.args([
        "--target=x86_64-unknown-linux-gnu",
        opts.optimization,
        "-x",
        "ir",
        "-",
    ]);
    if opts.action == Action::Object {
        cmd.arg("-c");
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

fn compile(opts: &Options) -> Result<(), String> {
    let bytes = fs::read(&opts.input).map_err(|e| e.to_string())?;
    let source = std::str::from_utf8(&bytes)
        .map_err(|e| format!("invalid UTF-8 at byte {}", e.valid_up_to()))?;
    let module = parser::parse_module(source)?;
    if !module.storage.is_empty() && !opts.single_core {
        return Err("shared storage requires --single-core and serialized calls".into());
    }
    if opts.action == Action::Check {
        return check::check_module(&module.functions, &module.storage);
    }
    let exports: Vec<_> = opts
        .exports
        .iter()
        .map(|(name, alias)| (name.as_str(), alias.as_str()))
        .collect();
    let mut ir = llvm::emit_module(
        &module.functions,
        &module.storage,
        opts.entry.as_deref(),
        &exports,
    )?;
    if opts.action == Action::Build {
        ir.push_str(MAIN);
    }
    if let Some(out) = &opts.output {
        publish(&opts.input, out, |tmp| {
            if opts.action == Action::Ir {
                fs::write(tmp, &ir).map_err(|e| e.to_string())
            } else {
                native(&ir, opts, tmp)
            }
        })
    } else {
        io::stdout()
            .lock()
            .write_all(ir.as_bytes())
            .map_err(|e| e.to_string())
    }
}

fn main() -> ExitCode {
    match options() {
        Ok(None) => return ExitCode::SUCCESS,
        Ok(Some(opts)) => match compile(&opts) {
            Ok(()) => return ExitCode::SUCCESS,
            Err(e) => eprintln!("{}: ਗ਼ਲਤੀ: {e}", opts.input.display()),
        },
        Err(e) => eprintln!("nirmal: {e}"),
    }
    ExitCode::FAILURE
}
