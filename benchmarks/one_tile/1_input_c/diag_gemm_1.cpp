#define M 8
#define N 24

void matrix_op_a(int R[N], int A[M][N], int B[N][M]) {
    for (int j=0; j<M; j++ ) {
        for (int k=0; k<N; k++) {
            R[j] += A[j][k] * B[k][j];
        }
    }
} 

void top(int R[N], int A[M][N], int B[N][M]) {
    matrix_op_a(R, A, B);
}