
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

void fn_29(
  ap_int<32> v0[16],
  int v1,
  ap_int<32> v2[24][16],
  int v3,
  ap_int<32> v4[24]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v4 core=ram_t2p_bram

  ap_int<32> v5 = v4[v3];	// L3
  ap_int<32> v6 = v2[v3][v1];	// L4
  ap_int<32> v7 = v0[v1];	// L5
  ap_int<32> v8 = v6 * v7;	// L6
  ap_int<32> v9 = v5 + v8;	// L7
  v4[v3] = v9;	// L8
}

void top_p0(
  ap_int<32> v10[24],
  ap_int<32> v11[24][16],
  ap_int<32> v12[16],
  ap_int<32> v13[24],
  ap_int<32> v14[24][16],
  ap_int<32> v15[16],
  ap_int<32> v16[8],
  ap_int<32> v17[1],
  ap_int<32> v18[8],
  ap_int<32> v19[8],
  ap_int<32> v20[8],
  ap_int<32> v21[8],
  ap_int<32> v22[1],
  ap_int<32> v23[8]
) {	// L11
  #pragma HLS resource variable=v10 core=ram_t2p_bram

  #pragma HLS resource variable=v11 core=ram_t2p_bram

  #pragma HLS resource variable=v12 core=ram_t2p_bram

  #pragma HLS resource variable=v13 core=ram_t2p_bram

  #pragma HLS resource variable=v14 core=ram_t2p_bram

  #pragma HLS resource variable=v15 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  #pragma HLS resource variable=v18 core=ram_t2p_bram

  #pragma HLS resource variable=v19 core=ram_t2p_bram

  #pragma HLS resource variable=v20 core=ram_t2p_bram

  #pragma HLS resource variable=v21 core=ram_t2p_bram

  #pragma HLS resource variable=v23 core=ram_t2p_bram

  for (int v24 = (int)0; v24 < (int)24; v24 += (int)1) {	// L18
    for (int v25 = (int)0; v25 < (int)8; v25 += (int)1) {	// L19
      fn_29(v12, v25, v11, v24, v10);	// L20
    }
  }
  for (int v26 = (int)0; v26 < (int)16; v26 += (int)1) {	// L23
    for (int v27 = (int)0; v27 < (int)16; v27 += (int)1) {	// L24
      fn_29(v15, v27, v14, v26, v13);	// L25
    }
  }
  for (int v28 = (int)0; v28 < (int)8; v28 += (int)1) {	// L28
    int v29 = v28 * v28;	// L29
    ap_int<32> v30 = v29;	// L30
    v16[v28] = v30;	// L31
  }
  for (int v31 = (int)0; v31 < (int)8; v31 += (int)1) {	// L33
    ap_int<32> v32 = v17[(int)0];	// L34
    ap_int<32> v33 = v18[v31];	// L35
    ap_int<32> v34 = v32 + v33;	// L36
    v17[(int)0] = v34;	// L37
  }
  for (int v35 = (int)0; v35 < (int)8; v35 += (int)1) {	// L39
    ap_int<32> v36 = v20[v35];	// L40
    v19[v35] = v36;	// L41
  }
  for (int v37 = (int)0; v37 < (int)8; v37 += (int)1) {	// L43
    v21[v37] = (ap_int<32>)0;	// L44
  }
  for (int v38 = (int)0; v38 < (int)8; v38 += (int)1) {	// L46
    ap_int<32> v39 = v22[(int)0];	// L47
    ap_int<32> v40 = v23[v38];	// L48
    ap_int<32> v41 = v39 + v40;	// L49
    v22[(int)0] = v41;	// L50
  }
}

