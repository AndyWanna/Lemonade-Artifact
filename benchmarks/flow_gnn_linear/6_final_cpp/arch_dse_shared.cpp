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

void fn_43(
  ap_int<32> v0[128][128],
  ap_int<32> v1[128],
  int v2,
  ap_int<32> v3[128]
) {	// L4, [0,52)
  #pragma HLS inline off
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v2 bundle=ctrl
  #pragma HLS array_partition variable=v0 cyclic factor=8 dim=2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS array_partition variable=v1 cyclic factor=8 dim=1
  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS resource variable=v3 core=ram_t2p_bram

  for (int v4 = 0; v4 < 16; v4 += 1) {	// L5, [0,50), iterCycle=3, II=3
    #pragma HLS pipeline II=3
    ap_int<32> v5 = v1[(v4 * 8)];	// L6, [0,2)
    ap_int<32> v6 = v0[v2][(v4 * 8)];	// L7, [0,2)
    ap_int<32> v7 = v5 * v6;	// L8, [2,2)
    ap_int<32> v8 = v1[((v4 * 8) + 1)];	// L9, [0,2)
    ap_int<32> v9 = v0[v2][((v4 * 8) + 1)];	// L10, [0,2)
    ap_int<32> v10 = v8 * v9;	// L11, [2,2)
    ap_int<32> v11 = v7 + v10;	// L12, [2,2)
    ap_int<32> v12 = v1[((v4 * 8) + 2)];	// L13, [0,2)
    ap_int<32> v13 = v0[v2][((v4 * 8) + 2)];	// L14, [0,2)
    ap_int<32> v14 = v12 * v13;	// L15, [2,2)
    ap_int<32> v15 = v11 + v14;	// L16, [2,2)
    ap_int<32> v16 = v1[((v4 * 8) + 3)];	// L17, [0,2)
    ap_int<32> v17 = v0[v2][((v4 * 8) + 3)];	// L18, [0,2)
    ap_int<32> v18 = v16 * v17;	// L19, [2,2)
    ap_int<32> v19 = v15 + v18;	// L20, [2,2)
    ap_int<32> v20 = v1[((v4 * 8) + 4)];	// L21, [0,2)
    ap_int<32> v21 = v0[v2][((v4 * 8) + 4)];	// L22, [0,2)
    ap_int<32> v22 = v20 * v21;	// L23, [2,2)
    ap_int<32> v23 = v19 + v22;	// L24, [2,2)
    ap_int<32> v24 = v1[((v4 * 8) + 5)];	// L25, [0,2)
    ap_int<32> v25 = v0[v2][((v4 * 8) + 5)];	// L26, [0,2)
    ap_int<32> v26 = v24 * v25;	// L27, [2,2)
    ap_int<32> v27 = v23 + v26;	// L28, [2,2)
    ap_int<32> v28 = v1[((v4 * 8) + 6)];	// L29, [0,2)
    ap_int<32> v29 = v0[v2][((v4 * 8) + 6)];	// L30, [0,2)
    ap_int<32> v30 = v28 * v29;	// L31, [2,2)
    ap_int<32> v31 = v27 + v30;	// L32, [2,2)
    ap_int<32> v32 = v1[((v4 * 8) + 7)];	// L33, [0,2)
    ap_int<32> v33 = v0[v2][((v4 * 8) + 7)];	// L34, [0,2)
    ap_int<32> v34 = v32 * v33;	// L35, [2,2)
    ap_int<32> v35 = v31 + v34;	// L36, [2,2)
    ap_int<32> v36 = v3[v2];	// L37, [0,2)
    ap_int<32> v37 = v36 + v35;	// L38, [2,2)
    v3[v2] = v37;	// L39, [2,3)
  }
}

void fn_1(
  ap_int<32> v10[128],
  ap_int<32> v11[128][128],
  ap_int<32> v12[128],
  ap_int<32> v13[1]
) {	// L13
  #pragma HLS resource variable=v10 core=ram_t2p_bram

  #pragma HLS resource variable=v11 core=ram_t2p_bram

  #pragma HLS resource variable=v12 core=ram_t2p_bram

  fn_43(v11, v10, (int)0, v12);	// L15
  ap_int<32> v14 = v12[0];	// L16
  v13[0] = v14;	// L17
}

void top_p0(
  ap_int<32> v15[16],
  ap_int<32> v16[1][16],
  ap_int<32> v17[1],
  ap_int<32> v18[1]
) {	// L20
  #pragma HLS resource variable=v15 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  ap_int<32> v19 = v17[0];	// L21
  v18[0] = v19;	// L22
  for (int v20 = 0; v20 < 16; v20 += 1) {	// L23
    ap_int<32> v21 = v18[0];	// L24
    ap_int<32> v22 = v15[v20];	// L25
    ap_int<32> v23 = v16[0][v20];	// L26
    ap_int<32> v24 = v22 * v23;	// L27
    ap_int<32> v25 = v21 + v24;	// L28
    v18[0] = v25;	// L29
  }
}

void top_p1(
  ap_int<32> v26[128],
  ap_int<32> v27[128][128],
  ap_int<32> v28[128],
  ap_int<32> v29[128],
  ap_int<32> v30
) {	// L33
  #pragma HLS resource variable=v26 core=ram_t2p_bram

  #pragma HLS resource variable=v27 core=ram_t2p_bram

  #pragma HLS resource variable=v28 core=ram_t2p_bram

  #pragma HLS resource variable=v29 core=ram_t2p_bram

  for (int v31 = 0; v31 < 128; v31 += 1) {	// L35
    fn_43(v27, v26, v31, v28);	// L36
  }
  for (int v32 = 0; v32 < 128; v32 += 1) {	// L38
    bool v33 = v30 != (ap_int<32>)0;	// L39
    if (v33) {	// L40
      ap_int<32> v34 = v28[v32];	// L41
      bool v35 = v34 < (ap_int<32>)0;	// L42
      if (v35) {	// L43
        v28[v32] = (ap_int<32>)0;	// L44
      }
    }
    ap_int<32> v36 = v28[v32];	// L47
    v29[v32] = v36;	// L48
  }
}

/// This is top function.
void top(
  ap_int<32> v37[16],
  ap_int<32> v38[1][16],
  ap_int<32> v39[1],
  ap_int<32> v40[1],
  ap_int<32> v41[128],
  ap_int<32> v42[128][128],
  ap_int<32> v43[128],
  ap_int<32> v44[128],
  ap_int<32> v45,
  ap_int<32> v46[128],
  ap_int<32> v47[128][128],
  ap_int<32> v48[128],
  ap_int<32> v49[1]
) {	// L52
#pragma HLS allocation function instances = fn_43 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v45 bundle=ctrl
  #pragma HLS resource variable=v37 core=ram_t2p_bram

  #pragma HLS resource variable=v38 core=ram_t2p_bram

  #pragma HLS resource variable=v41 core=ram_t2p_bram

  #pragma HLS resource variable=v42 core=ram_t2p_bram

  #pragma HLS resource variable=v43 core=ram_t2p_bram

  #pragma HLS resource variable=v44 core=ram_t2p_bram

  #pragma HLS resource variable=v46 core=ram_t2p_bram

  #pragma HLS resource variable=v47 core=ram_t2p_bram

  #pragma HLS resource variable=v48 core=ram_t2p_bram

  top_p0(v37, v38, v39, v40);	// L53
  top_p1(v41, v42, v43, v44, v45);	// L54
  fn_1(v46, v47, v48, v49);	// L55
}

