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

void fn_119(
  ap_int<32> v0[192][256],
  int v1,
  ap_int<32> v2[256][192],
  int v3,
  int v4,
  ap_int<32> v5[256][256]
) {	// L2
  #pragma HLS inline off
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v5 core=ram_t2p_bram

  for (int v6 = 0; v6 < 64; v6 += 1) {	// L3
    #pragma HLS unroll off=true
    for (int v7 = 0; v7 < 32; v7 += 1) {	// L4
      #pragma HLS unroll off=true
      for (int v8 = 0; v8 < 32; v8 += 1) {	// L5
        #pragma HLS unroll off=true
        ap_int<32> v9 = v5[(v7 + v4)][(v6 + v3)];	// L6
        ap_int<32> v10 = v2[(v7 + v4)][(v8 + v1)];	// L7
        ap_int<32> v11 = v0[(v8 + v1)][(v6 + v3)];	// L8
        ap_int<32> v12 = v10 * v11;	// L9
        ap_int<32> v13 = v9 + v12;	// L10
        v5[(v7 + v4)][(v6 + v3)] = v13;	// L11
      }
    }
  }
}

void fn_0(
  ap_int<32> v14[256][256],
  ap_int<32> v15[256][192],
  ap_int<32> v16[192][256]
) {	// L17
  #pragma HLS resource variable=v14 core=ram_t2p_bram

  #pragma HLS resource variable=v15 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  for (int v17 = 0; v17 < 192; v17 += 64) {	// L18
    for (int v18 = 0; v18 < 96; v18 += 32) {	// L19
      for (int v19 = 0; v19 < 128; v19 += 32) {	// L20
        fn_119(v16, v19, v15, v17, v18, v14);	// L21
      }
    }
  }
}

void fn_2(
  ap_int<32> v20[256][256],
  ap_int<32> v21[256][192],
  ap_int<32> v22[192][256]
) {	// L27
  #pragma HLS resource variable=v20 core=ram_t2p_bram

  #pragma HLS resource variable=v21 core=ram_t2p_bram

  #pragma HLS resource variable=v22 core=ram_t2p_bram

  for (int v23 = 0; v23 < 256; v23 += 64) {	// L28
    for (int v24 = 0; v24 < 128; v24 += 32) {	// L29
      for (int v25 = 0; v25 < 96; v25 += 32) {	// L30
        fn_119(v22, v25, v21, v23, v24, v20);	// L31
      }
    }
  }
}

void fn_4(
  ap_int<32> v26[256][256],
  ap_int<32> v27[256][192],
  ap_int<32> v28[192][256]
) {	// L37
  #pragma HLS resource variable=v26 core=ram_t2p_bram

  #pragma HLS resource variable=v27 core=ram_t2p_bram

  #pragma HLS resource variable=v28 core=ram_t2p_bram

  for (int v29 = 0; v29 < 128; v29 += 64) {	// L38
    for (int v30 = 0; v30 < 256; v30 += 32) {	// L39
      for (int v31 = 0; v31 < 192; v31 += 32) {	// L40
        fn_119(v28, v31, v27, v29, v30, v26);	// L41
      }
    }
  }
}

void top_p0(
  ap_int<32> v32[256][256],
  ap_int<32> v33[256][192],
  ap_int<32> v34[192][256]
) {	// L47
  #pragma HLS resource variable=v32 core=ram_t2p_bram

  #pragma HLS resource variable=v33 core=ram_t2p_bram

  #pragma HLS resource variable=v34 core=ram_t2p_bram

  fn_0(v32, v33, v34);	// L48
}

void top_p1(
  ap_int<32> v35[256][256],
  ap_int<32> v36[256][192],
  ap_int<32> v37[192][256]
) {	// L51
  #pragma HLS resource variable=v35 core=ram_t2p_bram

  #pragma HLS resource variable=v36 core=ram_t2p_bram

  #pragma HLS resource variable=v37 core=ram_t2p_bram

  fn_2(v35, v36, v37);	// L52
}

void top_p2(
  ap_int<32> v38[256][256],
  ap_int<32> v39[256][192],
  ap_int<32> v40[192][256]
) {	// L55
  #pragma HLS resource variable=v38 core=ram_t2p_bram

  #pragma HLS resource variable=v39 core=ram_t2p_bram

  #pragma HLS resource variable=v40 core=ram_t2p_bram

  fn_4(v38, v39, v40);	// L56
}

/// This is top function.
void top(
  ap_int<32> v41[256][256],
  ap_int<32> v42[256][192],
  ap_int<32> v43[192][256],
  ap_int<32> v44[256][256],
  ap_int<32> v45[256][192],
  ap_int<32> v46[192][256],
  ap_int<32> v47[256][256],
  ap_int<32> v48[256][192],
  ap_int<32> v49[192][256]
) {	// L59
#pragma HLS allocation function instances = fn_119 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS resource variable=v41 core=ram_t2p_bram

  #pragma HLS resource variable=v42 core=ram_t2p_bram

  #pragma HLS resource variable=v43 core=ram_t2p_bram

  #pragma HLS resource variable=v44 core=ram_t2p_bram

  #pragma HLS resource variable=v45 core=ram_t2p_bram

  #pragma HLS resource variable=v46 core=ram_t2p_bram

  #pragma HLS resource variable=v47 core=ram_t2p_bram

  #pragma HLS resource variable=v48 core=ram_t2p_bram

  #pragma HLS resource variable=v49 core=ram_t2p_bram

  top_p0(v41, v42, v43);	// L60
  top_p1(v44, v45, v46);	// L61
  top_p2(v47, v48, v49);	// L62
}

