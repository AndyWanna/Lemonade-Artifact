func.func @fn_43(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) {
%c0 = arith.constant 0 : i32
%c128 = arith.constant 128 : i32
%c1 = arith.constant 1 : i32
scf.for %arg1_ = %c0 to %c128 step %c1 {
%4 = memref.load %arg2_[%arg3_] : i32
%6 = memref.load %arg4_[%arg1_] : i32
%7 = memref.load %arg5_[%arg3_, %arg1_] : i32
%5 = arith.muli %6, %7 : i32
%3 = arith.addi %4, %5 : i32
memref.store %3, %arg2_[%arg3_] : i32 }
}
func.func @fn_1(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) {
call @fn_43(%arg1_f_0_p1, %arg0_f_0_p1, %c0, %arg2_f_0_p1, %arg4_f_0_p1, %loop-3_p1) : (i32, i32, i32, i32, i32, i32) -> ()
%12 = memref.load %arg2_f_0_p1[%c0] : i32
memref.store %12, %arg3_f_0_p1[%c0] : i32
return
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) {
%18 = memref.load %arg2_top_p0[%c0] : i32
memref.store %18, %arg3_top_p0[%c0] : i32
%c16 = arith.constant 16 : i32
scf.for %arg4_top_p0 = %c0 to %c16 step %c1 {
%22 = memref.load %arg3_top_p0[%c0] : i32
%24 = memref.load %arg0_top_p0[%arg4_top_p0] : i32
%25 = memref.load %arg1_top_p0[%c0, %arg4_top_p0] : i32
%23 = arith.muli %24, %25 : i32
%21 = arith.addi %22, %23 : i32
memref.store %21, %arg3_top_p0[%c0] : i32 }
return
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) {
scf.for %arg5_top_p1 = %c0 to %c128 step %c1 {
call @fn_43(%arg1_top_p1, %arg0_top_p1, %arg5_top_p1, %arg2_top_p1, %arg6_top_p1, %loop-1_p1) : (i32, i32, i32, i32, i32, i32) -> () }
%31 = arith.cmpi ne, %arg4_top_p1, %c0 : i32
scf.for %arg5_top_p1 = %c0 to %c128 step %c1 {
%35 = arith.cmpi ne, %arg4_top_p1, %c0 : i32
scf.if %35 {
%38 = memref.load %arg2_top_p1[%arg5_top_p1] : i32
%37 = arith.cmpi slt, %38, %c0 : i32
scf.if %37 {
memref.store %c0, %arg2_top_p1[%arg5_top_p1] : i32 } }
%41 = memref.load %arg2_top_p1[%arg5_top_p1] : i32
memref.store %41, %arg3_top_p1[%arg5_top_p1] : i32 }
return
}