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

/// This is top function.
void top(
  ap_int<32> v0[16],
  ap_int<32> v1[1][16],
  ap_int<32> v2[1],
  ap_int<32> v3[1]
) {	// L2
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

  ap_int<32> v4 = v2[0];	// L3
  v3[0] = v4;	// L4
  for (int v5 = 0; v5 < 16; v5 += 1) {	// L5
    #pragma HLS unroll off=true
    ap_int<32> v6 = v0[v5];	// L6
    ap_int<32> v7 = v1[0][v5];	// L7
    ap_int<32> v8 = v6 * v7;	// L8
    ap_int<32> v9 = v3[0];	// L9
    ap_int<32> v10 = v9 + v8;	// L10
    v3[0] = v10;	// L11
  }
}

