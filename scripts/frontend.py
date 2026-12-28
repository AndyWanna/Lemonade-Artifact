#!/usr/bin/env python3
"""C -> pre_opt MLIR, exactly as Lemonade's own step 1 does it
(`cpp_to_mlir` in src/babble/src/bin/hls_mlir/lemonade_expriments.rs).

    frontend.py SRC_DIR OUT_GROUP_DIR

Writes OUT_GROUP_DIR/pre_opt_mlir/{<stem>.mlir, pre_scale_<stem>.mlir} for
every *.c / *.cpp in SRC_DIR. Used for the baseline side of the placeholder
benchmarks: the original C is lowered here, the placeholder copy is lowered
by Lemonade itself.
"""
import subprocess
import sys
from pathlib import Path

CGEIST = ["cgeist", "-function=*", "-S", "-O0", "-memref-fullrank", "--raise-scf-to-affine"]
SCALEHLS = ["scalehls-opt",
            "--scalehls-affine-loop-perfection",
            "--scalehls-remove-variable-bound",
            "--affine-simplify-structures",
            "--scalehls-simplify-affine-if",
            "--canonicalize",
            "--cse",
            "--lower-affine"]


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2])
    dst = out / "pre_opt_mlir"
    dst.mkdir(parents=True, exist_ok=True)
    files = sorted(p for p in src.iterdir() if p.suffix in (".c", ".cpp"))
    if not files:
        print(f"no C sources in {src}", file=sys.stderr)
        return 1
    for f in files:
        pre = subprocess.run([*CGEIST[:1], "-I", str(f.parent), *CGEIST[1:], f.name],
                             cwd=f.parent, capture_output=True, check=True).stdout
        (dst / f"pre_scale_{f.stem}.mlir").write_bytes(pre)
        low = subprocess.run([*SCALEHLS, str(dst / f"pre_scale_{f.stem}.mlir")],
                             capture_output=True, check=True).stdout
        (dst / f"{f.stem}.mlir").write_bytes(low)
        print(f"{f} -> {dst / (f.stem + '.mlir')}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
