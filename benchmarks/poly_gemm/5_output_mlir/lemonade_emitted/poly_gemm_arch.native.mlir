func.func @fn_255(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) {
%c0 = arith.constant 0 : i32
%c64 = arith.constant 64 : i32
%c1 = arith.constant 1 : i32
scf.for %arg7_top_p1 = %c0 to %c64 step %c1 {
scf.for %arg8_top_p1 = %c0 to %c64 step %c1 {
scf.for %arg9_top_p1 = %c0 to %c64 step %c1 {
%6 = arith.cmpi eq, %arg9_top_p1, %c0 : i32
scf.if %6 {
memref.store %c0, %arg3_[%arg7_top_p1, %arg8_top_p1] : i32 }
%10 = memref.load %arg3_[%arg7_top_p1, %arg8_top_p1] : i32
%12 = memref.load %arg4_[%arg7_top_p1, %arg9_top_p1] : i32
%13 = memref.load %arg5_[%arg9_top_p1, %arg6_] : i32
%11 = arith.muli %12, %13 : i32
%9 = arith.addi %10, %11 : i32
memref.store %9, %arg3_[%arg7_top_p1, %arg8_top_p1] : i32 } } }
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) {
scf.for %arg7_top_p0 = %c0 to %c64 step %c1 {
scf.for %arg8_top_p0 = %c0 to %c64 step %c1 {
scf.for %arg9_top_p0 = %c0 to %c64 step %c1 {
%22 = arith.cmpi eq, %arg9_top_p0, %c0 : i32
scf.if %22 {
memref.store %c0, %arg2_top_p0[%arg7_top_p0, %arg8_top_p0] : i32 }
%26 = memref.load %arg2_top_p0[%arg7_top_p0, %arg8_top_p0] : i32
%29 = memref.load %arg3_top_p0[%arg7_top_p0, %arg9_top_p0] : i32
%28 = arith.muli %arg0_top_p0, %29 : i32
%30 = memref.load %arg4_top_p0[%arg9_top_p0, %arg8_top_p0] : i32
%27 = arith.muli %28, %30 : i32
%25 = arith.addi %26, %27 : i32
memref.store %25, %arg2_top_p0[%arg7_top_p0, %arg8_top_p0] : i32 } } }
scf.for %arg7_top_p0 = %c0 to %c64 step %c1 {
scf.for %arg8_top_p0 = %c0 to %c64 step %c1 {
scf.for %arg9_top_p0 = %c0 to %c64 step %c1 {
%36 = memref.load %arg6_top_p0[%arg7_top_p0, %arg8_top_p0] : i32
%35 = arith.muli %36, %arg1_top_p0 : i32
%38 = arith.cmpi eq, %arg9_top_p0, %c0 : i32
scf.if %38 {
%41 = memref.load %arg6_top_p0[%arg7_top_p0, %arg8_top_p0] : i32
%40 = arith.muli %41, %arg1_top_p0 : i32
memref.store %40, %arg6_top_p0[%arg7_top_p0, %arg8_top_p0] : i32 }
%44 = memref.load %arg6_top_p0[%arg7_top_p0, %arg8_top_p0] : i32
%46 = memref.load %arg2_top_p0[%arg7_top_p0, %arg9_top_p0] : i32
%47 = memref.load %arg5_top_p0[%arg9_top_p0, %arg8_top_p0] : i32
%45 = arith.muli %46, %47 : i32
%43 = arith.addi %44, %45 : i32
memref.store %43, %arg6_top_p0[%arg7_top_p0, %arg8_top_p0] : i32 } } }
return
}
call @fn_255(%arg8_top_p1, %arg2_top_p1, %arg1_top_p1, %arg0_top_p1, %loop-2_p1, %loop-1_p1, %loop-0_p1) : (i32, i32, i32, i32, i32, i32, i32) -> ()
call @fn_255(%arg8_top_p1, %arg5_top_p1, %arg4_top_p1, %arg3_top_p1, %loop-5_p1, %loop-4_p1, %loop-3_p1) : (i32, i32, i32, i32, i32, i32, i32) -> ()
call @fn_255(%arg8_top_p1, %arg3_top_p1, %arg0_top_p1, %arg6_top_p1, %loop-8_p1, %loop-7_p1, %loop-6_p1) : (i32, i32, i32, i32, i32, i32, i32) -> ()
return
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) {
scf.for %arg5_top_p2 = %c0 to %c64 step %c1 {
scf.for %arg6_top_p2 = %c0 to %c64 step %c1 {
scf.for %arg7_top_p2 = %c0 to %c64 step %c1 {
%62 = memref.load %arg2_top_p2[%arg5_top_p2, %arg6_top_p2] : i32
%61 = arith.muli %62, %arg1_top_p2 : i32
%64 = arith.cmpi eq, %arg7_top_p2, %c0 : i32
scf.if %64 {
%67 = memref.load %arg2_top_p2[%arg5_top_p2, %arg6_top_p2] : i32
%66 = arith.muli %67, %arg1_top_p2 : i32
memref.store %66, %arg2_top_p2[%arg5_top_p2, %arg6_top_p2] : i32 }
%70 = memref.load %arg2_top_p2[%arg5_top_p2, %arg6_top_p2] : i32
%73 = memref.load %arg3_top_p2[%arg5_top_p2, %arg7_top_p2] : i32
%72 = arith.muli %arg0_top_p2, %73 : i32
%74 = memref.load %arg4_top_p2[%arg7_top_p2, %arg6_top_p2] : i32
%71 = arith.muli %72, %74 : i32
%69 = arith.addi %70, %71 : i32
memref.store %69, %arg2_top_p2[%arg5_top_p2, %arg6_top_p2] : i32 } } }
return
}