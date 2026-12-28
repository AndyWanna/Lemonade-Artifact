#!/usr/bin/env python3
"""Compare fresh learned programs with the saved ones.

    compare_saved.py [LEARNED_DIR] [TEST ...]     (default runs/learned, all)

For each test case, LEARNED_DIR/lemonade/<test>/intermediate_lmd/<test>_arch.lmd
is compared with benchmarks/<test>/4_learned/<test>_arch.lmd (and the same for
the area_cost variant against 4_learned_area_cost/ where both exist). The
programs are compared as a set of library definitions plus the main
expression, so the order the definitions are printed in does not matter. Library numbers
(l123) come from e-class ids, which do not change the program, so they are
renamed in order of first use, starting from the main expression; variables
are renumbered within each definition. Learning is deterministic, so every row
should read `same`.
"""
import csv
import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent


LIB = re.compile(r"\bl\d+\b")


def split(text: str) -> tuple[dict[str, str], str]:
    """Top-level `lib lN = BODY in` definitions, and the main expression."""
    lines = text.rstrip("\n").split("\n")
    libs: dict[str, str] = {}
    i = 0
    while i < len(lines):
        m = re.fullmatch(r"(\s*)lib (l\d+) =", lines[i])
        if not m:
            break
        end = lines.index(m.group(1) + "in", i + 1)
        libs[m.group(2)] = "\n".join(l.strip() for l in lines[i + 1:end])
        i = end + 1
    return libs, "\n".join(l.strip() for l in lines[i:])


def renumber_vars(body: str) -> str:
    m: dict[str, str] = {}
    return re.sub(r"(?<![A-Za-z0-9_])x\d+\b", lambda x: m.setdefault(x.group(0), f"v{len(m)}"), body)


def norm(text: str) -> tuple:
    libs, main = split(text)
    order: list[str] = []
    todo = [main]
    while todo:
        for l in LIB.findall(todo.pop(0)):
            if l not in order and l in libs:
                order.append(l)
                todo.append(libs[l])
    order += sorted(set(libs) - set(order))
    name = {l: f"L{i}" for i, l in enumerate(order)}
    ren = lambda t: renumber_vars(LIB.sub(lambda x: name.get(x.group(0), x.group(0)), t))
    return ren(main), {name[l]: ren(b) for l, b in libs.items()}


def main() -> int:
    args = sys.argv[1:]
    learned = Path(args.pop(0)) if args and Path(args[0]).is_dir() else REPO / "runs" / "learned"
    tests = args or [r["name"] for r in csv.DictReader(open(REPO / "benchmarks" / "testcases.csv"))]
    bad = 0
    for t in tests:
        for variant, saved in (("lemonade", "4_learned"), ("area_cost", "4_learned_area_cost")):
            fresh = learned / variant / t / "intermediate_lmd" / f"{t}_arch.lmd"
            ref = REPO / "benchmarks" / t / saved / f"{t}_arch.lmd"
            if not ref.is_file() or not fresh.is_file():
                if variant == "lemonade":
                    print(f"{t:<20} {variant:<10} {'no fresh output' if ref.is_file() else 'no saved output'}")
                continue
            same = norm(fresh.read_text()) == norm(ref.read_text())
            bad += not same
            print(f"{t:<20} {variant:<10} {'same' if same else 'DIFFERENT'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
