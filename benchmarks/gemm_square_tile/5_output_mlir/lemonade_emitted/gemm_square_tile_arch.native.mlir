func.func @fn_127(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32, %arg9: i32, %arg10: i32, %arg11: i32) {
%c0 = arith.constant 0 : i32
%c8 = arith.constant 8 : i32
%c1 = arith.constant 1 : i32
scf.for %arg1_ = %c0 to %c8 step %c1 {
scf.for %arg3_ = %c0 to %c8 step %c1 {
scf.for %arg5_ = %c0 to %c8 step %c1 {
%5 = arith.addi %arg7_, %arg1_ : i32
%6 = arith.addi %arg8_, %arg3_ : i32
%9 = arith.addi %arg7_, %arg1_ : i32
%10 = arith.addi %arg8_, %arg3_ : i32
%8 = memref.load %arg6_[%9, %10] : i32
%13 = arith.addi %arg7_, %arg1_ : i32
%14 = arith.addi %arg10_, %arg5_ : i32
%12 = memref.load %arg9_[%13, %14] : i32
%16 = arith.addi %arg10_, %arg5_ : i32
%17 = arith.addi %arg8_, %arg3_ : i32
%15 = memref.load %arg11_[%16, %17] : i32
%11 = arith.muli %12, %15 : i32
%7 = arith.addi %8, %11 : i32
memref.store %7, %arg6_[%5, %6] : i32 } } }
}
func.func @fn_0(%arg0: i32, %arg1: i32, %arg2: i32) {
call @fn_127(%arg2_f_0_p0, %c0, %arg1_f_0_p0, %c0, %c0, %arg0_f_0_p0, %arg5_f_0_p0, %loop-2_p0, %arg4_f_0_p0, %loop-1_p0, %arg3_f_0_p0, %loop-0_p0) : (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> ()
return
}
func.func @fn_2(%arg0: i32, %arg1: i32, %arg2: i32) {
%c24 = arith.constant 24 : i32
scf.for %arg3_f_0_p1 = %c0 to %c24 step %c8 {
scf.for %arg4_f_0_p1 = %c0 to %c24 step %c8 {
scf.for %arg5_f_0_p1 = %c0 to %c24 step %c8 {
call @fn_127(%arg2_f_0_p1, %arg5_f_0_p1, %arg1_f_0_p1, %arg4_f_0_p1, %arg3_f_0_p1, %arg0_f_0_p1, %i_tile_8_105, %inner_tiled_loop_8_105, %i_tile_8_60, %inner_tiled_loop_8_60, %i_tile_8_62, %inner_tiled_loop_8_62) : (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> () } } }
return
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32) {
call @fn_0(%arg0_top_p0, %arg1_top_p0, %arg2_top_p0) : (i32, i32, i32) -> ()
return
}
call @fn_2(%arg0_top_p1, %arg1_top_p1, %arg2_top_p1) : (i32, i32, i32) -> ()
return
}