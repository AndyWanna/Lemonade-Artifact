#!/usr/bin/env python3
"""Whole-design area/delay points of one test case under each library-selection cost.

    design_points.py [--test gemm_tile] [--learned runs/learned]
                     [--out runs/synth/design_points] [-j 8] [--no-synth]

Where module_usefulness.py synthesises a shared module on its own, this
synthesises the *whole* modularized design, so the points show what each
choice of module does to the design that uses it:

  base           the input programs merged into one design, no sharing
                 (the perf flow's baseline)
  area           Lemonade's design with the module chosen by the plain area
                 cost (variant `area_cost`, hls_mlir --cost area)
  ci             Lemonade's design with the module chosen by C_I (variant
                 `lemonade`), as emitted
  ci_<dir>       the same design with directives on the shared module only:
                 innermost loop unrolled x2 / x4 / x8 / x16 (below its trip
                 count). The arrays the unrolled loop indexes are partitioned
                 to match, and the partitioning
                 is propagated to every caller (share_partition.py) so Vitis
                 keeps one shared instance.

The three base designs are built by scripts/perf_flow.sh --plain, which also
checks them against the original program by C simulation. The ci_<dir>
variants differ from `ci` only in pragmas, which C simulation ignores, so that
check covers them too.

Output: OUT/<test>.csv (one row per design point) and the Vitis projects
under OUT/<test>/points/. Run scripts/learn.py --variant lemonade --variant
area_cost <test> first (or use scripts/synthesize.sh --from-saved).
"""
import argparse
import concurrent.futures as cf
import csv
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO / "scripts"))
sys.path.insert(0, str(REPO / "scripts" / "scalehls_flow" / "gt"))
import share_partition  # noqa: E402
from module_usefulness import read  # noqa: E402

LOOP_RE = re.compile(r"^(\s*)for \(int (v\d+) = (\d+); \2 < (\d+); \2 \+= (\d+)\) \{")
CLOCK = "10"   # the flow's clock (ns)


def shared_fn(cpp: str) -> str:
    m = re.search(r"#pragma HLS allocation function instances\s*=\s*(\w+)", cpp)
    if not m:
        raise SystemExit("no shared module (allocation pragma) in the design")
    return m.group(1)


def fn_span(cpp: str, name: str) -> tuple[int, int]:
    f = next(f for f in share_partition.parse_functions(cpp) if f.name == name)
    return f.body_start, f.body_end


def loops_of(body: list[str]):
    """[(line index, var, trip)] of the loops in a function body, outermost first."""
    out = []
    for i, l in enumerate(body):
        m = LOOP_RE.match(l)
        if m:
            out.append((i, m.group(2), (int(m.group(4)) - int(m.group(3))) // int(m.group(5))))
    return out


def indexed_dims(body: list[str], start: int, ivar: str) -> set[tuple[str, int]]:
    """(array, dim) pairs whose index depends on loop variable `ivar`."""
    dep = {ivar}
    for l in body[start:]:
        m = re.match(r"\s*int (v\d+) = (.*);", l)
        if m and any(re.search(rf"\b{d}\b", m.group(2)) for d in dep):
            dep.add(m.group(1))
    parts = set()
    for arr, idx in re.findall(r"\b(v\d+)((?:\[[^\]]+\])+)", "\n".join(body[start:])):
        for dim, e in enumerate(re.findall(r"\[([^\]]+)\]", idx), 1):
            if any(re.search(rf"\b{d}\b", e) for d in dep):
                parts.add((arr, dim))
    return parts


def with_directives(cpp: str, fn: str, loop_dirs: dict[int, str], part: dict) -> str:
    """Set loop directives (by depth from the innermost: 0 = innermost) and
    array partitions {(array, dim): factor} on `fn`, then propagate the
    partitions to the callers."""
    bs, be = fn_span(cpp, fn)
    body = cpp[bs:be].split("\n")
    loops = loops_of(body)
    for depth, directive in loop_dirs.items():
        i = loops[-1 - depth][0]
        # ScaleHLS writes `#pragma HLS unroll off=true` under every loop
        if "#pragma HLS unroll off=true" in body[i + 1]:
            body[i + 1] = body[i + 1].replace("#pragma HLS unroll off=true", directive)
        else:
            body.insert(i + 1, LOOP_RE.match(body[i]).group(1) + "  " + directive)
    prag = [f"  #pragma HLS array_partition variable={a} cyclic factor={f} dim={d}"
            for (a, d), f in sorted(part.items())]
    body[1:1] = prag
    out = cpp[:bs] + "\n".join(body) + cpp[be:]
    out, _ = share_partition.propagate(out, [fn])
    return out


def ci_variants(cpp: str) -> dict[str, tuple[str, str]]:
    """{name: (source, label)} directive variants of the C_I design."""
    fn = shared_fn(cpp)
    bs, be = fn_span(cpp, fn)
    body = cpp[bs:be].split("\n")
    loops = loops_of(body)
    if not loops:
        return {}
    (ki, kvar, ktrip) = loops[-1]
    kdims = indexed_dims(body, ki, kvar)
    out = {}
    for f in (2, 4, 8, 16):
        if f < ktrip:
            out[f"ci_unroll{f}"] = (
                with_directives(cpp, fn, {0: f"#pragma HLS unroll factor={f}"},
                                {p: f for p in kdims}), f"Unroll {f}")
    return out


def build(test: str, variant: str, learned: Path, out: Path, reuse: bool) -> Path:
    """Base and arch designs of `test` from learned variant `variant`, built
    and checked by perf_flow.sh --plain. -> the group's directory."""
    d = out / variant
    res = d / "csim_results.csv"
    if reuse and res.is_file() and (d / test / f"{test}_arch" / "top.cpp").is_file():
        rows = list(csv.DictReader(open(res)))
        if rows and all(r["status"] == "MATCH" for r in rows if r["test"] == test):
            return d / test
    env = dict(os.environ, LEMONADE_DATASET=str(learned / variant),
               LEMONADE_BASE_DATASET=str(learned / "baseline"))
    r = subprocess.run([str(REPO / "scripts" / "perf_flow.sh"), "--plain", "--skip-synth",
                        "--out", str(d), test], env=env)
    if r.returncode != 0:
        raise SystemExit(f"{test} ({variant}): build or C simulation failed, see {d}")
    return d / test


def stage(src_dir: Path, dst: Path, cpp: str) -> None:
    dst.mkdir(parents=True, exist_ok=True)
    for f in src_dir.iterdir():
        if f.is_file() and f.name not in ("top.cpp", "vitis_hls.log"):
            shutil.copy(f, dst / f.name)
    t = dst / "top.cpp"
    if not t.is_file() or t.read_text() != cpp:
        t.write_text(cpp)
        shutil.rmtree(dst / "project_1", ignore_errors=True)


def synth(proj: Path) -> int:
    if (proj / "project_1/solution1/syn/report/csynth.xml").is_file():
        return 0
    with open(proj / "vitis_hls.log", "w") as log:
        return subprocess.run(["nice", "-n", "10", "vitis_hls", "-f", "run_hls.tcl"], cwd=proj,
                              stdout=log, stderr=subprocess.STDOUT).returncode


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[1])
    ap.add_argument("--test", default="gemm_tile")
    ap.add_argument("--learned", type=Path, default=REPO / "runs" / "learned")
    ap.add_argument("--out", type=Path, default=REPO / "runs" / "synth" / "design_points")
    ap.add_argument("-j", "--jobs", type=int, default=8)
    ap.add_argument("--no-synth", action="store_true", help="build and check only")
    ap.add_argument("--reuse-build", action="store_true",
                    help="keep designs already built and checked under OUT")
    a = ap.parse_args()
    t = a.test

    ci_dir = build(t, "lemonade", a.learned, a.out, a.reuse_build)
    area_dir = build(t, "area_cost", a.learned, a.out, a.reuse_build)
    ci_cpp = (ci_dir / f"{t}_arch" / "top.cpp").read_text()

    points = {  # name -> (source dir, cpp, cost, label)
        "base": (ci_dir / f"{t}_base", (ci_dir / f"{t}_base" / "top.cpp").read_text(), "input", "Input"),
        "area": (area_dir / f"{t}_arch", (area_dir / f"{t}_arch" / "top.cpp").read_text(), "area", "Module"),
        "ci": (ci_dir / f"{t}_arch", ci_cpp, "ci", "Module"),
    }
    for name, (cpp, label) in ci_variants(ci_cpp).items():
        points[name] = (ci_dir / f"{t}_arch", cpp, "ci", label)

    root = a.out / t / "points"
    for name, (src, cpp, _, _) in points.items():
        stage(src, root / name, cpp)
    if a.no_synth:
        return 0

    with cf.ThreadPoolExecutor(a.jobs) as ex:
        rcs = dict(zip(points, ex.map(synth, [root / n for n in points])))
    rows = []
    for name, (_, _, cost, label) in points.items():
        r = read(root / name, CLOCK)
        if rcs[name] != 0 or r is None:
            print(f"  {name}: synthesis failed, see {root / name / 'vitis_hls.log'}", file=sys.stderr)
            continue
        rows.append({"test": t, "design": name, "cost": cost, "label": label,
                     "LUT": r["LUT"], "DSP": r["DSP"], "FF": r["FF"],
                     "area": round(r["area"], 4), "cycles": r["cycles"]})
        print(f"  {name:<16} area {r['area']:7.2f}%  cycles {r['cycles']:>10}")
    with open(a.out / f"{t}.csv", "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)
    print(f"wrote {a.out / f'{t}.csv'}")
    return 0 if len(rows) == len(points) else 1


if __name__ == "__main__":
    sys.exit(main())
