#define L 32
#define M 8
#define N 24

void matmul_dot_a(int P[L][M], int A[L][N], int B[N][M]) {
    for (int i=0; i<L; i++ ) {
        for (int j=0; j<M; j++) {
            for (int k=0; k<N; k++) {
                P[i][j] += A[i][k] * B[k][j];
            }
        }
    }
} 

// void top(int P[L][M], int A[L][N], int B[N][M]) {
//     matmul_dot_a(P, A, B);
// }

// Inlined

// void top(int P[L][M], int A[L][N], int B[N][M]) {
//     for (int i=0; i<L; i++ ) {
//         for (int j=0; j<M; j++) {
//             for (int k=0; k<N; k++) {
//                 P[i][j] += A[i][k] * B[k][j];
//             }
//         }
//     }
// }