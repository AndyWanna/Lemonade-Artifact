#!/usr/bin/env python3
"""
Emit the LaTeX Pareto table from the four-point-per-group sweep.

    Testcase | Coverage | Gain | Change @ Iso- (Area @ Del., Del. @ Area)

**Coverage** is the shared module's share of the modularized design, read from
area_breakdown.csv -- the same number lemonade_area.png annotates on the
light-teal bar segment.

**Pareto-Size** is the normalised hypervolume of each front, before
(`Base`) and after (`LMND`).  Both are fractions of the unit square, so they
are directly comparable across testcases -- but note the ceiling is the
reference box, (1+margin)^2 = 1.21 at the default margin, not 1.0, which is why
a value above 1 is possible (datamining's LMND front reaches 1.110).

**Gain** is the ratio of those two, HV_lmnd / HV_base.

**Pareto-Size is the hypervolume indicator** (S-metric / Lebesgue measure): the
volume of objective space a front dominates, bounded by a reference point.  It
answers "how much of the (area, delay) plane does this design space cover" as
one number, rather than comparing fronts point by point.

Both objectives are minimised (area %, cycles).  Two choices make the number
meaningful, and both are per-testcase:

* **Reference point** is the nadir of the *union* of the two fronts -- the
  worst area and worst delay any of the four designs achieves -- pushed out by
  `--ref-margin` (10% of each range by default).  Using the same corner for
  both fronts is what makes their ratio comparable; a per-front reference would
  silently rescale each one.  The margin matters: sitting *exactly* on the
  nadir contributes zero volume, so without it a front that happens to own both
  extremes scores 0 and the ratio blows up.  DNN_Blocks is exactly that case: at an exact
  (1,1) reference its base front scores 0.001 and the ratio reads 86.8x, and
  flow-gnn's reads 0.05x, both purely from which front owns an extreme. A
  consequence of the margin is that hypervolume runs over [0, 1.21] rather than
  [0, 1].
* **Normalisation** maps each objective onto [0,1] over the union's range
  before integrating, so the reported hypervolume is a fraction of the unit
  square.  Without it cycles (1e4-1e7) would swamp area (0-100) and the metric
  would just be "delay, restated".

What each front contains:

* `base` -- the design space **without** Lemonade: {base, base_scale_dse}.
* `LMND` -- the design space **with** it.  By default this is the union of all
  four points, because Lemonade *adds* the shared-module designs to the ones
  you already had; it never takes them away.  `--lmnd-only` scores {arch,
  arch_scale_dse} alone instead, which answers the different question "is the
  arch side better on its own".

The iso- columns ask what the base front would have cost at a Lemonade
design's operating point, **linearly interpolating the base front** between its
two measured designs:

* **Area @ Del.** -- read the base front's area at a Lemonade design's delay.
* **Del. @ Area** -- read the base front's delay at its utilisation.

`--iso-mode front`, the default, scans *every* Lemonade design that survives
onto the front and reports the largest improvement, naming the design on
stderr. Two consequences worth knowing. The winning design **can differ between
the two columns** -- on gemm the area column comes from `arch_dse_shared` and
the delay column from `arch_scale_dse` -- so a row is a best case over the
front, not a description of one design. And because it is a maximum over
several candidates it is optimistic by construction; the per-point detail on
stderr is what makes it auditable.

`--iso-mode interp` anchors on `arch_scale_dse` alone.

Two things to know about it. **The chord overstates the baseline.** A real
area/delay tradeoff curve is convex toward the origin, so the straight line
between base and base_scale_dse lies *above* the designs ScaleHLS could
actually reach in between -- which inflates the reported reduction. The bias is
in Lemonade's favour, so it is worth stating rather than discovering later.
**And the interpolation only spans the two base points**: when
`arch_scale_dse` is faster than base_scale_dse or slower than base, there is
nothing to interpolate and the cell is `--` rather than an extrapolation. That
happens on real rows here (datamining's base front is nearly vertical), and it
is reported on stderr with the side it fell off.

`--iso-mode best` / `mean` / `worst` compare the *fronts* at every breakpoint
of either one, which answers "across all budgets" instead of "at this one
design". Per-anchor detail goes to stderr either
way, so whichever is quoted stays auditable.

    ./make_pareto_table.py --csv ../gt_results.csv
    ./make_pareto_table.py --csv ../gt_results.csv --lmnd-only --iso-mode best
"""

from __future__ import annotations

import argparse
import csv
import math
import sys
from pathlib import Path

# paper name <- directory name, in the order the table lists them
ROWS = [
    ("poly gemm", "poly_gemm"),
    ("poly mtx-vec", "poly_matrix_vector"),
    ("poly datamining", "poly_datamining"),
    ("MLP activations", "mlp_activations"),
    ("flow-gnn linear", "flow_gnn_linear"),
    ("encoder", "encoder"),
]
# Coverage: the shared module's share of the modularized design, i.e. the
# `shared_pct` column of area_breakdown.csv -- the same number annotated
# on the light-teal segment in lemonade_area.png. Keyed by the CSV's design
# path, which is the group name under REAL/.
COVERAGE_CSV = Path(__file__).resolve().parents[3] / "runs" / "synth" / "perf" / "area_breakdown.csv"

BASE_V = ["base", "base_scale_dse"]
ARCH_V = ["arch", "arch_scale_dse"]
# Extra arch design points: counted toward the Lemonade front when present,
# never required -- a group without them still reports.
ARCH_OPT = ["arch_dse_shared"]


def pareto(pts: list[tuple[float, float]]) -> list[tuple[float, float]]:
    """Non-dominated points, sorted by area ascending (so delay descends)."""
    out: list[tuple[float, float]] = []
    for p in sorted(pts):
        if not any(q[0] <= p[0] and q[1] <= p[1] and q != p for q in pts):
            if p not in out:
                out.append(p)
    return out


def hypervolume(front: list[tuple[float, float]], ref: tuple[float, float]) -> float:
    """2-D hypervolume by the standard sweep, both objectives minimised."""
    pts = [p for p in pareto(front) if p[0] < ref[0] and p[1] < ref[1]]
    if not pts:
        return 0.0
    hv = 0.0
    for i, (a, d) in enumerate(pts):      # area ascending, so delay descends
        a_next = pts[i + 1][0] if i + 1 < len(pts) else ref[0]
        hv += (a_next - a) * (ref[1] - d)
    return hv


def best_area_within(front: list[tuple[float, float]], delay: float) -> float | None:
    cand = [a for a, d in front if d <= delay]
    return min(cand) if cand else None


def best_delay_within(front: list[tuple[float, float]], area: float) -> float | None:
    cand = [d for a, d in front if a <= area]
    return min(cand) if cand else None


def interp_at(pts: list[tuple[float, float]], x: float) -> float | None:
    """Piecewise-linear y at x over `pts`; None if x is outside their span."""
    pts = sorted(pts)
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        if x0 <= x <= x1:
            return y0 if x1 == x0 else y0 + (x - x0) / (x1 - x0) * (y1 - y0)
    return None


def iso_pair(front_base, a, d):
    """Both iso- deltas for one design, as (area @ iso-delay, delay @ iso-area).

    Each is signed and relative, (cand - base) / base, so negative is better.
    A component is None when the design falls outside the base front's span on
    that axis -- the base front has two designs, so past them there is nothing
    to read and extrapolating would invent a baseline.
    """
    a_base = interp_at([(dd, aa) for aa, dd in front_base], d)
    d_base = interp_at([(aa, dd) for aa, dd in front_base], a)
    da = (a - a_base) / a_base * 100.0 if a_base else None
    dd_ = (d - d_base) / d_base * 100.0 if d_base else None
    return da, dd_


def pick_balanced(front_base, cand):
    """The single Lemonade design to quote, and its two iso- deltas.

    Selection, in order:
      1. keep only designs that improve on *both* axes (both deltas negative);
      2. among those, take the largest geometric mean of the two improvements.

    The geometric mean is what makes this prefer a balanced design: a 30%/40%
    pair scores 34.6 and beats an 8%/80% pair at 25.3, even though the latter
    has the larger single number.  Quoting one design also keeps a row
    self-consistent -- both columns describe the same synthesized point.

    Returns (name, da, dd, n_qualified) or (None, None, None, 0).
    """
    best, n = (None, None, None), 0
    best_score = -1.0
    for name, (a, d) in cand:
        da, dd = iso_pair(front_base, a, d)
        if da is None or dd is None or da >= 0 or dd >= 0:
            continue
        n += 1
        score = math.sqrt((-da) * (-dd))
        if score > best_score:
            best_score, best = score, (name, da, dd)
    return (*best, n)


def iso_over_front(front_base, cand, key):
    """Largest improvement any candidate design shows over the base *chord*.

    `key` picks the axis interpolated over: "delay" reads the base front's area
    at a candidate's delay, "area" reads its delay at a candidate's area.  The
    delta is signed and relative, (cand - base) / base, so negative is better;
    we return the most negative, i.e. the point of maximum improvement, with the
    point that produced it.  Candidates outside the base front's span are
    skipped rather than extrapolated -- the base front has only two designs, so
    beyond them there is nothing to read.

    Returns (delta_pct, point, base_value) or (None, None, None).
    """
    if key == "delay":
        curve = [(d, a) for a, d in front_base]   # x = delay, y = area
        probe = lambda a, d: (d, a)
    else:
        curve = [(a, d) for a, d in front_base]   # x = area, y = delay
        probe = lambda a, d: (a, d)

    best = (None, None, None)
    for name, (a, d) in cand:
        x, y = probe(a, d)
        y_base = interp_at(curve, x)
        if y_base is None or y_base == 0:
            continue
        delta = (y - y_base) / y_base * 100.0
        if best[0] is None or delta < best[0]:
            best = (delta, (name, a, d), y_base)
    return best


def combine(vals: list[float], mode: str) -> float | None:
    if not vals:
        return None
    if mode == "mean":
        return sum(vals) / len(vals)
    return max(vals) if mode == "best" else min(vals)


def pct_drop(base: float, other: float) -> float:
    """Positive = LMND is smaller/faster, i.e. an improvement."""
    return (base - other) / base * 100.0 if base else 0.0


def fmt_change(v: float | None) -> str:
    if v is None:
        return "--"
    if v >= 0:
        return f"{v:.1f}$\\%\\downarrow$"
    return f"\\textcolor{{red}}{{{-v:.1f}$\\%\\uparrow$}}"


def fmt_gain(base_hv: float, lmnd_hv: float) -> str:
    if base_hv <= 0:
        return "--"
    r = lmnd_hv / base_hv
    if r >= 1:
        return f"\\textcolor{{blue}}{{$\\uparrow {r:.1f}\\times$}}"
    return f"\\textcolor{{red}}{{$\\downarrow {1 / r:.1f}\\times$}}"


def fmt_gain_suffix(base_hv: float, lmnd_hv: float) -> str:
    """Gain in parentheses, to sit inside the LMND cell."""
    g = fmt_gain(base_hv, lmnd_hv)
    return "" if g == "--" else f" ({g})"


def fmt_delta(v: float | None) -> str:
    """Signed relative change where negative is the improvement."""
    if v is None:
        return "--"
    if v <= 0:
        return f"{-v:.1f}$\\%\\downarrow$"
    return f"\\textcolor{{red}}{{{v:.1f}$\\%\\uparrow$}}"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[1],
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--csv", type=Path,
                    default=Path(__file__).resolve().parent.parent / "gt_results.csv")
    ap.add_argument("--lmnd-only", action="store_true",
                    help="score {arch, arch_scale_dse} alone instead of the union")
    ap.add_argument("--iso-mode",
                    choices=["balanced", "front", "interp", "mean", "best", "worst"],
                    default="balanced",
                    help="balanced: quote the one Lemonade design that improves\n"
                         "on both axes with the best geometric mean (default).\n"
                         "front: largest improvement on each axis independently,\n"
                         "which may name a different design per column.\n"
                         "interp: anchor on arch_scale_dse alone.")
    ap.add_argument("--style", choices=["compact", "full", "coverage"],
                    default="compact",
                    help="compact: Testcase | Pareto-Size (Base, LMND+gain) |\n"
                         "iso pair (default).  full: adds a Coverage column and\n"
                         "breaks Gain out on its own.  coverage: Testcase |\n"
                         "Coverage | Gain | iso pair, no hypervolumes.")
    ap.add_argument("--coverage-csv", type=Path, default=COVERAGE_CSV,
                    help="source of the Coverage column (shared_pct)")
    ap.add_argument("--ref-margin", type=float, default=0.1,
                    help="push the reference point this far past the nadir, as a\n"
                         "fraction of each objective's range (default 0.1)")
    ap.add_argument("--out", type=Path, help="write LaTeX here (default stdout)")
    args = ap.parse_args()

    coverage: dict[str, float] = {}
    if args.coverage_csv.is_file():
        with open(args.coverage_csv) as fh:
            for r in csv.DictReader(fh):
                key = r["design"].rsplit("/", 1)[-1]
                try:
                    coverage[key] = float(r["shared_pct"])
                except (KeyError, TypeError, ValueError):
                    pass
    else:
        print(f"WARNING: {args.coverage_csv} not found -- Coverage will be --",
              file=sys.stderr)

    data: dict[str, dict[str, tuple[float, float]]] = {}
    with open(args.csv) as fh:
        for r in csv.DictReader(fh):
            data.setdefault(r["group"], {})[r["variant"]] = (
                float(r["area"]), float(r["cycles"]))

    HEADERS = {
        "compact": [
            r"\textbf{Testcase} & ",
            r"\multicolumn{2}{c}{\textbf{Pareto-Size}} & ",
            r"\multicolumn{2}{c}{\textbf{Change @ Iso-}} \\",
            r"&",
            r"Base & \texttt{LMND} &",
            r"Area @ Del. & Del. @ Area\\",
        ],
        "full": [
            r"\textbf{Testcase} & ",
            r"\textbf{Coverage} & ",
            r"\multicolumn{2}{c}{\textbf{Pareto-Size}} & ",
            r"\textbf{Gain} & ",
            r"\multicolumn{2}{c}{\textbf{Change @ Iso-}} \\",
            r"& ",
            r"& ",
            r"Base & \texttt{LMND} & ",
            r"& ",
            r"Area @ Del. & Del. @ Area\\",
        ],
        "coverage": [
            r"\textbf{Testcase} & ",
            r"\textbf{Coverage} & ",
            r"\textbf{Gain} & ",
            r"\multicolumn{2}{c}{\textbf{Change @ Iso-}} \\",
            r"& ",
            r"& ",
            r"& ",
            r"Area @ Del. & Del. @ Area\\",
        ],
    }
    NCOL = {"compact": 5, "full": 7, "coverage": 5}

    def row(label, cov_s, hv_b, hv_l, iso_a, iso_d):
        if args.style == "compact":
            body = f"{hv_b:.2f} & {hv_l:.2f}{fmt_gain_suffix(hv_b, hv_l)}"
        elif args.style == "coverage":
            body = f"{cov_s} & {fmt_gain(hv_b, hv_l)}"
        else:
            body = f"{cov_s} & {hv_b:.3f} & {hv_l:.3f} & {fmt_gain(hv_b, hv_l)}"
        return f"\\textit{{{label}}} & {body} & {iso_a} & {iso_d} \\\\"

    lines = [r"\toprule", *HEADERS[args.style], r"\midrule"]
    ratios: list[float] = []
    isos: list[tuple[float, float]] = []

    for label, group in ROWS:
        got = data.get(group, {})
        base_pts = [got[v] for v in BASE_V if v in got]
        arch_pts = [got[v] for v in ARCH_V if v in got]
        arch_pts += [got[v] for v in ARCH_OPT if v in got]
        # `arch` is required; at least one DSE'd arch point is required, but it
        # may be either -- encoder's arch_scale_dse does not synthesize (six
        # fn_2948 clones, then Out of Memory), and its arch_dse_shared does.
        dse_arch = [v for v in ARCH_V[1:] + ARCH_OPT if v in got]
        if (len(base_pts) < len(BASE_V) or "arch" not in got or not dse_arch):
            missing = [v for v in BASE_V + ["arch"] if v not in got]
            if not dse_arch:
                missing.append("a DSE'd arch point")
            print(f"[{group}] incomplete, missing {missing}", file=sys.stderr)
            lines.append(f"\\textit{{{label}}} & "
                         + " & ".join(["--"] * (NCOL[args.style] - 1))
                         + r" \\\\")
            continue

        lmnd_pts = arch_pts if args.lmnd_only else base_pts + arch_pts
        # Range comes from the two fronts, so a dominated design cannot stretch
        # the normalisation and shrink everyone else's hypervolume.
        union = pareto(base_pts) + pareto(lmnd_pts)
        ref_a = max(a for a, _ in union)
        ref_d = max(d for _, d in union)
        min_a = min(a for a, _ in union)
        min_d = min(d for _, d in union)
        span_a = (ref_a - min_a) or 1.0
        span_d = (ref_d - min_d) or 1.0

        def norm(pts):
            return [((a - min_a) / span_a, (d - min_d) / span_d) for a, d in pts]

        ref = (1.0 + args.ref_margin, 1.0 + args.ref_margin)
        hv_b = hypervolume(norm(base_pts), ref)
        hv_l = hypervolume(norm(lmnd_pts), ref)

        fb, fl = pareto(base_pts), pareto(lmnd_pts)

        cov = coverage.get(group)
        cov_s = f"{cov:.1f}\\%" if cov is not None else "--"

        if args.iso_mode == "balanced":
            cand = [(v, got[v]) for v in ARCH_V + ARCH_OPT if v in got]
            name, da, dd, nq = pick_balanced(fb, cand)
            ratios.append(hv_l / hv_b if hv_b > 0 else float("nan"))
            print(f"[{group}] HV base={hv_b:.4f} lmnd={hv_l:.4f} "
                  f"ratio={hv_l / hv_b:.2f}x  coverage={cov_s}", file=sys.stderr)
            for v, (a, d) in cand:
                pa, pd2 = iso_pair(fb, a, d)
                fa = "n/a  " if pa is None else f"{pa:+5.1f}%"
                fd = "n/a  " if pd2 is None else f"{pd2:+5.1f}%"
                gm = (f"{math.sqrt(pa * pd2):5.1f}"
                      if pa is not None and pd2 is not None
                      and pa < 0 and pd2 < 0 else "    -")
                mark = " <-- quoted" if v == name else ""
                print(f"    {v:<16} util {a:7.2f} delay {d:>9.0f}  "
                      f"area@iso-del {fa}  del@iso-area {fd}  geomean {gm}{mark}",
                      file=sys.stderr)
            if name is None:
                print("    none improve on both axes -> reporting n/a",
                      file=sys.stderr)
            # a benchmark with no iso- point counts as no saving (0%)
            isos.append((-da if da is not None else 0.0,
                         -dd if dd is not None else 0.0))
            lines.append(row(label, cov_s, hv_b, hv_l,
                             fmt_delta(da), fmt_delta(dd)))
            continue

        if args.iso_mode == "front":
            # Candidates are the Lemonade designs that survive onto the front.
            # A dominated design can never beat the base chord anyway: if some
            # base point dominates it, the chord at its delay already sits at or
            # below its area, so its delta is non-negative.
            front_set = set(fl)
            cand = [(v, got[v]) for v in ARCH_V + ARCH_OPT
                    if v in got and got[v] in front_set]
            da, pa, ba = iso_over_front(fb, cand, "delay")
            dd, pd_, bd = iso_over_front(fb, cand, "area")
            ratios.append(hv_l / hv_b if hv_b > 0 else float("nan"))
            print(f"[{group}] HV base={hv_b:.4f} lmnd={hv_l:.4f} "
                  f"ratio={hv_l / hv_b:.2f}x  coverage={cov_s}", file=sys.stderr)
            if pa is None:
                lo, hi = min(d for _, d in fb), max(d for _, d in fb)
                print(f"    area  @ iso-delay: n/a -- no Lemonade design's delay "
                      f"falls inside the base front's [{lo:.0f}, {hi:.0f}]",
                      file=sys.stderr)
            else:
                print(f"    area  @ iso-delay: {pa[0]} at (delay {pa[2]:.0f}, "
                      f"util {pa[1]:.2f}); base chord {ba:.2f} -> {pa[1]:.2f} "
                      f"({da:+.1f}%)", file=sys.stderr)
            if pd_ is None:
                lo, hi = min(a for a, _ in fb), max(a for a, _ in fb)
                print(f"    delay @ iso-area:  n/a -- no Lemonade design's util "
                      f"falls inside the base front's [{lo:.2f}, {hi:.2f}]",
                      file=sys.stderr)
            else:
                print(f"    delay @ iso-area:  {pd_[0]} at (delay {pd_[2]:.0f}, "
                      f"util {pd_[1]:.2f}); base chord {bd:.0f} -> {pd_[2]:.0f} "
                      f"({dd:+.1f}%)", file=sys.stderr)
            # a benchmark with no iso- point counts as no saving (0%)
            isos.append((-da if da is not None else 0.0,
                         -dd if dd is not None else 0.0))
            lines.append(row(label, cov_s, hv_b, hv_l,
                             fmt_delta(da), fmt_delta(dd)))
            continue

        if args.iso_mode == "interp":
            # anchor on arch_scale_dse when it exists, else the shared-only
            # point; `dse_arch` is ordered so the full-DSE variant wins.
            anchor = "arch_scale_dse" if "arch_scale_dse" in got else dse_arch[0]
            a_star, d_star = got[anchor]
            ba = interp_at([(d, a) for a, d in fb], d_star)
            bd = interp_at([(a, d) for a, d in fb], a_star)
            area_change = pct_drop(ba, a_star) if ba is not None else None
            delay_change = pct_drop(bd, d_star) if bd is not None else None
            span_d = [d for _, d in fb]
            span_ar = [a for a, _ in fb]
            print(f"[{group}] HV base={hv_b * 100:.1f} lmnd={hv_l * 100:.1f}  "
                  f"arch_scale_dse=({a_star:.2f}, {d_star:.0f})", file=sys.stderr)
            if ba is None:
                side = "faster" if d_star < min(span_d) else "slower"
                print(f"    area  @ delay {d_star:.0f}: OUT OF RANGE -- "
                      f"{side} than the base front's "
                      f"[{min(span_d):.0f}, {max(span_d):.0f}]", file=sys.stderr)
            else:
                print(f"    area  @ delay {d_star:>10.0f}: base {ba:7.2f} -> "
                      f"{a_star:7.2f}  ({area_change:+5.1f}%)", file=sys.stderr)
            if bd is None:
                side = "smaller" if a_star < min(span_ar) else "larger"
                print(f"    delay @ area  {a_star:.2f}: OUT OF RANGE -- "
                      f"{side} than the base front's "
                      f"[{min(span_ar):.2f}, {max(span_ar):.2f}]", file=sys.stderr)
            else:
                print(f"    delay @ area  {a_star:>10.2f}: base {bd:7.0f} -> "
                      f"{d_star:7.0f}  ({delay_change:+5.1f}%)", file=sys.stderr)
            ratios.append(hv_l / hv_b if hv_b > 0 else float("nan"))
            lines.append(row(label, cov_s, hv_b, hv_l,
                             fmt_change(area_change), fmt_change(delay_change)))
            continue

        area_drops, delay_drops, detail = [], [], []
        for a, d in sorted(set(fb) | set(fl)):
            ba, la = best_area_within(fb, d), best_area_within(fl, d)
            if ba is not None and la is not None:
                area_drops.append(pct_drop(ba, la))
                detail.append(f"    @delay<={d:>10.0f}: area {ba:7.2f} -> {la:7.2f}"
                              f"  ({pct_drop(ba, la):+5.1f}%)")
            elif la is not None:
                detail.append(f"    @delay<={d:>10.0f}: base infeasible, "
                              f"LMND area {la:.2f}")
            bd, ld = best_delay_within(fb, a), best_delay_within(fl, a)
            if bd is not None and ld is not None:
                delay_drops.append(pct_drop(bd, ld))
                detail.append(f"    @area <={a:>10.2f}: delay {bd:7.0f} -> {ld:7.0f}"
                              f"  ({pct_drop(bd, ld):+5.1f}%)")
            elif ld is not None:
                detail.append(f"    @area <={a:>10.2f}: base infeasible, "
                              f"LMND delay {ld:.0f}")

        print(f"[{group}] HV base={hv_b * 100:.1f} lmnd={hv_l * 100:.1f} "
              f"ref=({ref_a:.2f},{ref_d:.0f})", file=sys.stderr)
        for line in detail:
            print(line, file=sys.stderr)

        ratios.append(hv_l / hv_b if hv_b > 0 else float("nan"))
        lines.append(row(label, cov_s, hv_b, hv_l,
                         fmt_change(combine(area_drops, args.iso_mode)),
                         fmt_change(combine(delay_drops, args.iso_mode))))

    lines.append(r"\bottomrule")
    if isos:
        # Geometric mean of the remaining fraction (1 - saving), over every
        # benchmark, reported as a saving: 1 - geomean(1 - s).  A benchmark
        # with no iso- point contributes 1.0 (no saving).
        def gsave(vals: list[float]) -> float:
            return 100.0 * (1.0 - math.exp(
                sum(math.log(1.0 - v / 100.0) for v in vals) / len(vals)))
        gA = gsave([a for a, _ in isos])
        gD = gsave([d for _, d in isos])
        gB = gsave([v for pair in isos for v in pair])
        print(f"\ngeometric mean iso- improvement over {len(isos)} groups: "
              f"area {gA:.1f}%, delay {gD:.1f}%, combined {gB:.1f}%",
              file=sys.stderr)
        lines.append(f"% geometric mean iso- improvement over {len(isos)} "
                     f"groups: area {gA:.1f}%, delay {gD:.1f}%, "
                     f"combined {gB:.1f}%")

    finite = [r for r in ratios if r == r and r > 0]
    if finite:
        gm = math.exp(sum(math.log(r) for r in finite) / len(finite))
        print(f"\ngeometric mean of HV ratio over {len(finite)} groups: "
              f"{gm:.2f}x", file=sys.stderr)
        lines.append(f"% geometric mean of Gain over {len(finite)} groups: "
                     f"{gm:.2f}x")
    text = "\n".join(lines) + "\n"
    if args.out:
        args.out.write_text(text)
        print(f"wrote {args.out}", file=sys.stderr)
    else:
        sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
