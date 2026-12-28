#define M 24
#define N 8
#define L 32

#define T 6

void matmul_dot_b(int Q[1], int E[T], int F[T]) {
    for (int a=0; a<T; a++) {
        Q[0] += E[a] * F[a];
    }
}

// void top(int Q[1], int E[T], int F[T]) {
//     matmul_dot_b(Q, E, F);
// }

// Inlined

// void top(int Q[1], int E[T], int F[T]) {
//     for (int a=0; a<T; a++) {
//         Q[0] += E[a] * F[a];
//     }
// }
