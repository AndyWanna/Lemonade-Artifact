#ifndef GEMM_H
#define GEMM_H
#define NI 64
#define NJ 64
#define NK 64
#define DATA_TYPE int
void kernel_gemm(DATA_TYPE alpha, DATA_TYPE beta, DATA_TYPE C[NI][NJ], DATA_TYPE A[NI][NK], DATA_TYPE B[NK][NJ]);
#endif
