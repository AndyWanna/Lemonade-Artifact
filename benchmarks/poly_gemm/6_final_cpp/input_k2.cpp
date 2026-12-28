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

void kernel_3mm(
  ap_int<32> v0[64][64],
  ap_int<32> v1[64][64],
  ap_int<32> v2[64][64],
  ap_int<32> v3[64][64],
  ap_int<32> v4[64][64],
  ap_int<32> v5[64][64],
  ap_int<32> v6[64][64]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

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
          v0[v7][v8] = (ap_int<32>)0;	// L10
        }
        ap_int<32> v11 = v0[v7][v8];	// L12
        ap_int<32> v12 = v1[v7][v9];	// L13
        ap_int<32> v13 = v2[v9][v8];	// L14
        ap_int<32> v14 = v12 * v13;	// L15
        ap_int<32> v15 = v11 + v14;	// L16
        v0[v7][v8] = v15;	// L17
      }
    }
  }
  for (int v16 = 0; v16 < 64; v16 += 1) {	// L21
    #pragma HLS unroll off=true
    for (int v17 = 0; v17 < 64; v17 += 1) {	// L22
      #pragma HLS unroll off=true
      for (int v18 = 0; v18 < 64; v18 += 1) {	// L23
        #pragma HLS unroll off=true
        bool v19 = v18 == (int)0;	// L24
        if (v19) {	// L25
          v3[v16][v17] = (ap_int<32>)0;	// L26
        }
        ap_int<32> v20 = v3[v16][v17];	// L28
        ap_int<32> v21 = v4[v16][v18];	// L29
        ap_int<32> v22 = v5[v18][v17];	// L30
        ap_int<32> v23 = v21 * v22;	// L31
        ap_int<32> v24 = v20 + v23;	// L32
        v3[v16][v17] = v24;	// L33
      }
    }
  }
  for (int v25 = 0; v25 < 64; v25 += 1) {	// L37
    #pragma HLS unroll off=true
    for (int v26 = 0; v26 < 64; v26 += 1) {	// L38
      #pragma HLS unroll off=true
      for (int v27 = 0; v27 < 64; v27 += 1) {	// L39
        #pragma HLS unroll off=true
        bool v28 = v27 == (int)0;	// L40
        if (v28) {	// L41
          v6[v25][v26] = (ap_int<32>)0;	// L42
        }
        ap_int<32> v29 = v6[v25][v26];	// L44
        ap_int<32> v30 = v0[v25][v27];	// L45
        ap_int<32> v31 = v3[v27][v26];	// L46
        ap_int<32> v32 = v30 * v31;	// L47
        ap_int<32> v33 = v29 + v32;	// L48
        v6[v25][v26] = v33;	// L49
      }
    }
  }
}

/// This is top function.
void top(
  ap_int<32> v34[64][64],
  ap_int<32> v35[64][64],
  ap_int<32> v36[64][64],
  ap_int<32> v37[64][64],
  ap_int<32> v38[64][64],
  ap_int<32> v39[64][64],
  ap_int<32> v40[64][64]
) {	// L55
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS resource variable=v34 core=ram_t2p_bram

  #pragma HLS resource variable=v35 core=ram_t2p_bram

  #pragma HLS resource variable=v36 core=ram_t2p_bram

  #pragma HLS resource variable=v37 core=ram_t2p_bram

  #pragma HLS resource variable=v38 core=ram_t2p_bram

  #pragma HLS resource variable=v39 core=ram_t2p_bram

  #pragma HLS resource variable=v40 core=ram_t2p_bram

  kernel_3mm(v34, v35, v36, v37, v38, v39, v40);	// L56
}

