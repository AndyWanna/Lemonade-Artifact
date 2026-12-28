#ifndef POLYBENCH_H
#define POLYBENCH_H

// Integer square root: floor(sqrt(x)) for x > 0, and 0 for x <= 0.
// PolyBench's version is a linear `while` search; this computes the same
// result bit by bit in a fixed 16-iteration loop, which the polyhedral
// frontend and the HLS tools accept.
static inline int polybench_isqrt(int x) {
  int r = 0;
  for (int i = 0; i < 16; i++) {
    int t = r | (1 << (15 - i));
    if (t <= 46340)            // 46340^2 is the largest square below 2^31
      if (t * t <= x) r = t;
  }
  return r;
}

#endif
