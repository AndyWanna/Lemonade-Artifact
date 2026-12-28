// MLP-Activations: one program, two top-level layer functions. Each is a
// linear layer, batch normalisation, then ReLU or sigmoid. Integer
// fixed-point throughout; no floating point appears anywhere.
//
// Lemonade learns from ../2_learning_input, where batch-norm, ReLU and
// sigmoid are placeholders; their bodies below are put back into Lemonade's
// output afterwards (scripts/scalehls_flow/gt/fill_placeholders.py).

typedef int fx_t;

#define IMAX 16
#define JMAX 2048
#define KMAX 512

void l1_batchnorm(fx_t T[IMAX][JMAX], fx_t B[IMAX][JMAX]) {
    for (int i = 0; i < IMAX; i = i + 1) {
        fx_t sum = 0;
        for (int j = 0; j < JMAX; j = j + 1) {
            sum = sum + T[i][j];
        }
        fx_t mean = sum / JMAX;

        fx_t var_sum = 0;
        for (int j = 0; j < JMAX; j = j + 1) {
            fx_t diff = T[i][j] - mean;
            var_sum = var_sum + diff * diff;
        }
        fx_t variance = var_sum / JMAX;

        for (int j = 0; j < JMAX; j = j + 1) {
            B[i][j] = (T[i][j] - mean) / (variance + 1);
        }
    }
}

void l2_relu(fx_t X[IMAX][JMAX], fx_t Y[IMAX][JMAX]) {
    for (int i = 0; i < IMAX; i = i + 1) {
        for (int j = 0; j < JMAX; j = j + 1) {
            fx_t v = X[i][j];
            Y[i][j] = (v > 0) ? v : 0;
        }
    }
}

// Piecewise-linear ("hard") sigmoid, output in Q8 (256 = 1.0):
// clamp(0.5 + x/8, 0, 1). The submitted version computed 1/(1 - x), which is
// not a sigmoid and divides by zero at x = 1.
void l4_sigmoid(fx_t X[IMAX][JMAX], fx_t Y[IMAX][JMAX]) {
    for (int i = 0; i < IMAX; i = i + 1) {
        for (int j = 0; j < JMAX; j = j + 1) {
            fx_t s = 128 + 32 * X[i][j];
            s = (s < 0) ? 0 : s;
            s = (s > 256) ? 256 : s;
            Y[i][j] = s;
        }
    }
}

void dnn_chain_1(fx_t I1[IMAX][KMAX], fx_t W1[KMAX][JMAX],
                 fx_t T1[IMAX][JMAX], fx_t B1[IMAX][JMAX], fx_t A1[IMAX][JMAX]) {
    for (int i = 0; i < IMAX; i = i + 1) {
        for (int j = 0; j < JMAX; j = j + 1) {
            for (int k = 0; k < KMAX; k = k + 1) {
                T1[i][j] = T1[i][j] + I1[i][k] * W1[k][j];
            }
        }
    }
    l1_batchnorm(T1, B1);
    l2_relu(B1, A1);
}

void dnn_chain_2(fx_t I1[IMAX][KMAX], fx_t W1[KMAX][JMAX],
                 fx_t T1[IMAX][JMAX], fx_t B1[IMAX][JMAX], fx_t A1[IMAX][JMAX]) {
    for (int i = 0; i < IMAX; i = i + 1) {
        for (int j = 0; j < JMAX; j = j + 1) {
            for (int k = 0; k < KMAX; k = k + 1) {
                T1[i][j] = T1[i][j] + I1[i][k] * W1[k][j];
            }
        }
    }
    l1_batchnorm(T1, B1);
    l4_sigmoid(B1, A1);
}

void top(fx_t I1[IMAX][KMAX], fx_t W1[KMAX][JMAX], fx_t T1[IMAX][JMAX],
         fx_t B1[IMAX][JMAX], fx_t A1[IMAX][JMAX],
         fx_t I2[IMAX][KMAX], fx_t W2[KMAX][JMAX], fx_t T2[IMAX][JMAX],
         fx_t B2[IMAX][JMAX], fx_t A2[IMAX][JMAX]) {
    dnn_chain_1(I1, W1, T1, B1, A1);
    dnn_chain_2(I2, W2, T2, B2, A2);
}
