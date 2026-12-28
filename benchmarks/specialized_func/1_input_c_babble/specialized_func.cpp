#define TMAX 128
#define N 16

void specialized_func_1(int P[1], int A[N][N], int B[N]) {
    for (int i=0; i<N; i++) {
        for (int j=0; j<N; j++) {
            P[0] += A[i][j] * (B[i] * B[j]);
        }
    }
}

void specialized_func_2(int Q[1], int C[TMAX], int D[TMAX]) {
    for (int b=0; b<TMAX; b++) {
        Q[0] += b * (C[b] * D[b]);
    }
}

void specialized_func_3(int R[1], int E[TMAX], int F[TMAX]) {
    for (int c=0; c<TMAX; c++) {
        R[0] += c * (E[c] * F[c]);
    }
}

void top(int P[1], int A[N][N], int B[N], 
        int Q[1], int C[TMAX], int D[TMAX],
        int R[1], int E[TMAX], int F[TMAX]) 
{
    specialized_func_1(P, A, B);
    specialized_func_2(Q, C, D);
    specialized_func_3(R, E, F);
}