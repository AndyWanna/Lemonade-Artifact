#include "polybench.h"
#include "bicg.h"
void kernel_bicg(DATA_TYPE A[NX][NY], DATA_TYPE s[NY], DATA_TYPE q[NX], DATA_TYPE p[NY], DATA_TYPE r[NX]) {
  int i, j;
  for (i = 0; i < NX; i++) {
    for (j = 0; j < NY; j++) {
      s[j] = s[j] + r[i] * A[i][j];
      q[i] = q[i] + A[i][j] * p[j];
    }
  }
}
