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

void fn_127(
  ap_int<32> v0[24][24],
  int v1,
  ap_int<32> v2[24][24],
  int v3,
  int v4,
  ap_int<32> v5[24][24]
) {	// L2
  #pragma HLS inline off
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v5 core=ram_t2p_bram

  for (int v6 = 0; v6 < 8; v6 += 1) {	// L3
    #pragma HLS unroll off=true
    for (int v7 = 0; v7 < 8; v7 += 1) {	// L4
      #pragma HLS unroll off=true
      for (int v8 = 0; v8 < 8; v8 += 1) {	// L5
        #pragma HLS unroll off=true
        ap_int<32> v9 = v5[(v6 + v4)][(v7 + v3)];	// L6
        ap_int<32> v10 = v2[(v6 + v4)][(v8 + v1)];	// L7
        ap_int<32> v11 = v0[(v8 + v1)][(v7 + v3)];	// L8
        ap_int<32> v12 = v10 * v11;	// L9
        ap_int<32> v13 = v9 + v12;	// L10
        v5[(v6 + v4)][(v7 + v3)] = v13;	// L11
      }
    }
  }
}

void fn_0(
  ap_int<32> v14[24][24],
  ap_int<32> v15[24][24],
  ap_int<32> v16[24][24]
) {	// L17
  #pragma HLS resource variable=v14 core=ram_t2p_bram

  #pragma HLS resource variable=v15 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  fn_127(v16, (int)0, v15, (int)0, (int)0, v14);	// L19
}

void fn_2(
  ap_int<32> v17[24][24],
  ap_int<32> v18[24][24],
  ap_int<32> v19[24][24]
) {	// L22
  #pragma HLS resource variable=v17 core=ram_t2p_bram

  #pragma HLS resource variable=v18 core=ram_t2p_bram

  #pragma HLS resource variable=v19 core=ram_t2p_bram

  for (int v20 = 0; v20 < 24; v20 += 8) {	// L23
    for (int v21 = 0; v21 < 24; v21 += 8) {	// L24
      for (int v22 = 0; v22 < 24; v22 += 8) {	// L25
        fn_127(v19, v22, v18, v21, v20, v17);	// L26
      }
    }
  }
}

void top_p0(
  ap_int<32> v23[24][24],
  ap_int<32> v24[24][24],
  ap_int<32> v25[24][24]
) {	// L32
  #pragma HLS resource variable=v23 core=ram_t2p_bram

  #pragma HLS resource variable=v24 core=ram_t2p_bram

  #pragma HLS resource variable=v25 core=ram_t2p_bram

  fn_0(v23, v24, v25);	// L33
}

void top_p1(
  ap_int<32> v26[24][24],
  ap_int<32> v27[24][24],
  ap_int<32> v28[24][24]
) {	// L36
  #pragma HLS resource variable=v26 core=ram_t2p_bram

  #pragma HLS resource variable=v27 core=ram_t2p_bram

  #pragma HLS resource variable=v28 core=ram_t2p_bram

  fn_2(v26, v27, v28);	// L37
}

/// This is top function.
void top(
  ap_int<32> v29[24][24],
  ap_int<32> v30[24][24],
  ap_int<32> v31[24][24],
  ap_int<32> v32[24][24],
  ap_int<32> v33[24][24],
  ap_int<32> v34[24][24]
) {	// L40
#pragma HLS allocation function instances = fn_127 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS resource variable=v29 core=ram_t2p_bram

  #pragma HLS resource variable=v30 core=ram_t2p_bram

  #pragma HLS resource variable=v31 core=ram_t2p_bram

  #pragma HLS resource variable=v32 core=ram_t2p_bram

  #pragma HLS resource variable=v33 core=ram_t2p_bram

  #pragma HLS resource variable=v34 core=ram_t2p_bram

  top_p0(v29, v30, v31);	// L41
  top_p1(v32, v33, v34);	// L42
}

