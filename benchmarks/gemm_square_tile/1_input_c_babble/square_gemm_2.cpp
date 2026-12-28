#define N2 24

void square_gemm_b(int Q[N2][N2], int C[N2][N2], int D[N2][N2]) {
    for (int x=0; x<N2; x++ ) {
        for (int y=0; y<N2; y++) {
            for (int z=0; z<N2; z++) {
                Q[x][y] += C[x][z] * D[z][y];
            }
        }
    }
}

// void top(int Q[N2][N2], int C[N2][N2], int D[N2][N2]) {
//     square_gemm_b(Q, C, D);
// }
