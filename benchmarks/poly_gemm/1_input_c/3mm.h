#ifndef MM3_H
#define MM3_H
#define NI 64
#define NJ 64
#define NK 64
#define NL 64
#define NM 64
#define DATA_TYPE int
void kernel_3mm(DATA_TYPE E[NI][NJ], DATA_TYPE A[NI][NK], DATA_TYPE B[NK][NJ], DATA_TYPE F[NJ][NL], DATA_TYPE C[NJ][NM], DATA_TYPE D[NM][NL], DATA_TYPE G[NI][NL]);
#endif
