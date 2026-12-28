#define N 8

void square_gemm_a(int R[N][N], int A[N][N], int B[N][N]) {
    for (int i=0; i<N; i++ ) {
        for (int j=0; j<N; j++) {
            for (int k=0; k<N; k++) {
                R[i][j] += A[i][k] * B[k][j];
            }
        }
    }
}

// void top(int R[N][N], int A[N][N], int B[N][N]) {
//     square_gemm_a(R, A, B);
// }
