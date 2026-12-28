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

void fn_138(
  ap_int<32> v0,
  ap_int<32> v1[48][48],
  ap_int<32> v2[48]
) {	// L2
  #pragma HLS inline off
  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  for (int v3 = 0; v3 < 48; v3 += 1) {	// L6
    #pragma HLS unroll off=true
    for (int v4 = 0; v4 < 48; v4 += 1) {	// L7
      #pragma HLS unroll off=true
      bool v5 = v4 == (int)0;	// L8
      if (v5) {	// L9
        v2[v3] = (ap_int<32>)0;	// L10
      }
      ap_int<32> v6 = v2[v3];	// L12
      ap_int<32> v7 = v1[v4][v3];	// L13
      ap_int<32> v8 = v6 + v7;	// L14
      v2[v3] = v8;	// L15
      int v9 = (int)0 - v4;	// L16
      ap_int<32> v10 = v9;	// L17
      ap_int<32> v11 = v10 + (ap_int<32>)47;	// L18
      bool v12 = v11 == (ap_int<32>)0;	// L19
      if (v12) {	// L20
        ap_int<32> v13 = v8 / v0;	// L21
        v2[v3] = v13;	// L22
      }
    }
  }
}

void fn_1(
  ap_int<32> v14,
  ap_int<32> *v15
) {	// L28
  #pragma HLS inline off
  ap_int<32> v16[1];	// L33
  v16[0] = (ap_int<32>)0;	// L34
  for (int v17 = 0; v17 < 16; v17 += 1) {	// L35
    #pragma HLS unroll off=true
    ap_int<32> v18 = v16[0];	// L36
    ap_int<32> v19 = v17;	// L37
    ap_int<32> v20 = (ap_int<32>)15 - v19;	// L38
    ap_int<32> v21 = (ap_int<32>)1 << v20;	// L39
    ap_int<32> v22 = v18 | v21;	// L40
    bool v23 = v22 <= (ap_int<32>)46340;	// L41
    ap_int<32> v24;
    if (v23) {	// L42
      ap_int<32> v25 = v22 * v22;	// L43
      bool v26 = v25 <= v14;	// L44
      ap_int<32> v27 = v26 ? v22 : v18;	// L45
      v24 = v27;	// L46
    } else {
      v24 = v18;	// L48
    }
    v16[0] = v24;	// L50
  }
  *v15 = v16[0];	// L52
}

void top_p0(
  ap_int<32> v28,
  ap_int<32> v29[48][48],
  ap_int<32> v30[48][48],
  ap_int<32> v31[48],
  ap_int<32> v32[48]
) {	// L55
  #pragma HLS resource variable=v29 core=ram_t2p_bram

  #pragma HLS resource variable=v30 core=ram_t2p_bram

  #pragma HLS resource variable=v31 core=ram_t2p_bram

  #pragma HLS resource variable=v32 core=ram_t2p_bram

  fn_138(v28, v29, v31);	// L58
  for (int v33 = 0; v33 < 48; v33 += 1) {	// L59
    #pragma HLS unroll off=true
    v32[v33] = (ap_int<32>)0;	// L60
    for (int v34 = 0; v34 < 48; v34 += 1) {	// L61
      #pragma HLS unroll off=true
      ap_int<32> v35 = v32[v33];	// L62
      ap_int<32> v36 = v29[v34][v33];	// L63
      ap_int<32> v37 = v31[v33];	// L64
      ap_int<32> v38 = v36 - v37;	// L65
      ap_int<32> v39 = v38 * v38;	// L66
      ap_int<32> v40 = v35 + v39;	// L67
      v32[v33] = v40;	// L68
    }
    ap_int<32> v41 = v32[v33];	// L70
    ap_int<32> v42 = v41 / v28;	// L71
    v32[v33] = v42;	// L72
    ap_int<32> v43;
    fn_1(v42, &v43);	// L73
    v32[v33] = v43;	// L74
    bool v44 = v43 <= (ap_int<32>)0;	// L75
    if (v44) {	// L76
      v32[v33] = (ap_int<32>)1;	// L77
    }
  }
  for (int v45 = 0; v45 < 48; v45 += 1) {	// L80
    #pragma HLS unroll off=true
    for (int v46 = 0; v46 < 48; v46 += 1) {	// L81
      #pragma HLS unroll off=true
      ap_int<32> v47 = v29[v45][v46];	// L82
      ap_int<32> v48 = v31[v46];	// L83
      ap_int<32> v49 = v47 - v48;	// L84
      ap_int<32> v50;
      fn_1(v28, &v50);	// L85
      ap_int<32> v51 = v32[v46];	// L86
      ap_int<32> v52 = v50 * v51;	// L87
      bool v53 = v52 == (ap_int<32>)0;	// L88
      ap_int<32> v54;
      fn_1(v28, &v54);	// L89
      ap_int<32> v55 = v32[v46];	// L90
      ap_int<32> v56 = v54 * v55;	// L91
      ap_int<32> v57 = v53 ? (ap_int<32>)1 : v56;	// L92
      ap_int<32> v58 = v49 / v57;	// L93
      v29[v45][v46] = v58;	// L94
    }
  }
  v30[47][47] = (ap_int<32>)1;	// L97
}

void top_p1(
  ap_int<32> v59,
  ap_int<32> v60[48][48],
  ap_int<32> v61[48][48],
  ap_int<32> v62[48]
) {	// L100
  #pragma HLS resource variable=v60 core=ram_t2p_bram

  #pragma HLS resource variable=v61 core=ram_t2p_bram

  #pragma HLS resource variable=v62 core=ram_t2p_bram

  fn_138(v59, v60, v62);	// L104
  for (int v63 = 0; v63 < 48; v63 += 1) {	// L105
    #pragma HLS unroll off=true
    for (int v64 = 0; v64 < 48; v64 += 1) {	// L106
      #pragma HLS unroll off=true
      ap_int<32> v65 = v60[v63][v64];	// L107
      ap_int<32> v66 = v62[v64];	// L108
      ap_int<32> v67 = v65 - v66;	// L109
      v60[v63][v64] = v67;	// L110
    }
  }
  for (int v68 = 0; v68 < 48; v68 += 1) {	// L113
    #pragma HLS unroll off=true
    for (int v69 = 0; v69 < 48; v69 += 1) {	// L114
      #pragma HLS unroll off=true
      for (int v70 = 0; v70 < 48; v70 += 1) {	// L115
        #pragma HLS unroll off=true
        int v71 = (int)0 - v68;	// L116
        int v72 = v71 + v69;	// L117
        bool v73 = v72 >= (int)0;	// L118
        if (v73) {	// L119
          bool v74 = v70 == (int)0;	// L120
          if (v74) {	// L121
            v61[v68][v69] = (ap_int<32>)0;	// L122
          }
          ap_int<32> v75 = v61[v68][v69];	// L124
          ap_int<32> v76 = v60[v70][v68];	// L125
          ap_int<32> v77 = v60[v70][v69];	// L126
          ap_int<32> v78 = v76 * v77;	// L127
          ap_int<32> v79 = v75 + v78;	// L128
          v61[v68][v69] = v79;	// L129
          int v80 = (int)0 - v70;	// L130
          ap_int<32> v81 = v80;	// L131
          ap_int<32> v82 = v81 + (ap_int<32>)47;	// L132
          bool v83 = v82 == (ap_int<32>)0;	// L133
          if (v83) {	// L134
            ap_int<32> v84 = v61[v68][v69];	// L135
            v61[v69][v68] = v84;	// L136
          }
        }
      }
    }
  }
}

/// This is top function.
void top(
  ap_int<32> v85,
  ap_int<32> v86[48][48],
  ap_int<32> v87[48][48],
  ap_int<32> v88[48],
  ap_int<32> v89[48],
  ap_int<32> v90,
  ap_int<32> v91[48][48],
  ap_int<32> v92[48][48],
  ap_int<32> v93[48]
) {	// L144
#pragma HLS allocation function instances = fn_1 limit = 1
#pragma HLS allocation function instances = fn_138 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v85 bundle=ctrl
  #pragma HLS interface s_axilite port=v90 bundle=ctrl
  #pragma HLS resource variable=v86 core=ram_t2p_bram

  #pragma HLS resource variable=v87 core=ram_t2p_bram

  #pragma HLS resource variable=v88 core=ram_t2p_bram

  #pragma HLS resource variable=v89 core=ram_t2p_bram

  #pragma HLS resource variable=v91 core=ram_t2p_bram

  #pragma HLS resource variable=v92 core=ram_t2p_bram

  #pragma HLS resource variable=v93 core=ram_t2p_bram

  top_p0(v85, v86, v87, v88, v89);	// L145
  top_p1(v90, v91, v92, v93);	// L146
}

