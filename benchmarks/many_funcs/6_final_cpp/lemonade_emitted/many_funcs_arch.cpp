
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
  ap_int<32> v0[8],
  int v1,
  ap_int<32> v2[24][8],
  int v3,
  ap_int<32> v4[24]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v4 core=ram_t2p_bram

  for (int v5 = (int)0; v5 < (int)8; v5 += (int)1) {	// L6
    for (int v6 = (int)0; v6 < (int)8; v6 += (int)1) {	// L7
      int v7 = v3 + v5;	// L8
      ap_int<32> v8 = v4[v7];	// L9
      int v9 = v1 + v6;	// L10
      ap_int<32> v10 = v2[v7][v9];	// L11
      ap_int<32> v11 = v0[v9];	// L12
      ap_int<32> v12 = v10 * v11;	// L13
      ap_int<32> v13 = v8 + v12;	// L14
      v4[v7] = v13;	// L15
    }
  }
}

void fn_43_v1(
  ap_int<32> v14[16],
  int v15,
  ap_int<32> v16[16][16],
  int v17,
  ap_int<32> v18[16]
) {	// L20
  #pragma HLS resource variable=v14 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  #pragma HLS resource variable=v18 core=ram_t2p_bram

  for (int v19 = (int)0; v19 < (int)8; v19 += (int)1) {	// L24
    for (int v20 = (int)0; v20 < (int)8; v20 += (int)1) {	// L25
      int v21 = v17 + v19;	// L26
      ap_int<32> v22 = v18[v21];	// L27
      int v23 = v15 + v20;	// L28
      ap_int<32> v24 = v16[v21][v23];	// L29
      ap_int<32> v25 = v14[v23];	// L30
      ap_int<32> v26 = v24 * v25;	// L31
      ap_int<32> v27 = v22 + v26;	// L32
      v18[v21] = v27;	// L33
    }
  }
}

void top_p0(
  ap_int<32> v28[24],
  ap_int<32> v29[24][8],
  ap_int<32> v30[8],
  ap_int<32> v31[16],
  ap_int<32> v32[16][16],
  ap_int<32> v33[16],
  ap_int<32> v34[8],
  ap_int<32> v35[1],
  ap_int<32> v36[8],
  ap_int<32> v37[8],
  ap_int<32> v38[8],
  ap_int<32> v39[8],
  ap_int<32> v40[1],
  ap_int<32> v41[8]
) {	// L38
  #pragma HLS resource variable=v28 core=ram_t2p_bram

  #pragma HLS resource variable=v29 core=ram_t2p_bram

  #pragma HLS resource variable=v30 core=ram_t2p_bram

  #pragma HLS resource variable=v31 core=ram_t2p_bram

  #pragma HLS resource variable=v32 core=ram_t2p_bram

  #pragma HLS resource variable=v33 core=ram_t2p_bram

  #pragma HLS resource variable=v34 core=ram_t2p_bram

  #pragma HLS resource variable=v36 core=ram_t2p_bram

  #pragma HLS resource variable=v37 core=ram_t2p_bram

  #pragma HLS resource variable=v38 core=ram_t2p_bram

  #pragma HLS resource variable=v39 core=ram_t2p_bram

  #pragma HLS resource variable=v41 core=ram_t2p_bram

  for (int v42 = (int)0; v42 < (int)24; v42 += (int)8) {	// L45
    fn_43(v30, (int)0, v29, v42, v28);	// L46
  }
  for (int v43 = (int)0; v43 < (int)16; v43 += (int)8) {	// L48
    for (int v44 = (int)0; v44 < (int)16; v44 += (int)8) {	// L49
      fn_43_v1(v33, v44, v32, v43, v31);	// L50
    }
  }
  for (int v45 = (int)0; v45 < (int)8; v45 += (int)1) {	// L53
    int v46 = v45 * v45;	// L54
    ap_int<32> v47 = v46;	// L55
    v34[v45] = v47;	// L56
  }
  for (int v48 = (int)0; v48 < (int)8; v48 += (int)1) {	// L58
    ap_int<32> v49 = v35[(int)0];	// L59
    ap_int<32> v50 = v36[v48];	// L60
    ap_int<32> v51 = v49 + v50;	// L61
    v35[(int)0] = v51;	// L62
  }
  for (int v52 = (int)0; v52 < (int)8; v52 += (int)1) {	// L64
    ap_int<32> v53 = v38[v52];	// L65
    v37[v52] = v53;	// L66
  }
  for (int v54 = (int)0; v54 < (int)8; v54 += (int)1) {	// L68
    v39[v54] = (ap_int<32>)0;	// L69
  }
  for (int v55 = (int)0; v55 < (int)8; v55 += (int)1) {	// L71
    ap_int<32> v56 = v40[(int)0];	// L72
    ap_int<32> v57 = v41[v55];	// L73
    ap_int<32> v58 = v56 + v57;	// L74
    v40[(int)0] = v58;	// L75
  }
}

