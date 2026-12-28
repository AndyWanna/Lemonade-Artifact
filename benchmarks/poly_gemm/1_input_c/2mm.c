#include "polybench.h"
#include "2mm.h"
void kernel_2mm(DATA_TYPE alpha, DATA_TYPE beta, DATA_TYPE tmp[NI][NJ], DATA_TYPE A[NI][NK], DATA_TYPE B[NK][NJ], DATA_TYPE C[NL][NJ], DATA_TYPE D[NI][NL]) {
  int i, j, k;
  
  for (i = 0; i < NI; i++) {
    for (j = 0; j < NJ; j++) {
      tmp[i][j] = 0;
      for (k = 0; k < NK; k++) {
        tmp[i][j] = tmp[i][j] + alpha * A[i][k] * B[k][j];
      }
    }
  }

  for (i = 0; i < NI; i++) {
    for (j = 0; j < NL; j++) {
      D[i][j] = D[i][j] * beta;
      for (k = 0; k < NJ; k++) {
        D[i][j] = D[i][j] + tmp[i][k] * C[k][j];
      }
    }
  }

}
