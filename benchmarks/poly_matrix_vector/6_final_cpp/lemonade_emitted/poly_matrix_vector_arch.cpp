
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

void fn_507(
  ap_int<32> v0[64],
  ap_int<32> v1[64][64],
  ap_int<32> v2[64]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  for (int v3 = (int)0; v3 < (int)64; v3 += (int)1) {	// L6
    for (int v4 = (int)0; v4 < (int)64; v4 += (int)1) {	// L7
      ap_int<32> v5 = v2[v3];	// L8
      ap_int<32> v6 = v1[v3][v4];	// L9
      ap_int<32> v7 = v0[v4];	// L10
      ap_int<32> v8 = v6 * v7;	// L11
      ap_int<32> v9 = v5 + v8;	// L12
      v2[v3] = v9;	// L13
    }
  }
}

void transpose_64x64(
  ap_int<32> v10[64][64],
  ap_int<32> v11[64][64]
) {	// L18
  #pragma HLS resource variable=v10 core=ram_t2p_bram

  #pragma HLS resource variable=v11 core=ram_t2p_bram

  for (int v12 = (int)0; v12 < (int)64; v12 += (int)1) {	// L22
    for (int v13 = (int)0; v13 < (int)64; v13 += (int)1) {	// L23
      ap_int<32> v14 = v10[v12][v13];	// L24
      v11[v13][v12] = v14;	// L25
    }
  }
}

void top_p0(
  ap_int<32> v15[64][64],
  ap_int<32> v16[64],
  ap_int<32> v17[64],
  ap_int<32> v18[64]
) {	// L30
  #pragma HLS resource variable=v15 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  #pragma HLS resource variable=v17 core=ram_t2p_bram

  #pragma HLS resource variable=v18 core=ram_t2p_bram

  ap_int<32> v19[64][64];	// L31
  #pragma HLS resource variable=v19 core=ram_t2p_bram

  fn_507(v16, v15, v18);	// L32
  transpose_64x64(v15, v19);	// L33
  fn_507(v18, v19, v17);	// L34
}

void top_p1(
  ap_int<32> v20[64][64],
  ap_int<32> v21[64],
  ap_int<32> v22[64],
  ap_int<32> v23[64],
  ap_int<32> v24[64]
) {	// L37
  #pragma HLS resource variable=v20 core=ram_t2p_bram

  #pragma HLS resource variable=v21 core=ram_t2p_bram

  #pragma HLS resource variable=v22 core=ram_t2p_bram

  #pragma HLS resource variable=v23 core=ram_t2p_bram

  #pragma HLS resource variable=v24 core=ram_t2p_bram

  for (int v25 = (int)0; v25 < (int)64; v25 += (int)1) {	// L41
    for (int v26 = (int)0; v26 < (int)64; v26 += (int)1) {	// L42
      ap_int<32> v27 = v21[v26];	// L43
      ap_int<32> v28 = v24[v25];	// L44
      ap_int<32> v29 = v20[v25][v26];	// L45
      ap_int<32> v30 = v28 * v29;	// L46
      ap_int<32> v31 = v27 + v30;	// L47
      v21[v26] = v31;	// L48
      ap_int<32> v32 = v22[v25];	// L49
      ap_int<32> v33 = v20[v25][v26];	// L50
      ap_int<32> v34 = v23[v26];	// L51
      ap_int<32> v35 = v33 * v34;	// L52
      ap_int<32> v36 = v32 + v35;	// L53
      v22[v25] = v36;	// L54
    }
  }
}

void top_p2(
  ap_int<32> v37,
  ap_int<32> v38,
  ap_int<32> v39[64][64],
  ap_int<32> v40[64][64],
  ap_int<32> v41[64],
  ap_int<32> v42[64],
  ap_int<32> v43[64],
  ap_int<32> v44[64]
) {	// L59
  #pragma HLS resource variable=v39 core=ram_t2p_bram

  #pragma HLS resource variable=v40 core=ram_t2p_bram

  #pragma HLS resource variable=v41 core=ram_t2p_bram

  #pragma HLS resource variable=v42 core=ram_t2p_bram

  #pragma HLS resource variable=v43 core=ram_t2p_bram

  #pragma HLS resource variable=v44 core=ram_t2p_bram

  for (int v45 = (int)0; v45 < (int)64; v45 += (int)1) {	// L63
    for (int v46 = (int)0; v46 < (int)64; v46 += (int)1) {	// L64
      ap_int<32> v47 = v43[v45];	// L65
      ap_int<32> v48 = v39[v45][v46];	// L66
      ap_int<32> v49 = v37 * v48;	// L67
      ap_int<32> v50 = v41[v46];	// L68
      ap_int<32> v51 = v49 * v50;	// L69
      ap_int<32> v52 = v47 + v51;	// L70
      v43[v45] = v52;	// L71
    }
  }
  for (int v53 = (int)0; v53 < (int)64; v53 += (int)1) {	// L74
    for (int v54 = (int)0; v54 < (int)64; v54 += (int)1) {	// L75
      ap_int<32> v55 = v44[v53];	// L76
      ap_int<32> v56 = v40[v53][v54];	// L77
      ap_int<32> v57 = v38 * v56;	// L78
      ap_int<32> v58 = v41[v54];	// L79
      ap_int<32> v59 = v57 * v58;	// L80
      ap_int<32> v60 = v55 + v59;	// L81
      v44[v53] = v60;	// L82
    }
  }
  for (int v61 = (int)0; v61 < (int)64; v61 += (int)1) {	// L85
    ap_int<32> v62 = v43[v61];	// L86
    ap_int<32> v63 = v44[v61];	// L87
    ap_int<32> v64 = v62 + v63;	// L88
    v42[v61] = v64;	// L89
  }
}

void top_p3(
  ap_int<32> v65[64],
  ap_int<32> v66[64],
  ap_int<32> v67[64],
  ap_int<32> v68[64],
  ap_int<32> v69[64][64]
) {	// L93
  #pragma HLS resource variable=v65 core=ram_t2p_bram

  #pragma HLS resource variable=v66 core=ram_t2p_bram

  #pragma HLS resource variable=v67 core=ram_t2p_bram

  #pragma HLS resource variable=v68 core=ram_t2p_bram

  #pragma HLS resource variable=v69 core=ram_t2p_bram

  ap_int<32> v70[64][64];	// L94
  #pragma HLS resource variable=v70 core=ram_t2p_bram

  fn_507(v67, v69, v65);	// L95
  transpose_64x64(v69, v70);	// L96
  fn_507(v68, v70, v66);	// L97
}

