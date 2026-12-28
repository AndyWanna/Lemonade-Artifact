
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

void fn_16(
  ap_int<32> v0[6],
  int v1,
  ap_int<32> v2[6],
  int v3,
  ap_int<32> v4[1]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  for (int v5 = (int)0; v5 < (int)6; v5 += (int)1) {	// L6
    ap_int<32> v6 = v4[v3];	// L7
    int v7 = v1 + v5;	// L8
    ap_int<32> v8 = v2[v7];	// L9
    ap_int<32> v9 = v0[v7];	// L10
    ap_int<32> v10 = v8 * v9;	// L11
    ap_int<32> v11 = v6 + v10;	// L12
    v4[v3] = v11;	// L13
  }
}

void row_get_16x12(
  ap_int<32> v12[16][12],
  int v13,
  ap_int<32> v14[12]
) {	// L17
  #pragma HLS resource variable=v12 core=ram_t2p_bram

  #pragma HLS resource variable=v14 core=ram_t2p_bram

  for (int v15 = (int)0; v15 < (int)12; v15 += (int)1) {	// L21
    ap_int<32> v16 = v12[v13][v15];	// L22
    v14[v15] = v16;	// L23
  }
}

void fn_16_v1(
  ap_int<32> v17[12],
  int v18,
  ap_int<32> v19[12],
  int v20,
  ap_int<32> v21[16]
) {	// L27
  #pragma HLS resource variable=v17 core=ram_t2p_bram

  #pragma HLS resource variable=v19 core=ram_t2p_bram

  #pragma HLS resource variable=v21 core=ram_t2p_bram

  for (int v22 = (int)0; v22 < (int)6; v22 += (int)1) {	// L31
    ap_int<32> v23 = v21[v20];	// L32
    int v24 = v18 + v22;	// L33
    ap_int<32> v25 = v19[v24];	// L34
    ap_int<32> v26 = v17[v24];	// L35
    ap_int<32> v27 = v25 * v26;	// L36
    ap_int<32> v28 = v23 + v27;	// L37
    v21[v20] = v28;	// L38
  }
}

void top_p0(
  ap_int<32> v29[1],
  ap_int<32> v30[6],
  ap_int<32> v31[6]
) {	// L42
  #pragma HLS resource variable=v30 core=ram_t2p_bram

  #pragma HLS resource variable=v31 core=ram_t2p_bram

  fn_16(v31, (int)0, v30, (int)0, v29);	// L44
}

void top_p1(
  ap_int<32> v32[16],
  ap_int<32> v33[16][12],
  ap_int<32> v34[12]
) {	// L47
  #pragma HLS resource variable=v32 core=ram_t2p_bram

  #pragma HLS resource variable=v33 core=ram_t2p_bram

  #pragma HLS resource variable=v34 core=ram_t2p_bram

  ap_int<32> v35[12];	// L53
  #pragma HLS resource variable=v35 core=ram_t2p_bram

  for (int v36 = (int)0; v36 < (int)16; v36 += (int)1) {	// L54
    for (int v37 = (int)0; v37 < (int)12; v37 += (int)6) {	// L55
      row_get_16x12(v33, v36, v35);	// L56
      fn_16_v1(v34, v37, v35, v36, v32);	// L57
    }
  }
}

