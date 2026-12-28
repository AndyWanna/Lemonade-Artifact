#define X 16
#define Y 12
#define T 6

void dot_vectors_b(int P[X], int C[X][Y], int D[Y]) {
    for (int x=0; x<X; x++) {
        for (int y=0; y<Y; y++) {
            P[x] += C[x][y] * D[y];
        }
    }
}

// void top(int P[X], int C[X][Y], int D[Y]) {
//     dot_vectors_b(P, C, D);
// }
