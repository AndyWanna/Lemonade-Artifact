# ScaleHLS patches

Apply to upstream ScaleHLS (github.com/hanchenye/scalehls) at commit
`b69f334c` ("[HLS] Fix select op printing issue"), with its Polygeist
submodule at `737290e9` (branch `dataflow-dse`):

    git clone https://github.com/hanchenye/scalehls.git && cd scalehls
    git checkout b69f334c && git submodule update --init --recursive
    git apply ../patches/scalehls/0001-scf-iter-args-to-memref-pass.patch
    git apply ../patches/scalehls/0002-funcpreprocess-null-check-and-dse-seed.patch
    ./build-scalehls.sh

| patch | what it changes |
|---|---|
| 0001 | adds the `scalehls-scf-iter-args-to-memref` pass (loop-carried values and `scf.if` results to `memref<1xT>` scratchpads), which the frontend pass list uses; builds Polygeist with Polymer |
| 0002 | `FuncPreprocess`: null-check the constant operand before raising `addi`/`muli` to `affine.apply` (crashed on non-constant operands); `DesignSpaceExplore`: seed the DSE RNG once per process from `SCALEHLS_DSE_SEED` (default 0) instead of reseeding from the wall clock every iteration, so DSE results repeat |

The Dockerfile applies both.
