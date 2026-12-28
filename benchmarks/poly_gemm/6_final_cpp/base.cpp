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

void d0_kernel_2mm(
  ap_int<32> v0,
  ap_int<32> v1,
  ap_int<32> v2[64][64],
  ap_int<32> v3[64][64],
  ap_int<32> v4[64][64],
  ap_int<32> v5[64][64],
  ap_int<32> v6[64][64]
) {	// L2
  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v3 core=ram_t2p_bram

  #pragma HLS resource variable=v4 core=ram_t2p_bram

  #pragma HLS resource variable=v5 core=ram_t2p_bram

  #pragma HLS resource variable=v6 core=ram_t2p_bram

  for (int v7 = 0; v7 < 64; v7 += 1) {	// L5
    #pragma HLS unroll off=true
    for (int v8 = 0; v8 < 64; v8 += 1) {	// L6
      #pragma HLS unroll off=true
      for (int v9 = 0; v9 < 64; v9 += 1) {	// L7
        #pragma HLS unroll off=true
        bool v10 = v9 == (int)0;	// L8
        if (v10) {	// L9
          v2[v7][v8] = (ap_int<32>)0;	// L10
        }
        ap_int<32> v11 = v2[v7][v8];	// L12
        ap_int<32> v12 = v3[v7][v9];	// L13
        ap_int<32> v13 = v0 * v12;	// L14
        ap_int<32> v14 = v4[v9][v8];	// L15
        ap_int<32> v15 = v13 * v14;	// L16
        ap_int<32> v16 = v11 + v15;	// L17
        v2[v7][v8] = v16;	// L18
      }
    }
  }
  for (int v17 = 0; v17 < 64; v17 += 1) {	// L22
    #pragma HLS unroll off=true
    for (int v18 = 0; v18 < 64; v18 += 1) {	// L23
      #pragma HLS unroll off=true
      for (int v19 = 0; v19 < 64; v19 += 1) {	// L24
        #pragma HLS unroll off=true
        ap_int<32> v20 = v6[v17][v18];	// L25
        ap_int<32> v21 = v20 * v1;	// L26
        bool v22 = v19 == (int)0;	// L27
        if (v22) {	// L28
          v6[v17][v18] = v21;	// L29
        }
        ap_int<32> v23 = v6[v17][v18];	// L31
        ap_int<32> v24 = v2[v17][v19];	// L32
        ap_int<32> v25 = v5[v19][v18];	// L33
        ap_int<32> v26 = v24 * v25;	// L34
        ap_int<32> v27 = v23 + v26;	// L35
        v6[v17][v18] = v27;	// L36
      }
    }
  }
}

void d1_kernel_3mm(
  ap_int<32> v28[64][64],
  ap_int<32> v29[64][64],
  ap_int<32> v30[64][64],
  ap_int<32> v31[64][64],
  ap_int<32> v32[64][64],
  ap_int<32> v33[64][64],
  ap_int<32> v34[64][64]
) {	// L42
  #pragma HLS resource variable=v28 core=ram_t2p_bram

  #pragma HLS resource variable=v29 core=ram_t2p_bram

  #pragma HLS resource variable=v30 core=ram_t2p_bram

  #pragma HLS resource variable=v31 core=ram_t2p_bram

  #pragma HLS resource variable=v32 core=ram_t2p_bram

  #pragma HLS resource variable=v33 core=ram_t2p_bram

  #pragma HLS resource variable=v34 core=ram_t2p_bram

  for (int v35 = 0; v35 < 64; v35 += 1) {	// L45
    #pragma HLS unroll off=true
    for (int v36 = 0; v36 < 64; v36 += 1) {	// L46
      #pragma HLS unroll off=true
      for (int v37 = 0; v37 < 64; v37 += 1) {	// L47
        #pragma HLS unroll off=true
        bool v38 = v37 == (int)0;	// L48
        if (v38) {	// L49
          v28[v35][v36] = (ap_int<32>)0;	// L50
        }
        ap_int<32> v39 = v28[v35][v36];	// L52
        ap_int<32> v40 = v29[v35][v37];	// L53
        ap_int<32> v41 = v30[v37][v36];	// L54
        ap_int<32> v42 = v40 * v41;	// L55
        ap_int<32> v43 = v39 + v42;	// L56
        v28[v35][v36] = v43;	// L57
      }
    }
  }
  for (int v44 = 0; v44 < 64; v44 += 1) {	// L61
    #pragma HLS unroll off=true
    for (int v45 = 0; v45 < 64; v45 += 1) {	// L62
      #pragma HLS unroll off=true
      for (int v46 = 0; v46 < 64; v46 += 1) {	// L63
        #pragma HLS unroll off=true
        bool v47 = v46 == (int)0;	// L64
        if (v47) {	// L65
          v31[v44][v45] = (ap_int<32>)0;	// L66
        }
        ap_int<32> v48 = v31[v44][v45];	// L68
        ap_int<32> v49 = v32[v44][v46];	// L69
        ap_int<32> v50 = v33[v46][v45];	// L70
        ap_int<32> v51 = v49 * v50;	// L71
        ap_int<32> v52 = v48 + v51;	// L72
        v31[v44][v45] = v52;	// L73
      }
    }
  }
  for (int v53 = 0; v53 < 64; v53 += 1) {	// L77
    #pragma HLS unroll off=true
    for (int v54 = 0; v54 < 64; v54 += 1) {	// L78
      #pragma HLS unroll off=true
      for (int v55 = 0; v55 < 64; v55 += 1) {	// L79
        #pragma HLS unroll off=true
        bool v56 = v55 == (int)0;	// L80
        if (v56) {	// L81
          v34[v53][v54] = (ap_int<32>)0;	// L82
        }
        ap_int<32> v57 = v34[v53][v54];	// L84
        ap_int<32> v58 = v28[v53][v55];	// L85
        ap_int<32> v59 = v31[v55][v54];	// L86
        ap_int<32> v60 = v58 * v59;	// L87
        ap_int<32> v61 = v57 + v60;	// L88
        v34[v53][v54] = v61;	// L89
      }
    }
  }
}

void d2_kernel_gemm(
  ap_int<32> v62,
  ap_int<32> v63,
  ap_int<32> v64[64][64],
  ap_int<32> v65[64][64],
  ap_int<32> v66[64][64]
) {	// L95
  #pragma HLS resource variable=v64 core=ram_t2p_bram

  #pragma HLS resource variable=v65 core=ram_t2p_bram

  #pragma HLS resource variable=v66 core=ram_t2p_bram

  for (int v67 = 0; v67 < 64; v67 += 1) {	// L97
    #pragma HLS unroll off=true
    for (int v68 = 0; v68 < 64; v68 += 1) {	// L98
      #pragma HLS unroll off=true
      for (int v69 = 0; v69 < 64; v69 += 1) {	// L99
        #pragma HLS unroll off=true
        ap_int<32> v70 = v64[v67][v68];	// L100
        ap_int<32> v71 = v70 * v63;	// L101
        bool v72 = v69 == (int)0;	// L102
        if (v72) {	// L103
          v64[v67][v68] = v71;	// L104
        }
        ap_int<32> v73 = v64[v67][v68];	// L106
        ap_int<32> v74 = v65[v67][v69];	// L107
        ap_int<32> v75 = v62 * v74;	// L108
        ap_int<32> v76 = v66[v69][v68];	// L109
        ap_int<32> v77 = v75 * v76;	// L110
        ap_int<32> v78 = v73 + v77;	// L111
        v64[v67][v68] = v78;	// L112
      }
    }
  }
}

/// This is top function.
void top(
  ap_int<32> v79,
  ap_int<32> v80,
  ap_int<32> v81[64][64],
  ap_int<32> v82[64][64],
  ap_int<32> v83[64][64],
  ap_int<32> v84[64][64],
  ap_int<32> v85[64][64],
  ap_int<32> v86[64][64],
  ap_int<32> v87[64][64],
  ap_int<32> v88[64][64],
  ap_int<32> v89[64][64],
  ap_int<32> v90[64][64],
  ap_int<32> v91[64][64],
  ap_int<32> v92[64][64],
  ap_int<32> v93,
  ap_int<32> v94,
  ap_int<32> v95[64][64],
  ap_int<32> v96[64][64],
  ap_int<32> v97[64][64]
) {	// L118
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v79 bundle=ctrl
  #pragma HLS interface s_axilite port=v80 bundle=ctrl
  #pragma HLS interface s_axilite port=v93 bundle=ctrl
  #pragma HLS interface s_axilite port=v94 bundle=ctrl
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

  #pragma HLS resource variable=v95 core=ram_t2p_bram

  #pragma HLS resource variable=v96 core=ram_t2p_bram

  #pragma HLS resource variable=v97 core=ram_t2p_bram

  d0_kernel_2mm(v79, v80, v81, v82, v83, v84, v85);	// L119
  d1_kernel_3mm(v86, v87, v88, v89, v90, v91, v92);	// L120
  d2_kernel_gemm(v93, v94, v95, v96, v97);	// L121
}

