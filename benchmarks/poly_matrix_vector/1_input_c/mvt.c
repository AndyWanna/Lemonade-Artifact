#include "polybench.h"
#include "mvt.h"
void kernel_mvt(DATA_TYPE x1[N], DATA_TYPE x2[N], DATA_TYPE y_1[N], DATA_TYPE y_2[N], DATA_TYPE A[N][N]) {
  int i, j;
  l3:
  for (i = 0; i < N; i++)
    l4:
    for (j = 0; j < N; j++) x1[i] = x1[i] + A[i][j] * y_1[j];
  l5:
  for (i = 0; i < N; i++)
    l6:
    for (j = 0; j < N; j++) x2[i] = x2[i] + A[j][i] * y_2[j];
}
