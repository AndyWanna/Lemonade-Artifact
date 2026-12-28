#define X 16
#define Y 12
#define T 6

void dot_vectors_a(int Q[1], int E[T], int F[T]) {
    for (int a=0; a<T; a++) {
        Q[0] += E[a] * F[a];
    }
}

// void top(int Q[1], int E[T], int F[T]) {
//     dot_vectors_a(Q, E, F);
// }
