#!/usr/bin/env python3
"""
Build the four Pareto projects per group from Lemonade's own MLIR, structured to
match `vitis_synth/encoder/hls_files/` (the one validated reference we have).

    <group>_base              Lemonade INPUT decomposition, native sizes, no DSE
    <group>_base_scale_dse    same, split at call boundaries, each half DSE'd
    <group>_arch              Lemonade FIXED OUTPUT, variants collapsed by padding
    <group>_arch_scale_dse    same, shared module DSE'd

Differs from `../build_scale_v2.py` in where the designs come from (that one
uses recovered C++ in `hls_files/REAL/` via cgeist) and in how the baseline is
made DSE-able (that one inlines callees, this one splits at call boundaries as
the reference did).  Emission, splicing and pragma injection are reused from it
rather than reimplemented.

    ./build_gt.py --dry-run
    ./build_gt.py --groups gemm --keep-work
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent))

import build_scale_v2 as v2  # noqa: E402
import prep_arch  # noqa: E402
import prep_base  # noqa: E402
import fill_libs  # noqa: E402
import fill_placeholders  # noqa: E402
import share_partition  # noqa: E402
import split_calls  # noqa: E402
from mlir_module import parse_module  # noqa: E402

REPO = v2.REPO
# Lemonade group directories (each with intermediate_lmd/ and pre_opt_mlir/).
DATASET = Path(os.environ.get("LEMONADE_DATASET", str(REPO / "runs" / "lemonade")))
# frontend output of the original C, for benchmarks learned with placeholders
BASE_DATASET = Path(os.environ.get("LEMONADE_BASE_DATASET", str(DATASET)))
OUT_ROOT = REPO / "runs" / "synth" / "perf"
FIXER = Path(os.environ.get("LEMONADE_BIN",
                            str(REPO / "src" / "babble" / "target" / "release" / "hls_mlir")))

ROLL_ALL = False
NO_ALLOCATION = False
DSE_SHARED_ONLY = False
ADAPTER_RE = re.compile(r"transpose_\d+x\d+$")
STRIP_SHARED_PARTITIONING = False
PROPAGATE_SHARED_PARTITIONING = False
NO_ARCH_SPLIT = False

GROUPS = ["encoder", "mlp_activations", "poly_datamining",
          "flow_gnn_linear", "poly_gemm", "poly_matrix_vector"]
VARIANTS = ["base", "base_scale_dse", "arch", "arch_scale_dse"]


class BuildError(v2.BuildError):  # type: ignore[misc,valid-type]
    pass


# --------------------------------------------------------------------------
# stage 1+2: Lemonade MLIR -> prepped, affine MLIR
# --------------------------------------------------------------------------


def fixer_arch(group: str, work: Path, logs: Path) -> str:
    """Re-run the native fixer with singly-used libs KEPT.

    Default fixer policy inlines any lib applied once, which erases the input
    program's own decomposition -- encoder's fn_0..fn_8 vanish into top_p0
    where the ground truth keeps them, and base/arch stop being structurally
    comparable.  The knob is opt-in so the default path stays byte-identical to
    what the byte-equivalence checks compare against.
    """
    out = work / "arch_raw.mlir"
    cmd = [str(FIXER), "--fix-mlir", str(DATASET / group), "--fix-out", str(out)]
    prev = os.environ.get("LEMONADE_MLIR_FIXER_KEEP_SINGLE_LIBS")
    os.environ["LEMONADE_MLIR_FIXER_KEEP_SINGLE_LIBS"] = "1"
    try:
        v2.run(cmd, log=logs / "fixer.stderr.txt")
    finally:
        if prev is None:
            os.environ.pop("LEMONADE_MLIR_FIXER_KEEP_SINGLE_LIBS", None)
        else:
            os.environ["LEMONADE_MLIR_FIXER_KEEP_SINGLE_LIBS"] = prev
    if not out.is_file():
        raise BuildError(f"{group}: fixer produced no output")
    return out.read_text()


def raise_affine(src: Path, dst: Path, logs: Path, tag: str) -> str:
    """scf -> affine.  This is the step the C++-based flow got from cgeist's
    `-raise-scf-to-affine`; ScaleHLS DSE needs affine loop bands."""
    out = v2.run(["polygeist-opt", "--raise-scf-to-affine", str(src)],
                 log=logs / f"raise_{tag}.stderr.txt")
    dst.write_bytes(out)
    return out.decode(errors="replace")


def prep_group(group: str, work: Path, logs: Path):
    """-> (base scf, base affine, arch scf, arch affine, shared, entries, notes)"""
    notes: list[str] = []

    # Placeholder benchmarks learn from a stripped copy of the source; the
    # baseline is the frontend output of the original (LEMONADE_BASE_DATASET).
    # Functions that are not any file's entry but belong to the measured
    # design (flow-gnn's linear_GCN): extra_entries.json next to the learning
    # input. Both tops call them, after the per-file entries.
    extra_spec = DATASET / group / "extra_entries.json"
    extra = json.loads(extra_spec.read_text()) if extra_spec.is_file() else []
    base_mod, entries, bnotes = prep_base.build(BASE_DATASET / group, extra=extra)
    notes += bnotes
    base_raw = work / "base_raw.mlir"
    base_raw.write_text(base_mod.render())
    if (DATASET / group / "placeholders.json").is_file():
        ph_mod, _, _ = prep_base.build(DATASET / group, extra=extra)
        (work / "base_placeholder.mlir").write_text(ph_mod.render())

    arch_text = fixer_arch(group, work, logs)
    arch_mod = parse_module(arch_text)
    notes += [f"[arch] {n}" for n in prep_arch.prep(arch_mod)]

    tops = [f.name for f in arch_mod.funcs if f.name.startswith("top_p")]
    if not tops:
        raise BuildError(f"{group}: arch module has no @top_pK entry")
    # run_hls.tcl does `set_top top`, so the arch needs one too.  A single
    # program is renamed rather than wrapped, matching the ground truth, whose
    # arch entry is plain `@top`.
    ids = fill_placeholders.lib_ids(DATASET / group)
    extra_arch = []
    for name in extra:
        hit = [f"fn_{i}" for i in ids.get(name, []) if arch_mod.by_name(f"fn_{i}")]
        if len(hit) != 1:
            raise BuildError(f"{group}: extra entry {name} -> {hit} in the arch module")
        extra_arch.append(hit[0])
    if extra_arch:
        arch_mod.funcs.append(prep_base.make_top(arch_mod, tops + extra_arch))
        notes.append(f"[arch] [top] generated top() calling {', '.join(tops + extra_arch)}")
    elif len(tops) == 1:
        only = arch_mod.by_name(tops[0])
        for f in arch_mod.funcs:
            for i, line in enumerate(f.body):
                f.body[i] = line.replace(f"@{tops[0]}(", "@top(")
        only.name = "top"
        notes.append(f"[arch] [top] renamed @{tops[0]} -> @top")
    else:
        arch_mod.funcs.append(prep_base.make_top(arch_mod, tops))
        notes.append(f"[arch] [top] generated top() calling {', '.join(tops)}")

    if len(tops) + len(extra_arch) != len(entries) + len(extra):
        notes.append(
            f"[MISMATCH] base has {len(entries)} design(s) "
            f"({', '.join(entries)}) but arch has {len(tops)} top(s) "
            f"({', '.join(tops) or 'none'}). The two sides are not measuring "
            f"the same program."
        )

    notes += fill_libs.fill(arch_mod, base_mod)
    # placeholder-level copy, before real bodies go back in: checked against
    # the baseline built from the learning input itself
    (work / "arch_placeholder.mlir").write_text(arch_mod.render())
    notes += fill_placeholders.fill(arch_mod, base_mod, DATASET / group)

    arch_prepped = work / "arch_prepped.mlir"
    arch_prepped.write_text(arch_mod.render())

    base_aff = work / "base.mlir"
    arch_aff = work / "arch.mlir"
    raise_affine(base_raw, base_aff, logs, "base")
    raise_affine(arch_prepped, arch_aff, logs, "arch")

    shared = [f.name for f in arch_mod.funcs
              if sum(len([m for m in g.calls() if m.group("callee") == f.name])
                     for g in arch_mod.funcs) > 1]
    return base_raw, base_aff, arch_prepped, arch_aff, shared, entries, notes


# --------------------------------------------------------------------------
# stage 3: MLIR -> Vitis project
# --------------------------------------------------------------------------


_RET_RE = re.compile(r"^(?P<lead>\s*)return\s+(?P<ssa>%[A-Za-z0-9_]+)\s*:\s*(?P<ty>\S+)\s*$")
_CONST_DEF = r"^\s*{ssa}\s*=\s*arith\.constant\b"


def name_constant_returns(text: str) -> str:
    """Give a real SSA definition to a function result that is a bare constant.

    ScaleHLS turns each function result into an output port and names it with
    `getName()`, which short-circuits a scalar `arith.constant` to its literal
    (EmitHLSCpp.cpp:218).  A function whose return operand *is* a constant --
    datamining's `polybench_isqrt`, whose body is commented out in
    `cpp/polybench.h` leaving `return 0` -- therefore emits

        void d0_polybench_isqrt(ap_int<32> v0, (ap_int<32>)0)

    which is not C++.  Rewriting the return through an identity `x + 0` gives
    the result a definition the name table can hold, at no hardware cost.

    Runs between `scalehls-opt` and `scalehls-translate`: nothing canonicalises
    afterwards, so the identity survives to the emitter.
    """
    lines = text.split("\n")
    # function spans, so a `%c0_i32` in one function is not matched against a
    # same-named constant in another -- MLIR reuses those names freely
    spans, depth, start = [], 0, None
    for i, line in enumerate(lines):
        if start is None and re.match(r"\s*func\.func\b", line):
            start = i
        if start is not None:
            depth += line.count("{") - line.count("}")
            if depth == 0 and i > start:
                spans.append((start, i))
                start = None

    out = list(lines)
    for a, b in reversed(spans):
        for i in range(b, a, -1):
            m = _RET_RE.match(lines[i])
            if not m:
                continue
            ssa, ty, lead = m.group("ssa"), m.group("ty"), m.group("lead")
            pat = re.compile(_CONST_DEF.format(ssa=re.escape(ssa)))
            if not any(pat.match(lines[j]) for j in range(a, b)):
                break
            if ty.startswith("f"):
                add, zero = "arith.addf", f"{lead}{ssa}_z = arith.constant 0.0 : {ty}"
            elif ty.startswith(("i", "index")):
                add, zero = "arith.addi", f"{lead}{ssa}_z = arith.constant 0 : {ty}"
            else:
                break  # not a scalar we know how to add to; leave it alone
            out[i : i + 1] = [
                zero,
                f"{lead}{ssa}_r = {add} {ssa}, {ssa}_z : {ty}",
                f"{lead}return {ssa}_r : {ty}",
            ]
            break
    return "\n".join(out)


def emit_plain(src: Path, logs: Path, tag: str) -> str:
    opt = v2.run(["scalehls-opt", "--scalehls-func-preprocess=top-func=top",
                  *v2.NON_DSE_OPT_ARGS, str(src)],
                 log=logs / f"plain_opt_{tag}.stderr.txt")
    fixed = name_constant_returns(opt.decode(errors="replace")).encode()
    cpp = v2.run(["scalehls-translate", "--scalehls-emit-hlscpp"], stdin=fixed,
                 log=logs / f"plain_tr_{tag}.stderr.txt").decode(errors="replace")
    return v2.HEADER + cpp


def split_for_dse(src: Path, dst: Path, entries: list[str]) -> list[str]:  # noqa: ARG001
    """Split every design entry at its top-level calls so DSE can take the
    halves.  Reproduces the reference's attnN_pre_softmax / fn_N /
    attnN_post_softmax restructuring."""
    mod = parse_module(src.read_text())
    notes = split_calls.split_module(mod)
    dst.write_text(mod.render())
    return notes


def dse_targets(mod_text: str) -> list[str]:
    """Functions DSE will accept: at least one affine loop band, no call, and
    not the `top` wrapper.  Determined on the MLIR -- `v2.funcs` / `v2._CALL_RE`
    match `func.func @name` / `call @name`, so handing them emitted C++ silently
    returns nothing and every DSE variant comes out identical to its plain one."""
    out = []
    for fn in v2.funcs(mod_text):
        if fn == "top":
            continue
        body = v2.func_text(mod_text, fn)
        if v2._CALL_RE.findall(body):
            continue
        if not re.search(r"\baffine\.for\b", body):
            continue
        out.append(fn)
    return out


_FOR_LINE = re.compile(r"^([ \t]*)(for \([^\n]*\{[^\n]*)$", re.M)


def roll_all_loops(cpp: str) -> str:
    """Pin every loop rolled, across the whole module and on both sides.

    `inject_module_pragmas` only annotates *shared* modules, and the base has
    none by definition -- so the base was emitted with nothing pinned and Vitis
    unrolled it freely, while the arch had its shared modules held rolled.  That
    makes `arch` vs `base` a comparison of structure AND unroll factor at once.
    matrix_vector shows the size of it: our base is 5.463 area / 4169 cycles
    against the reference's four baselines summing to 1.057 / ~28.8k cycles --
    5x the area and 7x the speed, i.e. a different point on the same curve.

    The reference sources pin their own loops where the author wanted them
    (matrix_vector_1.c carries two `unroll off=true`), and cgeist discards every
    pragma on the way into MLIR, so nothing survives the round-trip.  This puts
    them back everywhere, which is what makes the non-DSE point a clean
    structural comparison.  Never applied to `_scale_dse`: choosing unroll
    factors is the whole content of that axis.
    """
    return _FOR_LINE.sub(r"\1\2\n\1  #pragma HLS unroll off=true", cpp)


def build_variant(
    group: str,
    variant: str,
    base_raw: Path,
    base_aff: Path,
    arch_prepped: Path,
    arch_aff: Path,
    shared: list[str],
    entries: list[str],
    work: Path,
    logs: Path,
    config: Path,
) -> str:
    arch_side = variant.startswith("arch")
    # `arch_dse_shared` is an EXTRA front point, not a replacement for
    # arch_scale_dse: the arch with DSE applied to the learned function alone.
    # It is a real, buildable design, so it belongs on the front, and it is the
    # configuration the April encoder reference used.  Splitting is suppressed
    # for it -- splitting manufactures `_partN` functions that are not shared,
    # which is precisely what this point is defined to exclude.
    shared_only = variant.endswith("_dse_shared")
    dse = variant.endswith("_scale_dse") or shared_only
    src = arch_aff if arch_side else base_aff

    if dse and not (arch_side and (NO_ARCH_SPLIT or shared_only)):
        # Split BOTH sides at call boundaries before DSE.
        #
        # Splitting only the baseline made the DSE axis asymmetric: `base_scale_dse`
        # had every eligible function optimised, while `arch_scale_dse` optimised
        # only the shared modules (`targets = shared`) and left the unshared
        # remainder of each `top_pK` untouched.  DSE did its job on the shared
        # module every time -- gemm's fn_252 went 262146 -> 4098 cycles, a 64x
        # win -- and it bought nothing, because top's own un-DSE'd loop nests
        # (131075 cycles each) set the floor: 786443 -> 262154, which is exactly
        # plain `base`'s latency at 6x its area, i.e. dominated.
        #
        # Splitting gives the arch's remainder the same treatment while keeping
        # the shared module shared.  That is the targeted alternative to
        # `build_scale_v2 --dse-all`, which DSEs whole functions by inlining and
        # was recorded there to unroll the design and throw the area advantage
        # away (gemm 54.07 vs base 44.50).
        #
        # NO_ARCH_SPLIT opts one design out on the arch side only.  Encoder
        # needs it: its `top` is a pure call sequence, so the split lands on
        # fn_3/fn_4 rather than on any un-DSE'd remainder, and that raised the
        # clone count 2 -> 3.  The clones are ~80% of the design, so the arch
        # went from April's 80,644 LUT (29.4%) to 283,934 (103.6%, past the
        # device).  Where the shared module *is* the work, splitting only
        # multiplies clones.
        tag = "arch" if arch_side else "base"
        raw = arch_prepped if arch_side else base_raw
        split = work / f"{tag}_split.mlir"
        for n in split_for_dse(raw, split, entries):
            print(f"    {n}", flush=True)
        src = work / f"{tag}_split.affine.mlir"
        raise_affine(split, src, logs, f"{tag}_split")

    shared_parts: list[str] = []
    if arch_side and shared_only:
        # A shared module that calls another function (MLP's fn_53: the
        # linear layer, then a call to batch-norm) is no DSE target, so this
        # variant would come out identical to plain `arch`. Split only the
        # shared modules, at their calls: the `_partN` pieces are the shared
        # module's own loop nests, called only from it, so optimising them
        # keeps it one module -- unlike splitting the rest of the design.
        mod = parse_module(arch_prepped.read_text())
        notes = split_calls.split_module(mod, roots=list(shared))
        made = [n for n in notes if n.startswith("[split]")]
        if made:
            for n in notes:
                print(f"    {n}", flush=True)
            split = work / "arch_shared_split.mlir"
            split.write_text(mod.render())
            src = work / "arch_shared_split.affine.mlir"
            raise_affine(split, src, logs, "arch_shared_split")
            shared_parts = [g.name for g in mod.funcs
                            if any(re.fullmatch(rf"{re.escape(sh)}_part\d+", g.name)
                                   for sh in shared)]

    cpp = emit_plain(src, logs, variant)
    aliases = v2.module_aliases(src.read_text())

    if dse:
        # Strip `private` before DSE extraction. make_dse_able() writes the
        # target plus its callees into a mini-module and runs
        # `polygeist-opt --inline`; a private function with no caller *in that
        # module* is dead, so the inliner deletes it and the extraction fails
        # with "no @fn in module" (DNN_Blocks fn_52, which calls fn_0).
        mod_text = re.sub(r"func\.func\s+private\s+@", "func.func @",
                          src.read_text())
        # dse_targets() covers both sides now: the shared modules are call-free
        # loop nests and qualify, and so do the split-out remainder pieces.
        targets = dse_targets(mod_text)
        if arch_side and (DSE_SHARED_ONLY or shared_only):
            # April's encoder recipe: DSE the shared module and nothing else.
            # Its top.cpp carries six array_partition pragmas, all on fn_2948 --
            # no other function has any.  Every call site therefore hands the
            # shared module uniformly unpartitioned arrays, Vitis sees one
            # interface, and it builds 2 instances.  DSE-ing the callers as
            # well partitions those arrays six different ways, which is six
            # interfaces and six clones.  The two goals genuinely conflict;
            # this flag buys April's structure back at the cost of leaving the
            # rest of the design unoptimised.
            # The fixer's operand adapters (`transpose_RxC`, emitted when
            # learning applied a shared library to `x^T`) exist only to feed
            # a shared module, so they belong to its hardware and are
            # optimised with it. Counting them by call sites instead made the
            # result depend on how many transposed uses learning found: in
            # matrix_vector, one use left a serial 64x64 copy (4098 cycles)
            # beside a 66-cycle shared module.
            targets = [t for t in targets
                       if t in shared or t in shared_parts or ADAPTER_RE.match(t)]
        if not targets:
            print(f"    no DSE-able function; {variant} == its non-DSE variant",
                  flush=True)
        cpp = v2.dse_leaves(mod_text, cpp, targets, aliases, work, logs, config,
                            variant)

    if arch_side and dse and shared and STRIP_SHARED_PARTITIONING:
        cpp = strip_shared_interface_partitioning(cpp, shared)
    elif arch_side and dse and shared and PROPAGATE_SHARED_PARTITIONING:
        # The transpose adapters feed the shared module, so their arrays must
        # agree with it too: a DSE-partitioned adapter output handed on to
        # the shared module otherwise gives each call site its own
        # interface, and Vitis clones the module (matrix_vector: three
        # fn_602 instances despite `allocation limit=1`).
        adapters = [f.name for f in share_partition.parse_functions(cpp)
                    if ADAPTER_RE.match(f.name)]
        hw = shared + [a for a in adapters if a not in shared]
        cpp, need = share_partition.propagate(cpp, hw)
        for (fn, arr), spec in sorted(need.items()):
            if fn in hw:
                continue
            print(f"    [partition] {fn}::{arr} <- "
                  f"{', '.join(f'{t}{f}d{d}' for t, f, d in spec)}", flush=True)
        cpp, unotes = share_partition.unroll_matched(cpp, hw, need)
        for n in unotes:
            print(f"    {n}", flush=True)

    if not dse and ROLL_ALL:
        cpp = roll_all_loops(cpp)

    if arch_side and shared:
        # The whole pragma set-up for sharing, and deliberately nothing more:
        # `inline off` on the shared module itself (otherwise Vitis inlines it
        # and there are no instances left for `allocation` to constrain), and
        # one `allocation ... limit = 1` in `top`, the only scope that can bind
        # every call site.  Callers are left alone.
        #
        # Scoping a pragma to each calling function (with `inline off` on the
        # callers) does not work: Vitis drops the pragma whenever it decides to clone -- "[HLS 214-300]
        # Ignoring ALLOCATION pragma, because the corresponding function is
        # cloned and results in calls to multiple clones" -- and it emits that
        # warning for the top-level placement as well, the April reference
        # included.  Clone count is driven by the call interfaces, not by where
        # the pragma sits, so `propagate_shared_partitioning` is the knob that
        # actually moves it.
        cpp = v2.inject_module_pragmas(
            cpp, shared, roll_loops=(not dse) and not ROLL_ALL)
        if not NO_ALLOCATION:
            cpp = v2.inject_allocation(cpp, shared)
    return cpp


def build_group(group: str, variants: list[str], out_root: Path, config: Path,
                keep_work: bool, dry_run: bool) -> list[str]:
    work = out_root / "_work" / group
    logs = work / "logs"
    if work.exists():
        shutil.rmtree(work)
    logs.mkdir(parents=True, exist_ok=True)

    print(f"[{group}]", flush=True)
    (base_raw, base_aff, arch_prepped, arch_aff,
     shared, entries, notes) = prep_group(group, work, logs)
    for n in notes:
        print(f"  {n}", flush=True)
    print(f"  shared modules: {', '.join(shared) or 'none'}", flush=True)

    failures: list[str] = []
    if dry_run:
        return failures

    for variant in variants:
        print(f"  {variant}", flush=True)
        try:
            cpp = build_variant(group, variant, base_raw, base_aff, arch_prepped,
                                arch_aff, shared, entries, work, logs, config)
        except (BuildError, v2.BuildError, subprocess.TimeoutExpired) as e:
            print(f"    FAILED: {str(e).splitlines()[0][:120]}", flush=True)
            failures.append(f"{group}/{variant}")
            continue
        v2.write_project(out_root / group / f"{group}_{variant}", cpp)

    if not keep_work:
        shutil.rmtree(work, ignore_errors=True)
    return failures


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[1])
    ap.add_argument("--groups", nargs="+", default=GROUPS, choices=GROUPS, metavar="G")
    ap.add_argument("--variants", nargs="+", default=VARIANTS, choices=VARIANTS,
                    metavar="V")
    ap.add_argument("--config", type=Path, default=HERE.parent / "config.json")
    ap.add_argument("--out", type=Path, default=OUT_ROOT)
    ap.add_argument("--dry-run", action="store_true",
                    help="prep and report structure; invoke no synthesis tools")
    ap.add_argument("--keep-work", action="store_true")
    ap.add_argument("--no-arch-split", action="store_true",
                    help="do not split the arch side at call boundaries; DSE then\n"
                         "takes the shared module and any other call-free function")
    ap.add_argument("--roll-all", action="store_true",
                    help="pin every loop rolled in BOTH base and arch at the\n                         non-DSE points, matching the reference sources")
    ap.add_argument("--no-allocation", action="store_true",
                    help="keep `inline off` on the shared module but emit no\n                         `allocation limit=1`: let Vitis decide the instance\n                         count instead of forcing the k calls to serialise")
    ap.add_argument("--dse-shared-only", action="store_true",
                    help="on the arch side, DSE only the shared modules\n"
                         "(April's encoder recipe: one interface, 2 clones)")
    ap.add_argument("--propagate-shared-partitioning", action="store_true",
                    help="push the shared module's partitioning out to its call\n"
                         "sites instead, keeping the parallelism DSE found")
    ap.add_argument("--strip-shared-partitioning", action="store_true",
                    help="drop array_partition on shared modules' parameters so\n"
                         "Vitis stops cloning them; see the function's docstring")
    args = ap.parse_args()

    global STRIP_SHARED_PARTITIONING, PROPAGATE_SHARED_PARTITIONING, NO_ARCH_SPLIT
    global DSE_SHARED_ONLY, NO_ALLOCATION, ROLL_ALL
    STRIP_SHARED_PARTITIONING = args.strip_shared_partitioning
    PROPAGATE_SHARED_PARTITIONING = args.propagate_shared_partitioning
    NO_ARCH_SPLIT = args.no_arch_split
    DSE_SHARED_ONLY = args.dse_shared_only
    NO_ALLOCATION = args.no_allocation
    ROLL_ALL = args.roll_all
    v2.setup_path()
    if not FIXER.is_file():
        print(f"no fixer binary at {FIXER}; "
              "run `cargo build --release --bin hls_mlir` in babble/", file=sys.stderr)
        return 2

    failures: list[str] = []
    for group in args.groups:
        try:
            failures += build_group(group, args.variants, args.out, args.config,
                                    args.keep_work, args.dry_run)
        except Exception as e:  # noqa: BLE001 -- one bad group must not stop the sweep
            print(f"  GROUP FAILED: {type(e).__name__}: {e}", flush=True)
            failures.append(group)

    if failures:
        print(f"\nfailed: {', '.join(failures)}")
        return 2
    print("\nall requested projects built")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
