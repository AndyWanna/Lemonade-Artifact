#ifndef ATAX_H
#define ATAX_H
#define NX 64
#define NY 64
#define DATA_TYPE int
void kernel_atax(DATA_TYPE A[NX][NY], DATA_TYPE x[NY], DATA_TYPE y[NY], DATA_TYPE tmp[NX]);
#endif
