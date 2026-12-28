#!/usr/bin/env python3
"""Copy each pipeline stage's files from runs/ into benchmarks/<name>/.

    collect_stages.py [NAME ...]          (default: every benchmark with results)

  3_mlir/          learning input MLIR (frontend output of 2_learning_input, or
                   of 1_input_c when there is no 2_learning_input)
  3_mlir_base/     placeholder benchmarks only: frontend output of 1_input_c
  4_learned/       learned program (*.lmd) and the recorded function mapping
  4_learned_area_cost/  the same for the area_cost variant (usefulness test cases)
  5_output_mlir/   base.mlir, arch.mlir (+ *_placeholder.mlir) as seeded for
                   synthesis, and Lemonade's raw emitted arch MLIR
  6_final_cpp/     HLS C++ per design variant (top.cpp of each Vitis project),
                   and Lemonade's raw emitted C++
  7_vitis_reports/ csynth.rpt / csynth.xml per Vitis project

Sources: runs/learned/{lemonade,baseline,area_cost} (scripts/learn.py) and
runs/synth/{perf,functional} (scripts/synthesize.sh). Existing files in a stage
folder are replaced; 1_input_c and 2_learning_input are never touched.
"""
import shutil
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
B, R = REPO / "benchmarks", REPO / "runs"


def fresh(d: Path) -> Path:
    """Empty a stage folder, keeping a hand-written README.md if there is one."""
    keep = (d / "README.md").read_text() if (d / "README.md").is_file() else None
    if d.exists():
        shutil.rmtree(d)
    d.mkdir(parents=True)
    if keep is not None:
        (d / "README.md").write_text(keep)
    return d


def copy_glob(src: Path, pattern: str, dst: Path) -> int:
    n = 0
    for f in sorted(src.glob(pattern)) if src.is_dir() else []:
        if f.is_file():
            dst.mkdir(parents=True, exist_ok=True)
            shutil.copy(f, dst / f.name)
            n += 1
    return n


def collect(name: str) -> list[str]:
    b = B / name
    learn = R / "learned" / "lemonade" / name
    did = []
    if (learn / "pre_opt_mlir").is_dir() and (b / "2_learning_input").is_dir():
        copy_glob(learn / "pre_opt_mlir", "*.mlir", fresh(b / "3_mlir"))
        did.append("3_mlir")
        base = R / "learned" / "baseline" / name / "pre_opt_mlir"
        if base.is_dir() and not base.is_symlink():
            copy_glob(base, "*.mlir", fresh(b / "3_mlir_base"))
            did.append("3_mlir_base")
    if (learn / "intermediate_lmd").is_dir() and any((learn / "intermediate_lmd").glob("*_arch.lmd")):
        d = fresh(b / "4_learned")
        copy_glob(learn / "intermediate_lmd", "*", d)
        for j in d.glob("*_recorded.json"):  # older runs stored absolute paths
            j.write_text(j.read_text().replace(str(learn.resolve()) + "/", "")
                         .replace(str(learn) + "/", ""))
        did.append("4_learned")
    area = R / "learned" / "area_cost" / name
    if (area / "intermediate_lmd").is_dir():
        d = fresh(b / "4_learned_area_cost")
        copy_glob(area / "intermediate_lmd", "*", d)
        for j in d.glob("*_recorded.json"):
            j.write_text(j.read_text().replace(str(area.resolve()) + "/", "").replace(str(area) + "/", ""))
        copy_glob(area / "arch_opt_cpp", "*.cpp", d)
        did.append("4_learned_area_cost")
    sh = R / "synth" / "perf" / name
    if not sh.is_dir():
        sh = R / "synth" / "functional" / name
    if (sh / "arch").is_dir():
        d = fresh(b / "5_output_mlir")
        for side in ("base", "arch"):
            copy_glob(sh / side, "*.mlir", d)
        copy_glob(sh / "inputs", "k*.mlir", d / "inputs")
        copy_glob(learn / "arch_opt_mlir", "*.mlir", d / "lemonade_emitted")
        did.append("5_output_mlir")
        c, rpt = fresh(b / "6_final_cpp"), fresh(b / "7_vitis_reports")
        for proj in sorted(p for p in sh.iterdir() if p.is_dir() and p.name.startswith(name + "_")):
            v = proj.name[len(name) + 1:]
            if (proj / "top.cpp").is_file():
                shutil.copy(proj / "top.cpp", c / f"{v}.cpp")
            rep = proj / "project_1" / "solution1" / "syn" / "report"
            for f in ("csynth.rpt", "csynth.xml"):
                if (rep / f).is_file():
                    shutil.copy(rep / f, rpt / f"{v}.{f.split('.')[1]}")
        copy_glob(learn / "arch_opt_cpp", "*.cpp", c / "lemonade_emitted")
        did += ["6_final_cpp", "7_vitis_reports"]
    elif (learn / "arch_opt_mlir").is_dir():
        copy_glob(learn / "arch_opt_mlir", "*.mlir", fresh(b / "5_output_mlir"))
        copy_glob(learn / "arch_opt_cpp", "*.cpp", fresh(b / "6_final_cpp"))
        did += ["5_output_mlir", "6_final_cpp"]
    return did


def main() -> int:
    names = sys.argv[1:] or sorted(p.name for p in B.iterdir() if p.is_dir())
    for n in names:
        print(f"{n:<20} {', '.join(collect(n)) or '(no results)'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
