func.func @fn_0(%arg0: i32, %arg1: i32, %arg2: i32) {
%c0 = arith.constant 0 : i32
%c16 = arith.constant 16 : i32
%c1 = arith.constant 1 : i32
scf.for %arg3_f_0_p0 = %c0 to %c16 step %c1 {
scf.for %arg4_f_0_p0 = %c0 to %c16 step %c1 {
%6 = memref.load %arg0_f_0_p0[%c0] : i32
%8 = memref.load %arg1_f_0_p0[%arg3_f_0_p0, %arg4_f_0_p0] : i32
%10 = memref.load %arg2_f_0_p0[%arg3_f_0_p0] : i32
%11 = memref.load %arg2_f_0_p0[%arg4_f_0_p0] : i32
%9 = arith.muli %10, %11 : i32
%7 = arith.muli %8, %9 : i32
%5 = arith.addi %6, %7 : i32
memref.store %5, %arg0_f_0_p0[%c0] : i32 } }
return
}
func.func @fn_45(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) {
%c128 = arith.constant 128 : i32
scf.for %arg1_ = %c0 to %c128 step %c1 {
%18 = memref.load %arg2_[%c0] : i32
%21 = memref.load %arg3_[%arg1_] : i32
%22 = memref.load %arg4_[%arg1_] : i32
%20 = arith.muli %21, %22 : i32
%19 = arith.muli %arg1_, %20 : i32
%17 = arith.addi %18, %19 : i32
memref.store %17, %arg2_[%c0] : i32 }
return
}
func.func @fn_1(%arg0: i32, %arg1: i32, %arg2: i32) {
call @fn_45(%arg2_f_1_p0, %arg1_f_1_p0, %arg0_f_1_p0, %arg3_f_1_p0, %loop-2_p0) : (i32, i32, i32, i32, i32) -> ()
}
func.func @fn_2(%arg0: i32, %arg1: i32, %arg2: i32) {
call @fn_45(%arg2_f_2_p0, %arg1_f_2_p0, %arg0_f_2_p0, %arg3_f_2_p0, %loop-3_p0) : (i32, i32, i32, i32, i32) -> ()
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32) {
call @fn_0(%arg0_top_p0, %arg1_top_p0, %arg2_top_p0) : (i32, i32, i32) -> ()
call @fn_1(%arg3_top_p0, %arg4_top_p0, %arg5_top_p0) : (i32, i32, i32) -> ()
call @fn_2(%arg6_top_p0, %arg7_top_p0, %arg8_top_p0) : (i32, i32, i32) -> ()
return
}