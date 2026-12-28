// Encoder: three single-head attention blocks (32, 16 and 8 tokens) with
// softmax and ReLU. Integer fixed-point throughout.
//
// The softmax is a base-2 fixed-point softmax with Q8 output (256 = 1.0):
// scores are scaled by 1/sqrt(d), exponentiated as 2^-(max - x) by a shift,
// and normalised by the row sum, which is at least 256. It is written for
// HLS: the 1/sqrt(d) scaling is a multiply by a reciprocal, and
// normalisation divides once per row and multiplies per element, instead of
// two divisions per element. Both give exactly the results of the plain
// divisions: the scaling for every distance up to the clamp (above it e = 0
// either way), and the normalisation because e is a power of two <= 256, so
// ((e * (65536 / sum)) >> 8) == (e * 256) / sum.
//
// Lemonade learns from ../2_learning_input, where the softmaxes are
// placeholders; these bodies go back into Lemonade's output afterwards
// (scripts/scalehls_flow/gt/fill_placeholders.py).


#define AMAX 32
#define BMAX 16
#define CMAX 8

#define EMB_DIM 8

// Row-wise softmax(QK / sqrt(d))
void softmax_1(int QK[AMAX][AMAX], int d) {
    // integer square root of d (d < 256); fixed trip count
    int sqrt_d = 1;
    for (int r = 1; r < 16; r = r + 1) {
        if (r * r <= d) sqrt_d = r;
    }
    // 1/sqrt(d) as a Q16 reciprocal, rounded up: (dist * inv_s) >> 16 equals
    // dist / sqrt_d exactly for dist <= 4096 and sqrt_d <= 15
    int inv_s = (65536 + sqrt_d - 1) / sqrt_d;
    for (int i = 0; i < AMAX; i = i + 1) {
        int m = QK[i][0];
        for (int j = 0; j < AMAX; j = j + 1) {
            m = (QK[i][j] > m) ? QK[i][j] : m;
        }
        int sum = 0;
        for (int j = 0; j < AMAX; j = j + 1) {
            int dist = m - QK[i][j];             // >= 0: distance below the row max
            int dsat = (dist < 4096) ? dist : 4096;  // beyond this, e = 0 anyway
            int v = (dsat * inv_s) >> 16;        // dist / sqrt(d)
            int e = (v < 9) ? (256 >> v) : 0;    // 2^-v in Q8 (base-2 exponential)
            QK[i][j] = e;
            sum = sum + e;
        }
        // the row maximum contributes 2^0 = 256, so sum >= 256; guarded anyway
        int denom = (sum == 0) ? 1 : sum;
        int recip = 65536 / denom;               // one division per row
        for (int j = 0; j < AMAX; j = j + 1) {
            QK[i][j] = (QK[i][j] * recip) >> 8;  // == e * 256 / denom (Q8 probability)
        }
    }
}

void softmax_2(int QK[BMAX][BMAX], int d) {
    // integer square root of d (d < 256); fixed trip count
    int sqrt_d = 1;
    for (int r = 1; r < 16; r = r + 1) {
        if (r * r <= d) sqrt_d = r;
    }
    // 1/sqrt(d) as a Q16 reciprocal, rounded up: (dist * inv_s) >> 16 equals
    // dist / sqrt_d exactly for dist <= 4096 and sqrt_d <= 15
    int inv_s = (65536 + sqrt_d - 1) / sqrt_d;
    for (int i = 0; i < BMAX; i = i + 1) {
        int m = QK[i][0];
        for (int j = 0; j < BMAX; j = j + 1) {
            m = (QK[i][j] > m) ? QK[i][j] : m;
        }
        int sum = 0;
        for (int j = 0; j < BMAX; j = j + 1) {
            int dist = m - QK[i][j];             // >= 0: distance below the row max
            int dsat = (dist < 4096) ? dist : 4096;  // beyond this, e = 0 anyway
            int v = (dsat * inv_s) >> 16;        // dist / sqrt(d)
            int e = (v < 9) ? (256 >> v) : 0;    // 2^-v in Q8 (base-2 exponential)
            QK[i][j] = e;
            sum = sum + e;
        }
        // the row maximum contributes 2^0 = 256, so sum >= 256; guarded anyway
        int denom = (sum == 0) ? 1 : sum;
        int recip = 65536 / denom;               // one division per row
        for (int j = 0; j < BMAX; j = j + 1) {
            QK[i][j] = (QK[i][j] * recip) >> 8;  // == e * 256 / denom (Q8 probability)
        }
    }
}

void softmax_3(int QK[CMAX][CMAX], int d) {
    // integer square root of d (d < 256); fixed trip count
    int sqrt_d = 1;
    for (int r = 1; r < 16; r = r + 1) {
        if (r * r <= d) sqrt_d = r;
    }
    // 1/sqrt(d) as a Q16 reciprocal, rounded up: (dist * inv_s) >> 16 equals
    // dist / sqrt_d exactly for dist <= 4096 and sqrt_d <= 15
    int inv_s = (65536 + sqrt_d - 1) / sqrt_d;
    for (int i = 0; i < CMAX; i = i + 1) {
        int m = QK[i][0];
        for (int j = 0; j < CMAX; j = j + 1) {
            m = (QK[i][j] > m) ? QK[i][j] : m;
        }
        int sum = 0;
        for (int j = 0; j < CMAX; j = j + 1) {
            int dist = m - QK[i][j];             // >= 0: distance below the row max
            int dsat = (dist < 4096) ? dist : 4096;  // beyond this, e = 0 anyway
            int v = (dsat * inv_s) >> 16;        // dist / sqrt(d)
            int e = (v < 9) ? (256 >> v) : 0;    // 2^-v in Q8 (base-2 exponential)
            QK[i][j] = e;
            sum = sum + e;
        }
        // the row maximum contributes 2^0 = 256, so sum >= 256; guarded anyway
        int denom = (sum == 0) ? 1 : sum;
        int recip = 65536 / denom;               // one division per row
        for (int j = 0; j < CMAX; j = j + 1) {
            QK[i][j] = (QK[i][j] * recip) >> 8;  // == e * 256 / denom (Q8 probability)
        }
    }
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