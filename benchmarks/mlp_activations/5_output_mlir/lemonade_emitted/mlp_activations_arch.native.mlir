func.func @fn_0(%arg0: i32, %arg1: i32) {
%c0 = arith.constant 0 : i32
%3 = memref.load %arg0_f_0_p0[%c0, %c0] : i32
memref.store %3, %arg1_f_0_p0[%c0, %c0] : i32
return
}
func.func @fn_1(%arg0: i32, %arg1: i32) {
%c1 = arith.constant 1 : i32
%8 = memref.load %arg0_f_1_p0[%c0, %c1] : i32
memref.store %8, %arg1_f_1_p0[%c0, %c1] : i32
return
}
func.func @fn_2(%arg0: i32, %arg1: i32) {
%c2 = arith.constant 2 : i32
%13 = memref.load %arg0_f_2_p0[%c0, %c2] : i32
memref.store %13, %arg1_f_2_p0[%c0, %c2] : i32
return
}
func.func @fn_53(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32, %arg9: i32) -> i32 {
%c16 = arith.constant 16 : i32
scf.for %arg1_ = %c0 to %c16 step %c1 {
%c2048 = arith.constant 2048 : i32
scf.for %arg3_ = %c0 to %c2048 step %c1 {
%c512 = arith.constant 512 : i32
scf.for %arg5_ = %c0 to %c512 step %c1 {
%23 = memref.load %arg6_[%arg1_, %arg3_] : i32
%25 = memref.load %arg7_[%arg1_, %arg5_] : i32
%26 = memref.load %arg8_[%arg5_, %arg3_] : i32
%24 = arith.muli %25, %26 : i32
%22 = arith.addi %23, %24 : i32
memref.store %22, %arg6_[%arg1_, %arg3_] : i32 } } }
call @fn_0(%arg6_, %arg9_) : (i32, i32) -> ()
}
func.func @fn_3(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) {
%31 = call @fn_53(%arg3_f_3_p0, %arg1_f_3_p0, %arg0_f_3_p0, %arg2_f_3_p0, %arg7_f_3_p0, %loop-2_p0, %arg6_f_3_p0, %loop-1_p0, %arg5_f_3_p0, %loop-0_p0) : (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> i32
call @fn_1(%arg3_f_3_p0, %arg4_f_3_p0) : (i32, i32) -> ()
return
}
func.func @fn_4(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) {
%37 = call @fn_53(%arg3_f_4_p0, %arg1_f_4_p0, %arg0_f_4_p0, %arg2_f_4_p0, %arg7_f_4_p0, %loop-5_p0, %arg6_f_4_p0, %loop-4_p0, %arg5_f_4_p0, %loop-3_p0) : (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> i32
call @fn_2(%arg3_f_4_p0, %arg4_f_4_p0) : (i32, i32) -> ()
return
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32, %arg9: i32) {
call @fn_3(%arg0_top_p0, %arg1_top_p0, %arg2_top_p0, %arg3_top_p0, %arg4_top_p0) : (i32, i32, i32, i32, i32) -> ()
call @fn_4(%arg5_top_p0, %arg6_top_p0, %arg7_top_p0, %arg8_top_p0, %arg9_top_p0) : (i32, i32, i32, i32, i32) -> ()
return
}