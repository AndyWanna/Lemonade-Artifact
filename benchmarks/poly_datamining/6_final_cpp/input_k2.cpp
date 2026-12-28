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
  ap_int<32> v0,
  ap_int<32> v1[48][48],
  ap_int<32> v2[48][48],
  ap_int<32> v3[48]
) {	// L4
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v0 bundle=ctrl
  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v3 core=ram_t2p_bram

  for (int v4 = 0; v4 < 48; v4 += 1) {	// L7
    #pragma HLS unroll off=true
    for (int v5 = 0; v5 < 48; v5 += 1) {	// L8
      #pragma HLS unroll off=true
      bool v6 = v5 == (int)0;	// L9
      if (v6) {	// L10
        v3[v4] = (ap_int<32>)0;	// L11
      }
      ap_int<32> v7 = v3[v4];	// L13
      ap_int<32> v8 = v1[v5][v4];	// L14
      ap_int<32> v9 = v7 + v8;	// L15
      v3[v4] = v9;	// L16
      ap_int<32> v10 = v9 / v0;	// L17
      int v11 = ((-v5) + 47);	// L18
      bool v12 = v11 == (int)0;	// L19
      if (v12) {	// L20
        v3[v4] = v10;	// L21
      }
    }
  }
  for (int v13 = 0; v13 < 48; v13 += 1) {	// L25
    #pragma HLS unroll off=true
    for (int v14 = 0; v14 < 48; v14 += 1) {	// L26
      #pragma HLS unroll off=true
      ap_int<32> v15 = v1[v13][v14];	// L27
      ap_int<32> v16 = v3[v14];	// L28
      ap_int<32> v17 = v15 - v16;	// L29
      v1[v13][v14] = v17;	// L30
    }
  }
  for (int v18 = 0; v18 < 48; v18 += 1) {	// L33
    #pragma HLS unroll off=true
    for (int v19 = 0; v19 < 48; v19 += 1) {	// L34
      #pragma HLS unroll off=true
      for (int v20 = 0; v20 < 48; v20 += 1) {	// L35
        #pragma HLS unroll off=true
        int v21 = (v19 - v18);	// L36
        bool v22 = v21 >= (int)0;	// L37
        if (v22) {	// L38
          bool v23 = v20 == (int)0;	// L39
          if (v23) {	// L40
            v2[v18][v19] = (ap_int<32>)0;	// L41
          }
          ap_int<32> v24 = v2[v18][v19];	// L43
          ap_int<32> v25 = v1[v20][v18];	// L44
          ap_int<32> v26 = v1[v20][v19];	// L45
          ap_int<32> v27 = v25 * v26;	// L46
          ap_int<32> v28 = v24 + v27;	// L47
          v2[v18][v19] = v28;	// L48
          int v29 = ((-v20) + 47);	// L49
          bool v30 = v29 == (int)0;	// L50
          if (v30) {	// L51
            v2[v19][v18] = v28;	// L52
          }
        }
      }
    }
  }
}

