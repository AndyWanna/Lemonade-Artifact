#define M 8
#define L 15

void matrix_op_b(int R[L], int A[L][M], int B[M][L]) {
    for (int j=0; j<M; j++ ) {
        for (int k=0; k<L; k++) {
            R[k] += A[k][j] * B[j][k];
        }
    }
} 

// void top(int R[L], int A[L][M], int B[M][L]) {
//     matrix_op_b(R, A, B);
// }