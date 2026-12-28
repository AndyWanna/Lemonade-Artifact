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

void kernel_2mm(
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

/// This is top function.
void top(
  ap_int<32> v28,
  ap_int<32> v29,
  ap_int<32> v30[64][64],
  ap_int<32> v31[64][64],
  ap_int<32> v32[64][64],
  ap_int<32> v33[64][64],
  ap_int<32> v34[64][64]
) {	// L42
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v28 bundle=ctrl
  #pragma HLS interface s_axilite port=v29 bundle=ctrl
  #pragma HLS resource variable=v30 core=ram_t2p_bram

  #pragma HLS resource variable=v31 core=ram_t2p_bram

  #pragma HLS resource variable=v32 core=ram_t2p_bram

  #pragma HLS resource variable=v33 core=ram_t2p_bram

  #pragma HLS resource variable=v34 core=ram_t2p_bram

  kernel_2mm(v28, v29, v30, v31, v32, v33, v34);	// L43
}

