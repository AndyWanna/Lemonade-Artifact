#include "polybench.h"
#include "covariance.h"

void top(DATA_TYPE scale_n, DATA_TYPE data[M][N], DATA_TYPE symmat[M][M], DATA_TYPE mean[M]) {
  for (int j = 0; j < M; j++) {
    mean[j] = 0;
    for (int i = 0; i < N; i++) mean[j] = mean[j] + data[i][j];
    mean[j] = mean[j] / scale_n;
  }
  for (int i = 0; i < N; i++)
    for (int j = 0; j < M; j++) data[i][j] = data[i][j] - mean[j];
  for (int j1 = 0; j1 < M; j1++)
    for (int j2 = j1; j2 < M; j2++) {
      symmat[j1][j2] = 0;
      for (int i = 0; i < N; i++) symmat[j1][j2] = symmat[j1][j2] + data[i][j1] * data[i][j2];
      symmat[j2][j1] = symmat[j1][j2];
    }
}
