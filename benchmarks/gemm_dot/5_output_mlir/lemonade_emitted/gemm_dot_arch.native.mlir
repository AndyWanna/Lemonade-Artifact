func.func @fn_74(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) {
%c0 = arith.constant 0 : i32
%c6 = arith.constant 6 : i32
%c1 = arith.constant 1 : i32
scf.for %arg1_ = %c0 to %c6 step %c1 {
%4 = memref.load %arg2_[%arg3_] : i32
%7 = arith.addi %arg5_, %arg1_ : i32
%6 = memref.load %arg4_[%7] : i32
%9 = arith.addi %arg5_, %arg1_ : i32
%8 = memref.load %arg6_[%9] : i32
%5 = arith.muli %6, %8 : i32
%3 = arith.addi %4, %5 : i32
memref.store %3, %arg2_[%arg3_] : i32 }
}
func.func @fn_0(%arg0: i32, %arg1: i32, %arg2: i32) {
%c32 = arith.constant 32 : i32
scf.for %arg3_f_0_p0 = %c0 to %c32 step %c1 {
%c8 = arith.constant 8 : i32
scf.for %arg4_f_0_p0 = %c0 to %c8 step %c1 {
%c24 = arith.constant 24 : i32
scf.for %arg5_f_0_p0 = %c0 to %c24 step %c6 {
%17 = linalg.transpose %arg2_f_0_p0 : i32
%16 = memref.load %17[%arg4_f_0_p0] : i32
%18 = memref.load %arg1_f_0_p0[%arg3_f_0_p0] : i32
%19 = memref.load %arg0_f_0_p0[%arg3_f_0_p0] : i32
call @fn_74(%16, %arg5_f_0_p0, %18, %arg4_f_0_p0, %19, %i_tile_6_21, %inner_tiled_loop_6_21) : (i32, i32, i32, i32, i32, i32, i32) -> () } } }
return
}
func.func @fn_2(%arg0: i32, %arg1: i32, %arg2: i32) {
call @fn_74(%arg2_f_0_p1, %c0, %arg1_f_0_p1, %c0, %arg0_f_0_p1, %arg3_f_0_p1, %loop-0_p1) : (i32, i32, i32, i32, i32, i32, i32) -> ()
return
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32) {
call @fn_0(%arg0_top_p0, %arg1_top_p0, %arg2_top_p0) : (i32, i32, i32) -> ()
return
}
call @fn_2(%arg0_top_p1, %arg1_top_p1, %arg2_top_p1) : (i32, i32, i32) -> ()
return
}