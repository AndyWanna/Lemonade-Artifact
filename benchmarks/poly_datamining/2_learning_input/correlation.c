#include "polybench.h"
#include "correlation.h"

void top(DATA_TYPE scale_n, DATA_TYPE data[M][N], DATA_TYPE symmat[M][M], DATA_TYPE mean[M], DATA_TYPE stddev[M]) {
  int i, j, j1, j2;
  DATA_TYPE eps = 0;
  for (int j = 0; j < M; j++) {
    mean[j] = 0;
    for (int i = 0; i < N; i++) mean[j] = mean[j] + data[i][j];
    mean[j] = mean[j] / scale_n;
  }
  for (int j = 0; j < M; j++) {
    stddev[j] = 0;
    for (int i = 0; i < N; i++) {
      DATA_TYPE d = data[i][j] - mean[j];
      stddev[j] = stddev[j] + d * d;
    }
    stddev[j] = stddev[j] / scale_n;
    stddev[j] = polybench_isqrt(stddev[j]);
    if (stddev[j] <= eps) stddev[j] = 1;
  }
  for (int i = 0; i < N; i++)
    for (int j = 0; j < M; j++) {
      DATA_TYPE den = polybench_isqrt(scale_n) * stddev[j];
      if (den == 0) den = 1;
      data[i][j] = (data[i][j] - mean[j]) / den;
    }
  symmat[M - 1][M - 1] = 1;
}
