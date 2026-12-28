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

void kernel_gemm(
  ap_int<32> v0,
  ap_int<32> v1,
  ap_int<32> v2[64][64],
  ap_int<32> v3[64][64],
  ap_int<32> v4[64][64]
) {	// L2
  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v3 core=ram_t2p_bram

  #pragma HLS resource variable=v4 core=ram_t2p_bram

  for (int v5 = 0; v5 < 64; v5 += 1) {	// L4
    #pragma HLS unroll off=true
    for (int v6 = 0; v6 < 64; v6 += 1) {	// L5
      #pragma HLS unroll off=true
      for (int v7 = 0; v7 < 64; v7 += 1) {	// L6
        #pragma HLS unroll off=true
        ap_int<32> v8 = v2[v5][v6];	// L7
        ap_int<32> v9 = v8 * v1;	// L8
        bool v10 = v7 == (int)0;	// L9
        if (v10) {	// L10
          v2[v5][v6] = v9;	// L11
        }
        ap_int<32> v11 = v2[v5][v6];	// L13
        ap_int<32> v12 = v3[v5][v7];	// L14
        ap_int<32> v13 = v0 * v12;	// L15
        ap_int<32> v14 = v4[v7][v6];	// L16
        ap_int<32> v15 = v13 * v14;	// L17
        ap_int<32> v16 = v11 + v15;	// L18
        v2[v5][v6] = v16;	// L19
      }
    }
  }
}

/// This is top function.
void top(
  ap_int<32> v17,
  ap_int<32> v18,
  ap_int<32> v19[64][64],
  ap_int<32> v20[64][64],
  ap_int<32> v21[64][64]
) {	// L25
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v17 bundle=ctrl
  #pragma HLS interface s_axilite port=v18 bundle=ctrl
  #pragma HLS resource variable=v19 core=ram_t2p_bram

  #pragma HLS resource variable=v20 core=ram_t2p_bram

  #pragma HLS resource variable=v21 core=ram_t2p_bram

  kernel_gemm(v17, v18, v19, v20, v21);	// L26
}

