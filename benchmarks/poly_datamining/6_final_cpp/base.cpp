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

void d0_polybench_isqrt(
  ap_int<32> v0,
  ap_int<32> *v1
) {	// L64
  ap_int<32> v2[1];	// L69
  v2[0] = (ap_int<32>)0;	// L70
  for (int v3 = 0; v3 < 16; v3 += 1) {	// L71
    #pragma HLS unroll off=true
    ap_int<32> v4 = v2[0];	// L72
    ap_int<32> v5 = v3;	// L73
    ap_int<32> v6 = (ap_int<32>)15 - v5;	// L74
    ap_int<32> v7 = (ap_int<32>)1 << v6;	// L75
    ap_int<32> v8 = v4 | v7;	// L76
    bool v9 = v8 <= (ap_int<32>)46340;	// L77
    ap_int<32> v10;
    if (v9) {	// L78
      ap_int<32> v11 = v8 * v8;	// L79
      bool v12 = v11 <= v0;	// L80
      ap_int<32> v13 = v12 ? v8 : v4;	// L81
      v10 = v13;	// L82
    } else {
      v10 = v4;	// L84
    }
    v2[0] = v10;	// L86
  }
  *v1 = v2[0];	// L88
}

void d0_top(
  ap_int<32> v14,
  ap_int<32> v15[48][48],
  ap_int<32> v16[48][48],
  ap_int<32> v17[48],
  ap_int<32> v18[48]
) {	// L4
  #pragma HLS resource variable=v15 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  #pragma HLS resource variable=v17 core=ram_t2p_bram

  #pragma HLS resource variable=v18 core=ram_t2p_bram

  for (int v19 = 0; v19 < 48; v19 += 1) {	// L8
    #pragma HLS unroll off=true
    for (int v20 = 0; v20 < 48; v20 += 1) {	// L9
      #pragma HLS unroll off=true
      bool v21 = v20 == (int)0;	// L10
      if (v21) {	// L11
        v17[v19] = (ap_int<32>)0;	// L12
      }
      ap_int<32> v22 = v17[v19];	// L14
      ap_int<32> v23 = v15[v20][v19];	// L15
      ap_int<32> v24 = v22 + v23;	// L16
      v17[v19] = v24;	// L17
      ap_int<32> v25 = v24 / v14;	// L18
      int v26 = ((-v20) + 47);	// L19
      bool v27 = v26 == (int)0;	// L20
      if (v27) {	// L21
        v17[v19] = v25;	// L22
      }
    }
  }
  for (int v28 = 0; v28 < 48; v28 += 1) {	// L26
    #pragma HLS unroll off=true
    v18[v28] = (ap_int<32>)0;	// L27
    for (int v29 = 0; v29 < 48; v29 += 1) {	// L28
      #pragma HLS unroll off=true
      ap_int<32> v30 = v15[v29][v28];	// L29
      ap_int<32> v31 = v17[v28];	// L30
      ap_int<32> v32 = v30 - v31;	// L31
      ap_int<32> v33 = v18[v28];	// L32
      ap_int<32> v34 = v32 * v32;	// L33
      ap_int<32> v35 = v33 + v34;	// L34
      v18[v28] = v35;	// L35
    }
    ap_int<32> v36 = v18[v28];	// L37
    ap_int<32> v37 = v36 / v14;	// L38
    v18[v28] = v37;	// L39
    ap_int<32> v38;
    d0_polybench_isqrt(v37, &v38);	// L40
    v18[v28] = v38;	// L41
    bool v39 = v38 <= (ap_int<32>)0;	// L42
    if (v39) {	// L43
      v18[v28] = (ap_int<32>)1;	// L44
    }
  }
  for (int v40 = 0; v40 < 48; v40 += 1) {	// L47
    #pragma HLS unroll off=true
    for (int v41 = 0; v41 < 48; v41 += 1) {	// L48
      #pragma HLS unroll off=true
      ap_int<32> v42;
      d0_polybench_isqrt(v14, &v42);	// L49
      ap_int<32> v43 = v18[v41];	// L50
      ap_int<32> v44 = v42 * v43;	// L51
      bool v45 = v44 == (ap_int<32>)0;	// L52
      ap_int<32> v46 = v45 ? (ap_int<32>)1 : v44;	// L53
      ap_int<32> v47 = v15[v40][v41];	// L54
      ap_int<32> v48 = v17[v41];	// L55
      ap_int<32> v49 = v47 - v48;	// L56
      ap_int<32> v50 = v49 / v46;	// L57
      v15[v40][v41] = v50;	// L58
    }
  }
  v16[47][47] = (ap_int<32>)1;	// L61
}

void d1_top(
  ap_int<32> v51,
  ap_int<32> v52[48][48],
  ap_int<32> v53[48][48],
  ap_int<32> v54[48]
) {	// L91
  #pragma HLS resource variable=v52 core=ram_t2p_bram

  #pragma HLS resource variable=v53 core=ram_t2p_bram

  #pragma HLS resource variable=v54 core=ram_t2p_bram

  for (int v55 = 0; v55 < 48; v55 += 1) {	// L94
    #pragma HLS unroll off=true
    for (int v56 = 0; v56 < 48; v56 += 1) {	// L95
      #pragma HLS unroll off=true
      bool v57 = v56 == (int)0;	// L96
      if (v57) {	// L97
        v54[v55] = (ap_int<32>)0;	// L98
      }
      ap_int<32> v58 = v54[v55];	// L100
      ap_int<32> v59 = v52[v56][v55];	// L101
      ap_int<32> v60 = v58 + v59;	// L102
      v54[v55] = v60;	// L103
      ap_int<32> v61 = v60 / v51;	// L104
      int v62 = ((-v56) + 47);	// L105
      bool v63 = v62 == (int)0;	// L106
      if (v63) {	// L107
        v54[v55] = v61;	// L108
      }
    }
  }
  for (int v64 = 0; v64 < 48; v64 += 1) {	// L112
    #pragma HLS unroll off=true
    for (int v65 = 0; v65 < 48; v65 += 1) {	// L113
      #pragma HLS unroll off=true
      ap_int<32> v66 = v52[v64][v65];	// L114
      ap_int<32> v67 = v54[v65];	// L115
      ap_int<32> v68 = v66 - v67;	// L116
      v52[v64][v65] = v68;	// L117
    }
  }
  for (int v69 = 0; v69 < 48; v69 += 1) {	// L120
    #pragma HLS unroll off=true
    for (int v70 = 0; v70 < 48; v70 += 1) {	// L121
      #pragma HLS unroll off=true
      for (int v71 = 0; v71 < 48; v71 += 1) {	// L122
        #pragma HLS unroll off=true
        int v72 = (v70 - v69);	// L123
        bool v73 = v72 >= (int)0;	// L124
        if (v73) {	// L125
          bool v74 = v71 == (int)0;	// L126
          if (v74) {	// L127
            v53[v69][v70] = (ap_int<32>)0;	// L128
          }
          ap_int<32> v75 = v53[v69][v70];	// L130
          ap_int<32> v76 = v52[v71][v69];	// L131
          ap_int<32> v77 = v52[v71][v70];	// L132
          ap_int<32> v78 = v76 * v77;	// L133
          ap_int<32> v79 = v75 + v78;	// L134
          v53[v69][v70] = v79;	// L135
          int v80 = ((-v71) + 47);	// L136
          bool v81 = v80 == (int)0;	// L137
          if (v81) {	// L138
            v53[v70][v69] = v79;	// L139
          }
        }
      }
    }
  }
}

/// This is top function.
void top(
  ap_int<32> v82,
  ap_int<32> v83[48][48],
  ap_int<32> v84[48][48],
  ap_int<32> v85[48],
  ap_int<32> v86[48],
  ap_int<32> v87,
  ap_int<32> v88[48][48],
  ap_int<32> v89[48][48],
  ap_int<32> v90[48]
) {	// L147
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v82 bundle=ctrl
  #pragma HLS interface s_axilite port=v87 bundle=ctrl
  #pragma HLS resource variable=v83 core=ram_t2p_bram

  #pragma HLS resource variable=v84 core=ram_t2p_bram

  #pragma HLS resource variable=v85 core=ram_t2p_bram

  #pragma HLS resource variable=v86 core=ram_t2p_bram

  #pragma HLS resource variable=v88 core=ram_t2p_bram

  #pragma HLS resource variable=v89 core=ram_t2p_bram

  #pragma HLS resource variable=v90 core=ram_t2p_bram

  d0_top(v82, v83, v84, v85, v86);	// L148
  d1_top(v87, v88, v89, v90);	// L149
}

