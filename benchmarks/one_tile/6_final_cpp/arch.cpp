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

void fn_13(
  ap_int<32> v0[24][15],
  int v1,
  ap_int<32> v2[15][24],
  int v3,
  ap_int<32> v4[24]
) {	// L2
  #pragma HLS inline off
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v4 core=ram_t2p_bram

  for (int v5 = 0; v5 < 8; v5 += 1) {	// L3
    #pragma HLS unroll off=true
    ap_int<32> v6 = v4[v3];	// L4
    ap_int<32> v7 = v2[v3][(v5 + v1)];	// L5
    ap_int<32> v8 = v0[(v5 + v1)][v3];	// L6
    ap_int<32> v9 = v7 * v8;	// L7
    ap_int<32> v10 = v6 + v9;	// L8
    v4[v3] = v10;	// L9
  }
}

void fn_0(
  ap_int<32> v11[24],
  ap_int<32> v12[15][24],
  ap_int<32> v13[24][15]
) {	// L13
  #pragma HLS resource variable=v11 core=ram_t2p_bram

  #pragma HLS resource variable=v12 core=ram_t2p_bram

  #pragma HLS resource variable=v13 core=ram_t2p_bram

  for (int v14 = 0; v14 < 8; v14 += 1) {	// L14
    for (int v15 = 0; v15 < 24; v15 += 8) {	// L15
      fn_13(v13, v15, v12, v14, v11);	// L16
    }
  }
}

void fn_2(
  ap_int<32> v16[24],
  ap_int<32> v17[15][24],
  ap_int<32> v18[24][15]
) {	// L21
  #pragma HLS resource variable=v16 core=ram_t2p_bram

  #pragma HLS resource variable=v17 core=ram_t2p_bram

  #pragma HLS resource variable=v18 core=ram_t2p_bram

  for (int v19 = 0; v19 < 15; v19 += 1) {	// L23
    fn_13(v18, (int)0, v17, v19, v16);	// L24
  }
}

void top_p0(
  ap_int<32> v20[24],
  ap_int<32> v21[15][24],
  ap_int<32> v22[24][15]
) {	// L28
  #pragma HLS resource variable=v20 core=ram_t2p_bram

  #pragma HLS resource variable=v21 core=ram_t2p_bram

  #pragma HLS resource variable=v22 core=ram_t2p_bram

  fn_0(v20, v21, v22);	// L29
}

void top_p1(
  ap_int<32> v23[24],
  ap_int<32> v24[15][24],
  ap_int<32> v25[24][15]
) {	// L32
  #pragma HLS resource variable=v23 core=ram_t2p_bram

  #pragma HLS resource variable=v24 core=ram_t2p_bram

  #pragma HLS resource variable=v25 core=ram_t2p_bram

  fn_2(v23, v24, v25);	// L33
}

/// This is top function.
void top(
  ap_int<32> v26[24],
  ap_int<32> v27[15][24],
  ap_int<32> v28[24][15],
  ap_int<32> v29[24],
  ap_int<32> v30[15][24],
  ap_int<32> v31[24][15]
) {	// L36
#pragma HLS allocation function instances = fn_13 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS resource variable=v26 core=ram_t2p_bram

  #pragma HLS resource variable=v27 core=ram_t2p_bram

  #pragma HLS resource variable=v28 core=ram_t2p_bram

  #pragma HLS resource variable=v29 core=ram_t2p_bram

  #pragma HLS resource variable=v30 core=ram_t2p_bram

  #pragma HLS resource variable=v31 core=ram_t2p_bram

  top_p0(v26, v27, v28);	// L37
  top_p1(v29, v30, v31);	// L38
}

