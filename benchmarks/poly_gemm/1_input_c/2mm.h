#ifndef MM2_H
#define MM2_H
#define NI 64
#define NJ 64
#define NK 64
#define NL 64
#define DATA_TYPE int
void kernel_2mm(DATA_TYPE alpha, DATA_TYPE beta, DATA_TYPE tmp[NI][NJ], DATA_TYPE A[NI][NK], DATA_TYPE B[NK][NJ], DATA_TYPE C[NL][NJ], DATA_TYPE D[NI][NL]);
#endif
