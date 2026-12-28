#!/usr/bin/env python3
"""Run Lemonade (or an ablation / Babble) on benchmarks and collect metrics.

    run_lemonade.py [--bin hls_mlir] [--binary PATH] [--cost lemonade|area]
                    [--out runs/lemonade] [--csv FILE] [--mem-cap-gb 60]
                    [-j 1] NAME ...

NAME is a directory under benchmarks/ listed in benchmarks/testcases.csv.
For each one a group directory OUT/NAME is set up and the binary runs on it:

  * benchmarks/NAME/3_mlir/*.mlir present  -> learned from that MLIR
    (--from-mlir): the exact frontend output the paper's runs used
    (3_mlir_babble/ instead for --bin hls_babble, where present);
  * benchmarks/NAME/2_learning_input/      -> learned from that C (placeholder
    benchmarks), and the original C in 1_input_c is lowered separately to
    BASE/NAME for the baseline (--base, default OUT/../baseline).

Every run is `nice`d, timed with /usr/bin/time -v, and capped at --mem-cap-gb
of address space (ulimit -v): a run that needs more fails instead of taking
the machine. Polybench gemm needs about 200 GB.

Writes one CSV row per benchmark: status, e-nodes after loop rewrites, e-nodes
after exploration (before anti-unification), loop design-space size, peak
memory (MB, as Lemonade reports it, and max RSS from time), Lemonade-internal
and wall-clock runtime.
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
BENCH = REPO / "benchmarks"

METRICS = {
    "enodes_after_loop_rewrites": r"enodes_after_loop_rewrites: (\d+)",
    "enodes_before_au": r"enodes_after_explore_before_au: (\d+)",
    "loop_design_space": r"loop_design_space: (\d+)",
    "peak_mem_kb": r"peak_mem_kb: (\d+)",
    "max_rss_kb": r"Maximum resident set size \(kbytes\): (\d+)",
}


def registry() -> dict[str, str]:
    out = {}
    with open(BENCH / "testcases.csv", newline="") as fh:
        for r in csv.DictReader(fh):
            out[r["name"]] = r["lemonade_testcase"]
    return out


def setup(name: str, group: Path, babble: bool = False, base_root: Path | None = None) -> bool:
    """-> True when the run should use --from-mlir.

    Babble gets its own copy of the inputs where one exists (3_mlir_babble):
    the same kernels with no `top` wrapper, which Babble cannot handle."""
    b = BENCH / name
    mlir_dir = b / ("3_mlir_babble" if babble and (b / "3_mlir_babble").is_dir() else "3_mlir")
    if group.exists():
        shutil.rmtree(group)
    group.mkdir(parents=True)
    if (b / "2_learning_input").is_dir():
        (group / "cpp").mkdir()
        for f in (b / "2_learning_input").iterdir():
            if f.suffix in (".c", ".cpp", ".h"):
                shutil.copy(f, group / "cpp")
            elif f.suffix == ".json":
                shutil.copy(f, group)
        base = (base_root or group.parent.parent / "baseline") / name
        if base.exists():
            shutil.rmtree(base)
        subprocess.run([sys.executable, str(REPO / "scripts" / "frontend.py"),
                        str(b / "1_input_c"), str(base)], check=True,
                       stdout=subprocess.DEVNULL)
        return False
    (group / "pre_opt_mlir").mkdir()
    for f in mlir_dir.glob("*.mlir"):
        shutil.copy(f, group / "pre_opt_mlir")
    if (b / "1_input_c").is_dir():
        shutil.copytree(b / "1_input_c", group / "cpp")
    for extra in ("extra_entries.json",):
        if (b / extra).is_file():
            shutil.copy(b / extra, group)
    return True


def run_one(name: str, tc: str, binary: Path, out: Path, cap_gb: float,
            extra: list[str] = (), base_root: Path | None = None) -> dict:
    group = out / name
    from_mlir = setup(name, group, babble=binary.name == "hls_babble", base_root=base_root)
    log = out / f"{name}.log"
    cmd = ["nice", "-n", "10", "/usr/bin/time", "-v", str(binary),
           "--testcase", tc, "--group", str(group)]
    if from_mlir:
        cmd.append("--from-mlir")
    cmd += list(extra)
    cap_kb = int(cap_gb * 1024 * 1024)
    with open(log, "w") as lf:
        rc = subprocess.run(["bash", "-c", f"ulimit -v {cap_kb}; exec \"$@\"", "_", *cmd],
                            stdout=lf, stderr=subprocess.STDOUT, cwd=REPO).returncode
    return parse_log(name, tc, binary.name, log, rc)


def parse_log(name: str, tc: str, binary_name: str, log: Path, rc: int = 0) -> dict:
    """One metrics row from a run's log (also usable on an old log)."""
    text = log.read_text(errors="replace")
    row = {"name": name, "testcase": tc, "binary": binary_name}
    for k, pat in METRICS.items():
        hits = re.findall(pat, text)
        row[k] = hits[-1] if hits else ""
    m = re.search(r"\[(PASS|FAIL)\] \S+ \(wall: ([\d.]+)s, lemonade: ([\d.]+)s", text)
    f = re.search(r"\[FAIL\] \S+ \(([\d.]+)s\)", text)
    if m:
        row["status"], row["lemonade_s"] = m.group(1), m.group(3)
    elif f and row["peak_mem_kb"]:
        # learning finished (peak memory is printed at its end), but the
        # emitted MLIR did not translate: Babble's emitter, see benchmarks/README
        row["status"], row["lemonade_s"] = "LEARNED-EMIT-FAIL", f.group(1)
    else:
        row["status"] = "OOM-cap" if "memory allocation" in text else f"rc={rc}"
        row["lemonade_s"] = ""
    w = re.search(r"Elapsed \(wall clock\) time \(h:mm:ss or m:ss\): ([\d:.]+)", text)
    if w:
        parts = [float(x) for x in w.group(1).split(":")]
        secs = 0.0
        for p in parts:
            secs = secs * 60 + p
        row["wall_s"] = f"{secs:.2f}"
    else:
        row["wall_s"] = ""
    row["peak_mem_mb"] = f"{int(row['peak_mem_kb']) / 1000:.2f}" if row["peak_mem_kb"] else ""
    return row


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("names", nargs="+")
    ap.add_argument("--bin", default="hls_mlir",
                    help="binary name under src/babble/target/release")
    ap.add_argument("--binary", type=Path, help="explicit binary path (overrides --bin)")
    ap.add_argument("--cost", choices=["lemonade", "area"],
                    help="library-selection cost (hls_mlir only; area = cost-function ablation)")
    ap.add_argument("--out", type=Path, default=REPO / "runs" / "lemonade")
    ap.add_argument("--base", type=Path, help="where placeholder benchmarks' baselines go (default OUT/../baseline)")
    ap.add_argument("--csv", type=Path)
    ap.add_argument("--mem-cap-gb", type=float, default=60)
    ap.add_argument("-j", "--jobs", type=int, default=1)
    a = ap.parse_args()

    reg = registry()
    binary = a.binary or REPO / "src" / "babble" / "target" / "release" / a.bin
    a.bin = binary.name
    extra = ["--cost", a.cost] if a.cost else []
    if not binary.is_file():
        raise SystemExit(f"{binary} not built (cargo build --release --bin {a.bin})")
    a.out.mkdir(parents=True, exist_ok=True)
    for n in a.names:
        if n not in reg:
            raise SystemExit(f"unknown benchmark {n}; see benchmarks/testcases.csv")

    rows = []
    with cf.ThreadPoolExecutor(max_workers=a.jobs) as ex:
        futs = {ex.submit(run_one, n, reg[n], binary, a.out, a.mem_cap_gb, extra, a.base): n for n in a.names}
        for f in cf.as_completed(futs):
            r = f.result()
            rows.append(r)
            print(f"{r['name']:<20} {r['status']:<8} e-nodes {r['enodes_before_au'] or '-':>6} "
                  f"mem {r['peak_mem_mb'] or '-':>9} MB  wall {r['wall_s'] or '-':>8} s", flush=True)
    rows.sort(key=lambda r: a.names.index(r["name"]))
    csv_path = a.csv or a.out / f"metrics_{a.bin}.csv"
    cols = ["name", "testcase", "binary", "status", "enodes_after_loop_rewrites", "enodes_before_au",
            "loop_design_space", "peak_mem_mb", "peak_mem_kb", "max_rss_kb", "lemonade_s", "wall_s"]
    # keep rows of benchmarks not rerun this time, so a partial rerun updates
    # its own rows instead of replacing the file
    keep = []
    if Path(csv_path).is_file():
        with open(csv_path, newline="") as f:
            keep = [r for r in csv.DictReader(f) if r.get("name") not in a.names]
    order = {n: i for i, n in enumerate(reg)}
    allrows = sorted(keep + rows, key=lambda r: order.get(r["name"], len(order)))
    with open(csv_path, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=cols, extrasaction="ignore")
        w.writeheader()
        w.writerows(allrows)
    print(f"wrote {csv_path}")
    ok = ("PASS", "LEARNED-EMIT-FAIL") if a.bin != "hls_mlir" else ("PASS",)
    return 0 if all(r["status"] in ok for r in rows) else 1


if __name__ == "__main__":
    sys.exit(main())
