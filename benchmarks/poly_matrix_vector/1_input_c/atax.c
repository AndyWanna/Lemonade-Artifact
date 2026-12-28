#include "polybench.h"
#include "atax.h"
void kernel_atax(DATA_TYPE A[NX][NY], DATA_TYPE x[NY], DATA_TYPE y[NY], DATA_TYPE tmp[NX]) {
  int i, j;
  for (i = 0; i < NX; i++)
    for (j = 0; j < NY; j++) tmp[i] = tmp[i] + A[i][j] * x[j];
  for (i = 0; i < NX; i++)
    for (j = 0; j < NY; j++) y[j] = y[j] + A[i][j] * tmp[i];
}
