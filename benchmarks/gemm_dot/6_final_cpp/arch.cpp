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

  for (int v3 = 0; v3 < 24; v3 += 1) {	// L3
    ap_int<32> v4 = v0[v3][v1];	// L4
    v2[v3] = v4;	// L5
  }
}

void row_get_32x24(
  ap_int<32> v5[32][24],
  int v6,
  ap_int<32> v7[24]
) {	// L9
  #pragma HLS resource variable=v5 core=ram_t2p_bram

  #pragma HLS resource variable=v7 core=ram_t2p_bram

  for (int v8 = 0; v8 < 24; v8 += 1) {	// L10
    ap_int<32> v9 = v5[v6][v8];	// L11
    v7[v8] = v9;	// L12
  }
}

void row_get_32x8(
  ap_int<32> v10[32][8],
  int v11,
  ap_int<32> v12[8]
) {	// L16
  #pragma HLS resource variable=v10 core=ram_t2p_bram

  #pragma HLS resource variable=v12 core=ram_t2p_bram

  for (int v13 = 0; v13 < 8; v13 += 1) {	// L17
    ap_int<32> v14 = v10[v11][v13];	// L18
    v12[v13] = v14;	// L19
  }
}

void row_put_32x8(
  ap_int<32> v15[8],
  int v16,
  ap_int<32> v17[32][8]
) {	// L23
  #pragma HLS resource variable=v15 core=ram_t2p_bram

  #pragma HLS resource variable=v17 core=ram_t2p_bram

  for (int v18 = 0; v18 < 8; v18 += 1) {	// L24
    ap_int<32> v19 = v15[v18];	// L25
    v17[v16][v18] = v19;	// L26
  }
}

void fn_74(
  ap_int<32> v20[24],
  int v21,
  ap_int<32> v22[24],
  int v23,
  ap_int<32> v24[8]
) {	// L30
  #pragma HLS inline off
  #pragma HLS resource variable=v20 core=ram_t2p_bram

  #pragma HLS resource variable=v22 core=ram_t2p_bram

  #pragma HLS resource variable=v24 core=ram_t2p_bram

  for (int v25 = 0; v25 < 6; v25 += 1) {	// L31
    #pragma HLS unroll off=true
    ap_int<32> v26 = v24[v23];	// L32
    ap_int<32> v27 = v22[(v25 + v21)];	// L33
    ap_int<32> v28 = v20[(v25 + v21)];	// L34
    ap_int<32> v29 = v27 * v28;	// L35
    ap_int<32> v30 = v26 + v29;	// L36
    v24[v23] = v30;	// L37
  }
}

void fn_0(
  ap_int<32> v31[32][8],
  ap_int<32> v32[32][24],
  ap_int<32> v33[24][8]
) {	// L41
  #pragma HLS resource variable=v31 core=ram_t2p_bram

  #pragma HLS resource variable=v32 core=ram_t2p_bram

  #pragma HLS resource variable=v33 core=ram_t2p_bram

  ap_int<32> v34[8];	// L42
  #pragma HLS resource variable=v34 core=ram_t2p_bram

  ap_int<32> v35[24];	// L43
  #pragma HLS resource variable=v35 core=ram_t2p_bram

  ap_int<32> v36[24];	// L44
  #pragma HLS resource variable=v36 core=ram_t2p_bram

  for (int v37 = 0; v37 < 32; v37 += 1) {	// L45
    for (int v38 = 0; v38 < 8; v38 += 1) {	// L46
      for (int v39 = 0; v39 < 24; v39 += 6) {	// L47
        col_get_24x8(v33, v38, v36);	// L48
        row_get_32x24(v32, v37, v35);	// L49
        row_get_32x8(v31, v37, v34);	// L50
        fn_74(v36, v39, v35, v38, v34);	// L51
        row_put_32x8(v34, v37, v31);	// L52
      }
    }
  }
}

void fn_2(
  ap_int<32> v40[8],
  ap_int<32> v41[24],
  ap_int<32> v42[24]
) {	// L58
  #pragma HLS resource variable=v40 core=ram_t2p_bram

  #pragma HLS resource variable=v41 core=ram_t2p_bram

  #pragma HLS resource variable=v42 core=ram_t2p_bram

  fn_74(v42, (int)0, v41, (int)0, v40);	// L60
}

void top_p0(
  ap_int<32> v43[32][8],
  ap_int<32> v44[32][24],
  ap_int<32> v45[24][8]
) {	// L63
  #pragma HLS resource variable=v43 core=ram_t2p_bram

  #pragma HLS resource variable=v44 core=ram_t2p_bram

  #pragma HLS resource variable=v45 core=ram_t2p_bram

  fn_0(v43, v44, v45);	// L64
}

void top_p1(
  ap_int<32> v46[8],
  ap_int<32> v47[24],
  ap_int<32> v48[24]
) {	// L67
  #pragma HLS resource variable=v46 core=ram_t2p_bram

  #pragma HLS resource variable=v47 core=ram_t2p_bram

  #pragma HLS resource variable=v48 core=ram_t2p_bram

  fn_2(v46, v47, v48);	// L68
}

/// This is top function.
void top(
  ap_int<32> v49[32][8],
  ap_int<32> v50[32][24],
  ap_int<32> v51[24][8],
  ap_int<32> v52[8],
  ap_int<32> v53[24],
  ap_int<32> v54[24]
) {	// L71
#pragma HLS allocation function instances = fn_74 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS resource variable=v49 core=ram_t2p_bram

  #pragma HLS resource variable=v50 core=ram_t2p_bram

  #pragma HLS resource variable=v51 core=ram_t2p_bram

  #pragma HLS resource variable=v52 core=ram_t2p_bram

  #pragma HLS resource variable=v53 core=ram_t2p_bram

  #pragma HLS resource variable=v54 core=ram_t2p_bram

  top_p0(v49, v50, v51);	// L72
  top_p1(v52, v53, v54);	// L73
}

