#!/usr/bin/env python3
"""
Run the ScaleHLS + synthesis flow over a tree of designs. It takes the two
MLIR modules of each test case as *inputs* and owns everything below them:

    <root>/<testcase>/base/base.mlir   ->  <testcase>_base
                                       ->  <testcase>_base_scale_dse
    <root>/<testcase>/arch/arch.mlir   ->  <testcase>_arch
                                       ->  <testcase>_arch_scale_dse

Projects land beside the inputs (scripts/perf_flow.sh drives this):

    ./run_design.py --root DIR --seed          # base.mlir / arch.mlir from the learned outputs
    ./run_design.py --root DIR --synth --parse

The contract per testcase is just the two files.  `base.mlir` needs an `@top`;
`arch.mlir` needs an `@top` plus whatever shared modules it wants.  Shared
modules are detected as any function with more than one *reachable* call site --
reachability matters, because a lib left dead in the module otherwise counts its
own dead call sites and fakes a shared module (DNN_Blocks' `fn_3` did exactly
that, making `fn_52` look shared 2x when one caller was unreachable).

Per-testcase knobs go in `<root>/<testcase>/flags.json`, so a plain sweep picks
them up instead of you remembering which design needs what:

    {"no_arch_split": true}                    # encoder: shared module is the work,
                                               # splitting only multiplies clones
    {"propagate_shared_partitioning": true}    # gemm: DSE partitions the shared
                                               # module's interface, so push it to
                                               # the call sites or Vitis clones
    {"config": {"max_loop_parallel": 8}}       # datamining: overrides merged onto
                                               # config.json, for a design whose
                                               # DSE point does not fit the part
"""

from __future__ import annotations

import argparse
import json
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent))

import build_gt  # noqa: E402
import hoist_buffers  # noqa: E402
import build_scale_v2 as v2  # noqa: E402
import share_partition  # noqa: E402
from mlir_module import parse_module  # noqa: E402

STACK_KB = 524288  # see run_hls_configs.py: Vitis's scheduler recurses deeply

VARIANTS = ["base", "base_scale_dse", "arch", "arch_scale_dse",
            "arch_dse_shared"]


def reachable(mod, root: str = "top") -> set[str]:
    """Functions reachable from `root`. Unreachable ones are dead: they inflate
    call counts and get dropped by Vitis, so they must not count as shared."""
    seen, stack = set(), [root]
    while stack:
        n = stack.pop()
        if n in seen:
            continue
        seen.add(n)
        f = mod.by_name(n)
        if f is None:
            continue
        stack += [m.group("callee") for m in f.calls()]
    return seen


def shared_modules(mod) -> list[str]:
    live = reachable(mod)
    counts: dict[str, int] = {}
    for f in mod.funcs:
        if f.name not in live:
            continue
        for m in f.calls():
            counts[m.group("callee")] = counts.get(m.group("callee"), 0) + 1
    return sorted(n for n, c in counts.items() if c > 1 and n in live)


DEFAULT_GROUPS = ["encoder", "mlp_activations", "poly_datamining",
          "flow_gnn_linear", "poly_gemm", "poly_matrix_vector"]


def write_inputs(g: str, out: Path, work: Path) -> None:
    """One module per input file of the baseline dataset, `top` calling that
    file's entry (and any extra entry defined in it): the designs whose summed
    area is Fig. 8's "Sigma Input" bar."""
    import re
    import prep_base
    src = build_gt.BASE_DATASET / g
    spec = build_gt.DATASET / g / "extra_entries.json"
    extra = json.loads(spec.read_text()) if spec.is_file() else []
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)
    for k, f in enumerate(prep_base.design_files(src), 1):
        tmp = work / f"input{k}"
        (tmp / "pre_opt_mlir").mkdir(parents=True, exist_ok=True)
        shutil.copy(f, tmp / "pre_opt_mlir" / f.name)
        text = f.read_text()
        mine = [e for e in extra if re.search(rf"@\w*{re.escape(e)}\w*\(", text)]
        mod, _, _ = prep_base.build(tmp, extra=mine)
        (out / f"k{k}.mlir").write_text(mod.render())
        print(f"   input k{k}: {f.name}{' + ' + ', '.join(mine) if mine else ''}")


def build_inputs(design: str, tdir: Path, config: Path) -> tuple[list[str], list[Path]]:
    """Plain (non-DSE) build of each inputs/k*.mlir, treated exactly like the
    `base` variant (same flags, same loop pinning)."""
    work = tdir / "_work_inputs"
    logs = work / "logs"
    if work.exists():
        shutil.rmtree(work)
    logs.mkdir(parents=True, exist_ok=True)
    failed, projects = [], []
    for raw in sorted((tdir / "inputs").glob("k*.mlir")):
        name = f"{design}_input_{raw.stem}"
        aff = work / f"{raw.stem}.affine.mlir"
        try:
            build_gt.raise_affine(raw, aff, logs, raw.stem)
            cpp = build_gt.build_variant(design, "base", raw, aff, raw, aff, [], [],
                                         work, logs, config)
        except Exception as e:  # noqa: BLE001
            print(f"  input {raw.stem} FAILED: {str(e).splitlines()[0][:120]}", flush=True)
            failed.append(name)
            continue
        proj = tdir / name
        v2.write_project(proj, cpp)
        tcl = proj / "run_hls.tcl"
        tcl.write_text(tcl.read_text().replace("open_project project_1",
                                               "open_project -reset project_1"))
        projects.append(proj)
        print(f"  input {raw.stem}", flush=True)
    return failed, projects


def seed(root: Path, groups: list[str], config: Path) -> int:
    """Populate <root>/<g>/{base,arch}/ with what the pipeline produces now, so
    there is something to build."""
    for g in groups:
        dst = root / g
        work = dst / "_prep"
        logs = work / "logs"
        if work.exists():
            shutil.rmtree(work)
        logs.mkdir(parents=True, exist_ok=True)
        print(f"[{g}]")
        try:
            base_raw, _, arch_prepped, _, shared, _, notes = build_gt.prep_group(
                g, work, logs)
        except Exception as e:  # noqa: BLE001
            print(f"   FAILED: {type(e).__name__}: {e}")
            continue
        for n in notes:
            print(f"   {n}")
        (dst / "base").mkdir(parents=True, exist_ok=True)
        (dst / "arch").mkdir(parents=True, exist_ok=True)
        shutil.copy(base_raw, dst / "base" / "base.mlir")
        shutil.copy(arch_prepped, dst / "arch" / "arch.mlir")
        # Fig. 8's "sum of inputs": each input program alone, as its own top
        try:
            write_inputs(g, dst / "inputs", work)
        except (Exception, SystemExit) as e:  # noqa: BLE001
            print(f"   inputs FAILED: {type(e).__name__}: {e}")
        # placeholder benchmarks: the learning-level pair, for check_equivalence
        for side, fname in (("base", "base_placeholder.mlir"), ("arch", "arch_placeholder.mlir")):
            if (work / "base_placeholder.mlir").is_file() and (work / fname).is_file():
                shutil.copy(work / fname, dst / side / fname)
        if not (dst / "flags.json").is_file():
            (dst / "flags.json").write_text(json.dumps(
                {"no_arch_split": False,
                 "propagate_shared_partitioning": False}, indent=2) + "\n")
        print(f"   -> {dst}/base/base.mlir, {dst}/arch/arch.mlir "
              f"(shared: {', '.join(shared) or 'none'})")
        shutil.rmtree(work, ignore_errors=True)
    print(f"\nseeded {len(groups)} testcase(s) under {root}")
    print("edit the .mlir files, then: ./run_design.py --root %s --synth --parse" % root)
    return 0


def build_one(design: str, tdir: Path, config: Path,
              variants: list[str]) -> list[str]:
    work = tdir / "_work"
    logs = work / "logs"
    if work.exists():
        shutil.rmtree(work)
    logs.mkdir(parents=True, exist_ok=True)

    base_raw = tdir / "base" / "base.mlir"
    arch_raw = tdir / "arch" / "arch.mlir"
    for f in (base_raw, arch_raw):
        if not f.is_file():
            print(f"  missing {f}, skipped")
            return list(variants)

    flags = {}
    if (tdir / "flags.json").is_file():
        flags = json.loads((tdir / "flags.json").read_text())
    build_gt.NO_ARCH_SPLIT = bool(flags.get("no_arch_split"))
    build_gt.PROPAGATE_SHARED_PARTITIONING = bool(
        flags.get("propagate_shared_partitioning"))
    build_gt.DSE_SHARED_ONLY = bool(flags.get("dse_shared_only"))
    build_gt.NO_ALLOCATION = bool(flags.get("no_allocation"))
    build_gt.ROLL_ALL = bool(flags.get("roll_all"))

    # A design whose DSE point does not fit the part needs smaller unroll
    # limits, and config.json is global -- so allow per-design overrides.
    # datamining is the case: it unrolls 16-wide and lands at 133.7% (base) /
    # 147.3% (arch) of the device's LUTs, i.e. not a realisable design point at
    # all.  Note `resource_constr` does NOT protect against this: its dsp_usage
    # table models only float ops (fadd/fmul/fdiv/fcmp/fexp) and these kernels
    # are all-integer, so ScaleHLS scores them ~0 DSP and the cap never binds.
    cfg = config
    if flags.get("config"):
        merged = json.loads(config.read_text())
        merged.update(flags["config"])
        cfg = work / "config.json"
        cfg.write_text(json.dumps(merged, indent=4) + "\n")

    arch_mod = parse_module(arch_raw.read_text())
    shared = shared_modules(arch_mod)
    on = [k for k, v in flags.items() if v and k != "config"]
    print(f"[{design}] shared: {', '.join(shared) or 'none'}"
          f"{'  flags: ' + ', '.join(on) if on else ''}")
    if cfg is not config:
        print("  config: " + ", ".join(f"{k}={v}" for k, v in
                                       sorted(flags["config"].items())))

    # Synthesis only: the fixer's transposed-copy buffers become `top` ports
    # (see hoist_buffers.py). arch/arch.mlir itself, which the equivalence
    # check reads, keeps the program's own interface.
    hoisted, hnotes = hoist_buffers.hoist(arch_raw.read_text())
    for n in hnotes:
        print(f"    {n}", flush=True)
    if hnotes:
        arch_raw = work / "arch_hoisted.mlir"
        arch_raw.write_text(hoisted)

    base_aff = work / "base.affine.mlir"
    arch_aff = work / "arch.affine.mlir"
    build_gt.raise_affine(base_raw, base_aff, logs, "base")
    build_gt.raise_affine(arch_raw, arch_aff, logs, "arch")

    failures = []
    for variant in variants:
        print(f"  {variant}", flush=True)
        try:
            cpp = build_gt.build_variant(design, variant, base_raw, base_aff,
                                         arch_raw, arch_aff, shared, [],
                                         work, logs, cfg)
        except Exception as e:  # noqa: BLE001
            print(f"    FAILED: {str(e).splitlines()[0][:120]}", flush=True)
            failures.append(variant)
            continue
        proj = tdir / f"{design}_{variant}"
        v2.write_project(proj, cpp)
        tcl = proj / "run_hls.tcl"
        tcl.write_text(tcl.read_text().replace("open_project project_1",
                                               "open_project -reset project_1"))
    return failures


def _build_design(job):
    """One design's builds, in its own process (the flow keeps per-design
    flags in module globals); output goes to <tdir>/build.log."""
    import contextlib
    d, tdir, config, variants, inputs = job
    with open(tdir / "build.log", "w") as log, contextlib.redirect_stdout(log):
        bad = build_one(d, tdir, config, variants)
        failed = [f"{d}/{v}" for v in bad]
        proj = [tdir / f"{d}_{v}" for v in variants
                if v not in bad and (tdir / f"{d}_{v}" / "run_hls.tcl").is_file()]
        if inputs and (tdir / "inputs").is_dir():
            ibad, iproj = build_inputs(d, tdir, config)
            failed += ibad
            proj += iproj
    return d, failed, proj


def synth(projects: list[Path], jobs: int) -> None:
    import concurrent.futures as cf

    def one(d: Path):
        with open(d / "vitis_hls.log", "w") as log:
            rc = subprocess.run(
                ["bash", "-c",
                 f"ulimit -s {STACK_KB}; exec vitis_hls -f run_hls.tcl"],
                cwd=str(d), stdout=log, stderr=subprocess.STDOUT,
                check=False).returncode
        return d, rc

    with cf.ThreadPoolExecutor(max_workers=jobs) as ex:
        for d, rc in ex.map(one, projects):
            print(f"  [synth] {d.name}: {'ok' if rc == 0 else f'FAILED rc={rc}'}")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[1],
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--root", type=Path, required=True,
                    help="tree of <testcase>/{base,arch}/*.mlir")
    ap.add_argument("--seed", action="store_true",
                    help="populate --root from the current Lemonade pipeline")
    ap.add_argument("--designs", nargs="+",
                    help="subset (default: every subdirectory of --root, "
                         "or the six DATASET groups when seeding)")
    ap.add_argument("--variants", nargs="+", default=VARIANTS, choices=VARIANTS)
    ap.add_argument("--config", type=Path, default=HERE.parent / "config.json")
    ap.add_argument("--inputs", action="store_true",
                    help="also build each input program alone (<root>/<d>/inputs/k*.mlir)")
    ap.add_argument("--build-jobs", type=int, default=6,
                    help="designs built in parallel (each also runs LEMONADE_DSE_JOBS "
                         "ScaleHLS DSE processes)")
    ap.add_argument("--no-build", action="store_true",
                    help="use the projects already built under --root (e.g. after checking their C++)")
    ap.add_argument("--synth", action="store_true")
    ap.add_argument("--parse", action="store_true")
    ap.add_argument("-j", "--jobs", type=int, default=8)
    args = ap.parse_args()

    v2.setup_path()

    if args.seed:
        args.root.mkdir(parents=True, exist_ok=True)
        return seed(args.root, args.designs or DEFAULT_GROUPS, args.config)

    if not args.root.is_dir():
        raise SystemExit(f"no such directory: {args.root}")
    designs = args.designs or sorted(
        p.name for p in args.root.iterdir()
        if p.is_dir() and not p.name.startswith("_"))
    if not designs:
        raise SystemExit(f"no testcases under {args.root}")

    failed, projects = [], []
    if args.no_build:
        for d in designs:
            tdir = args.root / d
            projects += [tdir / f"{d}_{v}" for v in args.variants
                         if (tdir / f"{d}_{v}" / "run_hls.tcl").is_file()]
            if args.inputs:
                projects += sorted(p.parent for p in tdir.glob(f"{d}_input_k*/run_hls.tcl"))
    else:
        import concurrent.futures as cf
        jobs = [(d, args.root / d, args.config, args.variants, args.inputs) for d in designs]
        with cf.ProcessPoolExecutor(max_workers=max(1, args.build_jobs)) as ex:
            for d, bad, proj in ex.map(_build_design, jobs):
                print((args.root / d / "build.log").read_text(), end="", flush=True)
                failed += bad
                projects += proj

    if failed:
        print(f"\nbuild failures: {', '.join(failed)}", file=sys.stderr)
    if args.synth and projects:
        print(f"\nsynthesising {len(projects)} project(s), -j{args.jobs}")
        synth(projects, args.jobs)
    if args.parse:
        subprocess.run([str(HERE.parent / "parse_scale_results.py"),
                        "--root", str(args.root),
                        "--csv", str(args.root / "results.csv")], check=False)
    return 2 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
