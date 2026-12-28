#!/usr/bin/env python3
"""
Collect PPA for the four ScaleHLS designs per group and report the Pareto story.

Area proxy = mean(LUT%, DSP%), delay = SummaryOfOverallLatency/Average-caseLatency
-- the same definitions vitis_synth/encoder used, so numbers are comparable to
the encoder reference:

    arch            area  0.44  cycles 48898
    base            area  2.25  cycles 20749
    arch_scale_dse  area 15.66  cycles  7123
    base_scale_dse  area 33.80  cycles  1070

    ./parse_scale_results.py
    ./parse_scale_results.py --csv results.csv
"""

from __future__ import annotations

import argparse
import csv
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCALE = HERE / "hls_files" / "SCALE"
VARIANTS = ["base", "base_scale_dse", "arch", "arch_scale_dse",
            "arch_dse_shared"]
USE_INT = False


def read(xml: Path) -> dict | None:
    try:
        root = ET.parse(xml).getroot()
    except Exception:
        return None
    area = root.find("AreaEstimates")
    perf = root.find("PerformanceEstimates")
    if area is None or perf is None:
        return None
    res, avail = area.find("Resources"), area.find("AvailableResources")
    lat = perf.find("SummaryOfOverallLatency/Average-caseLatency")
    if res is None or avail is None or lat is None:
        return None

    def num(node, tag):
        el = node.find(tag)
        try:
            return int(el.text)
        except Exception:
            return 0

    lut, dsp = num(res, "LUT"), num(res, "DSP")
    tlut, tdsp = num(avail, "LUT"), num(avail, "DSP")
    try:
        cycles = int(lat.text)
    except Exception:
        return None
    lutp = 100.0 * lut / tlut if tlut else 0.0
    dspp = 100.0 * dsp / tdsp if tdsp else 0.0
    return {"LUT": lut, "DSP": dsp, "LUT_pct": lutp, "DSP_pct": dspp,
            "area": (lutp + dspp) / 2.0, "cycles": cycles}


def pareto(points: list[tuple[str, float, int]]) -> set[str]:
    """Non-dominated on (area down, cycles down)."""
    keep = set()
    for name, a, c in points:
        if not any(a2 <= a and c2 <= c and (a2 < a or c2 < c)
                   for n2, a2, c2 in points if n2 != name):
            keep.add(name)
    return keep


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--csv", type=Path, default=HERE / "scale_results.csv")
    ap.add_argument("--root", type=Path, default=SCALE,
                    help="directory of <group>/<group>_<variant>/ projects\n"
                         "(default hls_files/SCALE; use hls_files/GT for the gt/ flow)")
    ap.add_argument("--int", dest="use_int", action="store_true",
                    help="prefer the ap_int->int converted builds (*_int), which are\n"
                         "what compares like-for-like with vitis_synth/encoder")
    args = ap.parse_args()
    global USE_INT
    USE_INT = args.use_int

    root = args.root
    if not root.is_dir():
        print(f"no {root}", file=sys.stderr)
        return 1

    rows = []
    for gdir in sorted(p for p in root.iterdir() if p.is_dir() and p.name != "_work"):
        g = gdir.name
        got = {}
        for v in VARIANTS:
            # With --int prefer the ap_int->int converted build. scalehls-translate
            # always emits ap_int<N>, and Vitis maps an ap_int<32> multiply to a
            # full 32x32 DSP; plain int lets it fold and share. On encoder_arch
            # that is the difference between DSP 36 and DSP 3 (the reference).
            names = ([f"{g}_{v}_int", f"{g}_{v}"] if USE_INT else [f"{g}_{v}"])
            d = None
            for nm in names:
                d = read(gdir / nm / "project_1" / "solution1" / "syn" / "report" / "csynth.xml")
                if d:
                    break
            if d:
                got[v] = d
                rows.append({"group": g, "variant": v, **{k: round(x, 3) if isinstance(x, float) else x
                                                          for k, x in d.items()}})
        if not got:
            print(f"[{g}] no results yet")
            continue
        pts = [(v, got[v]["area"], got[v]["cycles"]) for v in got]
        front = pareto(pts)
        print(f"\n[{g}]  ({len(got)}/4 synthesized)")
        print(f"  {'variant':<18}{'area%':>9}{'cycles':>10}{'LUT':>9}{'DSP':>7}   pareto")
        for v in VARIANTS:
            if v not in got:
                print(f"  {v:<18}{'-':>9}{'-':>10}{'-':>9}{'-':>7}")
                continue
            d = got[v]
            print(f"  {v:<18}{d['area']:>9.2f}{d['cycles']:>10}{d['LUT']:>9}{d['DSP']:>7}"
                  f"   {'*' if v in front else ''}")
        # the claim: sharing trades area for delay, DSE on the shared fn buys it back
        if "base" in got and "arch" in got:
            b, a = got["base"], got["arch"]
            print(f"  sharing: area x{a['area']/b['area']:.2f}, "
                  f"cycles x{a['cycles']/b['cycles']:.2f}")
        if "arch" in got and "arch_scale_dse" in got:
            a, ad = got["arch"], got["arch_scale_dse"]
            print(f"  DSE on shared fn: area x{ad['area']/a['area']:.2f}, "
                  f"cycles x{ad['cycles']/a['cycles']:.2f}")

    if rows:
        with open(args.csv, "w", newline="") as f:
            w = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
            w.writeheader()
            w.writerows(rows)
        print(f"\nwrote {args.csv} ({len(rows)} rows)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
