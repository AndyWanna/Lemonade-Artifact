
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

void fn_90(
  ap_int<32> v0[192][256],
  int v1,
  ap_int<32> v2[256][192],
  int v3,
  int v4,
  ap_int<32> v5[256][256]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v5 core=ram_t2p_bram

  ap_int<32> v6 = v5[v4][v3];	// L3
  ap_int<32> v7 = v2[v4][v1];	// L4
  ap_int<32> v8 = v0[v1][v3];	// L5
  ap_int<32> v9 = v7 * v8;	// L6
  ap_int<32> v10 = v6 + v9;	// L7
  v5[v4][v3] = v10;	// L8
}

void top_p0(
  ap_int<32> v11[256][256],
  ap_int<32> v12[256][192],
  ap_int<32> v13[192][256]
) {	// L11
  #pragma HLS resource variable=v11 core=ram_t2p_bram

  #pragma HLS resource variable=v12 core=ram_t2p_bram

  #pragma HLS resource variable=v13 core=ram_t2p_bram

  for (int v14 = (int)0; v14 < (int)96; v14 += (int)1) {	// L17
    for (int v15 = (int)0; v15 < (int)192; v15 += (int)1) {	// L18
      for (int v16 = (int)0; v16 < (int)128; v16 += (int)1) {	// L19
        fn_90(v13, v16, v12, v15, v14, v11);	// L20
      }
    }
  }
}

void top_p1(
  ap_int<32> v17[256][256],
  ap_int<32> v18[256][192],
  ap_int<32> v19[192][256]
) {	// L26
  #pragma HLS resource variable=v17 core=ram_t2p_bram

  #pragma HLS resource variable=v18 core=ram_t2p_bram

  #pragma HLS resource variable=v19 core=ram_t2p_bram

  for (int v20 = (int)0; v20 < (int)128; v20 += (int)1) {	// L32
    for (int v21 = (int)0; v21 < (int)256; v21 += (int)1) {	// L33
      for (int v22 = (int)0; v22 < (int)96; v22 += (int)1) {	// L34
        fn_90(v19, v22, v18, v21, v20, v17);	// L35
      }
    }
  }
}

void top_p2(
  ap_int<32> v23[256][256],
  ap_int<32> v24[256][192],
  ap_int<32> v25[192][256]
) {	// L41
  #pragma HLS resource variable=v23 core=ram_t2p_bram

  #pragma HLS resource variable=v24 core=ram_t2p_bram

  #pragma HLS resource variable=v25 core=ram_t2p_bram

  for (int v26 = (int)0; v26 < (int)256; v26 += (int)1) {	// L47
    for (int v27 = (int)0; v27 < (int)128; v27 += (int)1) {	// L48
      for (int v28 = (int)0; v28 < (int)192; v28 += (int)1) {	// L49
        fn_90(v25, v28, v24, v27, v26, v23);	// L50
      }
    }
  }
}

