# poly_gemm learned output

Learning on poly_gemm peaks at about 116 GB (7 min on 16 cores), so
`scripts/learn.py` runs it only with `--big`. Without `--big`,
`scripts/synthesize.sh --fill-from-saved` uses these files.
