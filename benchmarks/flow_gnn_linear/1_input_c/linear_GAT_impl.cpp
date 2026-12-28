#include "linear_GAT_impl.h"

void top(int input[EMB_DIM], int weight[NUM_TASK][EMB_DIM],
         int bias[NUM_TASK], int output[NUM_TASK]) {
    for (int dim_out = 0; dim_out < NUM_TASK; dim_out++) {
        output[dim_out] = bias[dim_out];
        for (int dim_in = 0; dim_in < EMB_DIM; dim_in++) {
            output[dim_out] += input[dim_in] * weight[dim_out][dim_in];
        }
    }
}
