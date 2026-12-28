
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
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS resource variable=v3 core=ram_t2p_bram

  for (int v4 = (int)0; v4 < (int)128; v4 += (int)1) {	// L6
    ap_int<32> v5 = v3[v2];	// L7
    ap_int<32> v6 = v1[v4];	// L8
    ap_int<32> v7 = v0[v2][v4];	// L9
    ap_int<32> v8 = v6 * v7;	// L10
    ap_int<32> v9 = v5 + v8;	// L11
    v3[v2] = v9;	// L12
  }
}

void fn_43_v1(
  ap_int<32> v10[1][128],
  ap_int<32> v11[128],
  int v12,
  ap_int<32> v13[1]
) {	// L16
  #pragma HLS resource variable=v10 core=ram_t2p_bram

  #pragma HLS resource variable=v11 core=ram_t2p_bram

  for (int v14 = (int)0; v14 < (int)128; v14 += (int)1) {	// L20
    ap_int<32> v15 = v13[v12];	// L21
    ap_int<32> v16 = v11[v14];	// L22
    ap_int<32> v17 = v10[v12][v14];	// L23
    ap_int<32> v18 = v16 * v17;	// L24
    ap_int<32> v19 = v15 + v18;	// L25
    v13[v12] = v19;	// L26
  }
}

void fn_1(
  ap_int<32> v20[128],
  ap_int<32> v21[1][128],
  ap_int<32> v22[1],
  ap_int<32> v23[1]
) {	// L30
  #pragma HLS resource variable=v20 core=ram_t2p_bram

  #pragma HLS resource variable=v21 core=ram_t2p_bram

  fn_43_v1(v21, v20, (int)0, v22);	// L32
  ap_int<32> v24 = v22[(int)0];	// L33
  v23[(int)0] = v24;	// L34
}

void top_p0(
  ap_int<32> v25[16],
  ap_int<32> v26[1][16],
  ap_int<32> v27[1],
  ap_int<32> v28[1]
) {	// L37
  #pragma HLS resource variable=v25 core=ram_t2p_bram

  #pragma HLS resource variable=v26 core=ram_t2p_bram

  ap_int<32> v29 = v27[(int)0];	// L41
  v28[(int)0] = v29;	// L42
  for (int v30 = (int)0; v30 < (int)16; v30 += (int)1) {	// L43
    ap_int<32> v31 = v28[(int)0];	// L44
    ap_int<32> v32 = v25[v30];	// L45
    ap_int<32> v33 = v26[(int)0][v30];	// L46
    ap_int<32> v34 = v32 * v33;	// L47
    ap_int<32> v35 = v31 + v34;	// L48
    v28[(int)0] = v35;	// L49
  }
}

void top_p1(
  ap_int<32> v36[128],
  ap_int<32> v37[128][128],
  ap_int<32> v38[128],
  ap_int<32> v39[128],
  ap_int<32> v40
) {	// L53
  #pragma HLS resource variable=v36 core=ram_t2p_bram

  #pragma HLS resource variable=v37 core=ram_t2p_bram

  #pragma HLS resource variable=v38 core=ram_t2p_bram

  #pragma HLS resource variable=v39 core=ram_t2p_bram

  for (int v41 = (int)0; v41 < (int)128; v41 += (int)1) {	// L58
    fn_43(v37, v36, v41, v38);	// L59
  }
  for (int v42 = (int)0; v42 < (int)128; v42 += (int)1) {	// L61
    bool v43 = v40 != (ap_int<32>)0;	// L62
    if (v43) {	// L63
      ap_int<32> v44 = v38[v42];	// L64
      bool v45 = v44 < (ap_int<32>)0;	// L65
      if (v45) {	// L66
        v38[v42] = (ap_int<32>)0;	// L67
      }
    }
    ap_int<32> v46 = v38[v42];	// L70
    v39[v42] = v46;	// L71
  }
}

