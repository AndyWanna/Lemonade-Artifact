#ifndef POLYBENCH_H
#define POLYBENCH_H

// LEARNING INPUT. The integer square root is a placeholder: it keeps its
// signature and dataflow (reads its argument, returns a value computed from
// it) and does nothing else. The real body is in ../1_input_c/polybench.h
// and goes back into Lemonade's output afterwards
// (scripts/scalehls_flow/gt/fill_placeholders.py).
//
// It is `x + 1`, not `x`: the lambda IR keeps a function's result as the
// last expression before `Return`, and a bare parameter there is dropped by
// the frontend, after which the emitter returns 0.
static inline int polybench_isqrt(int x) {
  return x + 1;
}

#endif
