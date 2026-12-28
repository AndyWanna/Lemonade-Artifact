func.func @fn_0(%arg0: i32, %arg1: i32) {
%c0 = arith.constant 0 : i32
%4 = memref.load %arg0_f_0_p0[%c0, %c0] : i32
%3 = arith.addi %4, %arg1_f_0_p0 : i32
memref.store %3, %arg0_f_0_p0[%c0, %c0] : i32
return
}
func.func @fn_1(%arg0: i32, %arg1: i32) {
%10 = memref.load %arg0_f_1_p0[%c0, %c0] : i32
%9 = arith.addi %10, %arg1_f_1_p0 : i32
memref.store %9, %arg0_f_1_p0[%c0, %c0] : i32
return
}
func.func @fn_2(%arg0: i32, %arg1: i32) {
%16 = memref.load %arg0_f_2_p0[%c0, %c0] : i32
%15 = arith.addi %16, %arg1_f_2_p0 : i32
memref.store %15, %arg0_f_2_p0[%c0, %c0] : i32
return
}
func.func @fn_2958(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32, %arg9: i32, %arg10: i32, %arg11: i32) {
%c8 = arith.constant 8 : i32
%c1 = arith.constant 1 : i32
scf.for %arg1_ = %c0 to %c8 step %c1 {
scf.for %arg3_ = %c0 to %c8 step %c1 {
scf.for %arg5_ = %c0 to %c8 step %c1 {
%23 = arith.addi %arg7_, %arg1_ : i32
%24 = arith.addi %arg8_, %arg3_ : i32
%27 = arith.addi %arg7_, %arg1_ : i32
%28 = arith.addi %arg8_, %arg3_ : i32
%26 = memref.load %arg6_[%27, %28] : i32
%31 = arith.addi %arg7_, %arg1_ : i32
%32 = arith.addi %arg10_, %arg5_ : i32
%30 = memref.load %arg9_[%31, %32] : i32
%34 = arith.addi %arg10_, %arg5_ : i32
%35 = arith.addi %arg8_, %arg3_ : i32
%33 = memref.load %arg11_[%34, %35] : i32
%29 = arith.muli %30, %33 : i32
%25 = arith.addi %26, %29 : i32
memref.store %25, %arg6_[%23, %24] : i32 } } }
}
func.func @fn_3(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) {
%c32 = arith.constant 32 : i32
scf.for %arg5_f_3_p0 = %c0 to %c32 step %c8 {
scf.for %arg6_f_3_p0 = %c0 to %c32 step %c8 {
scf.for %arg7_f_3_p0 = %c0 to %c32 step %c8 {
call @fn_2958(%arg1_f_3_p0, %arg7_f_3_p0, %arg0_f_3_p0, %arg6_f_3_p0, %arg5_f_3_p0, %arg3_f_3_p0, %i_tile_8_397, %inner_tiled_loop_8_397, %i_tile_8_169, %inner_tiled_loop_8_169, %i_tile_8_171, %inner_tiled_loop_8_171) : (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> () } } }
call @fn_0(%arg3_f_3_p0, %c32) : (i32, i32) -> ()
scf.for %arg5_f_3_p0 = %c0 to %c32 step %c8 {
scf.for %arg7_f_3_p0 = %c0 to %c32 step %c8 {
call @fn_2958(%arg2_f_3_p0, %arg7_f_3_p0, %arg3_f_3_p0, %c0, %arg5_f_3_p0, %arg4_f_3_p0, %i_tile_8_187, %inner_tiled_loop_8_187, %arg6_f_3_p0, %loop-4_p0, %i_tile_8_191, %inner_tiled_loop_8_191) : (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> () } }
return
}
func.func @fn_4(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) {
%c16 = arith.constant 16 : i32
scf.for %arg5_f_4_p0 = %c0 to %c16 step %c8 {
scf.for %arg6_f_4_p0 = %c0 to %c16 step %c8 {
scf.for %arg7_f_4_p0 = %c0 to %c16 step %c8 {
call @fn_2958(%arg1_f_4_p0, %arg7_f_4_p0, %arg0_f_4_p0, %arg6_f_4_p0, %arg5_f_4_p0, %arg3_f_4_p0, %i_tile_8_439, %inner_tiled_loop_8_439, %i_tile_8_122, %inner_tiled_loop_8_122, %i_tile_8_124, %inner_tiled_loop_8_124) : (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> () } } }
call @fn_1(%arg3_f_4_p0, %c16) : (i32, i32) -> ()
scf.for %arg5_f_4_p0 = %c0 to %c16 step %c8 {
scf.for %arg7_f_4_p0 = %c0 to %c16 step %c8 {
call @fn_2958(%arg2_f_4_p0, %arg7_f_4_p0, %arg3_f_4_p0, %c0, %arg5_f_4_p0, %arg4_f_4_p0, %i_tile_8_140, %inner_tiled_loop_8_140, %arg6_f_4_p0, %loop-10_p0, %i_tile_8_144, %inner_tiled_loop_8_144) : (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> () } }
return
}
func.func @fn_5(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) {
call @fn_2958(%arg1_f_5_p0, %c0, %arg0_f_5_p0, %c0, %c0, %arg3_f_5_p0, %arg7_f_5_p0, %loop-14_p0, %arg6_f_5_p0, %loop-13_p0, %arg5_f_5_p0, %loop-12_p0) : (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> ()
call @fn_2(%arg3_f_5_p0, %c8) : (i32, i32) -> ()
call @fn_2958(%arg2_f_5_p0, %c0, %arg3_f_5_p0, %c0, %c0, %arg4_f_5_p0, %arg7_f_5_p0, %loop-17_p0, %arg6_f_5_p0, %loop-16_p0, %arg5_f_5_p0, %loop-15_p0) : (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> ()
return
}
func.func @fn_6(%arg0: i32, %arg1: i32) {
scf.for %arg2_f_6_p0 = %c0 to %c32 step %c1 {
scf.for %arg3_f_6_p0 = %c0 to %c8 step %c1 {
%71 = memref.load %arg0_f_6_p0[%arg2_f_6_p0, %arg3_f_6_p0] : i32
%70 = arith.cmpi sgt, %71, %c0 : i32
%72 = memref.load %arg0_f_6_p0[%arg2_f_6_p0, %arg3_f_6_p0] : i32
%69 = arith.select %70, %72, %c0 : i32
memref.store %69, %arg1_f_6_p0[%arg2_f_6_p0, %arg3_f_6_p0] : i32 } }
return
}
func.func @fn_7(%arg0: i32, %arg1: i32) {
scf.for %arg2_f_7_p0 = %c0 to %c16 step %c1 {
scf.for %arg3_f_7_p0 = %c0 to %c8 step %c1 {
%81 = memref.load %arg0_f_7_p0[%arg2_f_7_p0, %arg3_f_7_p0] : i32
%80 = arith.cmpi sgt, %81, %c0 : i32
%82 = memref.load %arg0_f_7_p0[%arg2_f_7_p0, %arg3_f_7_p0] : i32
%79 = arith.select %80, %82, %c0 : i32
memref.store %79, %arg1_f_7_p0[%arg2_f_7_p0, %arg3_f_7_p0] : i32 } }
return
}
func.func @fn_8(%arg0: i32, %arg1: i32) {
scf.for %arg2_f_8_p0 = %c0 to %c8 step %c1 {
scf.for %arg3_f_8_p0 = %c0 to %c8 step %c1 {
%91 = memref.load %arg0_f_8_p0[%arg2_f_8_p0, %arg3_f_8_p0] : i32
%90 = arith.cmpi sgt, %91, %c0 : i32
%92 = memref.load %arg0_f_8_p0[%arg2_f_8_p0, %arg3_f_8_p0] : i32
%89 = arith.select %90, %92, %c0 : i32
memref.store %89, %arg1_f_8_p0[%arg2_f_8_p0, %arg3_f_8_p0] : i32 } }
return
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32, %arg9: i32, %arg10: i32, %arg11: i32, %arg12: i32, %arg13: i32, %arg14: i32) {
call @fn_3(%arg0_top_p0, %arg1_top_p0, %arg2_top_p0, %arg3_top_p0, %arg4_top_p0) : (i32, i32, i32, i32, i32) -> ()
call @fn_6(%arg4_top_p0, %arg4_top_p0) : (i32, i32) -> ()
call @fn_4(%arg5_top_p0, %arg6_top_p0, %arg7_top_p0, %arg8_top_p0, %arg9_top_p0) : (i32, i32, i32, i32, i32) -> ()
call @fn_7(%arg9_top_p0, %arg9_top_p0) : (i32, i32) -> ()
call @fn_5(%arg10_top_p0, %arg11_top_p0, %arg12_top_p0, %arg13_top_p0, %arg14_top_p0) : (i32, i32, i32, i32, i32) -> ()
call @fn_8(%arg14_top_p0, %arg14_top_p0) : (i32, i32) -> ()
return
}