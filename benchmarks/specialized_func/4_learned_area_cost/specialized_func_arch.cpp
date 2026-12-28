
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

void fn_21(
  int v0,
  ap_int<32> v1[16],
  int v2,
  ap_int<32> v3[16],
  ap_int<32> v4,
  ap_int<32> v5[1]
) {	// L2
  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS resource variable=v3 core=ram_t2p_bram

  ap_int<32> v6 = v5[(int)0];	// L4
  ap_int<32> v7 = v3[v2];	// L5
  ap_int<32> v8 = v1[v0];	// L6
  ap_int<32> v9 = v7 * v8;	// L7
  ap_int<32> v10 = v4 * v9;	// L8
  ap_int<32> v11 = v6 + v10;	// L9
  v5[(int)0] = v11;	// L10
}

void fn_21_v1(
  int v12,
  ap_int<32> v13[128],
  int v14,
  ap_int<32> v15[128],
  int v16,
  ap_int<32> v17[1]
) {	// L13
  #pragma HLS resource variable=v13 core=ram_t2p_bram

  #pragma HLS resource variable=v15 core=ram_t2p_bram

  ap_int<32> v18 = v17[(int)0];	// L15
  ap_int<32> v19 = v15[v14];	// L16
  ap_int<32> v20 = v13[v12];	// L17
  ap_int<32> v21 = v19 * v20;	// L18
  ap_int<32> v22 = v16;	// L19
  ap_int<32> v23 = v22 * v21;	// L20
  ap_int<32> v24 = v18 + v23;	// L21
  v17[(int)0] = v24;	// L22
}

void top_p0(
  ap_int<32> v25[1],
  ap_int<32> v26[16][16],
  ap_int<32> v27[16],
  ap_int<32> v28[1],
  ap_int<32> v29[128],
  ap_int<32> v30[128],
  ap_int<32> v31[1],
  ap_int<32> v32[128],
  ap_int<32> v33[128]
) {	// L25
  #pragma HLS resource variable=v26 core=ram_t2p_bram

  #pragma HLS resource variable=v27 core=ram_t2p_bram

  #pragma HLS resource variable=v29 core=ram_t2p_bram

  #pragma HLS resource variable=v30 core=ram_t2p_bram

  #pragma HLS resource variable=v32 core=ram_t2p_bram

  #pragma HLS resource variable=v33 core=ram_t2p_bram

  for (int v34 = (int)0; v34 < (int)16; v34 += (int)1) {	// L30
    for (int v35 = (int)0; v35 < (int)16; v35 += (int)1) {	// L31
      ap_int<32> v36 = v26[v34][v35];	// L32
      fn_21(v35, v27, v34, v27, v36, v25);	// L33
    }
  }
  for (int v37 = (int)0; v37 < (int)128; v37 += (int)1) {	// L36
    fn_21_v1(v37, v30, v37, v29, v37, v28);	// L37
  }
  for (int v38 = (int)0; v38 < (int)128; v38 += (int)1) {	// L39
    fn_21_v1(v38, v33, v38, v32, v38, v31);	// L40
  }
}

