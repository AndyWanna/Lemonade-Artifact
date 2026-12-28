#!/usr/bin/env python3
"""Put measured learning metrics next to the expected ones (expected/tables).

    compare_learning.py [LEARNED_DIR]          (default runs/learned)

Reads LEARNED_DIR/<variant>/metrics.csv (scripts/learn.py) and writes
  LEARNED_DIR/babble_vs_lemonade.csv  e-nodes, memory, runtime of Babble and
                                      Lemonade (expected/tables/learning_lemonade_vs_babble.csv)
  LEARNED_DIR/pla_ablation.csv        Lemonade with PLA vs the two no-PLA
                                      variants (expected/tables/pla_ablation.csv)
for whichever variants have been run. Prints an aligned table (measured /
expected per cell) and writes OUT.csv. E-node counts are deterministic and are
expected to match; memory and runtime depend on the machine.

The PLA ablation's "design space" is the exhaustive variant's loop design-space count;
each strategy's "proposed" is its own loop design-space count (the rewrites it
puts in the e-graph), and "% exposed" is proposed / design space.
"""
import csv
import sys


def load(path):
    try:
        with open(path) as f:
            return {r["name"]: r for r in csv.DictReader(f)}
    except FileNotFoundError:
        return {}


def cell(m, p):
    m = m if m not in (None, "") else "-"
    return f"{m} / {p}"


def babble_vs_lemonade(lmnd, babble, paper, out):
    L, B, P = load(lmnd), load(babble), load(paper)
    cols = ["name", "babble_enodes", "lmnd_enodes", "babble_mb", "lmnd_mb", "babble_s", "lmnd_s",
            "babble_status", "lmnd_status"]
    rows = []
    for name, p in P.items():
        l, b = L.get(name, {}), B.get(name, {})
        rows.append({
            "name": name,
            "babble_enodes": b.get("enodes_before_au", ""), "lmnd_enodes": l.get("enodes_before_au", ""),
            "babble_mb": b.get("peak_mem_mb", ""), "lmnd_mb": l.get("peak_mem_mb", ""),
            "babble_s": b.get("lemonade_s", ""), "lmnd_s": l.get("lemonade_s", ""),
            "babble_status": b.get("status", "missing"), "lmnd_status": l.get("status", "missing"),
        })
    with open(out, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=cols)
        w.writeheader()
        w.writerows(rows)
    print(f"{'test case':<18} {'Babble e-nodes':>16} {'LMND e-nodes':>14} {'Babble MB':>18} {'LMND MB':>18} "
          f"{'Babble s':>14} {'LMND s':>14}   (measured / expected)")
    for r in rows:
        p = P[r["name"]]
        print(f"{r['name']:<18} {cell(r['babble_enodes'], p['babble_enodes']):>16} "
              f"{cell(r['lmnd_enodes'], p['lmnd_enodes']):>14} {cell(r['babble_mb'], p['babble_mb']):>18} "
              f"{cell(r['lmnd_mb'], p['lmnd_mb']):>18} {cell(r['babble_s'], p['babble_s']):>14} "
              f"{cell(r['lmnd_s'], p['lmnd_s']):>14}")
    print(f"wrote {out}")


def pla_ablation(pla, exh, con, paper, out):
    A, E, C, P = load(pla), load(exh), load(con), load(paper)
    cols = ["name", "design_space"]
    for k in ("pla", "exh", "con"):
        cols += [f"{k}_proposed", f"{k}_exposed_pct", f"{k}_enodes", f"{k}_s", f"{k}_status"]
    rows = []
    for name in P:
        space = E.get(name, {}).get("loop_design_space", "")
        r = {"name": name, "design_space": space}
        for k, src in (("pla", A), ("exh", E), ("con", C)):
            m = src.get(name, {})
            prop = m.get("loop_design_space", "")
            r[f"{k}_proposed"] = prop
            r[f"{k}_exposed_pct"] = (f"{100 * int(prop) / int(space):.3g}" if prop and space else "")
            r[f"{k}_enodes"] = m.get("enodes_after_loop_rewrites", "")
            r[f"{k}_s"] = m.get("lemonade_s", "")
            r[f"{k}_status"] = m.get("status", "missing")
        rows.append(r)
    with open(out, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=cols)
        w.writeheader()
        w.writerows(rows)
    print(f"{'test case':<18} {'space':>14} | {'PLA e-nodes':>13} {'PLA s':>12} | {'exh e-nodes':>14} "
          f"{'exh s':>18} | {'con e-nodes':>13} {'con s':>14}   (measured / expected)")
    for r in rows:
        p = P[r["name"]]
        print(f"{r['name']:<18} {cell(r['design_space'], p['design_space']):>14} | "
              f"{cell(r['pla_enodes'], p['pla_enodes']):>13} {cell(r['pla_s'], p['pla_s']):>12} | "
              f"{cell(r['exh_enodes'] or r['exh_status'], p['exh_enodes']):>14} "
              f"{cell(r['exh_s'], p['exh_s']):>18} | {cell(r['con_enodes'], p['con_enodes']):>13} "
              f"{cell(r['con_s'], p['con_s']):>14}")
    print(f"wrote {out}")


if __name__ == "__main__":
    from pathlib import Path
    repo = Path(__file__).resolve().parent.parent
    d = Path(sys.argv[1]) if len(sys.argv) > 1 else repo / "runs" / "learned"
    m = lambda v: d / v / "metrics.csv"  # noqa: E731
    exp = repo / "expected"
    if m("lemonade").is_file() and m("babble").is_file():
        print("== Babble vs Lemonade")
        babble_vs_lemonade(m("lemonade"), m("babble"), exp / "tables" / "learning_lemonade_vs_babble.csv",
                           d / "babble_vs_lemonade.csv")
    if m("lemonade").is_file() and (m("no_pla_exhaustive").is_file() or m("no_pla_constrained").is_file()):
        print("== PLA ablation")
        pla_ablation(m("lemonade"), m("no_pla_exhaustive"), m("no_pla_constrained"),
                     exp / "tables" / "pla_ablation.csv", d / "pla_ablation.csv")
