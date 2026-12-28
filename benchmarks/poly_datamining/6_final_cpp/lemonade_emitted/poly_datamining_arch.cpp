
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
  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  for (int v3 = (int)0; v3 < (int)48; v3 += (int)1) {	// L8
    for (int v4 = (int)0; v4 < (int)48; v4 += (int)1) {	// L9
      bool v5 = v4 == (int)0;	// L10
      if (v5) {	// L11
        v2[v3] = (ap_int<32>)0;	// L12
      }
      ap_int<32> v6 = v2[v3];	// L14
      ap_int<32> v7 = v1[v4][v3];	// L15
      ap_int<32> v8 = v6 + v7;	// L16
      v2[v3] = v8;	// L17
      int v9 = (int)0 - v4;	// L18
      ap_int<32> v10 = v9;	// L19
      ap_int<32> v11 = v10 + (ap_int<32>)47;	// L20
      bool v12 = v11 == (ap_int<32>)0;	// L21
      if (v12) {	// L22
        ap_int<32> v13 = v2[v3];	// L23
        ap_int<32> v14 = v13 / v0;	// L24
        v2[v3] = v14;	// L25
      }
    }
  }
}

void fn_1(
  ap_int<32> v15,
  ap_int<32> *v16
) {	// L31
  *v16 = v15 + (ap_int<32>)1;	// L33
}

void fn_1_v1(
  ap_int<32> v17,
  ap_int<32> *v18
) {	// L36
  *v18 = v17 + (ap_int<32>)1;	// L38
}

void top_p0(
  ap_int<32> v19,
  ap_int<32> v20[48][48],
  ap_int<32> v21[48][48],
  ap_int<32> v22[48],
  ap_int<32> v23[48]
) {	// L41
  #pragma HLS resource variable=v20 core=ram_t2p_bram

  #pragma HLS resource variable=v21 core=ram_t2p_bram

  #pragma HLS resource variable=v22 core=ram_t2p_bram

  #pragma HLS resource variable=v23 core=ram_t2p_bram

  fn_138(v19, v20, v22);	// L48
  for (int v24 = (int)0; v24 < (int)48; v24 += (int)1) {	// L49
    v23[v24] = (ap_int<32>)0;	// L50
    for (int v25 = (int)0; v25 < (int)48; v25 += (int)1) {	// L51
      ap_int<32> v26 = v23[v24];	// L52
      ap_int<32> v27 = v20[v25][v24];	// L53
      ap_int<32> v28 = v22[v24];	// L54
      ap_int<32> v29 = v27 - v28;	// L55
      ap_int<32> v30 = v29 * v29;	// L56
      ap_int<32> v31 = v26 + v30;	// L57
      v23[v24] = v31;	// L58
    }
    ap_int<32> v32 = v23[v24];	// L60
    ap_int<32> v33 = v32 / v19;	// L61
    v23[v24] = v33;	// L62
    ap_int<32> v34 = v23[v24];	// L63
    ap_int<32> v35;
    fn_1(v34, &v35);	// L64
    v23[v24] = v35;	// L65
    ap_int<32> v36 = v23[v24];	// L66
    bool v37 = v36 <= (ap_int<32>)0;	// L67
    if (v37) {	// L68
      v23[v24] = (ap_int<32>)1;	// L69
    }
  }
  for (int v38 = (int)0; v38 < (int)48; v38 += (int)1) {	// L72
    for (int v39 = (int)0; v39 < (int)48; v39 += (int)1) {	// L73
      ap_int<32> v40 = v20[v38][v39];	// L74
      ap_int<32> v41 = v22[v39];	// L75
      ap_int<32> v42 = v40 - v41;	// L76
      ap_int<32> v43;
      fn_1_v1(v19, &v43);	// L77
      ap_int<32> v44 = v23[v39];	// L78
      ap_int<32> v45 = v43 * v44;	// L79
      bool v46 = v45 == (ap_int<32>)0;	// L80
      ap_int<32> v47;
      fn_1_v1(v19, &v47);	// L81
      ap_int<32> v48 = v23[v39];	// L82
      ap_int<32> v49 = v47 * v48;	// L83
      ap_int<32> v50 = v46 ? (ap_int<32>)1 : v49;	// L84
      ap_int<32> v51 = v42 / v50;	// L85
      v20[v38][v39] = v51;	// L86
    }
  }
  v21[(int)47][(int)47] = (ap_int<32>)1;	// L89
}

void top_p1(
  ap_int<32> v52,
  ap_int<32> v53[48][48],
  ap_int<32> v54[48][48],
  ap_int<32> v55[48]
) {	// L92
  #pragma HLS resource variable=v53 core=ram_t2p_bram

  #pragma HLS resource variable=v54 core=ram_t2p_bram

  #pragma HLS resource variable=v55 core=ram_t2p_bram

  fn_138(v52, v53, v55);	// L98
  for (int v56 = (int)0; v56 < (int)48; v56 += (int)1) {	// L99
    for (int v57 = (int)0; v57 < (int)48; v57 += (int)1) {	// L100
      ap_int<32> v58 = v53[v56][v57];	// L101
      ap_int<32> v59 = v55[v57];	// L102
      ap_int<32> v60 = v58 - v59;	// L103
      v53[v56][v57] = v60;	// L104
    }
  }
  for (int v61 = (int)0; v61 < (int)48; v61 += (int)1) {	// L107
    for (int v62 = (int)0; v62 < (int)48; v62 += (int)1) {	// L108
      for (int v63 = (int)0; v63 < (int)48; v63 += (int)1) {	// L109
        int v64 = (int)0 - v61;	// L110
        int v65 = v64 + v62;	// L111
        bool v66 = v65 >= (int)0;	// L112
        if (v66) {	// L113
          bool v67 = v63 == (int)0;	// L114
          if (v67) {	// L115
            v54[v61][v62] = (ap_int<32>)0;	// L116
          }
          ap_int<32> v68 = v54[v61][v62];	// L118
          ap_int<32> v69 = v53[v63][v61];	// L119
          ap_int<32> v70 = v53[v63][v62];	// L120
          ap_int<32> v71 = v69 * v70;	// L121
          ap_int<32> v72 = v68 + v71;	// L122
          v54[v61][v62] = v72;	// L123
          int v73 = (int)0 - v63;	// L124
          ap_int<32> v74 = v73;	// L125
          ap_int<32> v75 = v74 + (ap_int<32>)47;	// L126
          bool v76 = v75 == (ap_int<32>)0;	// L127
          if (v76) {	// L128
            ap_int<32> v77 = v54[v61][v62];	// L129
            v54[v62][v61] = v77;	// L130
          }
        }
      }
    }
  }
}

