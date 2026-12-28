#define Rr 256
#define Ss 128
#define Tt 192

void polyhedral_loop_c(int U[Rr][Ss], int E[Rr][Tt], int F[Tt][Ss]) {
    for (int r=0; r<Rr; r++ ) {
        for (int s=0; s<Ss; s++) {
            for (int t=0; t<Tt; t++) {
                U[r][s] += E[r][t] * F[t][s];
            }
        }
    }
}

// void top(int U[Rr][Ss], int E[Rr][Tt], int F[Tt][Ss]) {
//     polyhedral_loop_c(U, E, F);
// }

// inlined

// void top(int U[Rr][Ss], int E[Rr][Tt], int F[Tt][Ss]) {
//     for (int r=0; r<Rr; r++ ) {
//         for (int s=0; s<Ss; s++) {
//             for (int t=0; t<Tt; t++) {
//                 U[r][s] += E[r][t] * F[t][s];
//             }
//         }
//     }
// }
