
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

void fn_0(
  ap_int<32> v0[16][2048],
  ap_int<32> v1[16][2048]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

  ap_int<32> v2 = v0[(int)0][(int)0];	// L4
  v1[(int)0][(int)0] = v2;	// L5
}

void fn_53(
  ap_int<32> v3[16][2048],
  ap_int<32> v4[512][2048],
  ap_int<32> v5[16][512],
  ap_int<32> v6[16][2048]
) {	// L8
  #pragma HLS resource variable=v3 core=ram_t2p_bram

  #pragma HLS resource variable=v4 core=ram_t2p_bram

  #pragma HLS resource variable=v5 core=ram_t2p_bram

  #pragma HLS resource variable=v6 core=ram_t2p_bram

  for (int v7 = (int)0; v7 < (int)16; v7 += (int)1) {	// L14
    for (int v8 = (int)0; v8 < (int)2048; v8 += (int)1) {	// L15
      for (int v9 = (int)0; v9 < (int)512; v9 += (int)1) {	// L16
        ap_int<32> v10 = v6[v7][v8];	// L17
        ap_int<32> v11 = v5[v7][v9];	// L18
        ap_int<32> v12 = v4[v9][v8];	// L19
        ap_int<32> v13 = v11 * v12;	// L20
        ap_int<32> v14 = v10 + v13;	// L21
        v6[v7][v8] = v14;	// L22
      }
    }
  }
  fn_0(v6, v3);	// L26
}

void top_p0(
  ap_int<32> v15[16][512],
  ap_int<32> v16[512][2048],
  ap_int<32> v17[16][2048],
  ap_int<32> v18[16][2048],
  ap_int<32> v19[16][2048],
  ap_int<32> v20[16][512],
  ap_int<32> v21[512][2048],
  ap_int<32> v22[16][2048],
  ap_int<32> v23[16][2048],
  ap_int<32> v24[16][2048]
) {	// L29
  #pragma HLS resource variable=v15 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  #pragma HLS resource variable=v17 core=ram_t2p_bram

  #pragma HLS resource variable=v18 core=ram_t2p_bram

  #pragma HLS resource variable=v19 core=ram_t2p_bram

  #pragma HLS resource variable=v20 core=ram_t2p_bram

  #pragma HLS resource variable=v21 core=ram_t2p_bram

  #pragma HLS resource variable=v22 core=ram_t2p_bram

  #pragma HLS resource variable=v23 core=ram_t2p_bram

  #pragma HLS resource variable=v24 core=ram_t2p_bram

  fn_53(v18, v16, v15, v17);	// L33
  ap_int<32> v25 = v18[(int)0][(int)1];	// L34
  v19[(int)0][(int)1] = v25;	// L35
  fn_53(v23, v21, v20, v22);	// L36
  ap_int<32> v26 = v23[(int)0][(int)2];	// L37
  v24[(int)0][(int)2] = v26;	// L38
}

