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

void d0_kernel_atax(
  ap_int<32> v0[64][64],
  ap_int<32> v1[64],
  ap_int<32> v2[64],
  ap_int<32> v3[64]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v3 core=ram_t2p_bram

  for (int v4 = 0; v4 < 64; v4 += 1) {	// L3
    #pragma HLS unroll off=true
    for (int v5 = 0; v5 < 64; v5 += 1) {	// L4
      #pragma HLS unroll off=true
      ap_int<32> v6 = v3[v4];	// L5
      ap_int<32> v7 = v0[v4][v5];	// L6
      ap_int<32> v8 = v1[v5];	// L7
      ap_int<32> v9 = v7 * v8;	// L8
      ap_int<32> v10 = v6 + v9;	// L9
      v3[v4] = v10;	// L10
    }
  }
  for (int v11 = 0; v11 < 64; v11 += 1) {	// L13
    #pragma HLS unroll off=true
    for (int v12 = 0; v12 < 64; v12 += 1) {	// L14
      #pragma HLS unroll off=true
      ap_int<32> v13 = v2[v12];	// L15
      ap_int<32> v14 = v0[v11][v12];	// L16
      ap_int<32> v15 = v3[v11];	// L17
      ap_int<32> v16 = v14 * v15;	// L18
      ap_int<32> v17 = v13 + v16;	// L19
      v2[v12] = v17;	// L20
    }
  }
}

void d1_kernel_bicg(
  ap_int<32> v18[64][64],
  ap_int<32> v19[64],
  ap_int<32> v20[64],
  ap_int<32> v21[64],
  ap_int<32> v22[64]
) {	// L25
  #pragma HLS resource variable=v18 core=ram_t2p_bram

  #pragma HLS resource variable=v19 core=ram_t2p_bram

  #pragma HLS resource variable=v20 core=ram_t2p_bram

  #pragma HLS resource variable=v21 core=ram_t2p_bram

  #pragma HLS resource variable=v22 core=ram_t2p_bram

  for (int v23 = 0; v23 < 64; v23 += 1) {	// L26
    #pragma HLS unroll off=true
    for (int v24 = 0; v24 < 64; v24 += 1) {	// L27
      #pragma HLS unroll off=true
      ap_int<32> v25 = v19[v24];	// L28
      ap_int<32> v26 = v22[v23];	// L29
      ap_int<32> v27 = v18[v23][v24];	// L30
      ap_int<32> v28 = v26 * v27;	// L31
      ap_int<32> v29 = v25 + v28;	// L32
      v19[v24] = v29;	// L33
      ap_int<32> v30 = v20[v23];	// L34
      ap_int<32> v31 = v21[v24];	// L35
      ap_int<32> v32 = v27 * v31;	// L36
      ap_int<32> v33 = v30 + v32;	// L37
      v20[v23] = v33;	// L38
    }
  }
}

void d2_kernel_gesummv(
  ap_int<32> v34,
  ap_int<32> v35,
  ap_int<32> v36[64][64],
  ap_int<32> v37[64][64],
  ap_int<32> v38[64],
  ap_int<32> v39[64],
  ap_int<32> v40[64],
  ap_int<32> v41[64]
) {	// L43
  #pragma HLS resource variable=v36 core=ram_t2p_bram

  #pragma HLS resource variable=v37 core=ram_t2p_bram

  #pragma HLS resource variable=v38 core=ram_t2p_bram

  #pragma HLS resource variable=v39 core=ram_t2p_bram

  #pragma HLS resource variable=v40 core=ram_t2p_bram

  #pragma HLS resource variable=v41 core=ram_t2p_bram

  for (int v42 = 0; v42 < 64; v42 += 1) {	// L44
    #pragma HLS unroll off=true
    for (int v43 = 0; v43 < 64; v43 += 1) {	// L45
      #pragma HLS unroll off=true
      ap_int<32> v44 = v40[v42];	// L46
      ap_int<32> v45 = v36[v42][v43];	// L47
      ap_int<32> v46 = v34 * v45;	// L48
      ap_int<32> v47 = v38[v43];	// L49
      ap_int<32> v48 = v46 * v47;	// L50
      ap_int<32> v49 = v44 + v48;	// L51
      v40[v42] = v49;	// L52
    }
  }
  for (int v50 = 0; v50 < 64; v50 += 1) {	// L55
    #pragma HLS unroll off=true
    for (int v51 = 0; v51 < 64; v51 += 1) {	// L56
      #pragma HLS unroll off=true
      ap_int<32> v52 = v41[v50];	// L57
      ap_int<32> v53 = v37[v50][v51];	// L58
      ap_int<32> v54 = v35 * v53;	// L59
      ap_int<32> v55 = v38[v51];	// L60
      ap_int<32> v56 = v54 * v55;	// L61
      ap_int<32> v57 = v52 + v56;	// L62
      v41[v50] = v57;	// L63
    }
  }
  for (int v58 = 0; v58 < 64; v58 += 1) {	// L66
    #pragma HLS unroll off=true
    ap_int<32> v59 = v40[v58];	// L67
    ap_int<32> v60 = v41[v58];	// L68
    ap_int<32> v61 = v59 + v60;	// L69
    v39[v58] = v61;	// L70
  }
}

void d3_kernel_mvt(
  ap_int<32> v62[64],
  ap_int<32> v63[64],
  ap_int<32> v64[64],
  ap_int<32> v65[64],
  ap_int<32> v66[64][64]
) {	// L74
  #pragma HLS resource variable=v62 core=ram_t2p_bram

  #pragma HLS resource variable=v63 core=ram_t2p_bram

  #pragma HLS resource variable=v64 core=ram_t2p_bram

  #pragma HLS resource variable=v65 core=ram_t2p_bram

  #pragma HLS resource variable=v66 core=ram_t2p_bram

  for (int v67 = 0; v67 < 64; v67 += 1) {	// L75
    #pragma HLS unroll off=true
    for (int v68 = 0; v68 < 64; v68 += 1) {	// L76
      #pragma HLS unroll off=true
      ap_int<32> v69 = v62[v67];	// L77
      ap_int<32> v70 = v66[v67][v68];	// L78
      ap_int<32> v71 = v64[v68];	// L79
      ap_int<32> v72 = v70 * v71;	// L80
      ap_int<32> v73 = v69 + v72;	// L81
      v62[v67] = v73;	// L82
    }
  }
  for (int v74 = 0; v74 < 64; v74 += 1) {	// L85
    #pragma HLS unroll off=true
    for (int v75 = 0; v75 < 64; v75 += 1) {	// L86
      #pragma HLS unroll off=true
      ap_int<32> v76 = v63[v74];	// L87
      ap_int<32> v77 = v66[v75][v74];	// L88
      ap_int<32> v78 = v65[v75];	// L89
      ap_int<32> v79 = v77 * v78;	// L90
      ap_int<32> v80 = v76 + v79;	// L91
      v63[v74] = v80;	// L92
    }
  }
}

/// This is top function.
void top(
  ap_int<32> v81[64][64],
  ap_int<32> v82[64],
  ap_int<32> v83[64],
  ap_int<32> v84[64],
  ap_int<32> v85[64][64],
  ap_int<32> v86[64],
  ap_int<32> v87[64],
  ap_int<32> v88[64],
  ap_int<32> v89[64],
  ap_int<32> v90,
  ap_int<32> v91,
  ap_int<32> v92[64][64],
  ap_int<32> v93[64][64],
  ap_int<32> v94[64],
  ap_int<32> v95[64],
  ap_int<32> v96[64],
  ap_int<32> v97[64],
  ap_int<32> v98[64],
  ap_int<32> v99[64],
  ap_int<32> v100[64],
  ap_int<32> v101[64],
  ap_int<32> v102[64][64]
) {	// L97
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v90 bundle=ctrl
  #pragma HLS interface s_axilite port=v91 bundle=ctrl
  #pragma HLS resource variable=v81 core=ram_t2p_bram

  #pragma HLS resource variable=v82 core=ram_t2p_bram

  #pragma HLS resource variable=v83 core=ram_t2p_bram

  #pragma HLS resource variable=v84 core=ram_t2p_bram

  #pragma HLS resource variable=v85 core=ram_t2p_bram

  #pragma HLS resource variable=v86 core=ram_t2p_bram

  #pragma HLS resource variable=v87 core=ram_t2p_bram

  #pragma HLS resource variable=v88 core=ram_t2p_bram

  #pragma HLS resource variable=v89 core=ram_t2p_bram

  #pragma HLS resource variable=v92 core=ram_t2p_bram

  #pragma HLS resource variable=v93 core=ram_t2p_bram

  #pragma HLS resource variable=v94 core=ram_t2p_bram

  #pragma HLS resource variable=v95 core=ram_t2p_bram

  #pragma HLS resource variable=v96 core=ram_t2p_bram

  #pragma HLS resource variable=v97 core=ram_t2p_bram

  #pragma HLS resource variable=v98 core=ram_t2p_bram

  #pragma HLS resource variable=v99 core=ram_t2p_bram

  #pragma HLS resource variable=v100 core=ram_t2p_bram

  #pragma HLS resource variable=v101 core=ram_t2p_bram

  #pragma HLS resource variable=v102 core=ram_t2p_bram

  d0_kernel_atax(v81, v82, v83, v84);	// L98
  d1_kernel_bicg(v85, v86, v87, v88, v89);	// L99
  d2_kernel_gesummv(v90, v91, v92, v93, v94, v95, v96, v97);	// L100
  d3_kernel_mvt(v98, v99, v100, v101, v102);	// L101
}

