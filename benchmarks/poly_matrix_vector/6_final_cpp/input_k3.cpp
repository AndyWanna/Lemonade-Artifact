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

void kernel_gesummv(
  ap_int<32> v0,
  ap_int<32> v1,
  ap_int<32> v2[64][64],
  ap_int<32> v3[64][64],
  ap_int<32> v4[64],
  ap_int<32> v5[64],
  ap_int<32> v6[64],
  ap_int<32> v7[64]
) {	// L2
  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v3 core=ram_t2p_bram

  #pragma HLS resource variable=v4 core=ram_t2p_bram

  #pragma HLS resource variable=v5 core=ram_t2p_bram

  #pragma HLS resource variable=v6 core=ram_t2p_bram

  #pragma HLS resource variable=v7 core=ram_t2p_bram

  for (int v8 = 0; v8 < 64; v8 += 1) {	// L3
    #pragma HLS unroll off=true
    for (int v9 = 0; v9 < 64; v9 += 1) {	// L4
      #pragma HLS unroll off=true
      ap_int<32> v10 = v6[v8];	// L5
      ap_int<32> v11 = v2[v8][v9];	// L6
      ap_int<32> v12 = v0 * v11;	// L7
      ap_int<32> v13 = v4[v9];	// L8
      ap_int<32> v14 = v12 * v13;	// L9
      ap_int<32> v15 = v10 + v14;	// L10
      v6[v8] = v15;	// L11
    }
  }
  for (int v16 = 0; v16 < 64; v16 += 1) {	// L14
    #pragma HLS unroll off=true
    for (int v17 = 0; v17 < 64; v17 += 1) {	// L15
      #pragma HLS unroll off=true
      ap_int<32> v18 = v7[v16];	// L16
      ap_int<32> v19 = v3[v16][v17];	// L17
      ap_int<32> v20 = v1 * v19;	// L18
      ap_int<32> v21 = v4[v17];	// L19
      ap_int<32> v22 = v20 * v21;	// L20
      ap_int<32> v23 = v18 + v22;	// L21
      v7[v16] = v23;	// L22
    }
  }
  for (int v24 = 0; v24 < 64; v24 += 1) {	// L25
    #pragma HLS unroll off=true
    ap_int<32> v25 = v6[v24];	// L26
    ap_int<32> v26 = v7[v24];	// L27
    ap_int<32> v27 = v25 + v26;	// L28
    v5[v24] = v27;	// L29
  }
}

/// This is top function.
void top(
  ap_int<32> v28,
  ap_int<32> v29,
  ap_int<32> v30[64][64],
  ap_int<32> v31[64][64],
  ap_int<32> v32[64],
  ap_int<32> v33[64],
  ap_int<32> v34[64],
  ap_int<32> v35[64]
) {	// L33
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v28 bundle=ctrl
  #pragma HLS interface s_axilite port=v29 bundle=ctrl
  #pragma HLS resource variable=v30 core=ram_t2p_bram

  #pragma HLS resource variable=v31 core=ram_t2p_bram

  #pragma HLS resource variable=v32 core=ram_t2p_bram

  #pragma HLS resource variable=v33 core=ram_t2p_bram

  #pragma HLS resource variable=v34 core=ram_t2p_bram

  #pragma HLS resource variable=v35 core=ram_t2p_bram

  kernel_gesummv(v28, v29, v30, v31, v32, v33, v34, v35);	// L34
}

