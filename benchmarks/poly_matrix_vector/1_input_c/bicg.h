#ifndef BICG_H
#define BICG_H
#define NX 64
#define NY 64
#define DATA_TYPE int
void kernel_bicg(DATA_TYPE A[NX][NY], DATA_TYPE s[NY], DATA_TYPE q[NX], DATA_TYPE p[NY], DATA_TYPE r[NX]);
#endif
