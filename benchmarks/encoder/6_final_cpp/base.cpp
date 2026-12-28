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

void softmax_1(
  ap_int<32> v0[32][32],
  ap_int<32> v1
) {	// L2
  #pragma HLS resource variable=v0 core=ram_t2p_bram

  ap_int<32> v2[1];	// L12
  v2[0] = (ap_int<32>)1;	// L13
  for (int v3 = 1; v3 < 16; v3 += 1) {	// L14
    #pragma HLS unroll off=true
    ap_int<32> v4 = v2[0];	// L15
    ap_int<32> v5 = v3;	// L16
    ap_int<32> v6 = v5 * v5;	// L17
    bool v7 = v6 <= v1;	// L18
    ap_int<32> v8 = v7 ? v5 : v4;	// L19
    v2[0] = v8;	// L20
  }
  ap_int<32> v9 = v2[0];	// L22
  ap_int<32> v10 = v9 + (ap_int<32>)65535;	// L23
  ap_int<32> v11 = v10 / v9;	// L24
  for (int v12 = 0; v12 < 32; v12 += 1) {	// L25
    #pragma HLS unroll off=true
    ap_int<32> v13 = v0[v12][0];	// L26
    ap_int<32> v14[1];	// L27
    v14[0] = v13;	// L28
    for (int v15 = 0; v15 < 32; v15 += 1) {	// L29
      #pragma HLS unroll off=true
      ap_int<32> v16 = v14[0];	// L30
      ap_int<32> v17 = v0[v12][v15];	// L31
      bool v18 = v17 > v16;	// L32
      ap_int<32> v19 = v18 ? v17 : v16;	// L33
      v14[0] = v19;	// L34
    }
    ap_int<32> v20 = v14[0];	// L36
    ap_int<32> v21[1];	// L37
    v21[0] = (ap_int<32>)0;	// L38
    for (int v22 = 0; v22 < 32; v22 += 1) {	// L39
      #pragma HLS unroll off=true
      ap_int<32> v23 = v21[0];	// L40
      ap_int<32> v24 = v0[v12][v22];	// L41
      ap_int<32> v25 = v20 - v24;	// L42
      bool v26 = v25 < (ap_int<32>)4096;	// L43
      ap_int<32> v27 = v26 ? v25 : (ap_int<32>)4096;	// L44
      ap_int<32> v28 = v27 * v11;	// L45
      ap_int<32> v29 = v28 >> (ap_int<32>)16;	// L46
      bool v30 = v29 < (ap_int<32>)9;	// L47
      ap_int<32> v31;
      if (v30) {	// L48
        ap_int<32> v32 = (ap_int<32>)256 >> v29;	// L49
        v31 = v32;	// L50
      } else {
        v31 = (ap_int<32>)0;	// L52
      }
      v0[v12][v22] = v31;	// L54
      ap_int<32> v33 = v23 + v31;	// L55
      v21[0] = v33;	// L56
    }
    ap_int<32> v34 = v21[0];	// L58
    bool v35 = v34 == (ap_int<32>)0;	// L59
    ap_int<32> v36 = v35 ? (ap_int<32>)1 : v34;	// L60
    ap_int<32> v37 = (ap_int<32>)65536 / v36;	// L61
    for (int v38 = 0; v38 < 32; v38 += 1) {	// L62
      #pragma HLS unroll off=true
      ap_int<32> v39 = v0[v12][v38];	// L63
      ap_int<32> v40 = v39 * v37;	// L64
      ap_int<32> v41 = v40 >> (ap_int<32>)8;	// L65
      v0[v12][v38] = v41;	// L66
    }
  }
}

void softmax_2(
  ap_int<32> v42[16][16],
  ap_int<32> v43
) {	// L71
  #pragma HLS resource variable=v42 core=ram_t2p_bram

  ap_int<32> v44[1];	// L81
  v44[0] = (ap_int<32>)1;	// L82
  for (int v45 = 1; v45 < 16; v45 += 1) {	// L83
    #pragma HLS unroll off=true
    ap_int<32> v46 = v44[0];	// L84
    ap_int<32> v47 = v45;	// L85
    ap_int<32> v48 = v47 * v47;	// L86
    bool v49 = v48 <= v43;	// L87
    ap_int<32> v50 = v49 ? v47 : v46;	// L88
    v44[0] = v50;	// L89
  }
  ap_int<32> v51 = v44[0];	// L91
  ap_int<32> v52 = v51 + (ap_int<32>)65535;	// L92
  ap_int<32> v53 = v52 / v51;	// L93
  for (int v54 = 0; v54 < 16; v54 += 1) {	// L94
    #pragma HLS unroll off=true
    ap_int<32> v55 = v42[v54][0];	// L95
    ap_int<32> v56[1];	// L96
    v56[0] = v55;	// L97
    for (int v57 = 0; v57 < 16; v57 += 1) {	// L98
      #pragma HLS unroll off=true
      ap_int<32> v58 = v56[0];	// L99
      ap_int<32> v59 = v42[v54][v57];	// L100
      bool v60 = v59 > v58;	// L101
      ap_int<32> v61 = v60 ? v59 : v58;	// L102
      v56[0] = v61;	// L103
    }
    ap_int<32> v62 = v56[0];	// L105
    ap_int<32> v63[1];	// L106
    v63[0] = (ap_int<32>)0;	// L107
    for (int v64 = 0; v64 < 16; v64 += 1) {	// L108
      #pragma HLS unroll off=true
      ap_int<32> v65 = v63[0];	// L109
      ap_int<32> v66 = v42[v54][v64];	// L110
      ap_int<32> v67 = v62 - v66;	// L111
      bool v68 = v67 < (ap_int<32>)4096;	// L112
      ap_int<32> v69 = v68 ? v67 : (ap_int<32>)4096;	// L113
      ap_int<32> v70 = v69 * v53;	// L114
      ap_int<32> v71 = v70 >> (ap_int<32>)16;	// L115
      bool v72 = v71 < (ap_int<32>)9;	// L116
      ap_int<32> v73;
      if (v72) {	// L117
        ap_int<32> v74 = (ap_int<32>)256 >> v71;	// L118
        v73 = v74;	// L119
      } else {
        v73 = (ap_int<32>)0;	// L121
      }
      v42[v54][v64] = v73;	// L123
      ap_int<32> v75 = v65 + v73;	// L124
      v63[0] = v75;	// L125
    }
    ap_int<32> v76 = v63[0];	// L127
    bool v77 = v76 == (ap_int<32>)0;	// L128
    ap_int<32> v78 = v77 ? (ap_int<32>)1 : v76;	// L129
    ap_int<32> v79 = (ap_int<32>)65536 / v78;	// L130
    for (int v80 = 0; v80 < 16; v80 += 1) {	// L131
      #pragma HLS unroll off=true
      ap_int<32> v81 = v42[v54][v80];	// L132
      ap_int<32> v82 = v81 * v79;	// L133
      ap_int<32> v83 = v82 >> (ap_int<32>)8;	// L134
      v42[v54][v80] = v83;	// L135
    }
  }
}

void softmax_3(
  ap_int<32> v84[8][8],
  ap_int<32> v85
) {	// L140
  #pragma HLS resource variable=v84 core=ram_t2p_bram

  ap_int<32> v86[1];	// L150
  v86[0] = (ap_int<32>)1;	// L151
  for (int v87 = 1; v87 < 16; v87 += 1) {	// L152
    #pragma HLS unroll off=true
    ap_int<32> v88 = v86[0];	// L153
    ap_int<32> v89 = v87;	// L154
    ap_int<32> v90 = v89 * v89;	// L155
    bool v91 = v90 <= v85;	// L156
    ap_int<32> v92 = v91 ? v89 : v88;	// L157
    v86[0] = v92;	// L158
  }
  ap_int<32> v93 = v86[0];	// L160
  ap_int<32> v94 = v93 + (ap_int<32>)65535;	// L161
  ap_int<32> v95 = v94 / v93;	// L162
  for (int v96 = 0; v96 < 8; v96 += 1) {	// L163
    #pragma HLS unroll off=true
    ap_int<32> v97 = v84[v96][0];	// L164
    ap_int<32> v98[1];	// L165
    v98[0] = v97;	// L166
    for (int v99 = 0; v99 < 8; v99 += 1) {	// L167
      #pragma HLS unroll off=true
      ap_int<32> v100 = v98[0];	// L168
      ap_int<32> v101 = v84[v96][v99];	// L169
      bool v102 = v101 > v100;	// L170
      ap_int<32> v103 = v102 ? v101 : v100;	// L171
      v98[0] = v103;	// L172
    }
    ap_int<32> v104 = v98[0];	// L174
    ap_int<32> v105[1];	// L175
    v105[0] = (ap_int<32>)0;	// L176
    for (int v106 = 0; v106 < 8; v106 += 1) {	// L177
      #pragma HLS unroll off=true
      ap_int<32> v107 = v105[0];	// L178
      ap_int<32> v108 = v84[v96][v106];	// L179
      ap_int<32> v109 = v104 - v108;	// L180
      bool v110 = v109 < (ap_int<32>)4096;	// L181
      ap_int<32> v111 = v110 ? v109 : (ap_int<32>)4096;	// L182
      ap_int<32> v112 = v111 * v95;	// L183
      ap_int<32> v113 = v112 >> (ap_int<32>)16;	// L184
      bool v114 = v113 < (ap_int<32>)9;	// L185
      ap_int<32> v115;
      if (v114) {	// L186
        ap_int<32> v116 = (ap_int<32>)256 >> v113;	// L187
        v115 = v116;	// L188
      } else {
        v115 = (ap_int<32>)0;	// L190
      }
      v84[v96][v106] = v115;	// L192
      ap_int<32> v117 = v107 + v115;	// L193
      v105[0] = v117;	// L194
    }
    ap_int<32> v118 = v105[0];	// L196
    bool v119 = v118 == (ap_int<32>)0;	// L197
    ap_int<32> v120 = v119 ? (ap_int<32>)1 : v118;	// L198
    ap_int<32> v121 = (ap_int<32>)65536 / v120;	// L199
    for (int v122 = 0; v122 < 8; v122 += 1) {	// L200
      #pragma HLS unroll off=true
      ap_int<32> v123 = v84[v96][v122];	// L201
      ap_int<32> v124 = v123 * v121;	// L202
      ap_int<32> v125 = v124 >> (ap_int<32>)8;	// L203
      v84[v96][v122] = v125;	// L204
    }
  }
}

void single_head_attn_1(
  ap_int<32> v126[32][32],
  ap_int<32> v127[32][32],
  ap_int<32> v128[32][8],
  ap_int<32> v129[32][32],
  ap_int<32> v130[32][8]
) {	// L209
  #pragma HLS resource variable=v126 core=ram_t2p_bram

  #pragma HLS resource variable=v127 core=ram_t2p_bram

  #pragma HLS resource variable=v128 core=ram_t2p_bram

  #pragma HLS resource variable=v129 core=ram_t2p_bram

  #pragma HLS resource variable=v130 core=ram_t2p_bram

  for (int v131 = 0; v131 < 32; v131 += 1) {	// L211
    #pragma HLS unroll off=true
    for (int v132 = 0; v132 < 32; v132 += 1) {	// L212
      #pragma HLS unroll off=true
      for (int v133 = 0; v133 < 32; v133 += 1) {	// L213
        #pragma HLS unroll off=true
        ap_int<32> v134 = v129[v131][v132];	// L214
        ap_int<32> v135 = v126[v131][v133];	// L215
        ap_int<32> v136 = v127[v133][v132];	// L216
        ap_int<32> v137 = v135 * v136;	// L217
        ap_int<32> v138 = v134 + v137;	// L218
        v129[v131][v132] = v138;	// L219
      }
    }
  }
  softmax_1(v129, (ap_int<32>)32);	// L223
  for (int v139 = 0; v139 < 32; v139 += 1) {	// L224
    #pragma HLS unroll off=true
    for (int v140 = 0; v140 < 8; v140 += 1) {	// L225
      #pragma HLS unroll off=true
      for (int v141 = 0; v141 < 32; v141 += 1) {	// L226
        #pragma HLS unroll off=true
        ap_int<32> v142 = v130[v139][v140];	// L227
        ap_int<32> v143 = v129[v139][v141];	// L228
        ap_int<32> v144 = v128[v141][v140];	// L229
        ap_int<32> v145 = v143 * v144;	// L230
        ap_int<32> v146 = v142 + v145;	// L231
        v130[v139][v140] = v146;	// L232
      }
    }
  }
}

void single_head_attn_2(
  ap_int<32> v147[16][16],
  ap_int<32> v148[16][16],
  ap_int<32> v149[16][8],
  ap_int<32> v150[16][16],
  ap_int<32> v151[16][8]
) {	// L238
  #pragma HLS resource variable=v147 core=ram_t2p_bram

  #pragma HLS resource variable=v148 core=ram_t2p_bram

  #pragma HLS resource variable=v149 core=ram_t2p_bram

  #pragma HLS resource variable=v150 core=ram_t2p_bram

  #pragma HLS resource variable=v151 core=ram_t2p_bram

  for (int v152 = 0; v152 < 16; v152 += 1) {	// L240
    #pragma HLS unroll off=true
    for (int v153 = 0; v153 < 16; v153 += 1) {	// L241
      #pragma HLS unroll off=true
      for (int v154 = 0; v154 < 16; v154 += 1) {	// L242
        #pragma HLS unroll off=true
        ap_int<32> v155 = v150[v152][v153];	// L243
        ap_int<32> v156 = v147[v152][v154];	// L244
        ap_int<32> v157 = v148[v154][v153];	// L245
        ap_int<32> v158 = v156 * v157;	// L246
        ap_int<32> v159 = v155 + v158;	// L247
        v150[v152][v153] = v159;	// L248
      }
    }
  }
  softmax_2(v150, (ap_int<32>)16);	// L252
  for (int v160 = 0; v160 < 16; v160 += 1) {	// L253
    #pragma HLS unroll off=true
    for (int v161 = 0; v161 < 8; v161 += 1) {	// L254
      #pragma HLS unroll off=true
      for (int v162 = 0; v162 < 16; v162 += 1) {	// L255
        #pragma HLS unroll off=true
        ap_int<32> v163 = v151[v160][v161];	// L256
        ap_int<32> v164 = v150[v160][v162];	// L257
        ap_int<32> v165 = v149[v162][v161];	// L258
        ap_int<32> v166 = v164 * v165;	// L259
        ap_int<32> v167 = v163 + v166;	// L260
        v151[v160][v161] = v167;	// L261
      }
    }
  }
}

void single_head_attn_3(
  ap_int<32> v168[8][8],
  ap_int<32> v169[8][8],
  ap_int<32> v170[8][8],
  ap_int<32> v171[8][8],
  ap_int<32> v172[8][8]
) {	// L267
  #pragma HLS resource variable=v168 core=ram_t2p_bram

  #pragma HLS resource variable=v169 core=ram_t2p_bram

  #pragma HLS resource variable=v170 core=ram_t2p_bram

  #pragma HLS resource variable=v171 core=ram_t2p_bram

  #pragma HLS resource variable=v172 core=ram_t2p_bram

  for (int v173 = 0; v173 < 8; v173 += 1) {	// L269
    #pragma HLS unroll off=true
    for (int v174 = 0; v174 < 8; v174 += 1) {	// L270
      #pragma HLS unroll off=true
      for (int v175 = 0; v175 < 8; v175 += 1) {	// L271
        #pragma HLS unroll off=true
        ap_int<32> v176 = v171[v173][v174];	// L272
        ap_int<32> v177 = v168[v173][v175];	// L273
        ap_int<32> v178 = v169[v175][v174];	// L274
        ap_int<32> v179 = v177 * v178;	// L275
        ap_int<32> v180 = v176 + v179;	// L276
        v171[v173][v174] = v180;	// L277
      }
    }
  }
  softmax_3(v171, (ap_int<32>)8);	// L281
  for (int v181 = 0; v181 < 8; v181 += 1) {	// L282
    #pragma HLS unroll off=true
    for (int v182 = 0; v182 < 8; v182 += 1) {	// L283
      #pragma HLS unroll off=true
      for (int v183 = 0; v183 < 8; v183 += 1) {	// L284
        #pragma HLS unroll off=true
        ap_int<32> v184 = v172[v181][v182];	// L285
        ap_int<32> v185 = v171[v181][v183];	// L286
        ap_int<32> v186 = v170[v183][v182];	// L287
        ap_int<32> v187 = v185 * v186;	// L288
        ap_int<32> v188 = v184 + v187;	// L289
        v172[v181][v182] = v188;	// L290
      }
    }
  }
}

void relu_1(
  ap_int<32> v189[32][8],
  ap_int<32> v190[32][8]
) {	// L296
  #pragma HLS resource variable=v189 core=ram_t2p_bram

  #pragma HLS resource variable=v190 core=ram_t2p_bram

  for (int v191 = 0; v191 < 32; v191 += 1) {	// L298
    #pragma HLS unroll off=true
    for (int v192 = 0; v192 < 8; v192 += 1) {	// L299
      #pragma HLS unroll off=true
      ap_int<32> v193 = v189[v191][v192];	// L300
      bool v194 = v193 > (ap_int<32>)0;	// L301
      ap_int<32> v195 = v194 ? v193 : (ap_int<32>)0;	// L302
      v190[v191][v192] = v195;	// L303
    }
  }
}

void relu_2(
  ap_int<32> v196[16][8],
  ap_int<32> v197[16][8]
) {	// L308
  #pragma HLS resource variable=v196 core=ram_t2p_bram

  #pragma HLS resource variable=v197 core=ram_t2p_bram

  for (int v198 = 0; v198 < 16; v198 += 1) {	// L310
    #pragma HLS unroll off=true
    for (int v199 = 0; v199 < 8; v199 += 1) {	// L311
      #pragma HLS unroll off=true
      ap_int<32> v200 = v196[v198][v199];	// L312
      bool v201 = v200 > (ap_int<32>)0;	// L313
      ap_int<32> v202 = v201 ? v200 : (ap_int<32>)0;	// L314
      v197[v198][v199] = v202;	// L315
    }
  }
}

void relu_3(
  ap_int<32> v203[8][8],
  ap_int<32> v204[8][8]
) {	// L320
  #pragma HLS resource variable=v203 core=ram_t2p_bram

  #pragma HLS resource variable=v204 core=ram_t2p_bram

  for (int v205 = 0; v205 < 8; v205 += 1) {	// L322
    #pragma HLS unroll off=true
    for (int v206 = 0; v206 < 8; v206 += 1) {	// L323
      #pragma HLS unroll off=true
      ap_int<32> v207 = v203[v205][v206];	// L324
      bool v208 = v207 > (ap_int<32>)0;	// L325
      ap_int<32> v209 = v208 ? v207 : (ap_int<32>)0;	// L326
      v204[v205][v206] = v209;	// L327
    }
  }
}

/// This is top function.
void top(
  ap_int<32> v210[32][32],
  ap_int<32> v211[32][32],
  ap_int<32> v212[32][8],
  ap_int<32> v213[32][32],
  ap_int<32> v214[32][8],
  ap_int<32> v215[16][16],
  ap_int<32> v216[16][16],
  ap_int<32> v217[16][8],
  ap_int<32> v218[16][16],
  ap_int<32> v219[16][8],
  ap_int<32> v220[8][8],
  ap_int<32> v221[8][8],
  ap_int<32> v222[8][8],
  ap_int<32> v223[8][8],
  ap_int<32> v224[8][8]
) {	// L332
  #pragma HLS interface s_axilite port=return bundle=ctrl
  #pragma HLS resource variable=v210 core=ram_t2p_bram

  #pragma HLS resource variable=v211 core=ram_t2p_bram

  #pragma HLS resource variable=v212 core=ram_t2p_bram

  #pragma HLS resource variable=v213 core=ram_t2p_bram

  #pragma HLS resource variable=v214 core=ram_t2p_bram

  #pragma HLS resource variable=v215 core=ram_t2p_bram

  #pragma HLS resource variable=v216 core=ram_t2p_bram

  #pragma HLS resource variable=v217 core=ram_t2p_bram

  #pragma HLS resource variable=v218 core=ram_t2p_bram

  #pragma HLS resource variable=v219 core=ram_t2p_bram

  #pragma HLS resource variable=v220 core=ram_t2p_bram

  #pragma HLS resource variable=v221 core=ram_t2p_bram

  #pragma HLS resource variable=v222 core=ram_t2p_bram

  #pragma HLS resource variable=v223 core=ram_t2p_bram

  #pragma HLS resource variable=v224 core=ram_t2p_bram

  single_head_attn_1(v210, v211, v212, v213, v214);	// L333
  relu_1(v214, v214);	// L334
  single_head_attn_2(v215, v216, v217, v218, v219);	// L335
  relu_2(v219, v219);	// L336
  single_head_attn_3(v220, v221, v222, v223, v224);	// L337
  relu_3(v224, v224);	// L338
}

