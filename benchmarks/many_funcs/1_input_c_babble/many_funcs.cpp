#define AMAX 8
#define IMAX 24
#define JMAX 8
#define XMAX 16
#define YMAX 16

void many_funcs_1(int P[IMAX], int U[IMAX][JMAX], int V[JMAX]) {
    for (int i=0; i<IMAX; i++) {
        for (int j=0; j<JMAX; j++) {
            P[i] += U[i][j] * V[j];
        }
    }
}

void many_funcs_2(int Q[XMAX], int T[XMAX][YMAX], int S[YMAX]) {
    for (int x=0; x<XMAX; x++) {
        for (int y=0; y<YMAX; y++) {
            Q[x] += T[x][y] * S[y];
        }
    }
}

void many_funcs_3(int E[AMAX]) {
    for (int a=0; a<AMAX; a++) {
        E[a] = a * a;
    }
}

void many_funcs_4(int F[1], int G[AMAX]) {
    for (int b=0; b<AMAX; b++) {
        F[0] += G[b];
    }
}

void many_funcs_5(int H[AMAX], int Iarr[AMAX]) {
    for (int c=0; c<AMAX; c++) {
        H[c] = Iarr[c];
    }
}

void many_funcs_6(int J[AMAX]) {
    for (int d=0; d<AMAX; d++) {
        J[d] = 0;
    }
}

void many_funcs_7(int L[1], int M[AMAX]) {
    for (int e=0; e<AMAX; e++) {
        L[0] += M[e];
    }
}

void top(int P[IMAX], int U[IMAX][JMAX], int V[JMAX], // many_funcs_1
         int Q[XMAX], int T[XMAX][YMAX], int S[YMAX], // many_funcs_2
         int E[AMAX], // many_funcs_3
         int F[1], int G[AMAX], // many_funcs_4
         int H[AMAX], int Iarr[AMAX], // many_funcs_5
         int J[AMAX], // many_funcs_6
         int L[1], int M[AMAX]) // many_funcs_7
{
    many_funcs_1(P, U, V);
    many_funcs_2(Q, T, S);
    many_funcs_3(E);
    many_funcs_4(F, G);
    many_funcs_5(H, Iarr);
    many_funcs_6(J);
    many_funcs_7(L, M);
}