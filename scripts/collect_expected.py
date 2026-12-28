#!/usr/bin/env python3
"""Copy the artifact's results from runs/ into expected/, the reference that
fresh runs are compared against.

    collect_expected.py

  expected/tables/learning_lemonade_vs_babble.csv  runs/learned/babble_vs_lemonade.csv
                                                   + % reuse (runs/synth/functional/area_breakdown.csv)
  expected/tables/pla_ablation.csv                 runs/learned/pla_ablation.csv
  expected/tables/module_usefulness.csv            runs/synth/usefulness/usefulness.csv
  expected/tables/pareto_summary.{csv,tex}         runs/synth/perf/pareto_summary.tex
  expected/figures/area_breakdown.{csv,pdf,png}    runs/synth/perf/area_breakdown.csv, runs/figures/
  expected/figures/pareto/                         runs/figures/pareto/, runs/synth/perf/results.csv
  expected/figures/design_space/                   runs/figures/design_space/, runs/synth/usefulness/designs.csv
  expected/figures/design_points/                  runs/figures/design_points/, runs/synth/design_points/*.csv

expected/README.md (written by hand) says which file is which table or figure.
"""
import csv
import re
import shutil
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
R, E = REPO / "runs", REPO / "expected"
# area_breakdown.py names each functional row by its Lemonade group
GROUP_TO_TEST = {"REAL/DNN_Blocks": "mlp_activations"}


def rows(p: Path) -> list[dict]:
    with open(p, newline="") as fh:
        return list(csv.DictReader(fh))


def write(p: Path, fields: list[str], data: list[dict]) -> None:
    p.parent.mkdir(parents=True, exist_ok=True)
    with open(p, "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=fields, extrasaction="ignore")
        w.writeheader()
        w.writerows(data)
    print(f"wrote {p.relative_to(REPO)}")


def copy(src: Path, dst: Path) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    if src.is_dir():
        if dst.exists():
            shutil.rmtree(dst)
        shutil.copytree(src, dst)
    else:
        shutil.copy(src, dst)
    print(f"wrote {dst.relative_to(REPO)}")


def pareto_rows(tex: str) -> list[dict]:
    out = []
    for line in tex.splitlines():
        m = re.match(r"\\textit\{(.+?)\} & ([\d.]+) & ([\d.]+) \(.*?([\d.]+)\\times.*?\) & (.+?) & (.+?) \\\\", line)
        if m:
            pct = lambda s: re.match(r"([\d.]+)", s).group(1) if re.match(r"[\d.]", s) else ""  # noqa: E731
            out.append({"test": m.group(1), "pareto_size_base": m.group(2), "pareto_size_lemonade": m.group(3),
                        "gain": m.group(4), "iso_delay_area_reduction_pct": pct(m.group(5)),
                        "iso_area_delay_reduction_pct": pct(m.group(6))})
    for line in tex.splitlines():
        m = re.search(r"geometric mean iso- improvement over (\d+) groups: area ([\d.]+)%, delay ([\d.]+)%", line)
        if m:
            out.append({"test": f"geomean ({m.group(1)} groups)", "iso_delay_area_reduction_pct": m.group(2),
                        "iso_area_delay_reduction_pct": m.group(3)})
        m = re.search(r"geometric mean of Gain over (\d+) groups: ([\d.]+)x", line)
        if m:
            out.append({"test": f"geomean gain ({m.group(1)} groups)", "gain": m.group(2)})
    return out


def main() -> None:
    t, f = E / "tables", E / "figures"
    learn = rows(R / "learned" / "babble_vs_lemonade.csv")
    reuse = {GROUP_TO_TEST.get(r["design"], r["design"]): r["shared_pct"]
             for r in rows(R / "synth" / "functional" / "area_breakdown.csv")}
    for r in learn:
        v = reuse.get(r["name"], "")
        r["lmnd_reuse_pct"] = f"{float(v):.2f}" if v else ""
    write(t / "learning_lemonade_vs_babble.csv",
          ["name", "babble_enodes", "lmnd_enodes", "babble_mb", "lmnd_mb", "babble_s", "lmnd_s",
           "lmnd_reuse_pct", "babble_status", "lmnd_status"], learn)
    copy(R / "learned" / "pla_ablation.csv", t / "pla_ablation.csv")
    use = rows(R / "synth" / "usefulness" / "usefulness.csv")
    write(t / "module_usefulness.csv", [k for k in use[0] if not k.startswith("paper_")], use)
    tex = (R / "synth" / "perf" / "pareto_summary.tex").read_text()
    copy(R / "synth" / "perf" / "pareto_summary.tex", t / "pareto_summary.tex")
    write(t / "pareto_summary.csv", ["test", "pareto_size_base", "pareto_size_lemonade", "gain",
                                     "iso_delay_area_reduction_pct", "iso_area_delay_reduction_pct"],
          pareto_rows(tex))

    copy(R / "synth" / "perf" / "area_breakdown.csv", f / "area_breakdown.csv")
    for ext in ("pdf", "png"):
        copy(R / "figures" / f"area_breakdown.{ext}", f / f"area_breakdown.{ext}")
    copy(R / "figures" / "pareto", f / "pareto")
    copy(R / "synth" / "perf" / "results.csv", f / "pareto" / "pareto_points.csv")
    copy(R / "figures" / "design_space", f / "design_space")
    copy(R / "synth" / "usefulness" / "designs.csv", f / "design_space" / "designs.csv")
    copy(R / "figures" / "design_points", f / "design_points")
    for c in sorted((R / "synth" / "design_points").glob("*.csv")):
        copy(c, f / "design_points" / c.name)


if __name__ == "__main__":
    main()
