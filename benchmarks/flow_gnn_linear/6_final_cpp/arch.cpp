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

void fn_43(
  ap_int<32> v0[128][128],
  ap_int<32> v1[128],
  int v2,
  ap_int<32> v3[128]
) {	// L2
  #pragma HLS inline off
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS resource variable=v3 core=ram_t2p_bram

  for (int v4 = 0; v4 < 128; v4 += 1) {	// L3
    #pragma HLS unroll off=true
    ap_int<32> v5 = v3[v2];	// L4
    ap_int<32> v6 = v1[v4];	// L5
    ap_int<32> v7 = v0[v2][v4];	// L6
    ap_int<32> v8 = v6 * v7;	// L7
    ap_int<32> v9 = v5 + v8;	// L8
    v3[v2] = v9;	// L9
  }
}

void fn_1(
  ap_int<32> v10[128],
  ap_int<32> v11[128][128],
  ap_int<32> v12[128],
  ap_int<32> v13[1]
) {	// L13
  #pragma HLS resource variable=v10 core=ram_t2p_bram

  #pragma HLS resource variable=v11 core=ram_t2p_bram

  #pragma HLS resource variable=v12 core=ram_t2p_bram

  fn_43(v11, v10, (int)0, v12);	// L15
  ap_int<32> v14 = v12[0];	// L16
  v13[0] = v14;	// L17
}

void top_p0(
  ap_int<32> v15[16],
  ap_int<32> v16[1][16],
  ap_int<32> v17[1],
  ap_int<32> v18[1]
) {	// L20
  #pragma HLS resource variable=v15 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  ap_int<32> v19 = v17[0];	// L21
  v18[0] = v19;	// L22
  for (int v20 = 0; v20 < 16; v20 += 1) {	// L23
    #pragma HLS unroll off=true
    ap_int<32> v21 = v18[0];	// L24
    ap_int<32> v22 = v15[v20];	// L25
    ap_int<32> v23 = v16[0][v20];	// L26
    ap_int<32> v24 = v22 * v23;	// L27
    ap_int<32> v25 = v21 + v24;	// L28
    v18[0] = v25;	// L29
  }
}

void top_p1(
  ap_int<32> v26[128],
  ap_int<32> v27[128][128],
  ap_int<32> v28[128],
  ap_int<32> v29[128],
  ap_int<32> v30
) {	// L33
  #pragma HLS resource variable=v26 core=ram_t2p_bram

  #pragma HLS resource variable=v27 core=ram_t2p_bram

  #pragma HLS resource variable=v28 core=ram_t2p_bram

  #pragma HLS resource variable=v29 core=ram_t2p_bram

  for (int v31 = 0; v31 < 128; v31 += 1) {	// L35
    #pragma HLS unroll off=true
    fn_43(v27, v26, v31, v28);	// L36
  }
  for (int v32 = 0; v32 < 128; v32 += 1) {	// L38
    #pragma HLS unroll off=true
    bool v33 = v30 != (ap_int<32>)0;	// L39
    if (v33) {	// L40
      ap_int<32> v34 = v28[v32];	// L41
      bool v35 = v34 < (ap_int<32>)0;	// L42
      if (v35) {	// L43
        v28[v32] = (ap_int<32>)0;	// L44
      }
    }
    ap_int<32> v36 = v28[v32];	// L47
    v29[v32] = v36;	// L48
  }
}

/// This is top function.
void top(
  ap_int<32> v37[16],
  ap_int<32> v38[1][16],
  ap_int<32> v39[1],
  ap_int<32> v40[1],
  ap_int<32> v41[128],
  ap_int<32> v42[128][128],
  ap_int<32> v43[128],
  ap_int<32> v44[128],
  ap_int<32> v45,
  ap_int<32> v46[128],
  ap_int<32> v47[128][128],
  ap_int<32> v48[128],
  ap_int<32> v49[1]
) {	// L52
#pragma HLS allocation function instances = fn_43 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v45 bundle=ctrl
  #pragma HLS resource variable=v37 core=ram_t2p_bram

  #pragma HLS resource variable=v38 core=ram_t2p_bram

  #pragma HLS resource variable=v41 core=ram_t2p_bram

  #pragma HLS resource variable=v42 core=ram_t2p_bram

  #pragma HLS resource variable=v43 core=ram_t2p_bram

  #pragma HLS resource variable=v44 core=ram_t2p_bram

  #pragma HLS resource variable=v46 core=ram_t2p_bram

  #pragma HLS resource variable=v47 core=ram_t2p_bram

  #pragma HLS resource variable=v48 core=ram_t2p_bram

  top_p0(v37, v38, v39, v40);	// L53
  top_p1(v41, v42, v43, v44, v45);	// L54
  fn_1(v46, v47, v48, v49);	// L55
}

