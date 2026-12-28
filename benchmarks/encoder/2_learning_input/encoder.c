// Encoder: three single-head attention blocks (32, 16 and 8 tokens) with
// softmax and ReLU. Integer fixed-point throughout.
//
// LEARNING INPUT. The softmaxes are placeholders that keep their signature
// and dataflow (read and write QK, use d) and do nothing else. The real
// bodies are in ../1_input_c and go back into Lemonade's output afterwards
// (scripts/scalehls_flow/gt/fill_placeholders.py).


#define AMAX 32
#define BMAX 16
#define CMAX 8

#define EMB_DIM 8

// Row-wise softmax(QK / sqrt(d))
void softmax_1(int QK[AMAX][AMAX], int d) {
    QK[0][0] = QK[0][0] + d;
}

void softmax_2(int QK[BMAX][BMAX], int d) {
    QK[0][0] = QK[0][0] + d;
}

void softmax_3(int QK[CMAX][CMAX], int d) {
    QK[0][0] = QK[0][0] + d;
}

void single_head_attn_1(int Q[AMAX][AMAX], int Kt[AMAX][AMAX], int V[AMAX][EMB_DIM], int QK[AMAX][AMAX],
                        int QKV[AMAX][EMB_DIM]) {
    for (int i = 0; i < AMAX; i = i + 1) {
        for (int j = 0; j < AMAX; j = j + 1) {
            // int acc = QK[i][j];
            for (int k = 0; k < AMAX; k = k + 1) {
                QK[i][j] = QK[i][j] + Q[i][k] * Kt[k][j];
            }
            // QK[i][j] = acc;
        }
    }
    softmax_1(QK, AMAX);
    for (int x = 0; x < AMAX; x = x + 1) {
        for (int y = 0; y < EMB_DIM; y = y + 1) {
            // int acc = QKV[x][y];
            for (int z = 0; z < AMAX; z = z + 1) {
                QKV[x][y] = QKV[x][y] + QK[x][z] * V[z][y];
            }
            // QKV[x][y] = acc;
        }
    }
}

void single_head_attn_2(int Q[BMAX][BMAX], int Kt[BMAX][BMAX], int V[BMAX][EMB_DIM], int QK[BMAX][BMAX],
                        int QKV[BMAX][EMB_DIM]) {
    for (int i = 0; i < BMAX; i = i + 1) {
        for (int j = 0; j < BMAX; j = j + 1) {
            // int acc = QK[i][j];
            for (int k = 0; k < BMAX; k = k + 1) {
                QK[i][j] = QK[i][j] + Q[i][k] * Kt[k][j];
            }
            // QK[i][j] = acc;
        }
    }

    softmax_2(QK, BMAX);
    for (int x = 0; x < BMAX; x = x + 1) {
        for (int y = 0; y < EMB_DIM; y = y + 1) {
            // int acc = QKV[x][y];
            for (int z = 0; z < BMAX; z = z + 1) {
                QKV[x][y] = QKV[x][y] + QK[x][z] * V[z][y];
            }
            // QKV[x][y] = acc;
        }
    }
}

void single_head_attn_3(int Q[CMAX][CMAX], int Kt[CMAX][CMAX], int V[CMAX][EMB_DIM], int QK[CMAX][CMAX],
                        int QKV[CMAX][EMB_DIM]) {
    for (int i = 0; i < CMAX; i = i + 1) {
        for (int j = 0; j < CMAX; j = j + 1) {
            // int acc = QK[i][j];
            for (int k = 0; k < CMAX; k = k + 1) {
                QK[i][j] = QK[i][j] + Q[i][k] * Kt[k][j];
            }
            // QK[i][j] = acc;
        }
    }

    softmax_3(QK, CMAX);
    for (int x = 0; x < CMAX; x = x + 1) {
        for (int y = 0; y < EMB_DIM; y = y + 1) {
            // int acc = QKV[x][y];
            for (int z = 0; z < CMAX; z = z + 1) {
                QKV[x][y] = QKV[x][y] + QK[x][z] * V[z][y];
            }
            // QKV[x][y] = acc;
        }
    }
}

void relu_1(int input[AMAX][EMB_DIM], int output[AMAX][EMB_DIM]) {
    for (int i = 0; i < AMAX; i = i + 1) {
        for (int j = 0; j < EMB_DIM; j = j + 1) {
            output[i][j] = (input[i][j] > 0) ? input[i][j] : 0;
        }
    }
}

void relu_2(int input[BMAX][EMB_DIM], int output[BMAX][EMB_DIM]) {
    for (int i = 0; i < BMAX; i = i + 1) {
        for (int j = 0; j < EMB_DIM; j = j + 1) {
            output[i][j] = (input[i][j] > 0) ? input[i][j] : 0;
        }
    }
}

void relu_3(int input[CMAX][EMB_DIM], int output[CMAX][EMB_DIM]) {
    for (int i = 0; i < CMAX; i = i + 1) {
        for (int j = 0; j < EMB_DIM; j = j + 1) {
            output[i][j] = (input[i][j] > 0) ? input[i][j] : 0;
        }
    }
}
void top(int Q_1[AMAX][AMAX], int Kt_1[AMAX][AMAX], int V_1[AMAX][EMB_DIM], int QK_1[AMAX][AMAX],
         int QKV_1[AMAX][EMB_DIM], 
         int Q_2[BMAX][BMAX], int Kt_2[BMAX][BMAX], int V_2[BMAX][EMB_DIM],
         int QK_2[BMAX][BMAX], int QKV_2[BMAX][EMB_DIM], 
         int Q_3[CMAX][CMAX], int Kt_3[CMAX][CMAX],
         int V_3[CMAX][EMB_DIM], int QK_3[CMAX][CMAX], int QKV_3[CMAX][EMB_DIM]) {
    single_head_attn_1(Q_1, Kt_1, V_1, QK_1, QKV_1);
    relu_1(QKV_1, QKV_1);
    single_head_attn_2(Q_2, Kt_2, V_2, QK_2, QKV_2);
    relu_2(QKV_2, QKV_2);
    single_head_attn_3(Q_3, Kt_3, V_3, QK_3, QKV_3);
    relu_3(QKV_3, QKV_3);
}