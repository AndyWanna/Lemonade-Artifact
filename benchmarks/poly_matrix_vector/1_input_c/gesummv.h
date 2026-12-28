#ifndef GESUMMV_H
#define GESUMMV_H
#define N 64
#define DATA_TYPE int
void kernel_gesummv(DATA_TYPE alpha, DATA_TYPE beta, DATA_TYPE A[N][N], DATA_TYPE B[N][N], DATA_TYPE x[N], DATA_TYPE y[N]);
#endif
