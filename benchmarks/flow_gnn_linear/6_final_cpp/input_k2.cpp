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

void linear_GCN(
  ap_int<32> v0[128],
  ap_int<32> v1[1][128],
  ap_int<32> v2[1],
  ap_int<32> v3[1]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

  for (int v4 = 0; v4 < 128; v4 += 1) {	// L3
    #pragma HLS unroll off=true
    ap_int<32> v5 = v0[v4];	// L4
    ap_int<32> v6 = v1[0][v4];	// L5
    ap_int<32> v7 = v5 * v6;	// L6
    ap_int<32> v8 = v2[0];	// L7
    ap_int<32> v9 = v8 + v7;	// L8
    v2[0] = v9;	// L9
  }
  ap_int<32> v10 = v2[0];	// L11
  v3[0] = v10;	// L12
}

void d0_top(
  ap_int<32> v11[128],
  ap_int<32> v12[128][128],
  ap_int<32> v13[128],
  ap_int<32> v14[128],
  ap_int<32> v15
) {	// L15
  #pragma HLS resource variable=v11 core=ram_t2p_bram

  #pragma HLS resource variable=v12 core=ram_t2p_bram

  #pragma HLS resource variable=v13 core=ram_t2p_bram

  #pragma HLS resource variable=v14 core=ram_t2p_bram

  for (int v16 = 0; v16 < 128; v16 += 1) {	// L17
    #pragma HLS unroll off=true
    for (int v17 = 0; v17 < 128; v17 += 1) {	// L18
      #pragma HLS unroll off=true
      ap_int<32> v18 = v11[v17];	// L19
      ap_int<32> v19 = v12[v16][v17];	// L20
      ap_int<32> v20 = v18 * v19;	// L21
      ap_int<32> v21 = v13[v16];	// L22
      ap_int<32> v22 = v21 + v20;	// L23
      v13[v16] = v22;	// L24
    }
  }
  bool v23 = v15 != (ap_int<32>)0;	// L27
  for (int v24 = 0; v24 < 128; v24 += 1) {	// L28
    #pragma HLS unroll off=true
    if (v23) {	// L29
      ap_int<32> v25 = v13[v24];	// L30
      bool v26 = v25 < (ap_int<32>)0;	// L31
      if (v26) {	// L32
        v13[v24] = (ap_int<32>)0;	// L33
      }
    }
    ap_int<32> v27 = v13[v24];	// L36
    v14[v24] = v27;	// L37
  }
}

/// This is top function.
void top(
  ap_int<32> v28[128],
  ap_int<32> v29[128][128],
  ap_int<32> v30[128],
  ap_int<32> v31[128],
  ap_int<32> v32,
  ap_int<32> v33[128],
  ap_int<32> v34[1][128],
  ap_int<32> v35[1],
  ap_int<32> v36[1]
) {	// L41
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v32 bundle=ctrl
  #pragma HLS resource variable=v28 core=ram_t2p_bram

  #pragma HLS resource variable=v29 core=ram_t2p_bram

  #pragma HLS resource variable=v30 core=ram_t2p_bram

  #pragma HLS resource variable=v31 core=ram_t2p_bram

  #pragma HLS resource variable=v33 core=ram_t2p_bram

  #pragma HLS resource variable=v34 core=ram_t2p_bram

  d0_top(v28, v29, v30, v31, v32);	// L42
  linear_GCN(v33, v34, v35, v36);	// L43
}

