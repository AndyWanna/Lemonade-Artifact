#define X 128
#define Y 256
#define Z 96

void polyhedral_loop_b(int Q[X][Y], int C[X][Z], int D[Z][Y]) {
    for (int x=0; x<X; x++ ) {
        for (int y=0; y<Y; y++) {
            for (int z=0; z<Z; z++) {
                Q[x][y] += C[x][z] * D[z][y];
            }
        }
    }
}

// void top(int Q[X][Y], int C[X][Z], int D[Z][Y]) {
//     polyhedral_loop_b(Q, C, D);
// }

// Inlined

// void top(int Q[X][Y], int C[X][Z], int D[Z][Y]) {
//     for (int x=0; x<X; x++ ) {
//         for (int y=0; y<Y; y++) {
//             for (int z=0; z<Z; z++) {
//                 Q[x][y] += C[x][z] * D[z][y];
//             }
//         }
//     }
// }
