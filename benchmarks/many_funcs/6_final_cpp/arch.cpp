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

void fn_43(
  ap_int<32> v0[16],
  int v1,
  ap_int<32> v2[24][16],
  int v3,
  ap_int<32> v4[24]
) {	// L2
  #pragma HLS inline off
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v4 core=ram_t2p_bram

  for (int v5 = 0; v5 < 8; v5 += 1) {	// L3
    #pragma HLS unroll off=true
    for (int v6 = 0; v6 < 8; v6 += 1) {	// L4
      #pragma HLS unroll off=true
      ap_int<32> v7 = v4[(v5 + v3)];	// L5
      ap_int<32> v8 = v2[(v5 + v3)][(v6 + v1)];	// L6
      ap_int<32> v9 = v0[(v6 + v1)];	// L7
      ap_int<32> v10 = v8 * v9;	// L8
      ap_int<32> v11 = v7 + v10;	// L9
      v4[(v5 + v3)] = v11;	// L10
    }
  }
}

void fn_0(
  ap_int<32> v12[24],
  ap_int<32> v13[24][16],
  ap_int<32> v14[16]
) {	// L15
  #pragma HLS resource variable=v12 core=ram_t2p_bram

  #pragma HLS resource variable=v13 core=ram_t2p_bram

  #pragma HLS resource variable=v14 core=ram_t2p_bram

  for (int v15 = 0; v15 < 24; v15 += 8) {	// L17
    fn_43(v14, (int)0, v13, v15, v12);	// L18
  }
}

void fn_1(
  ap_int<32> v16[24],
  ap_int<32> v17[24][16],
  ap_int<32> v18[16]
) {	// L22
  #pragma HLS resource variable=v16 core=ram_t2p_bram

  #pragma HLS resource variable=v17 core=ram_t2p_bram

  #pragma HLS resource variable=v18 core=ram_t2p_bram

  for (int v19 = 0; v19 < 16; v19 += 8) {	// L23
    for (int v20 = 0; v20 < 16; v20 += 8) {	// L24
      fn_43(v18, v20, v17, v19, v16);	// L25
    }
  }
}

void fn_2(
  ap_int<32> v21[8]
) {	// L30
  #pragma HLS resource variable=v21 core=ram_t2p_bram

  for (int v22 = 0; v22 < 8; v22 += 1) {	// L31
    int v23 = v22 * v22;	// L32
    ap_int<32> v24 = v23;	// L33
    v21[v22] = v24;	// L34
  }
}

void fn_3(
  ap_int<32> v25[1],
  ap_int<32> v26[8]
) {	// L38
  #pragma HLS resource variable=v26 core=ram_t2p_bram

  for (int v27 = 0; v27 < 8; v27 += 1) {	// L39
    ap_int<32> v28 = v25[0];	// L40
    ap_int<32> v29 = v26[v27];	// L41
    ap_int<32> v30 = v28 + v29;	// L42
    v25[0] = v30;	// L43
  }
}

void fn_4(
  ap_int<32> v31[8],
  ap_int<32> v32[8]
) {	// L47
  #pragma HLS resource variable=v31 core=ram_t2p_bram

  #pragma HLS resource variable=v32 core=ram_t2p_bram

  for (int v33 = 0; v33 < 8; v33 += 1) {	// L48
    ap_int<32> v34 = v32[v33];	// L49
    v31[v33] = v34;	// L50
  }
}

void fn_5(
  ap_int<32> v35[8]
) {	// L54
  #pragma HLS resource variable=v35 core=ram_t2p_bram

  for (int v36 = 0; v36 < 8; v36 += 1) {	// L56
    v35[v36] = (ap_int<32>)0;	// L57
  }
}

void fn_6(
  ap_int<32> v37[1],
  ap_int<32> v38[8]
) {	// L61
  #pragma HLS resource variable=v38 core=ram_t2p_bram

  for (int v39 = 0; v39 < 8; v39 += 1) {	// L62
    ap_int<32> v40 = v37[0];	// L63
    ap_int<32> v41 = v38[v39];	// L64
    ap_int<32> v42 = v40 + v41;	// L65
    v37[0] = v42;	// L66
  }
}

/// This is top function.
void top(
  ap_int<32> v43[24],
  ap_int<32> v44[24][16],
  ap_int<32> v45[16],
  ap_int<32> v46[24],
  ap_int<32> v47[24][16],
  ap_int<32> v48[16],
  ap_int<32> v49[8],
  ap_int<32> v50[1],
  ap_int<32> v51[8],
  ap_int<32> v52[8],
  ap_int<32> v53[8],
  ap_int<32> v54[8],
  ap_int<32> v55[1],
  ap_int<32> v56[8]
) {	// L70
#pragma HLS allocation function instances = fn_43 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS resource variable=v43 core=ram_t2p_bram

  #pragma HLS resource variable=v44 core=ram_t2p_bram

  #pragma HLS resource variable=v45 core=ram_t2p_bram

  #pragma HLS resource variable=v46 core=ram_t2p_bram

  #pragma HLS resource variable=v47 core=ram_t2p_bram

  #pragma HLS resource variable=v48 core=ram_t2p_bram

  #pragma HLS resource variable=v49 core=ram_t2p_bram

  #pragma HLS resource variable=v51 core=ram_t2p_bram

  #pragma HLS resource variable=v52 core=ram_t2p_bram

  #pragma HLS resource variable=v53 core=ram_t2p_bram

  #pragma HLS resource variable=v54 core=ram_t2p_bram

  #pragma HLS resource variable=v56 core=ram_t2p_bram

  fn_0(v43, v44, v45);	// L71
  fn_1(v46, v47, v48);	// L72
  fn_2(v49);	// L73
  fn_3(v50, v51);	// L74
  fn_4(v52, v53);	// L75
  fn_5(v54);	// L76
  fn_6(v55, v56);	// L77
}

