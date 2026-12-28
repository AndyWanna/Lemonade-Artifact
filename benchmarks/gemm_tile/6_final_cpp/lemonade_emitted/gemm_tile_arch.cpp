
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

void fn_119(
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

  for (int v6 = (int)0; v6 < (int)64; v6 += (int)1) {	// L7
    for (int v7 = (int)0; v7 < (int)32; v7 += (int)1) {	// L8
      for (int v8 = (int)0; v8 < (int)32; v8 += (int)1) {	// L9
        int v9 = v4 + v7;	// L10
        int v10 = v3 + v6;	// L11
        ap_int<32> v11 = v5[v9][v10];	// L12
        int v12 = v1 + v8;	// L13
        ap_int<32> v13 = v2[v9][v12];	// L14
        ap_int<32> v14 = v0[v12][v10];	// L15
        ap_int<32> v15 = v13 * v14;	// L16
        ap_int<32> v16 = v11 + v15;	// L17
        v5[v9][v10] = v16;	// L18
      }
    }
  }
}

void top_p0(
  ap_int<32> v17[256][256],
  ap_int<32> v18[256][192],
  ap_int<32> v19[192][256]
) {	// L24
  #pragma HLS resource variable=v17 core=ram_t2p_bram

  #pragma HLS resource variable=v18 core=ram_t2p_bram

  #pragma HLS resource variable=v19 core=ram_t2p_bram

  for (int v20 = (int)0; v20 < (int)192; v20 += (int)64) {	// L31
    for (int v21 = (int)0; v21 < (int)96; v21 += (int)32) {	// L32
      for (int v22 = (int)0; v22 < (int)128; v22 += (int)32) {	// L33
        fn_119(v19, v22, v18, v20, v21, v17);	// L34
      }
    }
  }
}

void top_p1(
  ap_int<32> v23[256][256],
  ap_int<32> v24[256][192],
  ap_int<32> v25[192][256]
) {	// L40
  #pragma HLS resource variable=v23 core=ram_t2p_bram

  #pragma HLS resource variable=v24 core=ram_t2p_bram

  #pragma HLS resource variable=v25 core=ram_t2p_bram

  for (int v26 = (int)0; v26 < (int)256; v26 += (int)64) {	// L47
    for (int v27 = (int)0; v27 < (int)128; v27 += (int)32) {	// L48
      for (int v28 = (int)0; v28 < (int)96; v28 += (int)32) {	// L49
        fn_119(v25, v28, v24, v26, v27, v23);	// L50
      }
    }
  }
}

void top_p2(
  ap_int<32> v29[256][256],
  ap_int<32> v30[256][192],
  ap_int<32> v31[192][256]
) {	// L56
  #pragma HLS resource variable=v29 core=ram_t2p_bram

  #pragma HLS resource variable=v30 core=ram_t2p_bram

  #pragma HLS resource variable=v31 core=ram_t2p_bram

  for (int v32 = (int)0; v32 < (int)128; v32 += (int)64) {	// L63
    for (int v33 = (int)0; v33 < (int)256; v33 += (int)32) {	// L64
      for (int v34 = (int)0; v34 < (int)192; v34 += (int)32) {	// L65
        fn_119(v31, v34, v30, v32, v33, v29);	// L66
      }
    }
  }
}

