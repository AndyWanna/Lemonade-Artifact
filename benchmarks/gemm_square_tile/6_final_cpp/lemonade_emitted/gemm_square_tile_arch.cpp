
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

void fn_127(
  ap_int<32> v0[8][8],
  int v1,
  ap_int<32> v2[8][8],
  int v3,
  int v4,
  ap_int<32> v5[8][8]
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

void fn_127_v1(
  ap_int<32> v17[24][24],
  int v18,
  ap_int<32> v19[24][24],
  int v20,
  int v21,
  ap_int<32> v22[24][24]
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

void top_p0(
  ap_int<32> v34[8][8],
  ap_int<32> v35[8][8],
  ap_int<32> v36[8][8]
) {	// L44
  #pragma HLS resource variable=v34 core=ram_t2p_bram

  #pragma HLS resource variable=v35 core=ram_t2p_bram

  #pragma HLS resource variable=v36 core=ram_t2p_bram

  fn_127(v34, (int)0, v35, (int)0, (int)0, v36);	// L46
}

void top_p1(
  ap_int<32> v37[24][24],
  ap_int<32> v38[24][24],
  ap_int<32> v39[24][24]
) {	// L49
  #pragma HLS resource variable=v37 core=ram_t2p_bram

  #pragma HLS resource variable=v38 core=ram_t2p_bram

  #pragma HLS resource variable=v39 core=ram_t2p_bram

  for (int v40 = (int)0; v40 < (int)24; v40 += (int)8) {	// L53
    for (int v41 = (int)0; v41 < (int)24; v41 += (int)8) {	// L54
      for (int v42 = (int)0; v42 < (int)24; v42 += (int)8) {	// L55
        fn_127_v1(v37, v42, v38, v41, v40, v39);	// L56
      }
    }
  }
}

