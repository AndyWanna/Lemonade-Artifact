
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

void fn_2958(
  ap_int<32> v0[32][32],
  int v1,
  ap_int<32> v2[32][32],
  int v3,
  int v4,
  ap_int<32> v5[32][32]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v5 core=ram_t2p_bram

  for (int v6 = (int)0; v6 < (int)8; v6 += (int)1) {	// L6
    for (int v7 = (int)0; v7 < (int)8; v7 += (int)1) {	// L7
      for (int v8 = (int)0; v8 < (int)8; v8 += (int)1) {	// L8
        int v9 = v4 + v6;	// L9
        int v10 = v3 + v7;	// L10
        ap_int<32> v11 = v5[v9][v10];	// L11
        int v12 = v1 + v8;	// L12
        ap_int<32> v13 = v2[v9][v12];	// L13
        ap_int<32> v14 = v0[v12][v10];	// L14
        ap_int<32> v15 = v13 * v14;	// L15
        ap_int<32> v16 = v11 + v15;	// L16
        v5[v9][v10] = v16;	// L17
      }
    }
  }
}

void fn_2958_v1(
  ap_int<32> v17[32][8],
  int v18,
  ap_int<32> v19[32][32],
  int v20,
  int v21,
  ap_int<32> v22[32][8]
) {	// L23
  #pragma HLS resource variable=v17 core=ram_t2p_bram

  #pragma HLS resource variable=v19 core=ram_t2p_bram

  #pragma HLS resource variable=v22 core=ram_t2p_bram

  for (int v23 = (int)0; v23 < (int)8; v23 += (int)1) {	// L27
    for (int v24 = (int)0; v24 < (int)8; v24 += (int)1) {	// L28
      for (int v25 = (int)0; v25 < (int)8; v25 += (int)1) {	// L29
        int v26 = v21 + v23;	// L30
        int v27 = v20 + v24;	// L31
        ap_int<32> v28 = v22[v26][v27];	// L32
        int v29 = v18 + v25;	// L33
        ap_int<32> v30 = v19[v26][v29];	// L34
        ap_int<32> v31 = v17[v29][v27];	// L35
        ap_int<32> v32 = v30 * v31;	// L36
        ap_int<32> v33 = v28 + v32;	// L37
        v22[v26][v27] = v33;	// L38
      }
    }
  }
}

void fn_2958_v2(
  ap_int<32> v34[8][8],
  int v35,
  ap_int<32> v36[8][8],
  int v37,
  int v38,
  ap_int<32> v39[8][8]
) {	// L44
  #pragma HLS resource variable=v34 core=ram_t2p_bram

  #pragma HLS resource variable=v36 core=ram_t2p_bram

  #pragma HLS resource variable=v39 core=ram_t2p_bram

  for (int v40 = (int)0; v40 < (int)8; v40 += (int)1) {	// L48
    for (int v41 = (int)0; v41 < (int)8; v41 += (int)1) {	// L49
      for (int v42 = (int)0; v42 < (int)8; v42 += (int)1) {	// L50
        int v43 = v38 + v40;	// L51
        int v44 = v37 + v41;	// L52
        ap_int<32> v45 = v39[v43][v44];	// L53
        int v46 = v35 + v42;	// L54
        ap_int<32> v47 = v36[v43][v46];	// L55
        ap_int<32> v48 = v34[v46][v44];	// L56
        ap_int<32> v49 = v47 * v48;	// L57
        ap_int<32> v50 = v45 + v49;	// L58
        v39[v43][v44] = v50;	// L59
      }
    }
  }
}

void top_p0(
  ap_int<32> v51[32][32],
  ap_int<32> v52[32][32],
  ap_int<32> v53[32][8],
  ap_int<32> v54[32][32],
  ap_int<32> v55[32][8],
  ap_int<32> v56[32][32],
  ap_int<32> v57[32][32],
  ap_int<32> v58[32][8],
  ap_int<32> v59[32][32],
  ap_int<32> v60[32][8],
  ap_int<32> v61[8][8],
  ap_int<32> v62[8][8],
  ap_int<32> v63[8][8],
  ap_int<32> v64[8][8],
  ap_int<32> v65[8][8]
) {	// L65
  #pragma HLS resource variable=v51 core=ram_t2p_bram

  #pragma HLS resource variable=v52 core=ram_t2p_bram

  #pragma HLS resource variable=v53 core=ram_t2p_bram

  #pragma HLS resource variable=v54 core=ram_t2p_bram

  #pragma HLS resource variable=v55 core=ram_t2p_bram

  #pragma HLS resource variable=v56 core=ram_t2p_bram

  #pragma HLS resource variable=v57 core=ram_t2p_bram

  #pragma HLS resource variable=v58 core=ram_t2p_bram

  #pragma HLS resource variable=v59 core=ram_t2p_bram

  #pragma HLS resource variable=v60 core=ram_t2p_bram

  #pragma HLS resource variable=v61 core=ram_t2p_bram

  #pragma HLS resource variable=v62 core=ram_t2p_bram

  #pragma HLS resource variable=v63 core=ram_t2p_bram

  #pragma HLS resource variable=v64 core=ram_t2p_bram

  #pragma HLS resource variable=v65 core=ram_t2p_bram

  for (int v66 = (int)0; v66 < (int)32; v66 += (int)8) {	// L75
    for (int v67 = (int)0; v67 < (int)32; v67 += (int)8) {	// L76
      for (int v68 = (int)0; v68 < (int)32; v68 += (int)8) {	// L77
        fn_2958(v52, v68, v51, v67, v66, v54);	// L78
      }
    }
  }
  ap_int<32> v69 = v54[(int)0][(int)0];	// L82
  ap_int<32> v70 = v69 + (ap_int<32>)32;	// L83
  v54[(int)0][(int)0] = v70;	// L84
  for (int v71 = (int)0; v71 < (int)32; v71 += (int)8) {	// L85
    for (int v72 = (int)0; v72 < (int)32; v72 += (int)8) {	// L86
      fn_2958_v1(v53, v72, v54, (int)0, v71, v55);	// L87
    }
  }
  for (int v73 = (int)0; v73 < (int)32; v73 += (int)1) {	// L90
    for (int v74 = (int)0; v74 < (int)8; v74 += (int)1) {	// L91
      ap_int<32> v75 = v55[v73][v74];	// L92
      bool v76 = v75 > (ap_int<32>)0;	// L93
      ap_int<32> v77 = v76 ? v75 : (ap_int<32>)0;	// L94
      v55[v73][v74] = v77;	// L95
    }
  }
  for (int v78 = (int)0; v78 < (int)16; v78 += (int)8) {	// L98
    for (int v79 = (int)0; v79 < (int)16; v79 += (int)8) {	// L99
      for (int v80 = (int)0; v80 < (int)16; v80 += (int)8) {	// L100
        fn_2958(v57, v80, v56, v79, v78, v59);	// L101
      }
    }
  }
  ap_int<32> v81 = v59[(int)0][(int)0];	// L105
  ap_int<32> v82 = v81 + (ap_int<32>)16;	// L106
  v59[(int)0][(int)0] = v82;	// L107
  for (int v83 = (int)0; v83 < (int)16; v83 += (int)8) {	// L108
    for (int v84 = (int)0; v84 < (int)16; v84 += (int)8) {	// L109
      fn_2958_v1(v58, v84, v59, (int)0, v83, v60);	// L110
    }
  }
  for (int v85 = (int)0; v85 < (int)16; v85 += (int)1) {	// L113
    for (int v86 = (int)0; v86 < (int)8; v86 += (int)1) {	// L114
      ap_int<32> v87 = v60[v85][v86];	// L115
      bool v88 = v87 > (ap_int<32>)0;	// L116
      ap_int<32> v89 = v88 ? v87 : (ap_int<32>)0;	// L117
      v60[v85][v86] = v89;	// L118
    }
  }
  fn_2958_v2(v62, (int)0, v61, (int)0, (int)0, v64);	// L121
  ap_int<32> v90 = v64[(int)0][(int)0];	// L122
  ap_int<32> v91 = v90 + (ap_int<32>)8;	// L123
  v64[(int)0][(int)0] = v91;	// L124
  fn_2958_v2(v63, (int)0, v64, (int)0, (int)0, v65);	// L125
  for (int v92 = (int)0; v92 < (int)8; v92 += (int)1) {	// L126
    for (int v93 = (int)0; v93 < (int)8; v93 += (int)1) {	// L127
      ap_int<32> v94 = v65[v92][v93];	// L128
      bool v95 = v94 > (ap_int<32>)0;	// L129
      ap_int<32> v96 = v95 ? v94 : (ap_int<32>)0;	// L130
      v65[v92][v93] = v96;	// L131
    }
  }
}

