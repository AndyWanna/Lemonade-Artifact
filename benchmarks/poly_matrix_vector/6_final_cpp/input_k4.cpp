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

void kernel_mvt(
  ap_int<32> v0[64],
  ap_int<32> v1[64],
  ap_int<32> v2[64],
  ap_int<32> v3[64],
  ap_int<32> v4[64][64]
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v3 core=ram_t2p_bram

  #pragma HLS resource variable=v4 core=ram_t2p_bram

  for (int v5 = 0; v5 < 64; v5 += 1) {	// L3
    #pragma HLS unroll off=true
    for (int v6 = 0; v6 < 64; v6 += 1) {	// L4
      #pragma HLS unroll off=true
      ap_int<32> v7 = v0[v5];	// L5
      ap_int<32> v8 = v4[v5][v6];	// L6
      ap_int<32> v9 = v2[v6];	// L7
      ap_int<32> v10 = v8 * v9;	// L8
      ap_int<32> v11 = v7 + v10;	// L9
      v0[v5] = v11;	// L10
    }
  }
  for (int v12 = 0; v12 < 64; v12 += 1) {	// L13
    #pragma HLS unroll off=true
    for (int v13 = 0; v13 < 64; v13 += 1) {	// L14
      #pragma HLS unroll off=true
      ap_int<32> v14 = v1[v12];	// L15
      ap_int<32> v15 = v4[v13][v12];	// L16
      ap_int<32> v16 = v3[v13];	// L17
      ap_int<32> v17 = v15 * v16;	// L18
      ap_int<32> v18 = v14 + v17;	// L19
      v1[v12] = v18;	// L20
    }
  }
}

/// This is top function.
void top(
  ap_int<32> v19[64],
  ap_int<32> v20[64],
  ap_int<32> v21[64],
  ap_int<32> v22[64],
  ap_int<32> v23[64][64]
) {	// L25
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS resource variable=v19 core=ram_t2p_bram

  #pragma HLS resource variable=v20 core=ram_t2p_bram

  #pragma HLS resource variable=v21 core=ram_t2p_bram

  #pragma HLS resource variable=v22 core=ram_t2p_bram

  #pragma HLS resource variable=v23 core=ram_t2p_bram

  kernel_mvt(v19, v20, v21, v22, v23);	// L26
}

