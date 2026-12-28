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

void l1_batchnorm(
  ap_int<32> v0[16][2048],
  ap_int<32> v1[16][2048]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

  for (int v2 = 0; v2 < 16; v2 += 1) {	// L6
    #pragma HLS unroll off=true
    ap_int<32> v3[1];	// L7
    v3[0] = (ap_int<32>)0;	// L8
    for (int v4 = 0; v4 < 2048; v4 += 1) {	// L9
      #pragma HLS unroll off=true
      ap_int<32> v5 = v3[0];	// L10
      ap_int<32> v6 = v0[v2][v4];	// L11
      ap_int<32> v7 = v5 + v6;	// L12
      v3[0] = v7;	// L13
    }
    ap_int<32> v8 = v3[0];	// L15
    ap_int<32> v9 = v8 / (ap_int<32>)2048;	// L16
    ap_int<32> v10[1];	// L17
    v10[0] = (ap_int<32>)0;	// L18
    for (int v11 = 0; v11 < 2048; v11 += 1) {	// L19
      #pragma HLS unroll off=true
      ap_int<32> v12 = v10[0];	// L20
      ap_int<32> v13 = v0[v2][v11];	// L21
      ap_int<32> v14 = v13 - v9;	// L22
      ap_int<32> v15 = v14 * v14;	// L23
      ap_int<32> v16 = v12 + v15;	// L24
      v10[0] = v16;	// L25
    }
    ap_int<32> v17 = v10[0];	// L27
    ap_int<32> v18 = v17 / (ap_int<32>)2048;	// L28
    ap_int<32> v19 = v18 + (ap_int<32>)1;	// L29
    for (int v20 = 0; v20 < 2048; v20 += 1) {	// L30
      #pragma HLS unroll off=true
      ap_int<32> v21 = v0[v2][v20];	// L31
      ap_int<32> v22 = v21 - v9;	// L32
      ap_int<32> v23 = v22 / v19;	// L33
      v1[v2][v20] = v23;	// L34
    }
  }
}

void l2_relu(
  ap_int<32> v24[16][2048],
  ap_int<32> v25[16][2048]
) {	// L39
  #pragma HLS resource variable=v24 core=ram_t2p_bram

  #pragma HLS resource variable=v25 core=ram_t2p_bram

  for (int v26 = 0; v26 < 16; v26 += 1) {	// L41
    #pragma HLS unroll off=true
    for (int v27 = 0; v27 < 2048; v27 += 1) {	// L42
      #pragma HLS unroll off=true
      ap_int<32> v28 = v24[v26][v27];	// L43
      bool v29 = v28 > (ap_int<32>)0;	// L44
      ap_int<32> v30 = v29 ? v28 : (ap_int<32>)0;	// L45
      v25[v26][v27] = v30;	// L46
    }
  }
}

void l4_sigmoid(
  ap_int<32> v31[16][2048],
  ap_int<32> v32[16][2048]
) {	// L51
  #pragma HLS resource variable=v31 core=ram_t2p_bram

  #pragma HLS resource variable=v32 core=ram_t2p_bram

  for (int v33 = 0; v33 < 16; v33 += 1) {	// L57
    #pragma HLS unroll off=true
    for (int v34 = 0; v34 < 2048; v34 += 1) {	// L58
      #pragma HLS unroll off=true
      ap_int<32> v35 = v31[v33][v34];	// L59
      ap_int<32> v36 = v35 * (ap_int<32>)32;	// L60
      ap_int<32> v37 = v36 + (ap_int<32>)128;	// L61
      bool v38 = v37 < (ap_int<32>)0;	// L62
      ap_int<32> v39 = v38 ? (ap_int<32>)0 : v37;	// L63
      bool v40;
      if (v38) {	// L64
        v40 = false;	// L65
      } else {
        bool v41 = v37 > (ap_int<32>)256;	// L67
        v40 = v41;	// L68
      }
      ap_int<32> v42 = v40 ? (ap_int<32>)256 : v39;	// L70
      v32[v33][v34] = v42;	// L71
    }
  }
}

void dnn_chain_1(
  ap_int<32> v43[16][512],
  ap_int<32> v44[512][2048],
  ap_int<32> v45[16][2048],
  ap_int<32> v46[16][2048],
  ap_int<32> v47[16][2048]
) {	// L76
  #pragma HLS resource variable=v43 core=ram_t2p_bram

  #pragma HLS resource variable=v44 core=ram_t2p_bram

  #pragma HLS resource variable=v45 core=ram_t2p_bram

  #pragma HLS resource variable=v46 core=ram_t2p_bram

  #pragma HLS resource variable=v47 core=ram_t2p_bram

  for (int v48 = 0; v48 < 16; v48 += 1) {	// L77
    #pragma HLS unroll off=true
    for (int v49 = 0; v49 < 2048; v49 += 1) {	// L78
      #pragma HLS unroll off=true
      for (int v50 = 0; v50 < 512; v50 += 1) {	// L79
        #pragma HLS unroll off=true
        ap_int<32> v51 = v45[v48][v49];	// L80
        ap_int<32> v52 = v43[v48][v50];	// L81
        ap_int<32> v53 = v44[v50][v49];	// L82
        ap_int<32> v54 = v52 * v53;	// L83
        ap_int<32> v55 = v51 + v54;	// L84
        v45[v48][v49] = v55;	// L85
      }
    }
  }
  l1_batchnorm(v45, v46);	// L89
  l2_relu(v46, v47);	// L90
}

void dnn_chain_2(
  ap_int<32> v56[16][512],
  ap_int<32> v57[512][2048],
  ap_int<32> v58[16][2048],
  ap_int<32> v59[16][2048],
  ap_int<32> v60[16][2048]
) {	// L93
  #pragma HLS resource variable=v56 core=ram_t2p_bram

  #pragma HLS resource variable=v57 core=ram_t2p_bram

  #pragma HLS resource variable=v58 core=ram_t2p_bram

  #pragma HLS resource variable=v59 core=ram_t2p_bram

  #pragma HLS resource variable=v60 core=ram_t2p_bram

  for (int v61 = 0; v61 < 16; v61 += 1) {	// L94
    #pragma HLS unroll off=true
    for (int v62 = 0; v62 < 2048; v62 += 1) {	// L95
      #pragma HLS unroll off=true
      for (int v63 = 0; v63 < 512; v63 += 1) {	// L96
        #pragma HLS unroll off=true
        ap_int<32> v64 = v58[v61][v62];	// L97
        ap_int<32> v65 = v56[v61][v63];	// L98
        ap_int<32> v66 = v57[v63][v62];	// L99
        ap_int<32> v67 = v65 * v66;	// L100
        ap_int<32> v68 = v64 + v67;	// L101
        v58[v61][v62] = v68;	// L102
      }
    }
  }
  l1_batchnorm(v58, v59);	// L106
  l4_sigmoid(v59, v60);	// L107
}

/// This is top function.
void top(
  ap_int<32> v69[16][512],
  ap_int<32> v70[512][2048],
  ap_int<32> v71[16][2048],
  ap_int<32> v72[16][2048],
  ap_int<32> v73[16][2048],
  ap_int<32> v74[16][512],
  ap_int<32> v75[512][2048],
  ap_int<32> v76[16][2048],
  ap_int<32> v77[16][2048],
  ap_int<32> v78[16][2048]
) {	// L110
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS resource variable=v69 core=ram_t2p_bram

  #pragma HLS resource variable=v70 core=ram_t2p_bram

  #pragma HLS resource variable=v71 core=ram_t2p_bram

  #pragma HLS resource variable=v72 core=ram_t2p_bram

  #pragma HLS resource variable=v73 core=ram_t2p_bram

  #pragma HLS resource variable=v74 core=ram_t2p_bram

  #pragma HLS resource variable=v75 core=ram_t2p_bram

  #pragma HLS resource variable=v76 core=ram_t2p_bram

  #pragma HLS resource variable=v77 core=ram_t2p_bram

  #pragma HLS resource variable=v78 core=ram_t2p_bram

  dnn_chain_1(v69, v70, v71, v72, v73);	// L111
  dnn_chain_2(v74, v75, v76, v77, v78);	// L112
}

