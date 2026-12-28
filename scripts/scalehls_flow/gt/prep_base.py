#!/usr/bin/env python3
"""
Assemble the baseline module for a group from its Lemonade *input* MLIR.

`vitis_synth/encoder/hls_files/encoder_base` -- the ground truth -- is the
ScaleHLS emission of `pre_opt_mlir/encoder.mlir`: the same decomposition the
arch has, at native per-design sizes, with no shared module.  That is the
denominator we want: base and arch then come from one Lemonade run through one
front end, so the comparison isolates sharing rather than also measuring a
change of source program.

Multi-design groups (gemm has 3, matrix_vector 4) put every design in one
module and one `top`, matching how the arch side emits `top_p0..top_pK`.  Every
symbol is prefixed `d<K>_` first: designs from different files collide
otherwise (datamining defines `@top` twice, DNN_Blocks repeats
`@l1_batchnorm`).

    ./prep_base.py DATASET/<group> -o base.mlir [--report]
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from mlir_module import Func, Module, ParseError, parse_module  # noqa: E402

MANGLED_RE = re.compile(r"_Z(\d+)")


def demangle(sym: str) -> str:
    """Itanium `_Z<len><name>...` -> `<name>`; leave plain names alone."""
    m = MANGLED_RE.match(sym)
    if m:
        n = int(m.group(1))
        base = sym[m.end() : m.end() + n]
        if len(base) == n:
            return re.sub(r"\W", "_", base)
    return re.sub(r"\W", "_", sym)


def rename(mod: Module, mapping: dict[str, str]) -> None:
    for f in mod.funcs:
        f.name = mapping.get(f.name, f.name)
        for i, line in enumerate(f.body):
            for old, new in mapping.items():
                if old != new and f"@{old}" in line:
                    line = re.sub(rf"@{re.escape(old)}\b", f"@{new}", line)
            f.body[i] = line


def entry_point(mod: Module) -> str:
    """The one function Lemonade treats as this file's design.

    Must match `MLIRRecExprParser::is_main` + `find_or_last` in
    `babble/src/bin/hls_mlir/mlir_lang.rs`: the first function whose name
    contains "top", else the last function in the file.  Anything else and the
    base would not have one entry per `top_pK` on the arch side -- picking
    "every uncalled function" instead gives DNN_Blocks 4 entries against the
    arch's 2, silently adding dead helpers to the baseline's area.
    """
    for f in mod.funcs:
        if "top" in f.name:
            return f.name
    return mod.funcs[-1].name


def design_files(group_dir: Path) -> list[Path]:
    """`pre_scale_*` are ScaleHLS-preprocessed copies of the same designs, not
    extra designs -- including them would double-count every baseline."""
    return sorted(
        p
        for p in (group_dir / "pre_opt_mlir").glob("*.mlir")
        if not p.name.startswith("pre_scale_")
    )


def build(group_dir: Path, report: bool = False,
          extra: list[str] | tuple[str, ...] = ()) -> tuple[Module, list[str], list[str]]:
    """`extra`: plain names of further functions the top wrapper calls, after
    the per-file entries (see extra_entries.json in build_gt.prep_group)."""
    files = design_files(group_dir)
    if not files:
        raise SystemExit(f"no pre_opt_mlir/*.mlir under {group_dir}")

    combined = Module()
    notes: list[str] = []
    entries: list[str] = []

    for k, path in enumerate(files):
        mod = parse_module(path.read_text())
        mapping = {f.name: demangle(f.name) for f in mod.funcs}
        if len(files) > 1:
            mapping = {old: f"d{k}_{new}" for old, new in mapping.items()}
        rename(mod, mapping)

        entry = entry_point(mod)
        entries.append(entry)
        notes.append(f"[design] {path.name}: {len(mod.funcs)} funcs, entry {entry}")
        combined.funcs.extend(mod.funcs)

    names = [f.name for f in combined.funcs]
    dupes = {n for n in names if names.count(n) > 1}
    if dupes:
        raise SystemExit(f"symbol collision across designs: {sorted(dupes)}")

    # The top wrapper: run_hls.tcl does `set_top top`, and the arch side is
    # measured the same way -- one project holding every design.
    extra_names = []
    for name in extra:
        hits = [f.name for f in combined.funcs
                if f.name == name or re.fullmatch(rf"d\d+_{re.escape(name)}", f.name)]
        if len(hits) != 1:
            raise SystemExit(f"extra entry {name}: {len(hits)} matching functions {hits}")
        extra_names.append(hits[0])
    if entries == ["top"] and not extra_names:
        notes.append("[top] single design already named top")
    else:
        if "top" in [f.name for f in combined.funcs]:
            if len(files) != 1:
                raise SystemExit("a design is already named top; cannot add a wrapper")
            # one file whose entry is `top`, plus extra entries: rename it
            rename(combined, {"top": "d0_top"})
            entries = ["d0_top" if e == "top" else e for e in entries]
        combined.funcs.append(make_top(combined, entries + extra_names))
        notes.append(f"[top] generated top() calling {', '.join(entries + extra_names)}")

    if report:
        for f in combined.funcs:
            notes.append(f"[func]  @{f.name}({len(f.params)} params)")
    return combined, entries, notes


def make_top(mod: Module, entries: list[str]) -> Func:
    params: list[tuple[str, str]] = []
    body: list[str] = []
    for i, name in enumerate(entries):
        f = mod.by_name(name)
        if f is None:
            raise SystemExit(f"missing entry @{name}")
        args = []
        for j, (_, ty) in enumerate(f.params):
            ssa = f"%a{i}_{j}"
            params.append((ssa, ty))
            args.append(ssa)
        tys = ", ".join(t for _, t in f.params)
        body.append(f"    func.call @{name}({', '.join(args)}) : ({tys}) -> ()")
    body.append("    return")
    return Func(
        name="top",
        private=False,
        params=params,
        attrs="attributes {llvm.linkage = #llvm.linkage<external>}",
        body=body,
        indent="  ",
    )


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[1])
    ap.add_argument("group_dir", type=Path)
    ap.add_argument("-o", "--out", type=Path)
    ap.add_argument("--report", action="store_true")
    args = ap.parse_args()

    try:
        mod, entries, notes = build(args.group_dir, args.report)
    except ParseError as e:
        print(f"{args.group_dir}: {e}", file=sys.stderr)
        return 1

    for n in notes:
        print(n)
    if args.out is None:
        sys.stdout.write(mod.render())
    else:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(mod.render())
        print(f"wrote {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
