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

void fn_0(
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

void fn_53(
  ap_int<32> v24[16][2048],
  ap_int<32> v25[512][2048],
  ap_int<32> v26[16][512],
  ap_int<32> v27[16][2048]
) {	// L39
  #pragma HLS inline off
  #pragma HLS resource variable=v24 core=ram_t2p_bram

  #pragma HLS resource variable=v25 core=ram_t2p_bram

  #pragma HLS resource variable=v26 core=ram_t2p_bram

  #pragma HLS resource variable=v27 core=ram_t2p_bram

  for (int v28 = 0; v28 < 16; v28 += 1) {	// L40
    #pragma HLS unroll off=true
    for (int v29 = 0; v29 < 2048; v29 += 1) {	// L41
      #pragma HLS unroll off=true
      for (int v30 = 0; v30 < 512; v30 += 1) {	// L42
        #pragma HLS unroll off=true
        ap_int<32> v31 = v27[v28][v29];	// L43
        ap_int<32> v32 = v26[v28][v30];	// L44
        ap_int<32> v33 = v25[v30][v29];	// L45
        ap_int<32> v34 = v32 * v33;	// L46
        ap_int<32> v35 = v31 + v34;	// L47
        v27[v28][v29] = v35;	// L48
      }
    }
  }
  fn_0(v27, v24);	// L52
}

void fn_1(
  ap_int<32> v36[16][2048],
  ap_int<32> v37[16][2048]
) {	// L55
  #pragma HLS resource variable=v36 core=ram_t2p_bram

  #pragma HLS resource variable=v37 core=ram_t2p_bram

  for (int v38 = 0; v38 < 16; v38 += 1) {	// L57
    #pragma HLS unroll off=true
    for (int v39 = 0; v39 < 2048; v39 += 1) {	// L58
      #pragma HLS unroll off=true
      ap_int<32> v40 = v36[v38][v39];	// L59
      bool v41 = v40 > (ap_int<32>)0;	// L60
      ap_int<32> v42 = v41 ? v40 : (ap_int<32>)0;	// L61
      v37[v38][v39] = v42;	// L62
    }
  }
}

void fn_3(
  ap_int<32> v43[16][512],
  ap_int<32> v44[512][2048],
  ap_int<32> v45[16][2048],
  ap_int<32> v46[16][2048],
  ap_int<32> v47[16][2048]
) {	// L67
  #pragma HLS resource variable=v43 core=ram_t2p_bram

  #pragma HLS resource variable=v44 core=ram_t2p_bram

  #pragma HLS resource variable=v45 core=ram_t2p_bram

  #pragma HLS resource variable=v46 core=ram_t2p_bram

  #pragma HLS resource variable=v47 core=ram_t2p_bram

  fn_53(v46, v44, v43, v45);	// L68
  fn_1(v46, v47);	// L69
}

void fn_2(
  ap_int<32> v48[16][2048],
  ap_int<32> v49[16][2048]
) {	// L72
  #pragma HLS resource variable=v48 core=ram_t2p_bram

  #pragma HLS resource variable=v49 core=ram_t2p_bram

  for (int v50 = 0; v50 < 16; v50 += 1) {	// L78
    #pragma HLS unroll off=true
    for (int v51 = 0; v51 < 2048; v51 += 1) {	// L79
      #pragma HLS unroll off=true
      ap_int<32> v52 = v48[v50][v51];	// L80
      ap_int<32> v53 = v52 * (ap_int<32>)32;	// L81
      ap_int<32> v54 = v53 + (ap_int<32>)128;	// L82
      bool v55 = v54 < (ap_int<32>)0;	// L83
      ap_int<32> v56 = v55 ? (ap_int<32>)0 : v54;	// L84
      bool v57;
      if (v55) {	// L85
        v57 = false;	// L86
      } else {
        bool v58 = v54 > (ap_int<32>)256;	// L88
        v57 = v58;	// L89
      }
      ap_int<32> v59 = v57 ? (ap_int<32>)256 : v56;	// L91
      v49[v50][v51] = v59;	// L92
    }
  }
}

void fn_4(
  ap_int<32> v60[16][512],
  ap_int<32> v61[512][2048],
  ap_int<32> v62[16][2048],
  ap_int<32> v63[16][2048],
  ap_int<32> v64[16][2048]
) {	// L97
  #pragma HLS resource variable=v60 core=ram_t2p_bram

  #pragma HLS resource variable=v61 core=ram_t2p_bram

  #pragma HLS resource variable=v62 core=ram_t2p_bram

  #pragma HLS resource variable=v63 core=ram_t2p_bram

  #pragma HLS resource variable=v64 core=ram_t2p_bram

  fn_53(v63, v61, v60, v62);	// L98
  fn_2(v63, v64);	// L99
}

/// This is top function.
void top(
  ap_int<32> v65[16][512],
  ap_int<32> v66[512][2048],
  ap_int<32> v67[16][2048],
  ap_int<32> v68[16][2048],
  ap_int<32> v69[16][2048],
  ap_int<32> v70[16][512],
  ap_int<32> v71[512][2048],
  ap_int<32> v72[16][2048],
  ap_int<32> v73[16][2048],
  ap_int<32> v74[16][2048]
) {	// L102
#pragma HLS allocation function instances = fn_53 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS resource variable=v65 core=ram_t2p_bram

  #pragma HLS resource variable=v66 core=ram_t2p_bram

  #pragma HLS resource variable=v67 core=ram_t2p_bram

  #pragma HLS resource variable=v68 core=ram_t2p_bram

  #pragma HLS resource variable=v69 core=ram_t2p_bram

  #pragma HLS resource variable=v70 core=ram_t2p_bram

  #pragma HLS resource variable=v71 core=ram_t2p_bram

  #pragma HLS resource variable=v72 core=ram_t2p_bram

  #pragma HLS resource variable=v73 core=ram_t2p_bram

  #pragma HLS resource variable=v74 core=ram_t2p_bram

  fn_3(v65, v66, v67, v68, v69);	// L103
  fn_4(v70, v71, v72, v73, v74);	// L104
}

