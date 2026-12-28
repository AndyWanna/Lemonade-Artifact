func.func @fn_13(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) {
%c0 = arith.constant 0 : i32
%c8 = arith.constant 8 : i32
%c1 = arith.constant 1 : i32
scf.for %arg1_ = %c0 to %c8 step %c1 {
%4 = memref.load %arg2_[%arg3_] : i32
%7 = arith.addi %arg5_, %arg1_ : i32
%6 = memref.load %arg4_[%arg3_, %7] : i32
%9 = arith.addi %arg5_, %arg1_ : i32
%8 = memref.load %arg6_[%9, %arg3_] : i32
%5 = arith.muli %6, %8 : i32
%3 = arith.addi %4, %5 : i32
memref.store %3, %arg2_[%arg3_] : i32 }
}
func.func @fn_0(%arg0: i32, %arg1: i32, %arg2: i32) {
scf.for %arg3_f_0_p0 = %c0 to %c8 step %c1 {
%c24 = arith.constant 24 : i32
scf.for %arg4_f_0_p0 = %c0 to %c24 step %c8 {
call @fn_13(%arg2_f_0_p0, %arg4_f_0_p0, %arg1_f_0_p0, %arg3_f_0_p0, %arg0_f_0_p0, %i_tile_8_18, %inner_tiled_loop_8_18) : (i32, i32, i32, i32, i32, i32, i32) -> () } }
return
}
func.func @fn_2(%arg0: i32, %arg1: i32, %arg2: i32) {
%c15 = arith.constant 15 : i32
scf.for %arg4_f_0_p1 = %c0 to %c15 step %c1 {
call @fn_13(%arg2_f_0_p1, %c0, %arg1_f_0_p1, %arg4_f_0_p1, %arg0_f_0_p1, %arg3_f_0_p1, %loop-0_p1) : (i32, i32, i32, i32, i32, i32, i32) -> () }
return
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32) {
call @fn_0(%arg0_top_p0, %arg1_top_p0, %arg2_top_p0) : (i32, i32, i32) -> ()
return
}
call @fn_2(%arg0_top_p1, %arg1_top_p1, %arg2_top_p1) : (i32, i32, i32) -> ()
return
}