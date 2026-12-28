void arith_a(int R[2], int X[2], int a, int b, int c) {
    R[0] = (a * X[0] + b) * X[0] + c;
    R[1] = (a * X[1] + b) * X[1] + c;
}

// void top(int R[2], int X[2], int a, int b, int c) {
//     arith_a(R, X, a, b, c);
// }
