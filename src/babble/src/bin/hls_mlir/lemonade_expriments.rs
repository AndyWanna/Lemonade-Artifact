use babble::det::HashSet;
use core::f64;
use std::fmt::{Display, Formatter, Result as FmtResult, Write as FmtWrite};
use std::panic;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;
use std::{fs, io};

use babble::teachable::Teachable;
use egg::*;
use itertools::Itertools;
use log::{debug, info};

use crate::cpp_array_sizes::annotate_mlir_with_static_sizes;
use crate::hls_beam::{GroupedAnalysis, LibExtractorWithManyCF};
use crate::hls_beam_experiment::LemonadeExperiment;
use crate::lang::MLIRLang;
use crate::mlir_lang::{mlir_files_to_recexprs, MLIRRecExprParser, RecExprToMLIR};
use crate::specrewrites::get_rewrites;

use babble::ast_node::{combine_rec_exprs, AstNode, Expr, Pretty};
use clap::{ArgAction, Parser};
use rayon::prelude::*;

type HLSIR = AstNode<MLIRLang>;
type HLSAST = RecExpr<HLSIR>;


const CGEIST: &str = "cgeist";
const POLYGEIST_OPT: &str = "polygeist-opt";
const SCALEHLS_OPT: &str = "scalehls-opt";
const SCALEHLS_TRANSLATE: &str = "scalehls-translate";

#[derive(Parser)]
#[clap(version, author, about)]
pub struct Opts {
    /// Optional file with domain-specific rewrites.
    #[clap(long)]
    pub dsr: Option<PathBuf>,

    /// The beam sizes to use for the beam extractor
    #[clap(long, default_value = "1000")] // do i need to change this to stop memory leaking?
    pub beam: usize,

    /// The number of libs to learn at a time
    #[clap(long, default_value = "1")]
    pub lp: usize,

    /// The number of rounds of lib learning to run
    #[clap(long, default_value_t = 1)]
    pub rounds: usize,

    /// The number of dsrs iters to run
    #[clap(long, default_value_t = 3, short = 'x')]
    pub explore: usize,

    /// With Arith Rewrites
    #[clap(long, default_value_t = false, short='a', action=ArgAction::SetTrue)]
    pub arith: bool,

    /// With Array (Load/Store) Rewrites
    #[clap(long, default_value_t = false, short='m', action=ArgAction::SetTrue)]
    pub array: bool,

    /// With Expand Rewrites
    #[clap(long, default_value_t = false, short='e', action=ArgAction::SetTrue)]
    pub expand: bool,

    /// With Unroll Rewrite
    #[clap(long, default_value_t = false, short='u', action=ArgAction::SetTrue)]
    pub unroll: bool,

    #[clap(long, default_value_t = false, short='b', action=ArgAction::SetTrue)]
    pub split: bool,

    /// With Area Oriented Extractor
    #[clap(long, default_value_t = true, action=ArgAction::SetTrue)]
    pub ae: bool,

    /// With Delay Oriented Extractor
    #[clap(long, default_value_t = false, action=ArgAction::SetTrue)]
    pub de: bool,

    /// Input C/C++ source file or directory.
    /// Each `*.c` / `*.cpp` / `*.cc` is one translation unit (one `RecExpr` per file).
    /// Local `#include "..."` files are discovered per TU and passed to cgeist (`-I`) and
    /// to MLIR size annotation (merged source).
    #[clap(long, parse(from_os_str))]
    pub cpp_in: PathBuf,

    /// Run the C-to-C test suite on all test groups under --tests-root
    #[clap(long, default_value_t = false, action=ArgAction::SetTrue)]
    pub test_c2c: bool,

    /// Skip the C/C++ -> MLIR frontend (Polygeist + ScaleHLS) and read the
    /// already-lowered `pre_opt_mlir/*.mlir` of the group (files named
    /// `pre_scale_*` are ignored). Lets Lemonade run without Polygeist.
    #[clap(long, default_value_t = false, action=ArgAction::SetTrue)]
    pub from_mlir: bool,

    /// Skip the final MLIR -> HLS C++ step (needs `scalehls-opt` and
    /// `scalehls-translate`). The run then reports the step as skipped.
    #[clap(long, default_value_t = false, action=ArgAction::SetTrue)]
    pub skip_cpp: bool,
}

/// The lowered, per-program MLIR inputs of a group, in a stable order.
fn pre_opt_mlir_inputs(pre_opt_mlir_dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut paths: Vec<PathBuf> = fs::read_dir(pre_opt_mlir_dir)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension().and_then(|s| s.to_str()) == Some("mlir")
                && !p
                    .file_name()
                    .and_then(|s| s.to_str())
                    .is_some_and(|n| n.starts_with("pre_scale_"))
        })
        .collect();
    paths.sort();
    if paths.is_empty() {
        return Err(io::Error::other(format!(
            "--from-mlir: no *.mlir inputs in {}",
            pre_opt_mlir_dir.display()
        )));
    }
    Ok(paths)
}

/// If `line` is `#include "local.h"`, returns `Some("local.h")` for a path
/// resolvable next to the including file (not system `<...>` includes).
fn quote_include_file(line: &str) -> Option<&str> {
    let line = line.trim();
    let rest = line.strip_prefix("#include")?;
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('"')?;
    rest.split('"').next()
}

/// Expands a translation unit to a single string for [`annotate_mlir_with_static_sizes`]:
/// follows `#include "..."` to files in the same directory as each including file
/// (standard `"` include rules), inlines their contents, and skips headers already
/// seen (include-guard safe). Unresolved quote-includes are left as `#include` lines.
fn expand_local_quote_includes(
    path: &Path,
    visited: &mut HashSet<PathBuf>,
    out: &mut String,
) -> io::Result<()> {
    let key = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if !visited.insert(key) {
        return Ok(());
    }
    let content = fs::read_to_string(path)?;
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    for line in content.lines() {
        if let Some(inc_name) = quote_include_file(line) {
            let inc_path = parent.join(inc_name.trim());
            if inc_path.is_file() {
                expand_local_quote_includes(&inc_path, visited, out)?;
                continue;
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    Ok(())
}

/// C/C++ sources as one string for size annotation (local `#include "..."` trees inlined).
fn cpp_source_for_annotation(cpp_path: &Path) -> io::Result<String> {
    let mut visited = HashSet::default();
    let mut out = String::new();
    expand_local_quote_includes(cpp_path, &mut visited, &mut out)?;
    Ok(out)
}

/// One translation unit: local `#include "..."` graph for a root `.c`/`.cpp`/`.cc`.
struct LocalTranslationUnit {
    /// Transitive `#include "..."` targets (excluding the root file), in walk order.
    resolved_includes: Vec<PathBuf>,
    /// Parent dirs of every file in the TU closure, for cgeist `-I` (deduped).
    include_dirs: Vec<PathBuf>,
}

/// DFS order of first visit, matching [`expand_local_quote_includes`] (line order, skip duplicates).
fn collect_quote_include_walk_order(
    path: &Path,
    visited: &mut HashSet<PathBuf>,
    order: &mut Vec<PathBuf>,
) -> io::Result<()> {
    let key = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if !visited.insert(key) {
        return Ok(());
    }
    order.push(path.to_path_buf());
    let content = fs::read_to_string(path)?;
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    for line in content.lines() {
        if let Some(inc_name) = quote_include_file(line) {
            let inc_path = parent.join(inc_name.trim());
            if inc_path.is_file() {
                collect_quote_include_walk_order(&inc_path, visited, order)?;
            }
        }
    }
    Ok(())
}

fn unique_sorted_parent_dirs(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = paths
        .iter()
        .filter_map(|p| p.parent())
        .map(|d| fs::canonicalize(d).unwrap_or_else(|_| d.to_path_buf()))
        .collect();
    dirs.sort();
    dirs.dedup();
    dirs
}

/// Parses `#include "..."` from `entry` (transitively) to find co-located headers and
/// the set of `-I` directories that cover this TU.
fn local_translation_unit(entry: &Path) -> io::Result<LocalTranslationUnit> {
    let mut visited = HashSet::default();
    let mut order = Vec::new();
    collect_quote_include_walk_order(entry, &mut visited, &mut order)?;
    let entry_buf = entry.to_path_buf();
    let resolved_includes: Vec<PathBuf> =
        order.iter().filter(|p| *p != &entry_buf).cloned().collect();
    let include_dirs = unique_sorted_parent_dirs(&order);
    Ok(LocalTranslationUnit {
        resolved_includes,
        include_dirs,
    })
}

/// Lowers a C/C++ source file to MLIR using Polygeist (`cgeist`) followed by
/// `polygeist-opt --lower-affine` to convert affine ops to scf.
///
/// `include_dirs` are passed as repeated `-I` so headers reachable from nested paths
/// match the same resolution as [`local_translation_unit`]. [`Command::current_dir`]
/// is the source file’s parent; the input file is passed as **only the file name** so
/// it resolves inside that directory (a full relative path from the repo root would be
/// wrong once `current_dir` is `cpp/`).
#[allow(clippy::too_many_lines)]
fn cpp_to_mlir_new(cpp_path: &Path, mlir_out_path: &Path, include_dirs: &[PathBuf]) -> io::Result<()> {
    let src_dir = cpp_path.parent().unwrap_or_else(|| Path::new("."));
    let input_in_src_dir = cpp_path
        .file_name()
        .map(PathBuf::from)
        .unwrap_or_else(|| cpp_path.to_path_buf());

    // Stage 1: cgeist -memref-fullrank
    let mut cmd = Command::new(CGEIST);
    cmd.current_dir(src_dir);
    for d in include_dirs {
        cmd.arg("-I").arg(d);
    }
    cmd.args(["-function=*", "-S", "-O0", "-memref-fullrank"])
        .arg(&input_in_src_dir);
    let cgeist_output = cmd
        .output()
        .map_err(|e| io::Error::other(format!("cgeist failed to start: {e}")))?;

    if !cgeist_output.status.success() {
        let stderr = String::from_utf8_lossy(&cgeist_output.stderr);
        let stdout = String::from_utf8_lossy(&cgeist_output.stdout);
        let detail = if stderr.trim().is_empty() && !stdout.trim().is_empty() {
            format!("stdout:\n{stdout}")
        } else {
            stderr.into_owned()
        };
        return Err(io::Error::other(format!("cgeist failed:\n{detail}")));
    }

    if let Some(parent) = mlir_out_path.parent() {
        fs::create_dir_all(parent)?;
    }

    // Stage 2a: scalehls-opt --scalehls-scf-iter-args-to-memref
    // (pipe cgeist stdout in via stdin)
    let iter_args_output = Command::new(SCALEHLS_OPT)
        .args(["--scalehls-scf-iter-args-to-memref"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            child
                .stdin
                .as_mut()
                .unwrap()
                .write_all(&cgeist_output.stdout)?;
            child.wait_with_output()
        })
        .map_err(|e| {
            io::Error::other(format!(
                "scalehls-opt --scalehls-scf-iter-args-to-memref failed to start: {e}"
            ))
        })?;

    if !iter_args_output.status.success() {
        let stderr = String::from_utf8_lossy(&iter_args_output.stderr);
        return Err(io::Error::other(format!(
            "scalehls-opt --scalehls-scf-iter-args-to-memref failed:\n{stderr}"
        )));
    }

    debug!("iter_args_output: {:?}", String::from_utf8_lossy(&iter_args_output.stdout));

    // Stage 2b: polygeist-opt --raise-scf-to-affine
    let raise_output = Command::new(POLYGEIST_OPT)
        .args(["--raise-scf-to-affine"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            child
                .stdin
                .as_mut()
                .unwrap()
                .write_all(&iter_args_output.stdout)?;
            child.wait_with_output()
        })
        .map_err(|e| {
            io::Error::other(format!(
                "polygeist-opt --raise-scf-to-affine failed to start: {e}"
            ))
        })?;

    if !raise_output.status.success() {
        let stderr = String::from_utf8_lossy(&raise_output.stderr);
        return Err(io::Error::other(format!(
            "polygeist-opt --raise-scf-to-affine failed:\n{stderr}"
        )));
    }

    debug!("raise_output: {:?}", String::from_utf8_lossy(&raise_output.stdout));

    // Save intermediate: output before final scalehls-opt passes
    let pre_mlir_path = mlir_out_path.with_file_name(format!(
        "pre_scale_{}",
        mlir_out_path.file_name().unwrap().to_string_lossy()
    ));
    fs::write(&pre_mlir_path, &raise_output.stdout)?;
    println!(
        "[c_to_c] Wrote pre-scale MLIR to {}",
        pre_mlir_path.display()
    );

    // Stage 3: scalehls-opt [rest of passes]
    let mlir_opt_output = Command::new(SCALEHLS_OPT)
        .args([
            // "--affine-scalrep",
            "--scalehls-affine-loop-perfection",
            "--scalehls-remove-variable-bound",
            // "--scalehls-affine-loop-order-opt",
            // "--scalehls-affine-store-forward",
            // "--scf-for-loop-canonicalization",
            "--affine-simplify-structures",
            // "--scalehls-simplify-affine-if",
            "--canonicalize",
            "--cse",
            "--lower-affine",  
        ])
        .arg(&pre_mlir_path)
        .output()
        .map_err(|e| io::Error::other(format!("scalehls-opt failed to start: {e}")))?;

    if !mlir_opt_output.status.success() {
        let stderr = String::from_utf8_lossy(&mlir_opt_output.stderr);
        return Err(io::Error::other(format!(
            "scalehls-opt passes failed:\n{stderr}"
        )));
    }

    // Save final output: after all scalehls-opt passes
    fs::write(mlir_out_path, &mlir_opt_output.stdout)?;
    println!("[c_to_c] Wrote lowered MLIR to {}", mlir_out_path.display());
    Ok(())
}

#[allow(clippy::too_many_lines)]
fn cpp_to_mlir(cpp_path: &Path, mlir_out_path: &Path, include_dirs: &[PathBuf]) -> io::Result<()> {
    let src_dir = cpp_path.parent().unwrap_or_else(|| Path::new("."));
    let input_in_src_dir = cpp_path
        .file_name()
        .map(PathBuf::from)
        .unwrap_or_else(|| cpp_path.to_path_buf());

    // Stage 1: cgeist -memref-fullrank
    let mut cmd = Command::new(CGEIST);
    cmd.current_dir(src_dir);
    for d in include_dirs {
        cmd.arg("-I").arg(d);
    }
    cmd.args(["-function=*", "-S", "-O0", "-memref-fullrank", "--raise-scf-to-affine"])
        .arg(&input_in_src_dir);
    let cgeist_output = cmd
        .output()
        .map_err(|e| io::Error::other(format!("cgeist failed to start: {e}")))?;

    if !cgeist_output.status.success() {
        let stderr = String::from_utf8_lossy(&cgeist_output.stderr);
        let stdout = String::from_utf8_lossy(&cgeist_output.stdout);
        let detail = if stderr.trim().is_empty() && !stdout.trim().is_empty() {
            format!("stdout:\n{stdout}")
        } else {
            stderr.into_owned()
        };
        return Err(io::Error::other(format!("cgeist failed:\n{detail}")));
    }

    if let Some(parent) = mlir_out_path.parent() {
        fs::create_dir_all(parent)?;
    }

    // Save intermediate: output before final scalehls-opt passes
    let pre_mlir_path = mlir_out_path.with_file_name(format!(
        "pre_scale_{}",
        mlir_out_path.file_name().unwrap().to_string_lossy()
    ));
    fs::write(&pre_mlir_path, &cgeist_output.stdout)?;
    println!(
        "[c_to_c] Wrote pre-scale MLIR to {}",
        pre_mlir_path.display()
    );

    // Stage 3: scalehls-opt [rest of passes]
    let mlir_opt_output = Command::new(SCALEHLS_OPT)
        .args([
            "--scalehls-affine-loop-perfection",
            // "--scalehls-bufferize-dataflow",
            // "--convert-bufferization-to-memref",
            "--scalehls-remove-variable-bound",
            // "--scalehls-affine-loop-order-opt",
            // "--scalehls-affine-store-forward",
            // "--scf-for-loop-canonicalization",
            // "--affine-scalrep",
            "--affine-simplify-structures",
            "--scalehls-simplify-affine-if",
            "--canonicalize",
            "--cse",
            "--lower-affine",  
        ])
        .arg(&pre_mlir_path)
        .output()
        .map_err(|e| io::Error::other(format!("scalehls-opt failed to start: {e}")))?;

    if !mlir_opt_output.status.success() {
        let stderr = String::from_utf8_lossy(&mlir_opt_output.stderr);
        return Err(io::Error::other(format!(
            "scalehls-opt passes failed:\n{stderr}"
        )));
    }

    // Save final output: after all scalehls-opt passes
    fs::write(mlir_out_path, &mlir_opt_output.stdout)?;
    println!("[c_to_c] Wrote lowered MLIR to {}", mlir_out_path.display());
    Ok(())
}


/// Parses an MLIR file on disk into a `RecExpr` AST.
fn parse_mlir_to_recexpr(mlir_path: &Path) -> (HLSAST, usize, crate::mlir_fixer::Recorded) {
    let mlir_text = fs::read_to_string(mlir_path)
        .unwrap_or_else(|e| panic!("Failed to read MLIR file {}: {}", e, mlir_path.display()));

    let mut parser = MLIRRecExprParser::default();
    let (recexpr, _root_id, lib_count) = parser.mlir_to_expr(&mlir_text);
    println!(
        "[c_to_c] Parsed MLIR ({} nodes) from {}",
        recexpr.as_ref().len(),
        mlir_path.display()
    );
    // single-file input is program p0
    let mut recorded = crate::mlir_fixer::Recorded::default();
    recorded.funcs.extend(parser.recorded.into_iter().map(|mut r| {
        r.tag = format!("{}_p0", r.tag);
        r.source = mlir_path.display().to_string();
        r
    }));
    (recexpr, lib_count, recorded)
}

/// Converts a `RecExpr` back to MLIR text and writes it to the given path.
fn recexpr_to_mlir_file(recexpr: &HLSAST, mlir_out_path: &Path) -> io::Result<()> {
    let mut converter = RecExprToMLIR::new();
    let mlir_text = converter.convert(recexpr);

    if let Some(parent) = mlir_out_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(mlir_out_path, &mlir_text)?;
    println!("[c_to_c] Wrote RecExpr MLIR to {}", mlir_out_path.display());
    Ok(())
}

/// Re-emits well-formed arch MLIR from the saved .lmd + typed pre_opt MLIR,
/// recovering the types and program/top structure the native RecExpr printer
/// still drops (`crate::mlir_fixer`). An external Python fixer can be used
/// instead (LEMONADE_MLIR_FIXER_PATH).
///
/// Controlled by `LEMONADE_MLIR_FIXER`:
///   unset / "1" — native fixer; on failure fall back to the Python script,
///                 then to the untouched native printer output
///   "python"    — force the Python script (oracle mode)
///   "0"         — skip (native printer output only)
/// `LEMONADE_MLIR_FIXER_PATH` overrides the Python script location.
fn fix_arch_mlir(
    group_dir: &Path,
    arch_mlir: &Path,
    recexpr: &HLSAST,
    recorded: &crate::mlir_fixer::Recorded,
) -> bool {
    let mode = std::env::var("LEMONADE_MLIR_FIXER").unwrap_or_default();
    if mode == "0" {
        return false;
    }
    if mode != "python" {
        // preserve the native printer output for debugging / diffing
        let native = arch_mlir.with_extension("native.mlir");
        let _ = fs::copy(arch_mlir, &native);
        // natural path: in-memory RecExpr + facts recorded at lowering time.
        // Fall back to the text path only if the bridge cannot represent the
        // expression.
        let fixed = crate::mlir_fixer::fix_group_from_recexpr(
            group_dir,
            recexpr,
            Some(recorded),
            false,
        )
        .or_else(|e| {
            println!("[c_to_c] MLIR fixer (recorded) failed ({e}); trying .lmd file path");
            crate::mlir_fixer::fix_group(group_dir, false)
        });
        match fixed {
            Ok(text) => match fs::write(arch_mlir, text) {
                Ok(()) => {
                    println!("[c_to_c] MLIR fixer (native) rewrote {}", arch_mlir.display());
                    return true;
                }
                Err(e) => println!(
                    "[c_to_c] MLIR fixer (native) could not write output ({e}); trying Python fixer"
                ),
            },
            Err(e) => {
                println!("[c_to_c] MLIR fixer (native) failed ({e}); trying Python fixer");
            }
        }
    }
    let script = std::env::var("LEMONADE_MLIR_FIXER_PATH").unwrap_or_else(|_| {
        "fix_lemonade_mlir.py".to_string()
    });
    if !Path::new(&script).exists() {
        println!("[c_to_c] MLIR fixer not found at {script}; keeping native output");
        return false;
    }
    // preserve the native printer output for debugging / diffing
    let native = arch_mlir.with_extension("native.mlir");
    let _ = fs::copy(arch_mlir, &native);
    let out = Command::new("python3")
        .arg(&script)
        .arg(group_dir)
        .arg("-o")
        .arg(arch_mlir)
        .output();
    match out {
        Ok(o) if o.status.success() => {
            println!("[c_to_c] MLIR fixer rewrote {}", arch_mlir.display());
            true
        }
        Ok(o) => {
            println!(
                "[c_to_c] MLIR fixer failed ({}); restoring native output:\n{}",
                o.status,
                String::from_utf8_lossy(&o.stderr)
            );
            let _ = fs::copy(&native, arch_mlir);
            false
        }
        Err(e) => {
            println!("[c_to_c] MLIR fixer could not run ({e}); keeping native output");
            let _ = fs::copy(&native, arch_mlir);
            false
        }
    }
}

/// Raises MLIR back to C/C++ via the `EmitC` dialect:
///   1. `mlir-opt --convert-to-emitc` (LLVM 21 — converts arith/scf/func/memref → emitc)
///   2. `mlir-translate --mlir-to-cpp`
///
/// Requires all memref types to be statically sized (no `?` dimensions).
/// Use [`annotate_mlir_with_static_sizes`] beforehand to replace dynamic dims.
fn mlir_to_cpp(mlir_path: &Path, cpp_out_path: &Path) -> io::Result<()> {
    // The arch MLIR must be passed in: without it scalehls-opt reads an empty
    // stdin and the emitted C++ is header-only (a silent false PASS).
    let lowered = Command::new(SCALEHLS_OPT)
    .arg(mlir_path)
    .args([
        "--affine-simplify-structures",
        "--scalehls-simplify-affine-if",
        "--scalehls-affine-store-forward",
        "--canonicalize",
        "--cse",  
        "--affine-scalrep",
    ])
        .output()
        .map_err(|e| {
            io::Error::other(format!("scalehls-opt hls-c-prep failed to start: {e}"))
        })?;

    if !lowered.status.success() {
        let stderr = String::from_utf8_lossy(&lowered.stderr);
        return Err(io::Error::other(format!(
            "scalehls-opt hls-c-prep failed:\n{stderr}"
        )));
    }

    let translate_output = Command::new(SCALEHLS_TRANSLATE)
        .args(["--scalehls-emit-hlscpp"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            child.stdin.as_mut().unwrap().write_all(&lowered.stdout)?;
            child.wait_with_output()
        })
        .map_err(|e| {
            io::Error::other(format!("scalehls-translate ---scalehls-emit-hlscpp failed to start: {e}"))
        })?;

    if !translate_output.status.success() {
        let stderr = String::from_utf8_lossy(&translate_output.stderr);
        return Err(io::Error::other(format!(
            "scalehls-translate ---scalehls-emit-hlscpp failed:\n{stderr}"
        )));
    }

    // Guard against a header-only translation unit being reported as success.
    let emitted = String::from_utf8_lossy(&translate_output.stdout);
    if !emitted.lines().any(|l| l.starts_with("void ")) {
        return Err(io::Error::other(format!(
            "scalehls-translate emitted no function definitions for {}",
            mlir_path.display()
        )));
    }

    if let Some(parent) = cpp_out_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(cpp_out_path, &translate_output.stdout)?;
    println!("[c_to_c] Wrote C++ output to {}", cpp_out_path.display());
    Ok(())
}

/// Converts a C/C++ file to Annotated MLIR ready to be converted to RecExpr.
///
/// Steps:
///     - C/C++ -> MLIR         (cgeist + polygeist-opt --lower-affine)
///     - Annotate static sizes  (replace dynamic `?` dims from C++ source)
fn cpp_to_annotated_mlir(cpp_in: &Path, pre_opt_mlir: &Path) {
    let tu = local_translation_unit(cpp_in).unwrap_or_else(|e| {
        panic!(
            "local_translation_unit failed for {}: {}",
            cpp_in.display(),
            e
        )
    });
    println!(
        "[c_to_c] TU {} — {} local include file(s), {} -I dir(s)",
        cpp_in.display(),
        tu.resolved_includes.len(),
        tu.include_dirs.len()
    );

    // Step 1: C++ -> MLIR (cgeist sees same `-I` set as our include graph)
    cpp_to_mlir(cpp_in, pre_opt_mlir, &tu.include_dirs)
        .unwrap_or_else(|e| panic!("cpp_to_mlir failed: {}", e));

    // // Step 2: Annotate pre-opt MLIR with static memref sizes from the merged TU source.
    // //         `#define` and array sizes often live in `.h` files; merge local
    // //         `#include "..."` trees so [`parse_cpp_array_sizes`] sees them.
    // let cpp_source = cpp_source_for_annotation(cpp_in)
    //     .unwrap_or_else(|e| panic!("Failed to read / expand C/C++ source {}: {}", e, cpp_in.display()));
    // let mlir_text = fs::read_to_string(pre_opt_mlir)
    //     .unwrap_or_else(|e| panic!("Failed to read MLIR {}: {}", e, pre_opt_mlir.display()));
    // let annotated_mlir = annotate_mlir_with_static_sizes(&mlir_text, &cpp_source);
    // fs::write(pre_opt_mlir, &annotated_mlir)
    //     .unwrap_or_else(|e| panic!("Failed to write annotated MLIR: {}", e));
}

// ─── Multi-file / directory helpers ─────────────────────────────────────

/// Compiles each `*.c` / `*.cpp` / `*.cc` in `cpp_dir` to its own `RecExpr` (one TU per file).
/// Headers are not compiled alone; each TU’s local `#include "..."` graph feeds cgeist and annotation.
///
/// MLIR files are written into `mlir_out_dir` with the same stem as the
/// source file.  Compilation failures are printed as warnings and skipped.
/// Uses cpp_to_recexpr
fn cpp_dir_to_recexprs(
    cpp_dir: &Path,
    mlir_out_dir: &Path,
) -> (Vec<HLSAST>, usize, crate::mlir_fixer::Recorded) {
    fs::create_dir_all(mlir_out_dir).unwrap_or_else(|e| {
        panic!(
            "Cannot create MLIR output dir {}: {}",
            e,
            mlir_out_dir.display()
        )
    });

    let mut entries: Vec<_> = fs::read_dir(cpp_dir)
        .unwrap_or_else(|e| panic!("Cannot read directory {}: {}", e, cpp_dir.display()))
        .filter_map(Result::ok)
        .filter(|e| {
            let p = e.path();
            p.is_file()
                && matches!(
                    p.extension().and_then(|s| s.to_str()),
                    Some("cpp" | "c" | "cc")
                )
        })
        .collect();

    entries.sort_by_key(std::fs::DirEntry::path);

    let mlir_paths = entries
        .iter()
        .map(|entry| {
            let cpp_path = entry.path();
            let stem = cpp_path.file_stem().unwrap().to_str().unwrap();
            let mlir_path = mlir_out_dir.join(format!("{stem}.mlir"));
            cpp_to_annotated_mlir(&cpp_path, &mlir_path);
            mlir_path
        })
        .collect_vec();

    let (rec_exprs, offset, recorded) = mlir_files_to_recexprs(&mlir_paths);
    // let mlir_paths = cpp_paths.iter().map(|cpp_path| {
    //     let stem = cpp_path.file_stem().unwrap().to_str().unwrap();
    //     mlir_out_dir.join(format!("{stem}.mlir"))
    // }).collect_vec();

    // let rec_exprs = cpp_paths.iter().zip(mlir_paths).map(|(cpp_path, mlir_path)| cpp_to_recexpr(&cpp_path, &mlir_path)).collect_vec();

    println!(
        "[c_to_c] Compiled {}/{} source file(s) from {}",
        rec_exprs.len(),
        entries.len(),
        cpp_dir.display()
    );

    (rec_exprs, offset, recorded)
}

/// Unified entry point: accepts either a single C/C++ file or a directory of sources.
/// Returns a `Vec<RecExpr>` — one element for a single file, or one per `*.c`/`.cpp`/`.cc`
/// in a directory. Local `#include "..."` graphs are resolved per TU for cgeist and annotation.
/// The `ProgList` wrapping is left to the caller (e.g. via `combine_exprs`).
pub fn cpp_input_to_recexprs(
    input: &Path,
    mlir_out_dir: &Path,
) -> (Vec<HLSAST>, usize, crate::mlir_fixer::Recorded) {
    if input.is_dir() {
        println!("[c_to_c] Input is a directory — compiling all C/C++ files");
        cpp_dir_to_recexprs(input, mlir_out_dir)
    } else {
        println!("[c_to_c] Input is a single file");
        let stem = input.file_stem().unwrap().to_str().unwrap();
        let mlir_path = mlir_out_dir.join(format!("{stem}.mlir"));
        cpp_to_annotated_mlir(input, &mlir_path);
        let (recexpr, lib_count, recorded) = parse_mlir_to_recexpr(&mlir_path);
        (vec![recexpr], lib_count, recorded)
    }
}

// ─── Lemonade test suite ──────────────────────────────────────────────────

pub struct LemonadeFlowTestResult {
    pub group_name: String,
    pub passed: bool,
    pub failed_step: Option<String>,
    pub error_msg: Option<String>,
    pub elapsed_secs: f64,
    pub lemonade_secs: f64,
    pub mlir_size: Option<usize>,
    /// The MLIR -> C++ step was skipped on request (`--skip-cpp`).
    pub cpp_skipped: bool,
}

impl LemonadeFlowTestResult {
    fn failed(name: &str, step: &str, error: &str, start: Instant) -> Self {
        Self {
            group_name: name.to_string(),
            passed: false,
            failed_step: Some(step.to_string()),
            error_msg: Some(error.to_string()),
            elapsed_secs: start.elapsed().as_secs_f64(),
            lemonade_secs: f64::NAN,
            mlir_size: None,
            cpp_skipped: false,
        }
    }

    fn ok(name: &str, start: Instant, lemonade_secs: f64, mlir_size: usize) -> Self {
        Self {
            group_name: name.to_string(),
            passed: true,
            failed_step: None,
            error_msg: None,
            elapsed_secs: start.elapsed().as_secs_f64(),
            lemonade_secs,
            mlir_size: Some(mlir_size),
            cpp_skipped: false,
        }
    }
}

impl Display for LemonadeFlowTestResult {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        if self.passed {
            let size_str = self.mlir_size.map_or("N/A".to_string(), |s| s.to_string());
            write!(
                f,
                "[PASS] {} (wall: {:.2}s, lemonade: {:.2}s, mlir_size: {}{})",
                self.group_name,
                self.elapsed_secs,
                self.lemonade_secs,
                size_str,
                if self.cpp_skipped { ", C++ step skipped" } else { "" }
            )
        } else {
            writeln!(f, "[FAIL] {} ({:.2}s)", self.group_name, self.elapsed_secs)?;
            writeln!(
                f,
                "       Step:  {}",
                self.failed_step.as_deref().unwrap_or("?")
            )?;
            write!(
                f,
                "       Error: {}",
                self.error_msg.as_deref().unwrap_or("?")
            )
        }
    }
}

fn get_directory_names(cpp_in: &Path) -> (PathBuf, PathBuf) {
    if cpp_in.is_file() {
        // Single .cpp file: create `<parent>/<stem>/cpp/` and copy the file there.
        let parent = cpp_in.parent().unwrap_or_else(|| Path::new("."));
        let stem = cpp_in
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("Input file has no valid UTF-8 stem");

        let group_dir = parent.join(stem);
        let cpp_dir = group_dir.join("cpp");

        if let Err(e) = fs::create_dir_all(&cpp_dir) {
            panic!("Failed to create cpp dir {}: {e}", cpp_dir.display());
        }

        // Copy the input file into the cpp/ directory so the rest of the pipeline
        // can treat this like the standard "group with cpp dir" layout.
        let file_name = cpp_in.file_name().unwrap();
        let dest = cpp_dir.join(file_name);
        if let Err(e) = fs::copy(cpp_in, &dest) {
            panic!("Failed to copy {} to {}: {e}");
        }

        (group_dir, cpp_dir)
    } else if cpp_in.is_dir() {
        let name = cpp_in
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();

        if name.ends_with("_cpp") {
            // Directory ending in `_cpp`: treat this as the cpp/ dir and
            // create a sibling group directory with the suffix stripped.
            let base = &name[..name.len() - "_cpp".len()];
            let parent = cpp_in.parent().unwrap_or_else(|| Path::new("."));
            let group_dir = parent.join(base);

            if let Err(e) = fs::create_dir_all(&group_dir) {
                panic!("Failed to create group dir {}: {e}", group_dir.display());
            }

            (group_dir, cpp_in.to_path_buf())
        } else {
            // Treat `cpp_in` as the group directory. If it already has a `cpp/`
            // subdir, use that; otherwise, assume the directory itself is the
            // cpp dir (e.g., a flat directory of .cpp files).
            let group_dir = cpp_in.to_path_buf();
            let candidate_cpp_dir = group_dir.join("cpp");
            let cpp_dir = if candidate_cpp_dir.is_dir() {
                candidate_cpp_dir
            } else {
                group_dir.clone()
            };
            (group_dir, cpp_dir)
        }
    } else {
        panic!("Input path is neither a file nor a directory",);
    }
}

/// Runs the full lemonade pipeline for a single C/C++ input.
///
/// `cpp_in` can be:
/// - a *group directory* (we expect/construct `cpp/`, `pre_opt_mlir/`, `arch_opt_mlir/`, `arch_opt_cpp/`)
/// - a single `.cpp` file (we create a sibling group directory named after the stem and place the file in `group_dir/cpp/`)
/// - a directory whose name ends with `_cpp` (treated as the `cpp/` dir; we create a sibling group directory with the `_cpp` suffix stripped)
///
/// Output layout:
///   `group_dir/pre_opt_mlir/`                 — one MLIR per source file
///   `group_dir/arch_opt_mlir/<leaf>_arch.mlir` — combined MLIR after `RecExpr` round-trip
///   `group_dir/arch_opt_cpp/<leaf>_arch.cpp`   — raised C++ output
pub fn run_single_lemonade_test(display_name: &str, opts: &Opts) -> LemonadeFlowTestResult {
    let cpp_in = &opts.cpp_in;
    let start = Instant::now();

    // Normalize `cpp_in` into a logical `group_dir` plus the directory that actually
    // holds the C/C++ sources (`cpp_dir`), handling the three forms described above.
    let (group_dir, cpp_dir) =
        match panic::catch_unwind(panic::AssertUnwindSafe(|| get_directory_names(cpp_in))) {
            Ok(p) => p,
            Err(e) => {
                return LemonadeFlowTestResult::failed(
                    display_name,
                    "create-group-dir",
                    &panic_msg(&e),
                    start,
                )
            }
        };

    let pre_opt_mlir_dir = group_dir.join("pre_opt_mlir");
    let recexpr_dir = group_dir.join("intermediate_lmd");
    let arch_opt_mlir_dir = group_dir.join("arch_opt_mlir");
    let arch_opt_cpp_dir = group_dir.join("arch_opt_cpp");

    let csv_path = group_dir.join("lemonade_run.csv");

    if let Err(e) = fs::create_dir_all(&pre_opt_mlir_dir)
        .and_then(|_| fs::create_dir_all(&arch_opt_mlir_dir))
        .and_then(|_| fs::create_dir_all(&arch_opt_cpp_dir))
        .and_then(|_| fs::create_dir_all(&recexpr_dir))
    {
        return LemonadeFlowTestResult::failed(
            display_name,
            "setup_group_dir",
            &format!(
                "Failed to create output dirs under {}: {e}",
                group_dir.display()
            ),
            start,
        );
    }

    let leaf = group_dir.file_name().unwrap().to_str().unwrap();
    let pre_opt_rec_expr = recexpr_dir.join(format!("{leaf}_pre_opt.lmd"));
    let arch_rec_expr = recexpr_dir.join(format!("{leaf}_arch.lmd"));
    let arch_mlir = arch_opt_mlir_dir.join(format!("{leaf}_arch.mlir"));
    let arch_cpp = arch_opt_cpp_dir.join(format!("{leaf}_arch.cpp"));

    let dsrs: Vec<Rewrite<HLSIR, GroupedAnalysis>> = { get_rewrites(opts.arith, opts.array, opts.expand, false, opts.split) };

    // Step 1: C++ → pre-opt MLIR (per file)
    let (recexprs, offset, recorded) = match panic::catch_unwind(panic::AssertUnwindSafe(|| {
        if opts.from_mlir {
            let paths = pre_opt_mlir_inputs(&pre_opt_mlir_dir)
                .unwrap_or_else(|e| panic!("{e}"));
            for p in &paths {
                println!("[c_to_c] --from-mlir: using {}", p.display());
            }
            mlir_files_to_recexprs(&paths)
        } else {
            cpp_input_to_recexprs(&cpp_dir, &pre_opt_mlir_dir)
        }
    })) {
        Ok(p) => p,
        Err(e) => {
            return LemonadeFlowTestResult::failed(
                display_name,
                "cpp_to_recexpr",
                &panic_msg(&e),
                start,
            )
        }
    };

    let recexpr = combine_rec_exprs(recexprs.as_slice());

        // Compute MLIR size (e-graph node count of the optimized RecExpr)
    let mlir_size = {
        let mut e: EGraph<AstNode<MLIRLang>, ()> = EGraph::default();
        e.add_expr(&recexpr);
        e.total_size()
    };

    // Save a .lmd file as intermediate debug
    // debug!("{}", Pretty(&Expr::from(lemonade_opt)));
    // Step 2.5 Save RecExpr
    let pre_opt_rec_expr_text =
        Pretty(&Expr::from(combine_rec_exprs(recexprs.as_slice()))).to_string();

    //         let initial_expr: RecExpr<_> = combine_exprs(prog.clone());
    //         let initial_cost = AstSize.cost_rec(&initial_expr);

    //         println!("Initial expression (cost {initial_cost}):");
    //         println!("{}", Pretty(&Expr::from(initial_expr)));

    if let Some(parent) = pre_opt_rec_expr.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(pre_opt_rec_expr, &pre_opt_rec_expr_text).unwrap();

    // panic!("End Here");

    let lemonade_start = Instant::now();
    let lemonade_opt = match panic::catch_unwind(panic::AssertUnwindSafe(|| {
        let lemonade_exp = LemonadeExperiment::new(
            dsrs,
            opts.beam,
            opts.beam,
            opts.lp,
            1,
            opts.explore,
            opts.ae,
            opts.de,
            opts.unroll,
            offset,
        );
        let exprs = recexprs.into_iter().map_into().collect_vec();
        lemonade_exp.run_experiment(exprs, csv_path)
    })) {
        Ok(p) => p,
        Err(e) => {
            return LemonadeFlowTestResult::failed(display_name, "lemonade", &panic_msg(&e), start)
        }
    };
    let lemonade_run_time = lemonade_start.elapsed().as_secs_f64();

    // Save a .lmd file as intermediate debug
    // debug!("{}", Pretty(&Expr::from(lemonade_opt)));
    // Step 2.5 Save RecExpr
    let rec_expr_text = Pretty(&Expr::from(lemonade_opt.clone())).to_string();

    if let Some(parent) = arch_rec_expr.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(arch_rec_expr, &rec_expr_text).unwrap();

    // Step 3: RecExpr → MLIR
    if let Err(e) = recexpr_to_mlir_file(&lemonade_opt, &arch_mlir) {
        return LemonadeFlowTestResult::failed(
            display_name,
            "recexpr_to_mlir",
            &e.to_string(),
            start,
        );
    }

    // keep the recorded lowering facts next to the .lmd so the standalone
    // fixer CLI can use them too
    let recorded_path = recexpr_dir.join(format!("{leaf}_recorded.json"));
    // store source paths relative to the group dir, so the file is portable
    let mut portable = recorded.clone();
    for r in portable.funcs.iter_mut() {
        if let Ok(rel) = Path::new(&r.source).strip_prefix(&group_dir) {
            r.source = rel.display().to_string();
        }
    }
    match serde_json::to_string_pretty(&portable) {
        Ok(j) => {
            if let Err(e) = fs::write(&recorded_path, j) {
                println!("[c_to_c] could not write {}: {e}", recorded_path.display());
            }
        }
        Err(e) => println!("[c_to_c] could not serialize recorded types: {e}"),
    }

    // Step 3.5: re-emit well-formed MLIR from the learned RecExpr + recorded types
    fix_arch_mlir(&group_dir, &arch_mlir, &lemonade_opt, &recorded);

    // Step 4: MLIR → HLS C++ (ScaleHLS emitter)
    if opts.skip_cpp {
        println!("[c_to_c] MLIR -> C++ step skipped (--skip-cpp)");
    } else if let Err(e) = mlir_to_cpp(&arch_mlir, &arch_cpp) {
        return LemonadeFlowTestResult::failed(display_name, "mlir_to_cpp", &e.to_string(), start);
    }

    let mut result = LemonadeFlowTestResult::ok(display_name, start, lemonade_run_time, mlir_size);
    result.cpp_skipped = opts.skip_cpp;
    result
}

fn panic_msg(payload: &Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown panic".to_string()
    }
}

pub fn format_summary(results: &[LemonadeFlowTestResult], total_secs: f64) -> String {
    let mut s = String::new();
    let total = results.len();
    let passed = results.iter().filter(|r| r.passed).count();
    let failed = total - passed;

    let _ = writeln!(s, "===== C-to-C Test Suite Summary =====");
    let _ = writeln!(
        s,
        "Total: {total}  |  Passed: {passed}  |  Failed: {failed}  |  Time: {total_secs:.2}s"
    );
    let _ = writeln!(s);

    for r in results {
        let _ = writeln!(s, "{r}");
    }

    let _ = writeln!(s);
    if failed == 0 {
        let _ = writeln!(s, "All tests passed!");
    } else {
        let _ = writeln!(s, "{failed} test(s) failed.");
    }
    s
}

pub fn mlir_size_data(display_name: &str, opts: &Opts) -> usize {
    let _ = display_name;
    let cpp_in = &opts.cpp_in;

    // Normalize `cpp_in` into a logical `group_dir` plus the directory that actually
    // holds the C/C++ sources (`cpp_dir`), handling the three forms described above.
    let (group_dir, cpp_dir) = get_directory_names(cpp_in);

    let pre_opt_mlir_dir = group_dir.join("pre_opt_mlir");
    let recexpr_dir = group_dir.join("intermediate_lmd");

    if let Err(e) = fs::create_dir_all(&pre_opt_mlir_dir).and_then(|_| fs::create_dir_all(&recexpr_dir))
    {
        panic!(
            "Failed to create output dirs under {}: {}",
            group_dir.display(),
            e
        );
    }

    let leaf = group_dir.file_name().unwrap().to_str().unwrap();
    let pre_opt_rec_expr = recexpr_dir.join(format!("{leaf}_pre_opt.lmd"));

    let _dsrs: Vec<Rewrite<HLSIR, GroupedAnalysis>> =
        get_rewrites(opts.arith, opts.array, opts.expand, false, opts.split);

    // Step 1: C++ → pre-opt MLIR (per file)
    let (recexprs, _offset, _recorded) = cpp_input_to_recexprs(&cpp_dir, &pre_opt_mlir_dir);

    // Save a .lmd file as intermediate debug
    let pre_opt_rec_expr_text =
        Pretty(&Expr::from(combine_rec_exprs(recexprs.as_slice()))).to_string();

    if let Some(parent) = pre_opt_rec_expr.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(pre_opt_rec_expr, &pre_opt_rec_expr_text).unwrap();

    let recexpr = combine_rec_exprs(recexprs.as_slice());
    let mut e: EGraph<AstNode<MLIRLang>, ()> = EGraph::default();
    e.add_expr(&recexpr);
    let size = e.total_size();

    // println!(
    //     "[c_to_c] mlir_size_data for {} completed in {:.2}s",
    //     cpp_in.display(),
    //     start.elapsed().as_secs_f64()
    // );

    size
}