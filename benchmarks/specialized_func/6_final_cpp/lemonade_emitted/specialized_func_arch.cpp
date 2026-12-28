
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

void fn_45(
  ap_int<32> v0[128],
  ap_int<32> v1[128],
  ap_int<32> v2[1]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

  for (int v3 = (int)0; v3 < (int)128; v3 += (int)1) {	// L6
    ap_int<32> v4 = v2[(int)0];	// L7
    ap_int<32> v5 = v1[v3];	// L8
    ap_int<32> v6 = v0[v3];	// L9
    ap_int<32> v7 = v5 * v6;	// L10
    ap_int<32> v8 = v3;	// L11
    ap_int<32> v9 = v8 * v7;	// L12
    ap_int<32> v10 = v4 + v9;	// L13
    v2[(int)0] = v10;	// L14
  }
}

void top_p0(
  ap_int<32> v11[1],
  ap_int<32> v12[16][16],
  ap_int<32> v13[16],
  ap_int<32> v14[1],
  ap_int<32> v15[128],
  ap_int<32> v16[128],
  ap_int<32> v17[1],
  ap_int<32> v18[128],
  ap_int<32> v19[128]
) {	// L18
  #pragma HLS resource variable=v12 core=ram_t2p_bram

  #pragma HLS resource variable=v13 core=ram_t2p_bram

  #pragma HLS resource variable=v15 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  #pragma HLS resource variable=v18 core=ram_t2p_bram

  #pragma HLS resource variable=v19 core=ram_t2p_bram

  for (int v20 = (int)0; v20 < (int)16; v20 += (int)1) {	// L22
    for (int v21 = (int)0; v21 < (int)16; v21 += (int)1) {	// L23
      ap_int<32> v22 = v11[(int)0];	// L24
      ap_int<32> v23 = v12[v20][v21];	// L25
      ap_int<32> v24 = v13[v20];	// L26
      ap_int<32> v25 = v13[v21];	// L27
      ap_int<32> v26 = v24 * v25;	// L28
      ap_int<32> v27 = v23 * v26;	// L29
      ap_int<32> v28 = v22 + v27;	// L30
      v11[(int)0] = v28;	// L31
    }
  }
  fn_45(v16, v15, v14);	// L34
  fn_45(v19, v18, v17);	// L35
}

