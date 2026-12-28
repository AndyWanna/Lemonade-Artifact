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

void fn_16(
  ap_int<32> v0[12],
  int v1,
  ap_int<32> v2[12],
  int v3,
  ap_int<32> v4[16]
) {	// L2
  #pragma HLS inline off
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v4 core=ram_t2p_bram

  for (int v5 = 0; v5 < 6; v5 += 1) {	// L3
    #pragma HLS unroll off=true
    ap_int<32> v6 = v4[v3];	// L4
    ap_int<32> v7 = v2[(v5 + v1)];	// L5
    ap_int<32> v8 = v0[(v5 + v1)];	// L6
    ap_int<32> v9 = v7 * v8;	// L7
    ap_int<32> v10 = v6 + v9;	// L8
    v4[v3] = v10;	// L9
  }
}

void fn_0(
  ap_int<32> v11[16],
  ap_int<32> v12[12],
  ap_int<32> v13[12]
) {	// L13
  #pragma HLS resource variable=v11 core=ram_t2p_bram

  #pragma HLS resource variable=v12 core=ram_t2p_bram

  #pragma HLS resource variable=v13 core=ram_t2p_bram

  fn_16(v13, (int)0, v12, (int)0, v11);	// L15
}

void row_get_16x12(
  ap_int<32> v14[16][12],
  int v15,
  ap_int<32> v16[12]
) {	// L18
  #pragma HLS resource variable=v14 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  for (int v17 = 0; v17 < 12; v17 += 1) {	// L19
    ap_int<32> v18 = v14[v15][v17];	// L20
    v16[v17] = v18;	// L21
  }
}

void fn_2(
  ap_int<32> v19[16],
  ap_int<32> v20[16][12],
  ap_int<32> v21[12]
) {	// L25
  #pragma HLS resource variable=v19 core=ram_t2p_bram

  #pragma HLS resource variable=v20 core=ram_t2p_bram

  #pragma HLS resource variable=v21 core=ram_t2p_bram

  ap_int<32> v22[12];	// L26
  #pragma HLS resource variable=v22 core=ram_t2p_bram

  for (int v23 = 0; v23 < 16; v23 += 1) {	// L27
    for (int v24 = 0; v24 < 12; v24 += 6) {	// L28
      row_get_16x12(v20, v23, v22);	// L29
      fn_16(v21, v24, v22, v23, v19);	// L30
    }
  }
}

void top_p0(
  ap_int<32> v25[16],
  ap_int<32> v26[12],
  ap_int<32> v27[12]
) {	// L35
  #pragma HLS resource variable=v25 core=ram_t2p_bram

  #pragma HLS resource variable=v26 core=ram_t2p_bram

  #pragma HLS resource variable=v27 core=ram_t2p_bram

  fn_0(v25, v26, v27);	// L36
}

void top_p1(
  ap_int<32> v28[16],
  ap_int<32> v29[16][12],
  ap_int<32> v30[12]
) {	// L39
  #pragma HLS resource variable=v28 core=ram_t2p_bram

  #pragma HLS resource variable=v29 core=ram_t2p_bram

  #pragma HLS resource variable=v30 core=ram_t2p_bram

  fn_2(v28, v29, v30);	// L40
}

/// This is top function.
void top(
  ap_int<32> v31[16],
  ap_int<32> v32[12],
  ap_int<32> v33[12],
  ap_int<32> v34[16],
  ap_int<32> v35[16][12],
  ap_int<32> v36[12]
) {	// L43
#pragma HLS allocation function instances = fn_16 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS resource variable=v31 core=ram_t2p_bram

  #pragma HLS resource variable=v32 core=ram_t2p_bram

  #pragma HLS resource variable=v33 core=ram_t2p_bram

  #pragma HLS resource variable=v34 core=ram_t2p_bram

  #pragma HLS resource variable=v35 core=ram_t2p_bram

  #pragma HLS resource variable=v36 core=ram_t2p_bram

  top_p0(v31, v32, v33);	// L44
  top_p1(v34, v35, v36);	// L45
}

