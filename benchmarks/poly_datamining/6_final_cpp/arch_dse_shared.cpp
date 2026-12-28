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

void fn_138(
  ap_int<32> v0,
  ap_int<32> v1[48][48],
  ap_int<32> v2[48]
) {	// L6, [0,726)
  #pragma HLS inline off
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v0 bundle=ctrl
  #pragma HLS array_partition variable=v1 cyclic factor=2 dim=1
  #pragma HLS array_partition variable=v1 cyclic factor=8 dim=2
  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS array_partition variable=v2 cyclic factor=8 dim=1
  #pragma HLS resource variable=v2 core=ram_t2p_bram

  for (int v3 = 0; v3 < 24; v3 += 1) {	// L10, [0,724), iterCycle=7, II=5
    for (int v4 = 0; v4 < 6; v4 += 1) {	// L11, [0,34), iterCycle=7, II=5
      #pragma HLS pipeline II=5
      int v5 = (v3 * 2);	// L12, [4,4)
      bool v6 = v5 == (int)0;	// L13, [4,4)
      if (v6) {	// L14, [4,7)
        v2[(v4 * 8)] = (ap_int<32>)0;	// L15, [4,5)
      }
      ap_int<32> v7 = v2[(v4 * 8)];	// L17, [0,2)
      ap_int<32> v8 = v1[(v3 * 2)][(v4 * 8)];	// L18, [0,2)
      ap_int<32> v9 = v7 + v8;	// L19, [2,2)
      v2[(v4 * 8)] = v9;	// L20, [2,3)
      int v10 = (int)0 - v5;	// L21, [5,5)
      ap_int<32> v11 = v10;	// L22, [5,5)
      ap_int<32> v12 = v11 + (ap_int<32>)47;	// L23, [5,5)
      bool v13 = v12 == (ap_int<32>)0;	// L24, [5,5)
      if (v13) {	// L25, [5,7)
        ap_int<32> v14 = v9 / v0;	// L26, [5,5)
        v2[(v4 * 8)] = v14;	// L27, [5,6)
      }
      if (v6) {	// L29, [4,7)
        v2[((v4 * 8) + 1)] = (ap_int<32>)0;	// L30, [4,5)
      }
      ap_int<32> v15 = v2[((v4 * 8) + 1)];	// L32, [0,2)
      ap_int<32> v16 = v1[(v3 * 2)][((v4 * 8) + 1)];	// L33, [0,2)
      ap_int<32> v17 = v15 + v16;	// L34, [2,2)
      v2[((v4 * 8) + 1)] = v17;	// L35, [2,3)
      if (v13) {	// L36, [5,7)
        ap_int<32> v18 = v17 / v0;	// L37, [5,5)
        v2[((v4 * 8) + 1)] = v18;	// L38, [5,6)
      }
      if (v6) {	// L40, [4,7)
        v2[((v4 * 8) + 2)] = (ap_int<32>)0;	// L41, [4,5)
      }
      ap_int<32> v19 = v2[((v4 * 8) + 2)];	// L43, [0,2)
      ap_int<32> v20 = v1[(v3 * 2)][((v4 * 8) + 2)];	// L44, [0,2)
      ap_int<32> v21 = v19 + v20;	// L45, [2,2)
      v2[((v4 * 8) + 2)] = v21;	// L46, [2,3)
      if (v13) {	// L47, [5,7)
        ap_int<32> v22 = v21 / v0;	// L48, [5,5)
        v2[((v4 * 8) + 2)] = v22;	// L49, [5,6)
      }
      if (v6) {	// L51, [4,7)
        v2[((v4 * 8) + 3)] = (ap_int<32>)0;	// L52, [4,5)
      }
      ap_int<32> v23 = v2[((v4 * 8) + 3)];	// L54, [0,2)
      ap_int<32> v24 = v1[(v3 * 2)][((v4 * 8) + 3)];	// L55, [0,2)
      ap_int<32> v25 = v23 + v24;	// L56, [2,2)
      v2[((v4 * 8) + 3)] = v25;	// L57, [2,3)
      if (v13) {	// L58, [5,7)
        ap_int<32> v26 = v25 / v0;	// L59, [5,5)
        v2[((v4 * 8) + 3)] = v26;	// L60, [5,6)
      }
      if (v6) {	// L62, [4,7)
        v2[((v4 * 8) + 4)] = (ap_int<32>)0;	// L63, [4,5)
      }
      ap_int<32> v27 = v2[((v4 * 8) + 4)];	// L65, [0,2)
      ap_int<32> v28 = v1[(v3 * 2)][((v4 * 8) + 4)];	// L66, [0,2)
      ap_int<32> v29 = v27 + v28;	// L67, [2,2)
      v2[((v4 * 8) + 4)] = v29;	// L68, [2,3)
      if (v13) {	// L69, [5,7)
        ap_int<32> v30 = v29 / v0;	// L70, [5,5)
        v2[((v4 * 8) + 4)] = v30;	// L71, [5,6)
      }
      if (v6) {	// L73, [4,7)
        v2[((v4 * 8) + 5)] = (ap_int<32>)0;	// L74, [4,5)
      }
      ap_int<32> v31 = v2[((v4 * 8) + 5)];	// L76, [0,2)
      ap_int<32> v32 = v1[(v3 * 2)][((v4 * 8) + 5)];	// L77, [0,2)
      ap_int<32> v33 = v31 + v32;	// L78, [2,2)
      v2[((v4 * 8) + 5)] = v33;	// L79, [2,3)
      if (v13) {	// L80, [5,7)
        ap_int<32> v34 = v33 / v0;	// L81, [5,5)
        v2[((v4 * 8) + 5)] = v34;	// L82, [5,6)
      }
      if (v6) {	// L84, [4,7)
        v2[((v4 * 8) + 6)] = (ap_int<32>)0;	// L85, [4,5)
      }
      ap_int<32> v35 = v2[((v4 * 8) + 6)];	// L87, [0,2)
      ap_int<32> v36 = v1[(v3 * 2)][((v4 * 8) + 6)];	// L88, [0,2)
      ap_int<32> v37 = v35 + v36;	// L89, [2,2)
      v2[((v4 * 8) + 6)] = v37;	// L90, [2,3)
      if (v13) {	// L91, [5,7)
        ap_int<32> v38 = v37 / v0;	// L92, [5,5)
        v2[((v4 * 8) + 6)] = v38;	// L93, [5,6)
      }
      if (v6) {	// L95, [4,7)
        v2[((v4 * 8) + 7)] = (ap_int<32>)0;	// L96, [4,5)
      }
      ap_int<32> v39 = v2[((v4 * 8) + 7)];	// L98, [0,2)
      ap_int<32> v40 = v1[(v3 * 2)][((v4 * 8) + 7)];	// L99, [0,2)
      ap_int<32> v41 = v39 + v40;	// L100, [2,2)
      v2[((v4 * 8) + 7)] = v41;	// L101, [2,3)
      if (v13) {	// L102, [5,7)
        ap_int<32> v42 = v41 / v0;	// L103, [5,5)
        v2[((v4 * 8) + 7)] = v42;	// L104, [5,6)
      }
      int v43 = ((v3 * 2) + 1);	// L106, [6,6)
      bool v44 = v43 == (int)0;	// L107, [6,6)
      if (v44) {	// L108, [6,7)
        v2[(v4 * 8)] = (ap_int<32>)0;	// L109, [6,7)
      }
      ap_int<32> v45 = v2[(v4 * 8)];	// L111, [3,5)
      ap_int<32> v46 = v1[((v3 * 2) + 1)][(v4 * 8)];	// L112, [3,5)
      ap_int<32> v47 = v45 + v46;	// L113, [5,5)
      v2[(v4 * 8)] = v47;	// L114, [5,6)
      int v48 = (int)0 - v43;	// L115, [6,6)
      ap_int<32> v49 = v48;	// L116, [6,6)
      ap_int<32> v50 = v49 + (ap_int<32>)47;	// L117, [6,6)
      bool v51 = v50 == (ap_int<32>)0;	// L118, [6,6)
      if (v51) {	// L119, [6,7)
        ap_int<32> v52 = v47 / v0;	// L120, [6,6)
        v2[(v4 * 8)] = v52;	// L121, [6,7)
      }
      if (v44) {	// L123, [6,7)
        v2[((v4 * 8) + 1)] = (ap_int<32>)0;	// L124, [6,7)
      }
      ap_int<32> v53 = v2[((v4 * 8) + 1)];	// L126, [3,5)
      ap_int<32> v54 = v1[((v3 * 2) + 1)][((v4 * 8) + 1)];	// L127, [3,5)
      ap_int<32> v55 = v53 + v54;	// L128, [5,5)
      v2[((v4 * 8) + 1)] = v55;	// L129, [5,6)
      if (v51) {	// L130, [6,7)
        ap_int<32> v56 = v55 / v0;	// L131, [6,6)
        v2[((v4 * 8) + 1)] = v56;	// L132, [6,7)
      }
      if (v44) {	// L134, [6,7)
        v2[((v4 * 8) + 2)] = (ap_int<32>)0;	// L135, [6,7)
      }
      ap_int<32> v57 = v2[((v4 * 8) + 2)];	// L137, [3,5)
      ap_int<32> v58 = v1[((v3 * 2) + 1)][((v4 * 8) + 2)];	// L138, [3,5)
      ap_int<32> v59 = v57 + v58;	// L139, [5,5)
      v2[((v4 * 8) + 2)] = v59;	// L140, [5,6)
      if (v51) {	// L141, [6,7)
        ap_int<32> v60 = v59 / v0;	// L142, [6,6)
        v2[((v4 * 8) + 2)] = v60;	// L143, [6,7)
      }
      if (v44) {	// L145, [6,7)
        v2[((v4 * 8) + 3)] = (ap_int<32>)0;	// L146, [6,7)
      }
      ap_int<32> v61 = v2[((v4 * 8) + 3)];	// L148, [3,5)
      ap_int<32> v62 = v1[((v3 * 2) + 1)][((v4 * 8) + 3)];	// L149, [3,5)
      ap_int<32> v63 = v61 + v62;	// L150, [5,5)
      v2[((v4 * 8) + 3)] = v63;	// L151, [5,6)
      if (v51) {	// L152, [6,7)
        ap_int<32> v64 = v63 / v0;	// L153, [6,6)
        v2[((v4 * 8) + 3)] = v64;	// L154, [6,7)
      }
      if (v44) {	// L156, [6,7)
        v2[((v4 * 8) + 4)] = (ap_int<32>)0;	// L157, [6,7)
      }
      ap_int<32> v65 = v2[((v4 * 8) + 4)];	// L159, [3,5)
      ap_int<32> v66 = v1[((v3 * 2) + 1)][((v4 * 8) + 4)];	// L160, [3,5)
      ap_int<32> v67 = v65 + v66;	// L161, [5,5)
      v2[((v4 * 8) + 4)] = v67;	// L162, [5,6)
      if (v51) {	// L163, [6,7)
        ap_int<32> v68 = v67 / v0;	// L164, [6,6)
        v2[((v4 * 8) + 4)] = v68;	// L165, [6,7)
      }
      if (v44) {	// L167, [6,7)
        v2[((v4 * 8) + 5)] = (ap_int<32>)0;	// L168, [6,7)
      }
      ap_int<32> v69 = v2[((v4 * 8) + 5)];	// L170, [3,5)
      ap_int<32> v70 = v1[((v3 * 2) + 1)][((v4 * 8) + 5)];	// L171, [3,5)
      ap_int<32> v71 = v69 + v70;	// L172, [5,5)
      v2[((v4 * 8) + 5)] = v71;	// L173, [5,6)
      if (v51) {	// L174, [6,7)
        ap_int<32> v72 = v71 / v0;	// L175, [6,6)
        v2[((v4 * 8) + 5)] = v72;	// L176, [6,7)
      }
      if (v44) {	// L178, [6,7)
        v2[((v4 * 8) + 6)] = (ap_int<32>)0;	// L179, [6,7)
      }
      ap_int<32> v73 = v2[((v4 * 8) + 6)];	// L181, [3,5)
      ap_int<32> v74 = v1[((v3 * 2) + 1)][((v4 * 8) + 6)];	// L182, [3,5)
      ap_int<32> v75 = v73 + v74;	// L183, [5,5)
      v2[((v4 * 8) + 6)] = v75;	// L184, [5,6)
      if (v51) {	// L185, [6,7)
        ap_int<32> v76 = v75 / v0;	// L186, [6,6)
        v2[((v4 * 8) + 6)] = v76;	// L187, [6,7)
      }
      if (v44) {	// L189, [6,7)
        v2[((v4 * 8) + 7)] = (ap_int<32>)0;	// L190, [6,7)
      }
      ap_int<32> v77 = v2[((v4 * 8) + 7)];	// L192, [3,5)
      ap_int<32> v78 = v1[((v3 * 2) + 1)][((v4 * 8) + 7)];	// L193, [3,5)
      ap_int<32> v79 = v77 + v78;	// L194, [5,5)
      v2[((v4 * 8) + 7)] = v79;	// L195, [5,6)
      if (v51) {	// L196, [6,7)
        ap_int<32> v80 = v79 / v0;	// L197, [6,6)
        v2[((v4 * 8) + 7)] = v80;	// L198, [6,7)
      }
    }
  }
}

void fn_1(
  ap_int<32> v14,
  ap_int<32> *v15
) {	// L28
  #pragma HLS inline off
  ap_int<32> v16[1];	// L33
  v16[0] = (ap_int<32>)0;	// L34
  for (int v17 = 0; v17 < 16; v17 += 1) {	// L35
    ap_int<32> v18 = v16[0];	// L36
    ap_int<32> v19 = v17;	// L37
    ap_int<32> v20 = (ap_int<32>)15 - v19;	// L38
    ap_int<32> v21 = (ap_int<32>)1 << v20;	// L39
    ap_int<32> v22 = v18 | v21;	// L40
    bool v23 = v22 <= (ap_int<32>)46340;	// L41
    ap_int<32> v24;
    if (v23) {	// L42
      ap_int<32> v25 = v22 * v22;	// L43
      bool v26 = v25 <= v14;	// L44
      ap_int<32> v27 = v26 ? v22 : v18;	// L45
      v24 = v27;	// L46
    } else {
      v24 = v18;	// L48
    }
    v16[0] = v24;	// L50
  }
  *v15 = v16[0];	// L52
}

void top_p0(
  ap_int<32> v28,
  ap_int<32> v29[48][48],
  ap_int<32> v30[48][48],
  ap_int<32> v31[48],
  ap_int<32> v32[48]
) {	// L55
  #pragma HLS resource variable=v29 core=ram_t2p_bram

  #pragma HLS resource variable=v30 core=ram_t2p_bram

  #pragma HLS resource variable=v31 core=ram_t2p_bram

  #pragma HLS resource variable=v32 core=ram_t2p_bram

  fn_138(v28, v29, v31);	// L58
  for (int v33 = 0; v33 < 48; v33 += 1) {	// L59
    v32[v33] = (ap_int<32>)0;	// L60
    for (int v34 = 0; v34 < 48; v34 += 1) {	// L61
      ap_int<32> v35 = v32[v33];	// L62
      ap_int<32> v36 = v29[v34][v33];	// L63
      ap_int<32> v37 = v31[v33];	// L64
      ap_int<32> v38 = v36 - v37;	// L65
      ap_int<32> v39 = v38 * v38;	// L66
      ap_int<32> v40 = v35 + v39;	// L67
      v32[v33] = v40;	// L68
    }
    ap_int<32> v41 = v32[v33];	// L70
    ap_int<32> v42 = v41 / v28;	// L71
    v32[v33] = v42;	// L72
    ap_int<32> v43;
    fn_1(v42, &v43);	// L73
    v32[v33] = v43;	// L74
    bool v44 = v43 <= (ap_int<32>)0;	// L75
    if (v44) {	// L76
      v32[v33] = (ap_int<32>)1;	// L77
    }
  }
  for (int v45 = 0; v45 < 48; v45 += 1) {	// L80
    for (int v46 = 0; v46 < 48; v46 += 1) {	// L81
      ap_int<32> v47 = v29[v45][v46];	// L82
      ap_int<32> v48 = v31[v46];	// L83
      ap_int<32> v49 = v47 - v48;	// L84
      ap_int<32> v50;
      fn_1(v28, &v50);	// L85
      ap_int<32> v51 = v32[v46];	// L86
      ap_int<32> v52 = v50 * v51;	// L87
      bool v53 = v52 == (ap_int<32>)0;	// L88
      ap_int<32> v54;
      fn_1(v28, &v54);	// L89
      ap_int<32> v55 = v32[v46];	// L90
      ap_int<32> v56 = v54 * v55;	// L91
      ap_int<32> v57 = v53 ? (ap_int<32>)1 : v56;	// L92
      ap_int<32> v58 = v49 / v57;	// L93
      v29[v45][v46] = v58;	// L94
    }
  }
  v30[47][47] = (ap_int<32>)1;	// L97
}

void top_p1(
  ap_int<32> v59,
  ap_int<32> v60[48][48],
  ap_int<32> v61[48][48],
  ap_int<32> v62[48]
) {	// L100
  #pragma HLS resource variable=v60 core=ram_t2p_bram

  #pragma HLS resource variable=v61 core=ram_t2p_bram

  #pragma HLS resource variable=v62 core=ram_t2p_bram

  fn_138(v59, v60, v62);	// L104
  for (int v63 = 0; v63 < 48; v63 += 1) {	// L105
    for (int v64 = 0; v64 < 48; v64 += 1) {	// L106
      ap_int<32> v65 = v60[v63][v64];	// L107
      ap_int<32> v66 = v62[v64];	// L108
      ap_int<32> v67 = v65 - v66;	// L109
      v60[v63][v64] = v67;	// L110
    }
  }
  for (int v68 = 0; v68 < 48; v68 += 1) {	// L113
    for (int v69 = 0; v69 < 48; v69 += 1) {	// L114
      for (int v70 = 0; v70 < 48; v70 += 1) {	// L115
        int v71 = (int)0 - v68;	// L116
        int v72 = v71 + v69;	// L117
        bool v73 = v72 >= (int)0;	// L118
        if (v73) {	// L119
          bool v74 = v70 == (int)0;	// L120
          if (v74) {	// L121
            v61[v68][v69] = (ap_int<32>)0;	// L122
          }
          ap_int<32> v75 = v61[v68][v69];	// L124
          ap_int<32> v76 = v60[v70][v68];	// L125
          ap_int<32> v77 = v60[v70][v69];	// L126
          ap_int<32> v78 = v76 * v77;	// L127
          ap_int<32> v79 = v75 + v78;	// L128
          v61[v68][v69] = v79;	// L129
          int v80 = (int)0 - v70;	// L130
          ap_int<32> v81 = v80;	// L131
          ap_int<32> v82 = v81 + (ap_int<32>)47;	// L132
          bool v83 = v82 == (ap_int<32>)0;	// L133
          if (v83) {	// L134
            ap_int<32> v84 = v61[v68][v69];	// L135
            v61[v69][v68] = v84;	// L136
          }
        }
      }
    }
  }
}

/// This is top function.
void top(
  ap_int<32> v85,
  ap_int<32> v86[48][48],
  ap_int<32> v87[48][48],
  ap_int<32> v88[48],
  ap_int<32> v89[48],
  ap_int<32> v90,
  ap_int<32> v91[48][48],
  ap_int<32> v92[48][48],
  ap_int<32> v93[48]
) {	// L144
#pragma HLS allocation function instances = fn_1 limit = 1
#pragma HLS allocation function instances = fn_138 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v85 bundle=ctrl
  #pragma HLS interface s_axilite port=v90 bundle=ctrl
  #pragma HLS resource variable=v86 core=ram_t2p_bram

  #pragma HLS resource variable=v87 core=ram_t2p_bram

  #pragma HLS resource variable=v88 core=ram_t2p_bram

  #pragma HLS resource variable=v89 core=ram_t2p_bram

  #pragma HLS resource variable=v91 core=ram_t2p_bram

  #pragma HLS resource variable=v92 core=ram_t2p_bram

  #pragma HLS resource variable=v93 core=ram_t2p_bram

  top_p0(v85, v86, v87, v88, v89);	// L145
  top_p1(v90, v91, v92, v93);	// L146
}

