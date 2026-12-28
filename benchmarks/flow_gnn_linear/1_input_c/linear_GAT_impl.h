#ifndef LINEAR_GAT_IMPL_H
#define LINEAR_GAT_IMPL_H

// GAT Architecture Constants
constexpr int EMB_DIM = 16;
constexpr int NUM_TASK = 1;

// Linear layer: y = Wx + b (from GAT finalize)
void top(int input[EMB_DIM], int weight[NUM_TASK][EMB_DIM],
         int bias[NUM_TASK], int output[NUM_TASK]);

#endif
