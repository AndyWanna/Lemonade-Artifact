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

void fn_255(
  ap_int<32> v0[64][64],
  ap_int<32> v1[64][64],
  ap_int<32> v2[64][64]
) {	// L2
  #pragma HLS inline off
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  for (int v3 = 0; v3 < 64; v3 += 1) {	// L5
    #pragma HLS unroll off=true
    for (int v4 = 0; v4 < 64; v4 += 1) {	// L6
      #pragma HLS unroll off=true
      for (int v5 = 0; v5 < 64; v5 += 1) {	// L7
        #pragma HLS unroll off=true
        bool v6 = v5 == (int)0;	// L8
        if (v6) {	// L9
          v2[v3][v4] = (ap_int<32>)0;	// L10
        }
        ap_int<32> v7 = v2[v3][v4];	// L12
        ap_int<32> v8 = v1[v3][v5];	// L13
        ap_int<32> v9 = v0[v5][v4];	// L14
        ap_int<32> v10 = v8 * v9;	// L15
        ap_int<32> v11 = v7 + v10;	// L16
        v2[v3][v4] = v11;	// L17
      }
    }
  }
}

void top_p0(
  ap_int<32> v12,
  ap_int<32> v13,
  ap_int<32> v14[64][64],
  ap_int<32> v15[64][64],
  ap_int<32> v16[64][64],
  ap_int<32> v17[64][64],
  ap_int<32> v18[64][64]
) {	// L23
  #pragma HLS resource variable=v14 core=ram_t2p_bram

  #pragma HLS resource variable=v15 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  #pragma HLS resource variable=v17 core=ram_t2p_bram

  #pragma HLS resource variable=v18 core=ram_t2p_bram

  for (int v19 = 0; v19 < 64; v19 += 1) {	// L26
    #pragma HLS unroll off=true
    for (int v20 = 0; v20 < 64; v20 += 1) {	// L27
      #pragma HLS unroll off=true
      for (int v21 = 0; v21 < 64; v21 += 1) {	// L28
        #pragma HLS unroll off=true
        bool v22 = v21 == (int)0;	// L29
        if (v22) {	// L30
          v14[v19][v20] = (ap_int<32>)0;	// L31
        }
        ap_int<32> v23 = v14[v19][v20];	// L33
        ap_int<32> v24 = v15[v19][v21];	// L34
        ap_int<32> v25 = v12 * v24;	// L35
        ap_int<32> v26 = v16[v21][v20];	// L36
        ap_int<32> v27 = v25 * v26;	// L37
        ap_int<32> v28 = v23 + v27;	// L38
        v14[v19][v20] = v28;	// L39
      }
    }
  }
  for (int v29 = 0; v29 < 64; v29 += 1) {	// L43
    #pragma HLS unroll off=true
    for (int v30 = 0; v30 < 64; v30 += 1) {	// L44
      #pragma HLS unroll off=true
      for (int v31 = 0; v31 < 64; v31 += 1) {	// L45
        #pragma HLS unroll off=true
        bool v32 = v31 == (int)0;	// L46
        if (v32) {	// L47
          ap_int<32> v33 = v18[v29][v30];	// L48
          ap_int<32> v34 = v33 * v13;	// L49
          v18[v29][v30] = v34;	// L50
        }
        ap_int<32> v35 = v18[v29][v30];	// L52
        ap_int<32> v36 = v14[v29][v31];	// L53
        ap_int<32> v37 = v17[v31][v30];	// L54
        ap_int<32> v38 = v36 * v37;	// L55
        ap_int<32> v39 = v35 + v38;	// L56
        v18[v29][v30] = v39;	// L57
      }
    }
  }
}

void top_p1(
  ap_int<32> v40[64][64],
  ap_int<32> v41[64][64],
  ap_int<32> v42[64][64],
  ap_int<32> v43[64][64],
  ap_int<32> v44[64][64],
  ap_int<32> v45[64][64],
  ap_int<32> v46[64][64]
) {	// L63
  #pragma HLS resource variable=v40 core=ram_t2p_bram

  #pragma HLS resource variable=v41 core=ram_t2p_bram

  #pragma HLS resource variable=v42 core=ram_t2p_bram

  #pragma HLS resource variable=v43 core=ram_t2p_bram

  #pragma HLS resource variable=v44 core=ram_t2p_bram

  #pragma HLS resource variable=v45 core=ram_t2p_bram

  #pragma HLS resource variable=v46 core=ram_t2p_bram

  fn_255(v42, v41, v40);	// L64
  fn_255(v45, v44, v43);	// L65
  fn_255(v43, v40, v46);	// L66
}

void top_p2(
  ap_int<32> v47,
  ap_int<32> v48,
  ap_int<32> v49[64][64],
  ap_int<32> v50[64][64],
  ap_int<32> v51[64][64]
) {	// L69
  #pragma HLS resource variable=v49 core=ram_t2p_bram

  #pragma HLS resource variable=v50 core=ram_t2p_bram

  #pragma HLS resource variable=v51 core=ram_t2p_bram

  for (int v52 = 0; v52 < 64; v52 += 1) {	// L71
    #pragma HLS unroll off=true
    for (int v53 = 0; v53 < 64; v53 += 1) {	// L72
      #pragma HLS unroll off=true
      for (int v54 = 0; v54 < 64; v54 += 1) {	// L73
        #pragma HLS unroll off=true
        bool v55 = v54 == (int)0;	// L74
        if (v55) {	// L75
          ap_int<32> v56 = v49[v52][v53];	// L76
          ap_int<32> v57 = v56 * v48;	// L77
          v49[v52][v53] = v57;	// L78
        }
        ap_int<32> v58 = v49[v52][v53];	// L80
        ap_int<32> v59 = v50[v52][v54];	// L81
        ap_int<32> v60 = v47 * v59;	// L82
        ap_int<32> v61 = v51[v54][v53];	// L83
        ap_int<32> v62 = v60 * v61;	// L84
        ap_int<32> v63 = v58 + v62;	// L85
        v49[v52][v53] = v63;	// L86
      }
    }
  }
}

/// This is top function.
void top(
  ap_int<32> v64,
  ap_int<32> v65,
  ap_int<32> v66[64][64],
  ap_int<32> v67[64][64],
  ap_int<32> v68[64][64],
  ap_int<32> v69[64][64],
  ap_int<32> v70[64][64],
  ap_int<32> v71[64][64],
  ap_int<32> v72[64][64],
  ap_int<32> v73[64][64],
  ap_int<32> v74[64][64],
  ap_int<32> v75[64][64],
  ap_int<32> v76[64][64],
  ap_int<32> v77[64][64],
  ap_int<32> v78,
  ap_int<32> v79,
  ap_int<32> v80[64][64],
  ap_int<32> v81[64][64],
  ap_int<32> v82[64][64]
) {	// L92
#pragma HLS allocation function instances = fn_255 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v64 bundle=ctrl
  #pragma HLS interface s_axilite port=v65 bundle=ctrl
  #pragma HLS interface s_axilite port=v78 bundle=ctrl
  #pragma HLS interface s_axilite port=v79 bundle=ctrl
  #pragma HLS resource variable=v66 core=ram_t2p_bram

  #pragma HLS resource variable=v67 core=ram_t2p_bram

  #pragma HLS resource variable=v68 core=ram_t2p_bram

  #pragma HLS resource variable=v69 core=ram_t2p_bram

  #pragma HLS resource variable=v70 core=ram_t2p_bram

  #pragma HLS resource variable=v71 core=ram_t2p_bram

  #pragma HLS resource variable=v72 core=ram_t2p_bram

  #pragma HLS resource variable=v73 core=ram_t2p_bram

  #pragma HLS resource variable=v74 core=ram_t2p_bram

  #pragma HLS resource variable=v75 core=ram_t2p_bram

  #pragma HLS resource variable=v76 core=ram_t2p_bram

  #pragma HLS resource variable=v77 core=ram_t2p_bram

  #pragma HLS resource variable=v80 core=ram_t2p_bram

  #pragma HLS resource variable=v81 core=ram_t2p_bram

  #pragma HLS resource variable=v82 core=ram_t2p_bram

  top_p0(v64, v65, v66, v67, v68, v69, v70);	// L93
  top_p1(v71, v72, v73, v74, v75, v76, v77);	// L94
  top_p2(v78, v79, v80, v81, v82);	// L95
}

