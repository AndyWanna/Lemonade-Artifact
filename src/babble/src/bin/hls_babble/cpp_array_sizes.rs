use babble::det::HashMap;
use regex::Regex;

// ---------------------------------------------------------------------------
// C++ array-size extraction
// ---------------------------------------------------------------------------

/// Parse `#define NAME VALUE` integer constants from C++ source.
fn parse_cpp_defines(cpp_source: &str) -> HashMap<String, usize> {
    let mut defines = HashMap::default();
    for line in cpp_source.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("#define") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            if parts.len() >= 2 {
                if let Ok(val) = parts[1].parse::<usize>() {
                    defines.insert(parts[0].to_string(), val);
                }
            }
        }
    }
    defines
}

fn resolve_dim(expr: &str, defines: &HashMap<String, usize>) -> Option<usize> {
    let trimmed = expr.trim();
    trimmed
        .parse::<usize>()
        .ok()
        .or_else(|| defines.get(trimmed).copied())
}

/// Parse C++ source to extract array parameter sizes for every function.
///
/// Returns `function_name → Vec<Option<usize>>`, one entry per parameter.
/// `Some(n)` means the parameter's outermost array dimension is `n`
/// (the dimension lost to C pointer-decay).
/// `None` means the parameter is a scalar or bare pointer (no recoverable size).
#[must_use] 
pub fn parse_cpp_array_sizes(cpp_source: &str) -> HashMap<String, Vec<Option<usize>>> {
    let defines = parse_cpp_defines(cpp_source);
    let mut result = HashMap::default();

    let source = cpp_source.replace('\n', " ");
    let func_re = Regex::new(
        r"\b(?:void|int|float|double|unsigned|long)\s+(\w+)\s*\(([^)]*)\)\s*\{",
    )
    .unwrap();
    let bracket_re = Regex::new(r"\[([^\]]+)\]").unwrap();

    for cap in func_re.captures_iter(&source) {
        let func_name = cap[1].to_string();
        let params_str = &cap[2];

        let mut param_dims = Vec::new();
        for param in params_str.split(',') {
            let param = param.trim();
            if param.is_empty() {
                continue;
            }
            let brackets: Vec<&str> = bracket_re
                .captures_iter(param)
                .map(|c| c.get(1).unwrap().as_str())
                .collect();

            if brackets.is_empty() {
                param_dims.push(None);
            } else {
                param_dims.push(resolve_dim(brackets[0], &defines));
            }
        }

        result.insert(func_name, param_dims);
    }

    result
}

// ---------------------------------------------------------------------------
// MLIR static-size annotation
// ---------------------------------------------------------------------------

/// Replace dynamic (`?`) first-dimensions in MLIR memref types with static
/// sizes extracted from the original C++ source.
///
/// Handles: function signatures, memref load/store type annotations, and
/// call-site type signatures.  Matches MLIR mangled function names to C++
/// function names by substring containment.
///
/// **Limitation**: only rewrites operations that directly reference `%argN`
/// function parameters.  Indirect references (e.g. via `polygeist.subindex`
/// intermediate values) are not traced.
pub fn annotate_mlir_with_static_sizes(mlir_text: &str, cpp_source: &str) -> String {
    let cpp_sizes = parse_cpp_array_sizes(cpp_source);
    if cpp_sizes.is_empty() {
        return mlir_text.to_string();
    }

    // Phase 1 — build per-MLIR-function annotation tables.
    //   mangled_name →  %argN → (old_memref_type, new_memref_type)
    //   mangled_name →  ordered param type pairs for call-site rewrite
    let func_sig_re =
        Regex::new(r"func\.func\s+@(\w+)\(([^)]*)\)").unwrap();
    let arg_type_re =
        Regex::new(r"(%arg\d+)\s*:\s*(memref<[^>]+>)").unwrap();

    struct FuncAnn {
        arg_map: HashMap<String, (String, String)>,
        ordered_types: Vec<(String, String)>,
    }
    let mut annotations: HashMap<String, FuncAnn> = HashMap::default();

    for func_cap in func_sig_re.captures_iter(mlir_text) {
        let mangled = func_cap[1].to_string();
        let params_str = &func_cap[2];

        let cpp_match = cpp_sizes
            .iter()
            .find(|(name, _)| mangled.contains(name.as_str()));

        if let Some((_, dims)) = cpp_match {
            let mut arg_map = HashMap::default();
            let mut ordered_types = Vec::new();

            for (idx, arg_cap) in arg_type_re.captures_iter(params_str).enumerate()
            {
                let arg_name = arg_cap[1].to_string();
                let old_ty = arg_cap[2].to_string();

                if idx < dims.len() {
                    if let Some(first_dim) = dims[idx] {
                        if old_ty.contains("memref<?") {
                            let new_ty =
                                old_ty.replacen('?', &first_dim.to_string(), 1);
                            if new_ty != old_ty {
                                arg_map.insert(
                                    arg_name,
                                    (old_ty.clone(), new_ty.clone()),
                                );
                                ordered_types.push((old_ty, new_ty));
                                continue;
                            }
                        }
                    }
                }
                ordered_types.push((old_ty.clone(), old_ty));
            }

            if !arg_map.is_empty() {
                annotations.insert(
                    mangled,
                    FuncAnn { arg_map, ordered_types },
                );
            }
        }
    }

    if annotations.is_empty() {
        return mlir_text.to_string();
    }

    // Phase 2 — line-by-line rewrite.
    let func_start_re =
        Regex::new(r"^\s*func\.func\s+@(\w+)\s*\(").unwrap();
    let load_var_re =
        Regex::new(r"(?:memref\.load|affine\.load)\s+(%arg\d+)").unwrap();
    let store_var_re = Regex::new(
        r"(?:memref\.store|affine\.store)\s+[^,]+,\s*(%arg\d+)",
    )
    .unwrap();
    let call_re =
        Regex::new(r"call\s+@(\w+)\s*\([^)]*\)\s*:\s*\(([^)]*)\)").unwrap();

    let mut current_ann: Option<&FuncAnn> = None;
    let mut result = Vec::new();

    for line in mlir_text.lines() {
        let mut new_line = line.to_string();

        // Track which function scope we are in.
        if let Some(cap) = func_start_re.captures(line) {
            let name = &cap[1];
            current_ann = annotations.get(name);
        }

        if let Some(ann) = current_ann {
            // ── function signature ──
            if new_line.contains("func.func") {
                for (arg_name, (old_ty, new_ty)) in &ann.arg_map {
                    let old_pat = format!("{arg_name}: {old_ty}");
                    let new_pat = format!("{arg_name}: {new_ty}");
                    new_line = new_line.replace(&old_pat, &new_pat);
                }
            }

            // ── memref.load / affine.load ──
            if let Some(cap) = load_var_re.captures(&new_line.clone()) {
                let var = &cap[1];
                if let Some((old_ty, new_ty)) = ann.arg_map.get(var) {
                    new_line = new_line.replace(old_ty.as_str(), new_ty.as_str());
                }
            }

            // ── memref.store / affine.store ──
            if let Some(cap) = store_var_re.captures(&new_line.clone()) {
                let var = &cap[1];
                if let Some((old_ty, new_ty)) = ann.arg_map.get(var) {
                    new_line = new_line.replace(old_ty.as_str(), new_ty.as_str());
                }
            }
        }

        // ── call sites (in any function) ──
        if let Some(call_cap) = call_re.captures(&new_line.clone()) {
            let callee = call_cap[1].to_string();
            if let Some(ann) = annotations.get(&callee) {
                let old_sig = call_cap[2].to_string();
                let types: Vec<&str> = old_sig.split(',').map(str::trim).collect();
                let new_types: Vec<String> = types
                    .iter()
                    .enumerate()
                    .map(|(i, &t)| {
                        if i < ann.ordered_types.len()
                            && t == ann.ordered_types[i].0
                        {
                            ann.ordered_types[i].1.clone()
                        } else {
                            t.to_string()
                        }
                    })
                    .collect();
                let new_sig = new_types.join(", ");
                new_line = new_line.replace(&old_sig, &new_sig);
            }
        }

        result.push(new_line);
    }

    let annotated = result.join("\n");
    println!(
        "[c_to_c] Annotated {} function(s) with static memref sizes",
        annotations.len()
    );
    annotated
}
