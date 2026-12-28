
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

void col_get_24x8(
  ap_int<32> v0[24][8],
  int v1,
  ap_int<32> v2[24]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  for (int v3 = (int)0; v3 < (int)24; v3 += (int)1) {	// L6
    ap_int<32> v4 = v0[v3][v1];	// L7
    v2[v3] = v4;	// L8
  }
}

void row_get_32x24(
  ap_int<32> v5[32][24],
  int v6,
  ap_int<32> v7[24]
) {	// L12
  #pragma HLS resource variable=v5 core=ram_t2p_bram

  #pragma HLS resource variable=v7 core=ram_t2p_bram

  for (int v8 = (int)0; v8 < (int)24; v8 += (int)1) {	// L16
    ap_int<32> v9 = v5[v6][v8];	// L17
    v7[v8] = v9;	// L18
  }
}

void row_get_32x8(
  ap_int<32> v10[32][8],
  int v11,
  ap_int<32> v12[8]
) {	// L22
  #pragma HLS resource variable=v10 core=ram_t2p_bram

  #pragma HLS resource variable=v12 core=ram_t2p_bram

  for (int v13 = (int)0; v13 < (int)8; v13 += (int)1) {	// L26
    ap_int<32> v14 = v10[v11][v13];	// L27
    v12[v13] = v14;	// L28
  }
}

void row_put_32x8(
  ap_int<32> v15[8],
  int v16,
  ap_int<32> v17[32][8]
) {	// L32
  #pragma HLS resource variable=v15 core=ram_t2p_bram

  #pragma HLS resource variable=v17 core=ram_t2p_bram

  for (int v18 = (int)0; v18 < (int)8; v18 += (int)1) {	// L36
    ap_int<32> v19 = v15[v18];	// L37
    v17[v16][v18] = v19;	// L38
  }
}

void fn_74(
  ap_int<32> v20[24],
  int v21,
  ap_int<32> v22[24],
  int v23,
  ap_int<32> v24[8]
) {	// L42
  #pragma HLS resource variable=v20 core=ram_t2p_bram

  #pragma HLS resource variable=v22 core=ram_t2p_bram

  #pragma HLS resource variable=v24 core=ram_t2p_bram

  for (int v25 = (int)0; v25 < (int)6; v25 += (int)1) {	// L46
    ap_int<32> v26 = v24[v23];	// L47
    int v27 = v21 + v25;	// L48
    ap_int<32> v28 = v22[v27];	// L49
    ap_int<32> v29 = v20[v27];	// L50
    ap_int<32> v30 = v28 * v29;	// L51
    ap_int<32> v31 = v26 + v30;	// L52
    v24[v23] = v31;	// L53
  }
}

void fn_74_v1(
  ap_int<32> v32[6],
  int v33,
  ap_int<32> v34[6],
  int v35,
  ap_int<32> v36[1]
) {	// L57
  #pragma HLS resource variable=v32 core=ram_t2p_bram

  #pragma HLS resource variable=v34 core=ram_t2p_bram

  for (int v37 = (int)0; v37 < (int)6; v37 += (int)1) {	// L61
    ap_int<32> v38 = v36[v35];	// L62
    int v39 = v33 + v37;	// L63
    ap_int<32> v40 = v34[v39];	// L64
    ap_int<32> v41 = v32[v39];	// L65
    ap_int<32> v42 = v40 * v41;	// L66
    ap_int<32> v43 = v38 + v42;	// L67
    v36[v35] = v43;	// L68
  }
}

void top_p0(
  ap_int<32> v44[32][8],
  ap_int<32> v45[32][24],
  ap_int<32> v46[24][8]
) {	// L72
  #pragma HLS resource variable=v44 core=ram_t2p_bram

  #pragma HLS resource variable=v45 core=ram_t2p_bram

  #pragma HLS resource variable=v46 core=ram_t2p_bram

  ap_int<32> v47[8];	// L79
  #pragma HLS resource variable=v47 core=ram_t2p_bram

  ap_int<32> v48[24];	// L80
  #pragma HLS resource variable=v48 core=ram_t2p_bram

  ap_int<32> v49[24];	// L81
  #pragma HLS resource variable=v49 core=ram_t2p_bram

  for (int v50 = (int)0; v50 < (int)32; v50 += (int)1) {	// L82
    for (int v51 = (int)0; v51 < (int)8; v51 += (int)1) {	// L83
      for (int v52 = (int)0; v52 < (int)24; v52 += (int)6) {	// L84
        col_get_24x8(v46, v51, v49);	// L85
        row_get_32x24(v45, v50, v48);	// L86
        row_get_32x8(v44, v50, v47);	// L87
        fn_74(v49, v52, v48, v51, v47);	// L88
        row_put_32x8(v47, v50, v44);	// L89
      }
    }
  }
}

void top_p1(
  ap_int<32> v53[1],
  ap_int<32> v54[6],
  ap_int<32> v55[6]
) {	// L95
  #pragma HLS resource variable=v54 core=ram_t2p_bram

  #pragma HLS resource variable=v55 core=ram_t2p_bram

  fn_74_v1(v55, (int)0, v54, (int)0, v53);	// L97
}

