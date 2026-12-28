
//===------------------------------------------------------------*- C++ -*-===//
//
// Automatically generated file for High-level Synthesis (HLS).
//
//===----------------------------------------------------------------------===//

#include <algorithm>
#include <ap_axi_sdata.h>
#include <ap_fixed.h>
#include <ap_int.h>
#include <hls_math.h>
#include <hls_stream.h>
#include <math.h>
#include <stdint.h>
#include <string.h>

using namespace std;

void fn_13(
  ap_int<32> v0[24][8],
  int v1,
  ap_int<32> v2[8][24],
  int v3,
  ap_int<32> v4[24]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v4 core=ram_t2p_bram

  for (int v5 = (int)0; v5 < (int)8; v5 += (int)1) {	// L6
    ap_int<32> v6 = v4[v3];	// L7
    int v7 = v1 + v5;	// L8
    ap_int<32> v8 = v2[v3][v7];	// L9
    ap_int<32> v9 = v0[v7][v3];	// L10
    ap_int<32> v10 = v8 * v9;	// L11
    ap_int<32> v11 = v6 + v10;	// L12
    v4[v3] = v11;	// L13
  }
}

void fn_13_v1(
  ap_int<32> v12[8][15],
  int v13,
  ap_int<32> v14[15][8],
  int v15,
  ap_int<32> v16[15]
) {	// L17
  #pragma HLS resource variable=v12 core=ram_t2p_bram

  #pragma HLS resource variable=v14 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  for (int v17 = (int)0; v17 < (int)8; v17 += (int)1) {	// L21
    ap_int<32> v18 = v16[v15];	// L22
    int v19 = v13 + v17;	// L23
    ap_int<32> v20 = v14[v15][v19];	// L24
    ap_int<32> v21 = v12[v19][v15];	// L25
    ap_int<32> v22 = v20 * v21;	// L26
    ap_int<32> v23 = v18 + v22;	// L27
    v16[v15] = v23;	// L28
  }
}

void top_p0(
  ap_int<32> v24[24],
  ap_int<32> v25[8][24],
  ap_int<32> v26[24][8]
) {	// L32
  #pragma HLS resource variable=v24 core=ram_t2p_bram

  #pragma HLS resource variable=v25 core=ram_t2p_bram

  #pragma HLS resource variable=v26 core=ram_t2p_bram

  for (int v27 = (int)0; v27 < (int)8; v27 += (int)1) {	// L37
    for (int v28 = (int)0; v28 < (int)24; v28 += (int)8) {	// L38
      fn_13(v26, v28, v25, v27, v24);	// L39
    }
  }
}

void top_p1(
  ap_int<32> v29[15],
  ap_int<32> v30[15][8],
  ap_int<32> v31[8][15]
) {	// L44
  #pragma HLS resource variable=v29 core=ram_t2p_bram

  #pragma HLS resource variable=v30 core=ram_t2p_bram

  #pragma HLS resource variable=v31 core=ram_t2p_bram

  for (int v32 = (int)0; v32 < (int)15; v32 += (int)1) {	// L48
    fn_13_v1(v31, (int)0, v30, v32, v29);	// L49
  }
}

