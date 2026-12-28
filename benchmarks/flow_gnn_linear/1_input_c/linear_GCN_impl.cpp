#include "linear_GCN_impl.h"

void linear_GCN(int input[EMB_DIM], int weight[NUM_TASK][EMB_DIM],
                int bias[NUM_TASK], int output[NUM_TASK]) {
    for (int dim_out = 0; dim_out < NUM_TASK; dim_out++) {
        // int acc = bias[dim_out];
        for (int dim_in = 0; dim_in < EMB_DIM; dim_in++) {
            bias[dim_out] += input[dim_in] * weight[dim_out][dim_in];
        }
        output[dim_out] = bias[dim_out];
    }
}

void top(int input[EMB_DIM], int weight[EMB_DIM][EMB_DIM],
                    int bias[EMB_DIM], int output[EMB_DIM], int apply_relu) {
    for (int dim_out = 0; dim_out < EMB_DIM; dim_out++) {
        for (int dim_in = 0; dim_in < EMB_DIM; dim_in++) {
            bias[dim_out] += input[dim_in] * weight[dim_out][dim_in];
        }
    }
    for (int dim_out = 0; dim_out < EMB_DIM; dim_out++) {
        if (apply_relu && bias[dim_out] < 0) bias[dim_out] = 0;
        output[dim_out] = bias[dim_out];
    }
}
