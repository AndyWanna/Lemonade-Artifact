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

void polybench_isqrt(
  ap_int<32> v0,
  ap_int<32> *v1
) {	// L63
  ap_int<32> v2[1];	// L68
  v2[0] = (ap_int<32>)0;	// L69
  for (int v3 = 0; v3 < 16; v3 += 1) {	// L70
    #pragma HLS unroll off=true
    ap_int<32> v4 = v2[0];	// L71
    ap_int<32> v5 = v3;	// L72
    ap_int<32> v6 = (ap_int<32>)15 - v5;	// L73
    ap_int<32> v7 = (ap_int<32>)1 << v6;	// L74
    ap_int<32> v8 = v4 | v7;	// L75
    bool v9 = v8 <= (ap_int<32>)46340;	// L76
    ap_int<32> v10;
    if (v9) {	// L77
      ap_int<32> v11 = v8 * v8;	// L78
      bool v12 = v11 <= v0;	// L79
      ap_int<32> v13 = v12 ? v8 : v4;	// L80
      v10 = v13;	// L81
    } else {
      v10 = v4;	// L83
    }
    v2[0] = v10;	// L85
  }
  *v1 = v2[0];	// L87
}

/// This is top function.
void top(
  ap_int<32> v14,
  ap_int<32> v15[48][48],
  ap_int<32> v16[48][48],
  ap_int<32> v17[48],
  ap_int<32> v18[48]
) {	// L3
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v14 bundle=ctrl
  #pragma HLS resource variable=v15 core=ram_t2p_bram

  #pragma HLS resource variable=v16 core=ram_t2p_bram

  #pragma HLS resource variable=v17 core=ram_t2p_bram

  #pragma HLS resource variable=v18 core=ram_t2p_bram

  for (int v19 = 0; v19 < 48; v19 += 1) {	// L7
    #pragma HLS unroll off=true
    for (int v20 = 0; v20 < 48; v20 += 1) {	// L8
      #pragma HLS unroll off=true
      bool v21 = v20 == (int)0;	// L9
      if (v21) {	// L10
        v17[v19] = (ap_int<32>)0;	// L11
      }
      ap_int<32> v22 = v17[v19];	// L13
      ap_int<32> v23 = v15[v20][v19];	// L14
      ap_int<32> v24 = v22 + v23;	// L15
      v17[v19] = v24;	// L16
      ap_int<32> v25 = v24 / v14;	// L17
      int v26 = ((-v20) + 47);	// L18
      bool v27 = v26 == (int)0;	// L19
      if (v27) {	// L20
        v17[v19] = v25;	// L21
      }
    }
  }
  for (int v28 = 0; v28 < 48; v28 += 1) {	// L25
    #pragma HLS unroll off=true
    v18[v28] = (ap_int<32>)0;	// L26
    for (int v29 = 0; v29 < 48; v29 += 1) {	// L27
      #pragma HLS unroll off=true
      ap_int<32> v30 = v15[v29][v28];	// L28
      ap_int<32> v31 = v17[v28];	// L29
      ap_int<32> v32 = v30 - v31;	// L30
      ap_int<32> v33 = v18[v28];	// L31
      ap_int<32> v34 = v32 * v32;	// L32
      ap_int<32> v35 = v33 + v34;	// L33
      v18[v28] = v35;	// L34
    }
    ap_int<32> v36 = v18[v28];	// L36
    ap_int<32> v37 = v36 / v14;	// L37
    v18[v28] = v37;	// L38
    ap_int<32> v38;
    polybench_isqrt(v37, &v38);	// L39
    v18[v28] = v38;	// L40
    bool v39 = v38 <= (ap_int<32>)0;	// L41
    if (v39) {	// L42
      v18[v28] = (ap_int<32>)1;	// L43
    }
  }
  for (int v40 = 0; v40 < 48; v40 += 1) {	// L46
    #pragma HLS unroll off=true
    for (int v41 = 0; v41 < 48; v41 += 1) {	// L47
      #pragma HLS unroll off=true
      ap_int<32> v42;
      polybench_isqrt(v14, &v42);	// L48
      ap_int<32> v43 = v18[v41];	// L49
      ap_int<32> v44 = v42 * v43;	// L50
      bool v45 = v44 == (ap_int<32>)0;	// L51
      ap_int<32> v46 = v45 ? (ap_int<32>)1 : v44;	// L52
      ap_int<32> v47 = v15[v40][v41];	// L53
      ap_int<32> v48 = v17[v41];	// L54
      ap_int<32> v49 = v47 - v48;	// L55
      ap_int<32> v50 = v49 / v46;	// L56
      v15[v40][v41] = v50;	// L57
    }
  }
  v16[47][47] = (ap_int<32>)1;	// L60
}

