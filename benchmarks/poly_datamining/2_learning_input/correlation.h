#ifndef CORRELATION_H
#define CORRELATION_H
#define M 48
#define N 48
#define DATA_TYPE int
void kernel_correlation(DATA_TYPE scale_n, DATA_TYPE data[M][N], DATA_TYPE symmat[M][M], DATA_TYPE mean[M], DATA_TYPE stddev[M]);
#endif
