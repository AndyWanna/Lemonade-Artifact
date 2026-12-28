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

void top_p0_part0(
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

  for (int v33 = 0; v33 < 48; v33 += 1) {	// L58
    v32[v33] = (ap_int<32>)0;	// L59
    for (int v34 = 0; v34 < 48; v34 += 1) {	// L60
      ap_int<32> v35 = v32[v33];	// L61
      ap_int<32> v36 = v29[v34][v33];	// L62
      ap_int<32> v37 = v31[v33];	// L63
      ap_int<32> v38 = v36 - v37;	// L64
      ap_int<32> v39 = v38 * v38;	// L65
      ap_int<32> v40 = v35 + v39;	// L66
      v32[v33] = v40;	// L67
    }
    ap_int<32> v41 = v32[v33];	// L69
    ap_int<32> v42 = v41 / v28;	// L70
    v32[v33] = v42;	// L71
    ap_int<32> v43;
    fn_1(v42, &v43);	// L72
    v32[v33] = v43;	// L73
    bool v44 = v43 <= (ap_int<32>)0;	// L74
    if (v44) {	// L75
      v32[v33] = (ap_int<32>)1;	// L76
    }
  }
  for (int v45 = 0; v45 < 48; v45 += 1) {	// L79
    for (int v46 = 0; v46 < 48; v46 += 1) {	// L80
      ap_int<32> v47 = v29[v45][v46];	// L81
      ap_int<32> v48 = v31[v46];	// L82
      ap_int<32> v49 = v47 - v48;	// L83
      ap_int<32> v50;
      fn_1(v28, &v50);	// L84
      ap_int<32> v51 = v32[v46];	// L85
      ap_int<32> v52 = v50 * v51;	// L86
      bool v53 = v52 == (ap_int<32>)0;	// L87
      ap_int<32> v54;
      fn_1(v28, &v54);	// L88
      ap_int<32> v55 = v32[v46];	// L89
      ap_int<32> v56 = v54 * v55;	// L90
      ap_int<32> v57 = v53 ? (ap_int<32>)1 : v56;	// L91
      ap_int<32> v58 = v49 / v57;	// L92
      v29[v45][v46] = v58;	// L93
    }
  }
  v30[47][47] = (ap_int<32>)1;	// L96
}

void top_p0(
  ap_int<32> v59,
  ap_int<32> v60[48][48],
  ap_int<32> v61[48][48],
  ap_int<32> v62[48],
  ap_int<32> v63[48]
) {	// L99
  #pragma HLS resource variable=v60 core=ram_t2p_bram

  #pragma HLS resource variable=v61 core=ram_t2p_bram

  #pragma HLS resource variable=v62 core=ram_t2p_bram

  #pragma HLS resource variable=v63 core=ram_t2p_bram

  fn_138(v59, v60, v62);	// L100
  top_p0_part0(v59, v60, v61, v62, v63);	// L101
}

void top_p1_part0(
  ap_int<32> v0[48][48],
  ap_int<32> v1[48][48],
  ap_int<32> v2[48]
) {	// L4, [0,442473)
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS array_partition variable=v0 cyclic factor=6 dim=1
  #pragma HLS array_partition variable=v0 cyclic factor=8 dim=2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v1 core=ram_t2p_bram

  #pragma HLS array_partition variable=v2 cyclic factor=8 dim=1
  #pragma HLS resource variable=v2 core=ram_t2p_bram

  for (int v3 = 0; v3 < 8; v3 += 1) {	// L8, [0,99), iterCycle=3, II=2
    for (int v4 = 0; v4 < 6; v4 += 1) {	// L9, [442372,442387), iterCycle=3, II=2
      #pragma HLS pipeline II=2
      ap_int<32> v5 = v0[(v3 * 6)][(v4 * 8)];	// L10, [0,2)
      ap_int<32> v6 = v2[(v4 * 8)];	// L11, [0,2)
      ap_int<32> v7 = v5 - v6;	// L12, [2,2)
      v0[(v3 * 6)][(v4 * 8)] = v7;	// L13, [2,3)
      ap_int<32> v8 = v0[(v3 * 6)][((v4 * 8) + 1)];	// L14, [0,2)
      ap_int<32> v9 = v2[((v4 * 8) + 1)];	// L15, [0,2)
      ap_int<32> v10 = v8 - v9;	// L16, [2,2)
      v0[(v3 * 6)][((v4 * 8) + 1)] = v10;	// L17, [2,3)
      ap_int<32> v11 = v0[(v3 * 6)][((v4 * 8) + 2)];	// L18, [0,2)
      ap_int<32> v12 = v2[((v4 * 8) + 2)];	// L19, [0,2)
      ap_int<32> v13 = v11 - v12;	// L20, [2,2)
      v0[(v3 * 6)][((v4 * 8) + 2)] = v13;	// L21, [2,3)
      ap_int<32> v14 = v0[(v3 * 6)][((v4 * 8) + 3)];	// L22, [0,2)
      ap_int<32> v15 = v2[((v4 * 8) + 3)];	// L23, [0,2)
      ap_int<32> v16 = v14 - v15;	// L24, [2,2)
      v0[(v3 * 6)][((v4 * 8) + 3)] = v16;	// L25, [2,3)
      ap_int<32> v17 = v0[(v3 * 6)][((v4 * 8) + 4)];	// L26, [0,2)
      ap_int<32> v18 = v2[((v4 * 8) + 4)];	// L27, [0,2)
      ap_int<32> v19 = v17 - v18;	// L28, [2,2)
      v0[(v3 * 6)][((v4 * 8) + 4)] = v19;	// L29, [2,3)
      ap_int<32> v20 = v0[(v3 * 6)][((v4 * 8) + 5)];	// L30, [0,2)
      ap_int<32> v21 = v2[((v4 * 8) + 5)];	// L31, [0,2)
      ap_int<32> v22 = v20 - v21;	// L32, [2,2)
      v0[(v3 * 6)][((v4 * 8) + 5)] = v22;	// L33, [2,3)
      ap_int<32> v23 = v0[(v3 * 6)][((v4 * 8) + 6)];	// L34, [0,2)
      ap_int<32> v24 = v2[((v4 * 8) + 6)];	// L35, [0,2)
      ap_int<32> v25 = v23 - v24;	// L36, [2,2)
      v0[(v3 * 6)][((v4 * 8) + 6)] = v25;	// L37, [2,3)
      ap_int<32> v26 = v0[(v3 * 6)][((v4 * 8) + 7)];	// L38, [0,2)
      ap_int<32> v27 = v2[((v4 * 8) + 7)];	// L39, [0,2)
      ap_int<32> v28 = v26 - v27;	// L40, [2,2)
      v0[(v3 * 6)][((v4 * 8) + 7)] = v28;	// L41, [2,3)
      ap_int<32> v29 = v0[((v3 * 6) + 1)][(v4 * 8)];	// L42, [0,2)
      ap_int<32> v30 = v29 - v6;	// L43, [2,2)
      v0[((v3 * 6) + 1)][(v4 * 8)] = v30;	// L44, [2,3)
      ap_int<32> v31 = v0[((v3 * 6) + 1)][((v4 * 8) + 1)];	// L45, [0,2)
      ap_int<32> v32 = v31 - v9;	// L46, [2,2)
      v0[((v3 * 6) + 1)][((v4 * 8) + 1)] = v32;	// L47, [2,3)
      ap_int<32> v33 = v0[((v3 * 6) + 1)][((v4 * 8) + 2)];	// L48, [0,2)
      ap_int<32> v34 = v33 - v12;	// L49, [2,2)
      v0[((v3 * 6) + 1)][((v4 * 8) + 2)] = v34;	// L50, [2,3)
      ap_int<32> v35 = v0[((v3 * 6) + 1)][((v4 * 8) + 3)];	// L51, [0,2)
      ap_int<32> v36 = v35 - v15;	// L52, [2,2)
      v0[((v3 * 6) + 1)][((v4 * 8) + 3)] = v36;	// L53, [2,3)
      ap_int<32> v37 = v0[((v3 * 6) + 1)][((v4 * 8) + 4)];	// L54, [0,2)
      ap_int<32> v38 = v37 - v18;	// L55, [2,2)
      v0[((v3 * 6) + 1)][((v4 * 8) + 4)] = v38;	// L56, [2,3)
      ap_int<32> v39 = v0[((v3 * 6) + 1)][((v4 * 8) + 5)];	// L57, [0,2)
      ap_int<32> v40 = v39 - v21;	// L58, [2,2)
      v0[((v3 * 6) + 1)][((v4 * 8) + 5)] = v40;	// L59, [2,3)
      ap_int<32> v41 = v0[((v3 * 6) + 1)][((v4 * 8) + 6)];	// L60, [0,2)
      ap_int<32> v42 = v41 - v24;	// L61, [2,2)
      v0[((v3 * 6) + 1)][((v4 * 8) + 6)] = v42;	// L62, [2,3)
      ap_int<32> v43 = v0[((v3 * 6) + 1)][((v4 * 8) + 7)];	// L63, [0,2)
      ap_int<32> v44 = v43 - v27;	// L64, [2,2)
      v0[((v3 * 6) + 1)][((v4 * 8) + 7)] = v44;	// L65, [2,3)
      ap_int<32> v45 = v0[((v3 * 6) + 2)][(v4 * 8)];	// L66, [0,2)
      ap_int<32> v46 = v45 - v6;	// L67, [2,2)
      v0[((v3 * 6) + 2)][(v4 * 8)] = v46;	// L68, [2,3)
      ap_int<32> v47 = v0[((v3 * 6) + 2)][((v4 * 8) + 1)];	// L69, [0,2)
      ap_int<32> v48 = v47 - v9;	// L70, [2,2)
      v0[((v3 * 6) + 2)][((v4 * 8) + 1)] = v48;	// L71, [2,3)
      ap_int<32> v49 = v0[((v3 * 6) + 2)][((v4 * 8) + 2)];	// L72, [0,2)
      ap_int<32> v50 = v49 - v12;	// L73, [2,2)
      v0[((v3 * 6) + 2)][((v4 * 8) + 2)] = v50;	// L74, [2,3)
      ap_int<32> v51 = v0[((v3 * 6) + 2)][((v4 * 8) + 3)];	// L75, [0,2)
      ap_int<32> v52 = v51 - v15;	// L76, [2,2)
      v0[((v3 * 6) + 2)][((v4 * 8) + 3)] = v52;	// L77, [2,3)
      ap_int<32> v53 = v0[((v3 * 6) + 2)][((v4 * 8) + 4)];	// L78, [0,2)
      ap_int<32> v54 = v53 - v18;	// L79, [2,2)
      v0[((v3 * 6) + 2)][((v4 * 8) + 4)] = v54;	// L80, [2,3)
      ap_int<32> v55 = v0[((v3 * 6) + 2)][((v4 * 8) + 5)];	// L81, [0,2)
      ap_int<32> v56 = v55 - v21;	// L82, [2,2)
      v0[((v3 * 6) + 2)][((v4 * 8) + 5)] = v56;	// L83, [2,3)
      ap_int<32> v57 = v0[((v3 * 6) + 2)][((v4 * 8) + 6)];	// L84, [0,2)
      ap_int<32> v58 = v57 - v24;	// L85, [2,2)
      v0[((v3 * 6) + 2)][((v4 * 8) + 6)] = v58;	// L86, [2,3)
      ap_int<32> v59 = v0[((v3 * 6) + 2)][((v4 * 8) + 7)];	// L87, [0,2)
      ap_int<32> v60 = v59 - v27;	// L88, [2,2)
      v0[((v3 * 6) + 2)][((v4 * 8) + 7)] = v60;	// L89, [2,3)
      ap_int<32> v61 = v0[((v3 * 6) + 3)][(v4 * 8)];	// L90, [0,2)
      ap_int<32> v62 = v61 - v6;	// L91, [2,2)
      v0[((v3 * 6) + 3)][(v4 * 8)] = v62;	// L92, [2,3)
      ap_int<32> v63 = v0[((v3 * 6) + 3)][((v4 * 8) + 1)];	// L93, [0,2)
      ap_int<32> v64 = v63 - v9;	// L94, [2,2)
      v0[((v3 * 6) + 3)][((v4 * 8) + 1)] = v64;	// L95, [2,3)
      ap_int<32> v65 = v0[((v3 * 6) + 3)][((v4 * 8) + 2)];	// L96, [0,2)
      ap_int<32> v66 = v65 - v12;	// L97, [2,2)
      v0[((v3 * 6) + 3)][((v4 * 8) + 2)] = v66;	// L98, [2,3)
      ap_int<32> v67 = v0[((v3 * 6) + 3)][((v4 * 8) + 3)];	// L99, [0,2)
      ap_int<32> v68 = v67 - v15;	// L100, [2,2)
      v0[((v3 * 6) + 3)][((v4 * 8) + 3)] = v68;	// L101, [2,3)
      ap_int<32> v69 = v0[((v3 * 6) + 3)][((v4 * 8) + 4)];	// L102, [0,2)
      ap_int<32> v70 = v69 - v18;	// L103, [2,2)
      v0[((v3 * 6) + 3)][((v4 * 8) + 4)] = v70;	// L104, [2,3)
      ap_int<32> v71 = v0[((v3 * 6) + 3)][((v4 * 8) + 5)];	// L105, [0,2)
      ap_int<32> v72 = v71 - v21;	// L106, [2,2)
      v0[((v3 * 6) + 3)][((v4 * 8) + 5)] = v72;	// L107, [2,3)
      ap_int<32> v73 = v0[((v3 * 6) + 3)][((v4 * 8) + 6)];	// L108, [0,2)
      ap_int<32> v74 = v73 - v24;	// L109, [2,2)
      v0[((v3 * 6) + 3)][((v4 * 8) + 6)] = v74;	// L110, [2,3)
      ap_int<32> v75 = v0[((v3 * 6) + 3)][((v4 * 8) + 7)];	// L111, [0,2)
      ap_int<32> v76 = v75 - v27;	// L112, [2,2)
      v0[((v3 * 6) + 3)][((v4 * 8) + 7)] = v76;	// L113, [2,3)
      ap_int<32> v77 = v0[((v3 * 6) + 4)][(v4 * 8)];	// L114, [0,2)
      ap_int<32> v78 = v77 - v6;	// L115, [2,2)
      v0[((v3 * 6) + 4)][(v4 * 8)] = v78;	// L116, [2,3)
      ap_int<32> v79 = v0[((v3 * 6) + 4)][((v4 * 8) + 1)];	// L117, [0,2)
      ap_int<32> v80 = v79 - v9;	// L118, [2,2)
      v0[((v3 * 6) + 4)][((v4 * 8) + 1)] = v80;	// L119, [2,3)
      ap_int<32> v81 = v0[((v3 * 6) + 4)][((v4 * 8) + 2)];	// L120, [0,2)
      ap_int<32> v82 = v81 - v12;	// L121, [2,2)
      v0[((v3 * 6) + 4)][((v4 * 8) + 2)] = v82;	// L122, [2,3)
      ap_int<32> v83 = v0[((v3 * 6) + 4)][((v4 * 8) + 3)];	// L123, [0,2)
      ap_int<32> v84 = v83 - v15;	// L124, [2,2)
      v0[((v3 * 6) + 4)][((v4 * 8) + 3)] = v84;	// L125, [2,3)
      ap_int<32> v85 = v0[((v3 * 6) + 4)][((v4 * 8) + 4)];	// L126, [0,2)
      ap_int<32> v86 = v85 - v18;	// L127, [2,2)
      v0[((v3 * 6) + 4)][((v4 * 8) + 4)] = v86;	// L128, [2,3)
      ap_int<32> v87 = v0[((v3 * 6) + 4)][((v4 * 8) + 5)];	// L129, [0,2)
      ap_int<32> v88 = v87 - v21;	// L130, [2,2)
      v0[((v3 * 6) + 4)][((v4 * 8) + 5)] = v88;	// L131, [2,3)
      ap_int<32> v89 = v0[((v3 * 6) + 4)][((v4 * 8) + 6)];	// L132, [0,2)
      ap_int<32> v90 = v89 - v24;	// L133, [2,2)
      v0[((v3 * 6) + 4)][((v4 * 8) + 6)] = v90;	// L134, [2,3)
      ap_int<32> v91 = v0[((v3 * 6) + 4)][((v4 * 8) + 7)];	// L135, [0,2)
      ap_int<32> v92 = v91 - v27;	// L136, [2,2)
      v0[((v3 * 6) + 4)][((v4 * 8) + 7)] = v92;	// L137, [2,3)
      ap_int<32> v93 = v0[((v3 * 6) + 5)][(v4 * 8)];	// L138, [0,2)
      ap_int<32> v94 = v93 - v6;	// L139, [2,2)
      v0[((v3 * 6) + 5)][(v4 * 8)] = v94;	// L140, [2,3)
      ap_int<32> v95 = v0[((v3 * 6) + 5)][((v4 * 8) + 1)];	// L141, [0,2)
      ap_int<32> v96 = v95 - v9;	// L142, [2,2)
      v0[((v3 * 6) + 5)][((v4 * 8) + 1)] = v96;	// L143, [2,3)
      ap_int<32> v97 = v0[((v3 * 6) + 5)][((v4 * 8) + 2)];	// L144, [0,2)
      ap_int<32> v98 = v97 - v12;	// L145, [2,2)
      v0[((v3 * 6) + 5)][((v4 * 8) + 2)] = v98;	// L146, [2,3)
      ap_int<32> v99 = v0[((v3 * 6) + 5)][((v4 * 8) + 3)];	// L147, [0,2)
      ap_int<32> v100 = v99 - v15;	// L148, [2,2)
      v0[((v3 * 6) + 5)][((v4 * 8) + 3)] = v100;	// L149, [2,3)
      ap_int<32> v101 = v0[((v3 * 6) + 5)][((v4 * 8) + 4)];	// L150, [0,2)
      ap_int<32> v102 = v101 - v18;	// L151, [2,2)
      v0[((v3 * 6) + 5)][((v4 * 8) + 4)] = v102;	// L152, [2,3)
      ap_int<32> v103 = v0[((v3 * 6) + 5)][((v4 * 8) + 5)];	// L153, [0,2)
      ap_int<32> v104 = v103 - v21;	// L154, [2,2)
      v0[((v3 * 6) + 5)][((v4 * 8) + 5)] = v104;	// L155, [2,3)
      ap_int<32> v105 = v0[((v3 * 6) + 5)][((v4 * 8) + 6)];	// L156, [0,2)
      ap_int<32> v106 = v105 - v24;	// L157, [2,2)
      v0[((v3 * 6) + 5)][((v4 * 8) + 6)] = v106;	// L158, [2,3)
      ap_int<32> v107 = v0[((v3 * 6) + 5)][((v4 * 8) + 7)];	// L159, [0,2)
      ap_int<32> v108 = v107 - v27;	// L160, [2,2)
      v0[((v3 * 6) + 5)][((v4 * 8) + 7)] = v108;	// L161, [2,3)
    }
  }
  for (int v109 = 0; v109 < 48; v109 += 1) {	// L164, [99,442471), iterCycle=6, II=4
    for (int v110 = 0; v110 < 48; v110 += 1) {	// L165, [0,9220), iterCycle=6, II=4
      for (int v111 = 0; v111 < 48; v111 += 1) {	// L166, [0,196), iterCycle=6, II=4
        #pragma HLS pipeline II=4
        int v112 = (int)0 - v109;	// L167, [0,0)
        int v113 = v112 + v111;	// L168, [0,0)
        bool v114 = v113 >= (int)0;	// L169, [0,0)
        if (v114) {	// L170, [0,6)
          bool v115 = v110 == (int)0;	// L171, [5,5)
          if (v115) {	// L172, [5,6)
            v1[v109][v111] = (ap_int<32>)0;	// L173, [5,6)
          }
          ap_int<32> v116 = v1[v109][v111];	// L175, [2,4)
          ap_int<32> v117 = v0[v110][v109];	// L176, [0,2)
          ap_int<32> v118 = v0[v110][v111];	// L177, [2,4)
          ap_int<32> v119 = v117 * v118;	// L178, [4,4)
          ap_int<32> v120 = v116 + v119;	// L179, [4,4)
          v1[v109][v111] = v120;	// L180, [4,5)
          int v121 = (int)0 - v110;	// L181, [3,3)
          ap_int<32> v122 = v121;	// L182, [3,3)
          ap_int<32> v123 = v122 + (ap_int<32>)47;	// L183, [3,3)
          bool v124 = v123 == (ap_int<32>)0;	// L184, [3,3)
          if (v124) {	// L185, [3,6)
            ap_int<32> v125 = v1[v109][v111];	// L186, [3,5)
            v1[v111][v109] = v125;	// L187, [5,6)
          }
        }
      }
    }
  }
}

void top_p1(
  ap_int<32> v89,
  ap_int<32> v90[48][48],
  ap_int<32> v91[48][48],
  ap_int<32> v92[48]
) {	// L147
  #pragma HLS resource variable=v90 core=ram_t2p_bram

  #pragma HLS resource variable=v91 core=ram_t2p_bram

  #pragma HLS resource variable=v92 core=ram_t2p_bram

  fn_138(v89, v90, v92);	// L148
  top_p1_part0(v90, v91, v92);	// L149
}

/// This is top function.
void top(
  ap_int<32> v93,
  ap_int<32> v94[48][48],
  ap_int<32> v95[48][48],
  ap_int<32> v96[48],
  ap_int<32> v97[48],
  ap_int<32> v98,
  ap_int<32> v99[48][48],
  ap_int<32> v100[48][48],
  ap_int<32> v101[48]
) {	// L152
#pragma HLS allocation function instances = fn_1 limit = 1
#pragma HLS allocation function instances = fn_138 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS interface s_axilite port=v93 bundle=ctrl
  #pragma HLS interface s_axilite port=v98 bundle=ctrl
  #pragma HLS resource variable=v94 core=ram_t2p_bram

  #pragma HLS resource variable=v95 core=ram_t2p_bram

  #pragma HLS resource variable=v96 core=ram_t2p_bram

  #pragma HLS resource variable=v97 core=ram_t2p_bram

  #pragma HLS resource variable=v99 core=ram_t2p_bram

  #pragma HLS resource variable=v100 core=ram_t2p_bram

  #pragma HLS resource variable=v101 core=ram_t2p_bram

  top_p0(v93, v94, v95, v96, v97);	// L153
  top_p1(v98, v99, v100, v101);	// L154
}

