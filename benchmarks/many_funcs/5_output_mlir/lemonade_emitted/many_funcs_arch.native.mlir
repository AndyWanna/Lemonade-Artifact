func.func @fn_43(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32) {
%c0 = arith.constant 0 : i32
%c8 = arith.constant 8 : i32
%c1 = arith.constant 1 : i32
scf.for %arg1_ = %c0 to %c8 step %c1 {
scf.for %arg3_ = %c0 to %c8 step %c1 {
%4 = arith.addi %arg5_, %arg1_ : i32
%7 = arith.addi %arg5_, %arg1_ : i32
%6 = memref.load %arg4_[%7] : i32
%10 = arith.addi %arg5_, %arg1_ : i32
%11 = arith.addi %arg7_, %arg3_ : i32
%9 = memref.load %arg6_[%10, %11] : i32
%13 = arith.addi %arg7_, %arg3_ : i32
%12 = memref.load %arg8_[%13] : i32
%8 = arith.muli %9, %12 : i32
%5 = arith.addi %6, %8 : i32
memref.store %5, %arg4_[%4] : i32 } }
}
func.func @fn_0(%arg0: i32, %arg1: i32, %arg2: i32) {
%c24 = arith.constant 24 : i32
scf.for %arg3_f_0_p0 = %c0 to %c24 step %c8 {
call @fn_43(%arg2_f_0_p0, %c0, %arg1_f_0_p0, %arg3_f_0_p0, %arg0_f_0_p0, %arg4_f_0_p0, %loop-1_p0, %i_tile_8_97, %inner_tiled_loop_8_97) : (i32, i32, i32, i32, i32, i32, i32, i32, i32) -> () }
return
}
func.func @fn_1(%arg0: i32, %arg1: i32, %arg2: i32) {
%c16 = arith.constant 16 : i32
scf.for %arg3_f_1_p0 = %c0 to %c16 step %c8 {
scf.for %arg4_f_1_p0 = %c0 to %c16 step %c8 {
call @fn_43(%arg2_f_1_p0, %arg4_f_1_p0, %arg1_f_1_p0, %arg3_f_1_p0, %arg0_f_1_p0, %i_tile_8_73, %inner_tiled_loop_8_73, %i_tile_8_75, %inner_tiled_loop_8_75) : (i32, i32, i32, i32, i32, i32, i32, i32, i32) -> () } }
return
}
func.func @fn_2(%arg0: i32) {
scf.for %arg1_f_2_p0 = %c0 to %c8 step %c1 {
%29 = arith.muli %arg1_f_2_p0, %arg1_f_2_p0 : i32
memref.store %29, %arg0_f_2_p0[%arg1_f_2_p0] : i32 }
return
}
func.func @fn_3(%arg0: i32, %arg1: i32) {
scf.for %arg2_f_3_p0 = %c0 to %c8 step %c1 {
%36 = memref.load %arg0_f_3_p0[%c0] : i32
%37 = memref.load %arg1_f_3_p0[%arg2_f_3_p0] : i32
%35 = arith.addi %36, %37 : i32
memref.store %35, %arg0_f_3_p0[%c0] : i32 }
return
}
func.func @fn_4(%arg0: i32, %arg1: i32) {
scf.for %arg2_f_4_p0 = %c0 to %c8 step %c1 {
%43 = memref.load %arg1_f_4_p0[%arg2_f_4_p0] : i32
memref.store %43, %arg0_f_4_p0[%arg2_f_4_p0] : i32 }
return
}
func.func @fn_5(%arg0: i32) {
scf.for %arg1_f_5_p0 = %c0 to %c8 step %c1 {
memref.store %c0, %arg0_f_5_p0[%arg1_f_5_p0] : i32 }
return
}
func.func @fn_6(%arg0: i32, %arg1: i32) {
scf.for %arg2_f_6_p0 = %c0 to %c8 step %c1 {
%55 = memref.load %arg0_f_6_p0[%c0] : i32
%56 = memref.load %arg1_f_6_p0[%arg2_f_6_p0] : i32
%54 = arith.addi %55, %56 : i32
memref.store %54, %arg0_f_6_p0[%c0] : i32 }
return
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32, %arg9: i32, %arg10: i32, %arg11: i32, %arg12: i32, %arg13: i32) {
call @fn_0(%arg0_top_p0, %arg1_top_p0, %arg2_top_p0) : (i32, i32, i32) -> ()
call @fn_1(%arg3_top_p0, %arg4_top_p0, %arg5_top_p0) : (i32, i32, i32) -> ()
call @fn_2(%arg6_top_p0) : (i32) -> ()
call @fn_3(%arg7_top_p0, %arg8_top_p0) : (i32, i32) -> ()
call @fn_4(%arg9_top_p0, %arg10_top_p0) : (i32, i32) -> ()
call @fn_5(%arg11_top_p0) : (i32) -> ()
call @fn_6(%arg12_top_p0, %arg13_top_p0) : (i32, i32) -> ()
return
}