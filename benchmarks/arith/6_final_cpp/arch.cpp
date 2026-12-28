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

void fn_8(
  ap_int<32> v0,
  ap_int<32> v1,
  ap_int<32> v2,
  ap_int<32> v3,
  ap_int<32> *v4
) {	// L2
  #pragma HLS inline off
  ap_int<32> v5 = v3 * v2;	// L3
  ap_int<32> v6 = v5 + v1;	// L4
  ap_int<32> v7 = v6 * v2;	// L5
  *v4 = v7 + v0;	// L6
}

void fn_0(
  ap_int<32> v8[2],
  ap_int<32> v9[2],
  ap_int<32> v10,
  ap_int<32> v11,
  ap_int<32> v12
) {	// L9
  #pragma HLS resource variable=v8 core=ram_t2p_bram

  #pragma HLS resource variable=v9 core=ram_t2p_bram

  ap_int<32> v13 = v9[0];	// L10
  ap_int<32> v14;
  fn_8(v12, v11, v13, v10, &v14);	// L11
  v8[0] = v14;	// L12
  ap_int<32> v15 = v9[1];	// L13
  ap_int<32> v16;
  fn_8(v12, v11, v15, v10, &v16);	// L14
  v8[1] = v16;	// L15
}

void fn_2(
  ap_int<32> v17[1],
  ap_int<32> v18,
  ap_int<32> v19,
  ap_int<32> v20,
  ap_int<32> v21
) {	// L18
  ap_int<32> v22;
  fn_8(v21, v20, v18, v19, &v22);	// L19
  v17[0] = v22;	// L20
}

void fn_4(
  ap_int<32> v23[1],
  ap_int<32> v24,
  ap_int<32> v25,
  ap_int<32> v26,
  ap_int<32> v27,
  ap_int<32> v28
) {	// L23
  ap_int<32> v29;
  fn_8(v27, v26, v24, v25, &v29);	// L24
  ap_int<32> v30 = v28 * v29;	// L25
  v23[0] = v30;	// L26
}

void top_p0(
  ap_int<32> v31[2],
  ap_int<32> v32[2],
  ap_int<32> v33,
  ap_int<32> v34,
  ap_int<32> v35
) {	// L29
  #pragma HLS resource variable=v31 core=ram_t2p_bram

  #pragma HLS resource variable=v32 core=ram_t2p_bram

  fn_0(v31, v32, v33, v34, v35);	// L30
}

void top_p1(
  ap_int<32> v36[1],
  ap_int<32> v37,
  ap_int<32> v38,
  ap_int<32> v39,
  ap_int<32> v40
) {	// L33
  fn_2(v36, v37, v38, v39, v40);	// L34
}

void top_p2(
  ap_int<32> v41[1],
  ap_int<32> v42,
  ap_int<32> v43,
  ap_int<32> v44,
  ap_int<32> v45,
  ap_int<32> v46
) {	// L37
  fn_4(v41, v42, v43, v44, v45, v46);	// L38
}

/// This is top function.
void top(
  ap_int<32> v47[2],
  ap_int<32> v48[2],
  ap_int<32> v49,
  ap_int<32> v50,
  ap_int<32> v51,
  ap_int<32> v52[1],
  ap_int<32> v53,
  ap_int<32> v54,
  ap_int<32> v55,
  ap_int<32> v56,
  ap_int<32> v57[1],
  ap_int<32> v58,
  ap_int<32> v59,
  ap_int<32> v60,
  ap_int<32> v61,
  ap_int<32> v62
) {	// L41
#pragma HLS allocation function instances = fn_8 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v49 bundle=ctrl
  #pragma HLS interface s_axilite port=v50 bundle=ctrl
  #pragma HLS interface s_axilite port=v51 bundle=ctrl
  #pragma HLS interface s_axilite port=v53 bundle=ctrl
  #pragma HLS interface s_axilite port=v54 bundle=ctrl
  #pragma HLS interface s_axilite port=v55 bundle=ctrl
  #pragma HLS interface s_axilite port=v56 bundle=ctrl
  #pragma HLS interface s_axilite port=v58 bundle=ctrl
  #pragma HLS interface s_axilite port=v59 bundle=ctrl
  #pragma HLS interface s_axilite port=v60 bundle=ctrl
  #pragma HLS interface s_axilite port=v61 bundle=ctrl
  #pragma HLS interface s_axilite port=v62 bundle=ctrl
  #pragma HLS resource variable=v47 core=ram_t2p_bram

  #pragma HLS resource variable=v48 core=ram_t2p_bram

  top_p0(v47, v48, v49, v50, v51);	// L42
  top_p1(v52, v53, v54, v55, v56);	// L43
  top_p2(v57, v58, v59, v60, v61, v62);	// L44
}

