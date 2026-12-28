#include "polybench.h"
#include "gesummv.h"
void kernel_gesummv(DATA_TYPE alpha, DATA_TYPE beta, DATA_TYPE A[N][N], DATA_TYPE B[N][N], DATA_TYPE x[N], DATA_TYPE y[N], DATA_TYPE t1[N], DATA_TYPE t2[N]) {
  int i, j;
  DATA_TYPE bA[N][N], bB[N][N], bx[N], by[N];
  l3:
  for (i = 0; i < N; i++)
    l4:
    for (j = 0; j < N; j++) t1[i] = t1[i] + alpha * A[i][j] * x[j];
  l5:
  for (i = 0; i < N; i++)
    l6:
    for (j = 0; j < N; j++) t2[i] = t2[i] + beta * B[i][j] * x[j];
  l7:
  for (i = 0; i < N; i++) y[i] = t1[i] + t2[i];
}
