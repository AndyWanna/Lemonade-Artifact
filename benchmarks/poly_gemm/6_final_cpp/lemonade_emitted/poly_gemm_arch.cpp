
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
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  for (int v3 = (int)0; v3 < (int)64; v3 += (int)1) {	// L7
    for (int v4 = (int)0; v4 < (int)64; v4 += (int)1) {	// L8
      for (int v5 = (int)0; v5 < (int)64; v5 += (int)1) {	// L9
        bool v6 = v5 == (int)0;	// L10
        if (v6) {	// L11
          v2[v3][v4] = (ap_int<32>)0;	// L12
        }
        ap_int<32> v7 = v2[v3][v4];	// L14
        ap_int<32> v8 = v1[v3][v5];	// L15
        ap_int<32> v9 = v0[v5][v4];	// L16
        ap_int<32> v10 = v8 * v9;	// L17
        ap_int<32> v11 = v7 + v10;	// L18
        v2[v3][v4] = v11;	// L19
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
) {	// L25
  #pragma HLS resource variable=v14 core=ram_t2p_bram

  #pragma HLS resource variable=v15 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  #pragma HLS resource variable=v17 core=ram_t2p_bram

  #pragma HLS resource variable=v18 core=ram_t2p_bram

  for (int v19 = (int)0; v19 < (int)64; v19 += (int)1) {	// L30
    for (int v20 = (int)0; v20 < (int)64; v20 += (int)1) {	// L31
      for (int v21 = (int)0; v21 < (int)64; v21 += (int)1) {	// L32
        bool v22 = v21 == (int)0;	// L33
        if (v22) {	// L34
          v14[v19][v20] = (ap_int<32>)0;	// L35
        }
        ap_int<32> v23 = v14[v19][v20];	// L37
        ap_int<32> v24 = v15[v19][v21];	// L38
        ap_int<32> v25 = v12 * v24;	// L39
        ap_int<32> v26 = v16[v21][v20];	// L40
        ap_int<32> v27 = v25 * v26;	// L41
        ap_int<32> v28 = v23 + v27;	// L42
        v14[v19][v20] = v28;	// L43
      }
    }
  }
  for (int v29 = (int)0; v29 < (int)64; v29 += (int)1) {	// L47
    for (int v30 = (int)0; v30 < (int)64; v30 += (int)1) {	// L48
      for (int v31 = (int)0; v31 < (int)64; v31 += (int)1) {	// L49
        bool v32 = v31 == (int)0;	// L50
        if (v32) {	// L51
          ap_int<32> v33 = v18[v29][v30];	// L52
          ap_int<32> v34 = v33 * v13;	// L53
          v18[v29][v30] = v34;	// L54
        }
        ap_int<32> v35 = v18[v29][v30];	// L56
        ap_int<32> v36 = v14[v29][v31];	// L57
        ap_int<32> v37 = v17[v31][v30];	// L58
        ap_int<32> v38 = v36 * v37;	// L59
        ap_int<32> v39 = v35 + v38;	// L60
        v18[v29][v30] = v39;	// L61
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
) {	// L67
  #pragma HLS resource variable=v40 core=ram_t2p_bram

  #pragma HLS resource variable=v41 core=ram_t2p_bram

  #pragma HLS resource variable=v42 core=ram_t2p_bram

  #pragma HLS resource variable=v43 core=ram_t2p_bram

  #pragma HLS resource variable=v44 core=ram_t2p_bram

  #pragma HLS resource variable=v45 core=ram_t2p_bram

  #pragma HLS resource variable=v46 core=ram_t2p_bram

  fn_255(v44, v45, v46);	// L68
  fn_255(v41, v42, v43);	// L69
  fn_255(v43, v46, v40);	// L70
}

void top_p2(
  ap_int<32> v47,
  ap_int<32> v48,
  ap_int<32> v49[64][64],
  ap_int<32> v50[64][64],
  ap_int<32> v51[64][64]
) {	// L73
  #pragma HLS resource variable=v49 core=ram_t2p_bram

  #pragma HLS resource variable=v50 core=ram_t2p_bram

  #pragma HLS resource variable=v51 core=ram_t2p_bram

  for (int v52 = (int)0; v52 < (int)64; v52 += (int)1) {	// L77
    for (int v53 = (int)0; v53 < (int)64; v53 += (int)1) {	// L78
      for (int v54 = (int)0; v54 < (int)64; v54 += (int)1) {	// L79
        bool v55 = v54 == (int)0;	// L80
        if (v55) {	// L81
          ap_int<32> v56 = v49[v52][v53];	// L82
          ap_int<32> v57 = v56 * v48;	// L83
          v49[v52][v53] = v57;	// L84
        }
        ap_int<32> v58 = v49[v52][v53];	// L86
        ap_int<32> v59 = v50[v52][v54];	// L87
        ap_int<32> v60 = v47 * v59;	// L88
        ap_int<32> v61 = v51[v54][v53];	// L89
        ap_int<32> v62 = v60 * v61;	// L90
        ap_int<32> v63 = v58 + v62;	// L91
        v49[v52][v53] = v63;	// L92
      }
    }
  }
}

