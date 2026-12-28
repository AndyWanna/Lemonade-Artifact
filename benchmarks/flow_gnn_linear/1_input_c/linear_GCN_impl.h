#ifndef LINEAR_GCN_IMPL_H
#define LINEAR_GCN_IMPL_H

// GCN Architecture Constants
constexpr int EMB_DIM = 128;
constexpr int NUM_TASK = 1;

// Linear layer: y = Wx + b (from GCN finalize)
void linear_GCN(int input[EMB_DIM], int weight[NUM_TASK][EMB_DIM],
                int bias[NUM_TASK], int output[NUM_TASK]);

// General linear used in GCN convolution
void linear_GCN_emb(int input[EMB_DIM], int weight[EMB_DIM][EMB_DIM],
                    int bias[EMB_DIM], int output[EMB_DIM], int apply_relu);

#endif
