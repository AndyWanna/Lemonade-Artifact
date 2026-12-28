#define I 96
#define J 192
#define K 128

void polyhedral_loop_a(int R[I][J], int A[I][K], int B[K][J]) {
    for (int i=0; i<I; i++ ) {
        for (int j=0; j<J; j++) {
            for (int k=0; k<K; k++) {
                R[i][j] += A[i][k] * B[k][j];
            }
        }
    }
}

// void top(int R[I][J], int A[I][K], int B[K][J]) {
//     polyhedral_loop_a(R, A, B);
// }

// Inlined

// void top(int R[I][J], int A[I][K], int B[K][J]) {
//     for (int i=0; i<I; i++ ) {
//         for (int j=0; j<J; j++) {
//             for (int k=0; k<K; k++) {
//                 R[i][j] += A[i][k] * B[k][j];
//             }
//         }
//     }
// }
