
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

void fn_8(
  ap_int<32> v0,
  ap_int<32> v1,
  ap_int<32> v2,
  ap_int<32> v3,
  ap_int<32> *v4
) {	// L2
  ap_int<32> v5 = v3 * v2;	// L3
  ap_int<32> v6 = v5 + v1;	// L4
  ap_int<32> v7 = v6 * v2;	// L5
  *v4 = v7 + v0;	// L6
}

void fn_8_v1(
  ap_int<32> v8,
  ap_int<32> v9,
  ap_int<32> v10,
  ap_int<32> v11,
  ap_int<32> *v12
) {	// L9
  ap_int<32> v13 = v11 * v10;	// L10
  ap_int<32> v14 = v13 + v9;	// L11
  ap_int<32> v15 = v14 * v10;	// L12
  *v12 = v15 + v8;	// L13
}

void top_p0(
  ap_int<32> v16[2],
  ap_int<32> v17[2],
  ap_int<32> v18,
  ap_int<32> v19,
  ap_int<32> v20
) {	// L16
  #pragma HLS resource variable=v16 core=ram_t2p_bram

  #pragma HLS resource variable=v17 core=ram_t2p_bram

  ap_int<32> v21 = v17[(int)0];	// L19
  ap_int<32> v22;
  fn_8(v20, v19, v21, v18, &v22);	// L20
  v16[(int)0] = v22;	// L21
  ap_int<32> v23 = v17[(int)1];	// L22
  ap_int<32> v24;
  fn_8(v20, v19, v23, v18, &v24);	// L23
  v16[(int)1] = v24;	// L24
}

void top_p1(
  ap_int<32> v25[1],
  ap_int<32> v26,
  ap_int<32> v27,
  ap_int<32> v28,
  ap_int<32> v29
) {	// L27
  ap_int<32> v30;
  fn_8_v1(v29, v28, v26, v27, &v30);	// L29
  v25[(int)0] = v30;	// L30
}

void top_p2(
  ap_int<32> v31[1],
  ap_int<32> v32,
  ap_int<32> v33,
  ap_int<32> v34,
  ap_int<32> v35,
  ap_int<32> v36
) {	// L33
  ap_int<32> v37;
  fn_8_v1(v35, v34, v32, v33, &v37);	// L35
  ap_int<32> v38 = v36 * v37;	// L36
  v31[(int)0] = v38;	// L37
}

