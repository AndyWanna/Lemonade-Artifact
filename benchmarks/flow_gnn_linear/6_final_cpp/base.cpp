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

void d0_top(
  ap_int<32> v0[16],
  ap_int<32> v1[1][16],
  ap_int<32> v2[1],
  ap_int<32> v3[1]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

  ap_int<32> v4 = v2[0];	// L3
  v3[0] = v4;	// L4
  for (int v5 = 0; v5 < 16; v5 += 1) {	// L5
    #pragma HLS unroll off=true
    ap_int<32> v6 = v0[v5];	// L6
    ap_int<32> v7 = v1[0][v5];	// L7
    ap_int<32> v8 = v6 * v7;	// L8
    ap_int<32> v9 = v3[0];	// L9
    ap_int<32> v10 = v9 + v8;	// L10
    v3[0] = v10;	// L11
  }
}

void d1_linear_GCN(
  ap_int<32> v11[128],
  ap_int<32> v12[1][128],
  ap_int<32> v13[1],
  ap_int<32> v14[1]
) {	// L15
  #pragma HLS resource variable=v11 core=ram_t2p_bram

  #pragma HLS resource variable=v12 core=ram_t2p_bram

  for (int v15 = 0; v15 < 128; v15 += 1) {	// L16
    #pragma HLS unroll off=true
    ap_int<32> v16 = v11[v15];	// L17
    ap_int<32> v17 = v12[0][v15];	// L18
    ap_int<32> v18 = v16 * v17;	// L19
    ap_int<32> v19 = v13[0];	// L20
    ap_int<32> v20 = v19 + v18;	// L21
    v13[0] = v20;	// L22
  }
  ap_int<32> v21 = v13[0];	// L24
  v14[0] = v21;	// L25
}

void d1_top(
  ap_int<32> v22[128],
  ap_int<32> v23[128][128],
  ap_int<32> v24[128],
  ap_int<32> v25[128],
  ap_int<32> v26
) {	// L28
  #pragma HLS resource variable=v22 core=ram_t2p_bram

  #pragma HLS resource variable=v23 core=ram_t2p_bram

  #pragma HLS resource variable=v24 core=ram_t2p_bram

  #pragma HLS resource variable=v25 core=ram_t2p_bram

  for (int v27 = 0; v27 < 128; v27 += 1) {	// L30
    #pragma HLS unroll off=true
    for (int v28 = 0; v28 < 128; v28 += 1) {	// L31
      #pragma HLS unroll off=true
      ap_int<32> v29 = v22[v28];	// L32
      ap_int<32> v30 = v23[v27][v28];	// L33
      ap_int<32> v31 = v29 * v30;	// L34
      ap_int<32> v32 = v24[v27];	// L35
      ap_int<32> v33 = v32 + v31;	// L36
      v24[v27] = v33;	// L37
    }
  }
  bool v34 = v26 != (ap_int<32>)0;	// L40
  for (int v35 = 0; v35 < 128; v35 += 1) {	// L41
    #pragma HLS unroll off=true
    if (v34) {	// L42
      ap_int<32> v36 = v24[v35];	// L43
      bool v37 = v36 < (ap_int<32>)0;	// L44
      if (v37) {	// L45
        v24[v35] = (ap_int<32>)0;	// L46
      }
    }
    ap_int<32> v38 = v24[v35];	// L49
    v25[v35] = v38;	// L50
  }
}

/// This is top function.
void top(
  ap_int<32> v39[16],
  ap_int<32> v40[1][16],
  ap_int<32> v41[1],
  ap_int<32> v42[1],
  ap_int<32> v43[128],
  ap_int<32> v44[128][128],
  ap_int<32> v45[128],
  ap_int<32> v46[128],
  ap_int<32> v47,
  ap_int<32> v48[128],
  ap_int<32> v49[1][128],
  ap_int<32> v50[1],
  ap_int<32> v51[1]
) {	// L54
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v47 bundle=ctrl
  #pragma HLS resource variable=v39 core=ram_t2p_bram

  #pragma HLS resource variable=v40 core=ram_t2p_bram

  #pragma HLS resource variable=v43 core=ram_t2p_bram

  #pragma HLS resource variable=v44 core=ram_t2p_bram

  #pragma HLS resource variable=v45 core=ram_t2p_bram

  #pragma HLS resource variable=v46 core=ram_t2p_bram

  #pragma HLS resource variable=v48 core=ram_t2p_bram

  #pragma HLS resource variable=v49 core=ram_t2p_bram

  d0_top(v39, v40, v41, v42);	// L55
  d1_top(v43, v44, v45, v46, v47);	// L56
  d1_linear_GCN(v48, v49, v50, v51);	// L57
}

