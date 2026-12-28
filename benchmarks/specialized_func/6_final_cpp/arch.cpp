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

void fn_0(
  ap_int<32> v0[1],
  ap_int<32> v1[16][16],
  ap_int<32> v2[16]
) {	// L2
  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  for (int v3 = 0; v3 < 16; v3 += 1) {	// L3
    for (int v4 = 0; v4 < 16; v4 += 1) {	// L4
      ap_int<32> v5 = v0[0];	// L5
      ap_int<32> v6 = v1[v3][v4];	// L6
      ap_int<32> v7 = v2[v3];	// L7
      ap_int<32> v8 = v2[v4];	// L8
      ap_int<32> v9 = v7 * v8;	// L9
      ap_int<32> v10 = v6 * v9;	// L10
      ap_int<32> v11 = v5 + v10;	// L11
      v0[0] = v11;	// L12
    }
  }
}

void fn_45(
  ap_int<32> v12[128],
  ap_int<32> v13[128],
  ap_int<32> v14[1]
) {	// L17
  #pragma HLS inline off
  #pragma HLS resource variable=v12 core=ram_t2p_bram

  #pragma HLS resource variable=v13 core=ram_t2p_bram

  for (int v15 = 0; v15 < 128; v15 += 1) {	// L18
    #pragma HLS unroll off=true
    ap_int<32> v16 = v14[0];	// L19
    ap_int<32> v17 = v13[v15];	// L20
    ap_int<32> v18 = v12[v15];	// L21
    ap_int<32> v19 = v17 * v18;	// L22
    ap_int<32> v20 = v15;	// L23
    ap_int<32> v21 = v20 * v19;	// L24
    ap_int<32> v22 = v16 + v21;	// L25
    v14[0] = v22;	// L26
  }
}

void fn_1(
  ap_int<32> v23[1],
  ap_int<32> v24[128],
  ap_int<32> v25[128]
) {	// L30
  #pragma HLS resource variable=v24 core=ram_t2p_bram

  #pragma HLS resource variable=v25 core=ram_t2p_bram

  fn_45(v25, v24, v23);	// L31
}

void fn_2(
  ap_int<32> v26[1],
  ap_int<32> v27[128],
  ap_int<32> v28[128]
) {	// L34
  #pragma HLS resource variable=v27 core=ram_t2p_bram

  #pragma HLS resource variable=v28 core=ram_t2p_bram

  fn_45(v28, v27, v26);	// L35
}

/// This is top function.
void top(
  ap_int<32> v29[1],
  ap_int<32> v30[16][16],
  ap_int<32> v31[16],
  ap_int<32> v32[1],
  ap_int<32> v33[128],
  ap_int<32> v34[128],
  ap_int<32> v35[1],
  ap_int<32> v36[128],
  ap_int<32> v37[128]
) {	// L38
#pragma HLS allocation function instances = fn_45 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS resource variable=v30 core=ram_t2p_bram

  #pragma HLS resource variable=v31 core=ram_t2p_bram

  #pragma HLS resource variable=v33 core=ram_t2p_bram

  #pragma HLS resource variable=v34 core=ram_t2p_bram

  #pragma HLS resource variable=v36 core=ram_t2p_bram

  #pragma HLS resource variable=v37 core=ram_t2p_bram

  fn_0(v29, v30, v31);	// L39
  fn_1(v32, v33, v34);	// L40
  fn_2(v35, v36, v37);	// L41
}

