// MLP-Activations: one program, two top-level layer functions. Each is a
// linear layer, batch normalisation, then ReLU or sigmoid. Integer
// fixed-point throughout; no floating point appears anywhere.
//
// LEARNING INPUT. Batch-norm, ReLU and sigmoid are placeholders: each keeps
// its signature and dataflow (reads its input, writes its output) and does
// nothing else. Each touches a different element so no two are identical.
// The real bodies are in ../1_input_c and go back into Lemonade's output
// afterwards (scripts/scalehls_flow/gt/fill_placeholders.py).

typedef int fx_t;

#define IMAX 16
#define JMAX 2048
#define KMAX 512

void l1_batchnorm(fx_t T[IMAX][JMAX], fx_t B[IMAX][JMAX]) {
    B[0][0] = T[0][0];
}

void l2_relu(fx_t X[IMAX][JMAX], fx_t Y[IMAX][JMAX]) {
    Y[0][1] = X[0][1];
}

void l4_sigmoid(fx_t X[IMAX][JMAX], fx_t Y[IMAX][JMAX]) {
    Y[0][2] = X[0][2];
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
