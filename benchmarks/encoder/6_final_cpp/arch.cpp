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

void fn_2958(
  ap_int<32> v0[32][32],
  int v1,
  ap_int<32> v2[32][32],
  int v3,
  int v4,
  ap_int<32> v5[32][32]
) {	// L2
  #pragma HLS inline off
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  #pragma HLS resource variable=v2 core=ram_t2p_bram

  #pragma HLS resource variable=v5 core=ram_t2p_bram

  for (int v6 = 0; v6 < 8; v6 += 1) {	// L3
    #pragma HLS unroll off=true
    for (int v7 = 0; v7 < 8; v7 += 1) {	// L4
      #pragma HLS unroll off=true
      for (int v8 = 0; v8 < 8; v8 += 1) {	// L5
        #pragma HLS unroll off=true
        ap_int<32> v9 = v5[(v6 + v4)][(v7 + v3)];	// L6
        ap_int<32> v10 = v2[(v6 + v4)][(v8 + v1)];	// L7
        ap_int<32> v11 = v0[(v8 + v1)][(v7 + v3)];	// L8
        ap_int<32> v12 = v10 * v11;	// L9
        ap_int<32> v13 = v9 + v12;	// L10
        v5[(v6 + v4)][(v7 + v3)] = v13;	// L11
      }
    }
  }
}

void fn_0(
  ap_int<32> v14[32][32],
  int v15
) {	// L17
  #pragma HLS resource variable=v14 core=ram_t2p_bram

  ap_int<32> v16 = v15;	// L27
  ap_int<32> v17[1];	// L28
  v17[0] = (ap_int<32>)1;	// L29
  for (int v18 = 1; v18 < 16; v18 += 1) {	// L30
    #pragma HLS unroll off=true
    ap_int<32> v19 = v17[0];	// L31
    ap_int<32> v20 = v18;	// L32
    ap_int<32> v21 = v20 * v20;	// L33
    bool v22 = v21 <= v16;	// L34
    ap_int<32> v23 = v22 ? v20 : v19;	// L35
    v17[0] = v23;	// L36
  }
  ap_int<32> v24 = v17[0];	// L38
  ap_int<32> v25 = v24 + (ap_int<32>)65535;	// L39
  ap_int<32> v26 = v25 / v24;	// L40
  for (int v27 = 0; v27 < 32; v27 += 1) {	// L41
    #pragma HLS unroll off=true
    ap_int<32> v28 = v14[v27][0];	// L42
    ap_int<32> v29[1];	// L43
    v29[0] = v28;	// L44
    for (int v30 = 0; v30 < 32; v30 += 1) {	// L45
      #pragma HLS unroll off=true
      ap_int<32> v31 = v29[0];	// L46
      ap_int<32> v32 = v14[v27][v30];	// L47
      bool v33 = v32 > v31;	// L48
      ap_int<32> v34 = v33 ? v32 : v31;	// L49
      v29[0] = v34;	// L50
    }
    ap_int<32> v35 = v29[0];	// L52
    ap_int<32> v36[1];	// L53
    v36[0] = (ap_int<32>)0;	// L54
    for (int v37 = 0; v37 < 32; v37 += 1) {	// L55
      #pragma HLS unroll off=true
      ap_int<32> v38 = v36[0];	// L56
      ap_int<32> v39 = v14[v27][v37];	// L57
      ap_int<32> v40 = v35 - v39;	// L58
      bool v41 = v40 < (ap_int<32>)4096;	// L59
      ap_int<32> v42 = v41 ? v40 : (ap_int<32>)4096;	// L60
      ap_int<32> v43 = v42 * v26;	// L61
      ap_int<32> v44 = v43 >> (ap_int<32>)16;	// L62
      bool v45 = v44 < (ap_int<32>)9;	// L63
      ap_int<32> v46;
      if (v45) {	// L64
        ap_int<32> v47 = (ap_int<32>)256 >> v44;	// L65
        v46 = v47;	// L66
      } else {
        v46 = (ap_int<32>)0;	// L68
      }
      v14[v27][v37] = v46;	// L70
      ap_int<32> v48 = v38 + v46;	// L71
      v36[0] = v48;	// L72
    }
    ap_int<32> v49 = v36[0];	// L74
    bool v50 = v49 == (ap_int<32>)0;	// L75
    ap_int<32> v51 = v50 ? (ap_int<32>)1 : v49;	// L76
    ap_int<32> v52 = (ap_int<32>)65536 / v51;	// L77
    for (int v53 = 0; v53 < 32; v53 += 1) {	// L78
      #pragma HLS unroll off=true
      ap_int<32> v54 = v14[v27][v53];	// L79
      ap_int<32> v55 = v54 * v52;	// L80
      ap_int<32> v56 = v55 >> (ap_int<32>)8;	// L81
      v14[v27][v53] = v56;	// L82
    }
  }
}

void fn_3(
  ap_int<32> v57[32][32],
  ap_int<32> v58[32][32],
  ap_int<32> v59[32][32],
  ap_int<32> v60[32][32],
  ap_int<32> v61[32][32]
) {	// L87
  #pragma HLS resource variable=v57 core=ram_t2p_bram

  #pragma HLS resource variable=v58 core=ram_t2p_bram

  #pragma HLS resource variable=v59 core=ram_t2p_bram

  #pragma HLS resource variable=v60 core=ram_t2p_bram

  #pragma HLS resource variable=v61 core=ram_t2p_bram

  for (int v62 = 0; v62 < 32; v62 += 8) {	// L90
    #pragma HLS unroll off=true
    for (int v63 = 0; v63 < 32; v63 += 8) {	// L91
      #pragma HLS unroll off=true
      for (int v64 = 0; v64 < 32; v64 += 8) {	// L92
        #pragma HLS unroll off=true
        fn_2958(v58, v64, v57, v63, v62, v60);	// L93
      }
    }
  }
  fn_0(v60, (int)32);	// L97
  for (int v65 = 0; v65 < 32; v65 += 8) {	// L98
    #pragma HLS unroll off=true
    for (int v66 = 0; v66 < 32; v66 += 8) {	// L99
      #pragma HLS unroll off=true
      fn_2958(v59, v66, v60, (int)0, v65, v61);	// L100
    }
  }
}

void fn_6(
  ap_int<32> v67[32][32],
  ap_int<32> v68[32][32]
) {	// L105
  #pragma HLS resource variable=v67 core=ram_t2p_bram

  #pragma HLS resource variable=v68 core=ram_t2p_bram

  for (int v69 = 0; v69 < 32; v69 += 1) {	// L107
    #pragma HLS unroll off=true
    for (int v70 = 0; v70 < 8; v70 += 1) {	// L108
      #pragma HLS unroll off=true
      ap_int<32> v71 = v67[v69][v70];	// L109
      bool v72 = v71 > (ap_int<32>)0;	// L110
      ap_int<32> v73 = v72 ? v71 : (ap_int<32>)0;	// L111
      v68[v69][v70] = v73;	// L112
    }
  }
}

void fn_1(
  ap_int<32> v74[32][32],
  int v75
) {	// L117
  #pragma HLS resource variable=v74 core=ram_t2p_bram

  ap_int<32> v76 = v75;	// L127
  ap_int<32> v77[1];	// L128
  v77[0] = (ap_int<32>)1;	// L129
  for (int v78 = 1; v78 < 16; v78 += 1) {	// L130
    #pragma HLS unroll off=true
    ap_int<32> v79 = v77[0];	// L131
    ap_int<32> v80 = v78;	// L132
    ap_int<32> v81 = v80 * v80;	// L133
    bool v82 = v81 <= v76;	// L134
    ap_int<32> v83 = v82 ? v80 : v79;	// L135
    v77[0] = v83;	// L136
  }
  ap_int<32> v84 = v77[0];	// L138
  ap_int<32> v85 = v84 + (ap_int<32>)65535;	// L139
  ap_int<32> v86 = v85 / v84;	// L140
  for (int v87 = 0; v87 < 16; v87 += 1) {	// L141
    #pragma HLS unroll off=true
    ap_int<32> v88 = v74[v87][0];	// L142
    ap_int<32> v89[1];	// L143
    v89[0] = v88;	// L144
    for (int v90 = 0; v90 < 16; v90 += 1) {	// L145
      #pragma HLS unroll off=true
      ap_int<32> v91 = v89[0];	// L146
      ap_int<32> v92 = v74[v87][v90];	// L147
      bool v93 = v92 > v91;	// L148
      ap_int<32> v94 = v93 ? v92 : v91;	// L149
      v89[0] = v94;	// L150
    }
    ap_int<32> v95 = v89[0];	// L152
    ap_int<32> v96[1];	// L153
    v96[0] = (ap_int<32>)0;	// L154
    for (int v97 = 0; v97 < 16; v97 += 1) {	// L155
      #pragma HLS unroll off=true
      ap_int<32> v98 = v96[0];	// L156
      ap_int<32> v99 = v74[v87][v97];	// L157
      ap_int<32> v100 = v95 - v99;	// L158
      bool v101 = v100 < (ap_int<32>)4096;	// L159
      ap_int<32> v102 = v101 ? v100 : (ap_int<32>)4096;	// L160
      ap_int<32> v103 = v102 * v86;	// L161
      ap_int<32> v104 = v103 >> (ap_int<32>)16;	// L162
      bool v105 = v104 < (ap_int<32>)9;	// L163
      ap_int<32> v106;
      if (v105) {	// L164
        ap_int<32> v107 = (ap_int<32>)256 >> v104;	// L165
        v106 = v107;	// L166
      } else {
        v106 = (ap_int<32>)0;	// L168
      }
      v74[v87][v97] = v106;	// L170
      ap_int<32> v108 = v98 + v106;	// L171
      v96[0] = v108;	// L172
    }
    ap_int<32> v109 = v96[0];	// L174
    bool v110 = v109 == (ap_int<32>)0;	// L175
    ap_int<32> v111 = v110 ? (ap_int<32>)1 : v109;	// L176
    ap_int<32> v112 = (ap_int<32>)65536 / v111;	// L177
    for (int v113 = 0; v113 < 16; v113 += 1) {	// L178
      #pragma HLS unroll off=true
      ap_int<32> v114 = v74[v87][v113];	// L179
      ap_int<32> v115 = v114 * v112;	// L180
      ap_int<32> v116 = v115 >> (ap_int<32>)8;	// L181
      v74[v87][v113] = v116;	// L182
    }
  }
}

void fn_4(
  ap_int<32> v117[32][32],
  ap_int<32> v118[32][32],
  ap_int<32> v119[32][32],
  ap_int<32> v120[32][32],
  ap_int<32> v121[32][32]
) {	// L187
  #pragma HLS resource variable=v117 core=ram_t2p_bram

  #pragma HLS resource variable=v118 core=ram_t2p_bram

  #pragma HLS resource variable=v119 core=ram_t2p_bram

  #pragma HLS resource variable=v120 core=ram_t2p_bram

  #pragma HLS resource variable=v121 core=ram_t2p_bram

  for (int v122 = 0; v122 < 16; v122 += 8) {	// L190
    #pragma HLS unroll off=true
    for (int v123 = 0; v123 < 16; v123 += 8) {	// L191
      #pragma HLS unroll off=true
      for (int v124 = 0; v124 < 16; v124 += 8) {	// L192
        #pragma HLS unroll off=true
        fn_2958(v118, v124, v117, v123, v122, v120);	// L193
      }
    }
  }
  fn_1(v120, (int)16);	// L197
  for (int v125 = 0; v125 < 16; v125 += 8) {	// L198
    #pragma HLS unroll off=true
    for (int v126 = 0; v126 < 16; v126 += 8) {	// L199
      #pragma HLS unroll off=true
      fn_2958(v119, v126, v120, (int)0, v125, v121);	// L200
    }
  }
}

void fn_7(
  ap_int<32> v127[32][32],
  ap_int<32> v128[32][32]
) {	// L205
  #pragma HLS resource variable=v127 core=ram_t2p_bram

  #pragma HLS resource variable=v128 core=ram_t2p_bram

  for (int v129 = 0; v129 < 16; v129 += 1) {	// L207
    #pragma HLS unroll off=true
    for (int v130 = 0; v130 < 8; v130 += 1) {	// L208
      #pragma HLS unroll off=true
      ap_int<32> v131 = v127[v129][v130];	// L209
      bool v132 = v131 > (ap_int<32>)0;	// L210
      ap_int<32> v133 = v132 ? v131 : (ap_int<32>)0;	// L211
      v128[v129][v130] = v133;	// L212
    }
  }
}

void fn_2(
  ap_int<32> v134[32][32],
  int v135
) {	// L217
  #pragma HLS resource variable=v134 core=ram_t2p_bram

  ap_int<32> v136 = v135;	// L227
  ap_int<32> v137[1];	// L228
  v137[0] = (ap_int<32>)1;	// L229
  for (int v138 = 1; v138 < 16; v138 += 1) {	// L230
    #pragma HLS unroll off=true
    ap_int<32> v139 = v137[0];	// L231
    ap_int<32> v140 = v138;	// L232
    ap_int<32> v141 = v140 * v140;	// L233
    bool v142 = v141 <= v136;	// L234
    ap_int<32> v143 = v142 ? v140 : v139;	// L235
    v137[0] = v143;	// L236
  }
  ap_int<32> v144 = v137[0];	// L238
  ap_int<32> v145 = v144 + (ap_int<32>)65535;	// L239
  ap_int<32> v146 = v145 / v144;	// L240
  for (int v147 = 0; v147 < 8; v147 += 1) {	// L241
    #pragma HLS unroll off=true
    ap_int<32> v148 = v134[v147][0];	// L242
    ap_int<32> v149[1];	// L243
    v149[0] = v148;	// L244
    for (int v150 = 0; v150 < 8; v150 += 1) {	// L245
      #pragma HLS unroll off=true
      ap_int<32> v151 = v149[0];	// L246
      ap_int<32> v152 = v134[v147][v150];	// L247
      bool v153 = v152 > v151;	// L248
      ap_int<32> v154 = v153 ? v152 : v151;	// L249
      v149[0] = v154;	// L250
    }
    ap_int<32> v155 = v149[0];	// L252
    ap_int<32> v156[1];	// L253
    v156[0] = (ap_int<32>)0;	// L254
    for (int v157 = 0; v157 < 8; v157 += 1) {	// L255
      #pragma HLS unroll off=true
      ap_int<32> v158 = v156[0];	// L256
      ap_int<32> v159 = v134[v147][v157];	// L257
      ap_int<32> v160 = v155 - v159;	// L258
      bool v161 = v160 < (ap_int<32>)4096;	// L259
      ap_int<32> v162 = v161 ? v160 : (ap_int<32>)4096;	// L260
      ap_int<32> v163 = v162 * v146;	// L261
      ap_int<32> v164 = v163 >> (ap_int<32>)16;	// L262
      bool v165 = v164 < (ap_int<32>)9;	// L263
      ap_int<32> v166;
      if (v165) {	// L264
        ap_int<32> v167 = (ap_int<32>)256 >> v164;	// L265
        v166 = v167;	// L266
      } else {
        v166 = (ap_int<32>)0;	// L268
      }
      v134[v147][v157] = v166;	// L270
      ap_int<32> v168 = v158 + v166;	// L271
      v156[0] = v168;	// L272
    }
    ap_int<32> v169 = v156[0];	// L274
    bool v170 = v169 == (ap_int<32>)0;	// L275
    ap_int<32> v171 = v170 ? (ap_int<32>)1 : v169;	// L276
    ap_int<32> v172 = (ap_int<32>)65536 / v171;	// L277
    for (int v173 = 0; v173 < 8; v173 += 1) {	// L278
      #pragma HLS unroll off=true
      ap_int<32> v174 = v134[v147][v173];	// L279
      ap_int<32> v175 = v174 * v172;	// L280
      ap_int<32> v176 = v175 >> (ap_int<32>)8;	// L281
      v134[v147][v173] = v176;	// L282
    }
  }
}

void fn_5(
  ap_int<32> v177[32][32],
  ap_int<32> v178[32][32],
  ap_int<32> v179[32][32],
  ap_int<32> v180[32][32],
  ap_int<32> v181[32][32]
) {	// L287
  #pragma HLS resource variable=v177 core=ram_t2p_bram

  #pragma HLS resource variable=v178 core=ram_t2p_bram

  #pragma HLS resource variable=v179 core=ram_t2p_bram

  #pragma HLS resource variable=v180 core=ram_t2p_bram

  #pragma HLS resource variable=v181 core=ram_t2p_bram

  fn_2958(v178, (int)0, v177, (int)0, (int)0, v180);	// L290
  fn_2(v180, (int)8);	// L291
  fn_2958(v179, (int)0, v180, (int)0, (int)0, v181);	// L292
}

void fn_8(
  ap_int<32> v182[32][32],
  ap_int<32> v183[32][32]
) {	// L295
  #pragma HLS resource variable=v182 core=ram_t2p_bram

  #pragma HLS resource variable=v183 core=ram_t2p_bram

  for (int v184 = 0; v184 < 8; v184 += 1) {	// L297
    #pragma HLS unroll off=true
    for (int v185 = 0; v185 < 8; v185 += 1) {	// L298
      #pragma HLS unroll off=true
      ap_int<32> v186 = v182[v184][v185];	// L299
      bool v187 = v186 > (ap_int<32>)0;	// L300
      ap_int<32> v188 = v187 ? v186 : (ap_int<32>)0;	// L301
      v183[v184][v185] = v188;	// L302
    }
  }
}

/// This is top function.
void top(
  ap_int<32> v189[32][32],
  ap_int<32> v190[32][32],
  ap_int<32> v191[32][32],
  ap_int<32> v192[32][32],
  ap_int<32> v193[32][32],
  ap_int<32> v194[32][32],
  ap_int<32> v195[32][32],
  ap_int<32> v196[32][32],
  ap_int<32> v197[32][32],
  ap_int<32> v198[32][32],
  ap_int<32> v199[32][32],
  ap_int<32> v200[32][32],
  ap_int<32> v201[32][32],
  ap_int<32> v202[32][32],
  ap_int<32> v203[32][32]
) {	// L307
#pragma HLS allocation function instances = fn_2958 limit = 1
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS resource variable=v189 core=ram_t2p_bram

  #pragma HLS resource variable=v190 core=ram_t2p_bram

  #pragma HLS resource variable=v191 core=ram_t2p_bram

  #pragma HLS resource variable=v192 core=ram_t2p_bram

  #pragma HLS resource variable=v193 core=ram_t2p_bram

  #pragma HLS resource variable=v194 core=ram_t2p_bram

  #pragma HLS resource variable=v195 core=ram_t2p_bram

  #pragma HLS resource variable=v196 core=ram_t2p_bram

  #pragma HLS resource variable=v197 core=ram_t2p_bram

  #pragma HLS resource variable=v198 core=ram_t2p_bram

  #pragma HLS resource variable=v199 core=ram_t2p_bram

  #pragma HLS resource variable=v200 core=ram_t2p_bram

  #pragma HLS resource variable=v201 core=ram_t2p_bram

  #pragma HLS resource variable=v202 core=ram_t2p_bram

  #pragma HLS resource variable=v203 core=ram_t2p_bram

  fn_3(v189, v190, v191, v192, v193);	// L308
  fn_6(v193, v193);	// L309
  fn_4(v194, v195, v196, v197, v198);	// L310
  fn_7(v198, v198);	// L311
  fn_5(v199, v200, v201, v202, v203);	// L312
  fn_8(v203, v203);	// L313
}

