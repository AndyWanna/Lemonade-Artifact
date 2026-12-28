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

void fn_507(
  ap_int<32> v0[64],
  ap_int<32> v1[64][64],
  ap_int<32> v2[64]
) {	// L2
  #pragma HLS inline off
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  for (int v3 = 0; v3 < 64; v3 += 1) {	// L3
    #pragma HLS unroll off=true
    for (int v4 = 0; v4 < 64; v4 += 1) {	// L4
      #pragma HLS unroll off=true
      ap_int<32> v5 = v2[v3];	// L5
      ap_int<32> v6 = v1[v3][v4];	// L6
      ap_int<32> v7 = v0[v4];	// L7
      ap_int<32> v8 = v6 * v7;	// L8
      ap_int<32> v9 = v5 + v8;	// L9
      v2[v3] = v9;	// L10
    }
  }
}

void transpose_64x64(
  ap_int<32> v10[64][64],
  ap_int<32> v11[64][64]
) {	// L15
  #pragma HLS inline off
  #pragma HLS resource variable=v10 core=ram_t2p_bram

  #pragma HLS resource variable=v11 core=ram_t2p_bram

  for (int v12 = 0; v12 < 64; v12 += 1) {	// L16
    #pragma HLS unroll off=true
    for (int v13 = 0; v13 < 64; v13 += 1) {	// L17
      #pragma HLS unroll off=true
      ap_int<32> v14 = v10[v12][v13];	// L18
      v11[v13][v12] = v14;	// L19
    }
  }
}

void top_p0(
  ap_int<32> v15[64][64],
  ap_int<32> v16[64],
  ap_int<32> v17[64],
  ap_int<32> v18[64],
  ap_int<32> v19[64][64]
) {	// L24
  #pragma HLS resource variable=v15 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  #pragma HLS resource variable=v17 core=ram_t2p_bram

  #pragma HLS resource variable=v18 core=ram_t2p_bram

  #pragma HLS resource variable=v19 core=ram_t2p_bram

  fn_507(v16, v15, v18);	// L25
  transpose_64x64(v15, v19);	// L26
  fn_507(v18, v19, v17);	// L27
}

void top_p1(
  ap_int<32> v20[64][64],
  ap_int<32> v21[64],
  ap_int<32> v22[64],
  ap_int<32> v23[64],
  ap_int<32> v24[64]
) {	// L30
  #pragma HLS resource variable=v20 core=ram_t2p_bram

  #pragma HLS resource variable=v21 core=ram_t2p_bram

  #pragma HLS resource variable=v22 core=ram_t2p_bram

  #pragma HLS resource variable=v23 core=ram_t2p_bram

  #pragma HLS resource variable=v24 core=ram_t2p_bram

  for (int v25 = 0; v25 < 64; v25 += 1) {	// L31
    #pragma HLS unroll off=true
    for (int v26 = 0; v26 < 64; v26 += 1) {	// L32
      #pragma HLS unroll off=true
      ap_int<32> v27 = v21[v26];	// L33
      ap_int<32> v28 = v24[v25];	// L34
      ap_int<32> v29 = v20[v25][v26];	// L35
      ap_int<32> v30 = v28 * v29;	// L36
      ap_int<32> v31 = v27 + v30;	// L37
      v21[v26] = v31;	// L38
      ap_int<32> v32 = v22[v25];	// L39
      ap_int<32> v33 = v23[v26];	// L40
      ap_int<32> v34 = v29 * v33;	// L41
      ap_int<32> v35 = v32 + v34;	// L42
      v22[v25] = v35;	// L43
    }
  }
}

void top_p2(
  ap_int<32> v36,
  ap_int<32> v37,
  ap_int<32> v38[64][64],
  ap_int<32> v39[64][64],
  ap_int<32> v40[64],
  ap_int<32> v41[64],
  ap_int<32> v42[64],
  ap_int<32> v43[64]
) {	// L48
  #pragma HLS resource variable=v38 core=ram_t2p_bram

  #pragma HLS resource variable=v39 core=ram_t2p_bram

  #pragma HLS resource variable=v40 core=ram_t2p_bram

  #pragma HLS resource variable=v41 core=ram_t2p_bram

  #pragma HLS resource variable=v42 core=ram_t2p_bram

  #pragma HLS resource variable=v43 core=ram_t2p_bram

  for (int v44 = 0; v44 < 64; v44 += 1) {	// L49
    #pragma HLS unroll off=true
    for (int v45 = 0; v45 < 64; v45 += 1) {	// L50
      #pragma HLS unroll off=true
      ap_int<32> v46 = v42[v44];	// L51
      ap_int<32> v47 = v38[v44][v45];	// L52
      ap_int<32> v48 = v36 * v47;	// L53
      ap_int<32> v49 = v40[v45];	// L54
      ap_int<32> v50 = v48 * v49;	// L55
      ap_int<32> v51 = v46 + v50;	// L56
      v42[v44] = v51;	// L57
    }
  }
  for (int v52 = 0; v52 < 64; v52 += 1) {	// L60
    #pragma HLS unroll off=true
    for (int v53 = 0; v53 < 64; v53 += 1) {	// L61
      #pragma HLS unroll off=true
      ap_int<32> v54 = v43[v52];	// L62
      ap_int<32> v55 = v39[v52][v53];	// L63
      ap_int<32> v56 = v37 * v55;	// L64
      ap_int<32> v57 = v40[v53];	// L65
      ap_int<32> v58 = v56 * v57;	// L66
      ap_int<32> v59 = v54 + v58;	// L67
      v43[v52] = v59;	// L68
    }
  }
  for (int v60 = 0; v60 < 64; v60 += 1) {	// L71
    #pragma HLS unroll off=true
    ap_int<32> v61 = v42[v60];	// L72
    ap_int<32> v62 = v43[v60];	// L73
    ap_int<32> v63 = v61 + v62;	// L74
    v41[v60] = v63;	// L75
  }
}

void top_p3(
  ap_int<32> v64[64],
  ap_int<32> v65[64],
  ap_int<32> v66[64],
  ap_int<32> v67[64],
  ap_int<32> v68[64][64],
  ap_int<32> v69[64][64]
) {	// L79
  #pragma HLS resource variable=v64 core=ram_t2p_bram

  #pragma HLS resource variable=v65 core=ram_t2p_bram

  #pragma HLS resource variable=v66 core=ram_t2p_bram

  #pragma HLS resource variable=v67 core=ram_t2p_bram

  #pragma HLS resource variable=v68 core=ram_t2p_bram

  #pragma HLS resource variable=v69 core=ram_t2p_bram

  fn_507(v66, v68, v64);	// L80
  transpose_64x64(v68, v69);	// L81
  fn_507(v67, v69, v65);	// L82
}

/// This is top function.
void top(
  ap_int<32> v70[64][64],
  ap_int<32> v71[64],
  ap_int<32> v72[64],
  ap_int<32> v73[64],
  ap_int<32> v74[64][64],
  ap_int<32> v75[64],
  ap_int<32> v76[64],
  ap_int<32> v77[64],
  ap_int<32> v78[64],
  ap_int<32> v79,
  ap_int<32> v80,
  ap_int<32> v81[64][64],
  ap_int<32> v82[64][64],
  ap_int<32> v83[64],
  ap_int<32> v84[64],
  ap_int<32> v85[64],
  ap_int<32> v86[64],
  ap_int<32> v87[64],
  ap_int<32> v88[64],
  ap_int<32> v89[64],
  ap_int<32> v90[64],
  ap_int<32> v91[64][64],
  ap_int<32> v92[64][64],
  ap_int<32> v93[64][64]
) {	// L85
#pragma HLS allocation function instances = fn_507 limit = 1
#pragma HLS allocation function instances = transpose_64x64 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v79 bundle=ctrl
  #pragma HLS interface s_axilite port=v80 bundle=ctrl
  #pragma HLS resource variable=v70 core=ram_t2p_bram

  #pragma HLS resource variable=v71 core=ram_t2p_bram

  #pragma HLS resource variable=v72 core=ram_t2p_bram

  #pragma HLS resource variable=v73 core=ram_t2p_bram

  #pragma HLS resource variable=v74 core=ram_t2p_bram

  #pragma HLS resource variable=v75 core=ram_t2p_bram

  #pragma HLS resource variable=v76 core=ram_t2p_bram

  #pragma HLS resource variable=v77 core=ram_t2p_bram

  #pragma HLS resource variable=v78 core=ram_t2p_bram

  #pragma HLS resource variable=v81 core=ram_t2p_bram

  #pragma HLS resource variable=v82 core=ram_t2p_bram

  #pragma HLS resource variable=v83 core=ram_t2p_bram

  #pragma HLS resource variable=v84 core=ram_t2p_bram

  #pragma HLS resource variable=v85 core=ram_t2p_bram

  #pragma HLS resource variable=v86 core=ram_t2p_bram

  #pragma HLS resource variable=v87 core=ram_t2p_bram

  #pragma HLS resource variable=v88 core=ram_t2p_bram

  #pragma HLS resource variable=v89 core=ram_t2p_bram

  #pragma HLS resource variable=v90 core=ram_t2p_bram

  #pragma HLS resource variable=v91 core=ram_t2p_bram

  #pragma HLS resource variable=v92 core=ram_t2p_bram

  #pragma HLS resource variable=v93 core=ram_t2p_bram

  top_p0(v70, v71, v72, v73, v92);	// L86
  top_p1(v74, v75, v76, v77, v78);	// L87
  top_p2(v79, v80, v81, v82, v83, v84, v85, v86);	// L88
  top_p3(v87, v88, v89, v90, v91, v93);	// L89
}

