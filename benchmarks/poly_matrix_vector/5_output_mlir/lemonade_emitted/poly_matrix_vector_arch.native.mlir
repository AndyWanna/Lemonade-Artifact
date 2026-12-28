func.func @fn_507(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) {
%c0 = arith.constant 0 : i32
%c64 = arith.constant 64 : i32
%c1 = arith.constant 1 : i32
scf.for %arg1_ = %c0 to %c64 step %c1 {
scf.for %arg3_ = %c0 to %c64 step %c1 {
%5 = memref.load %arg4_[%arg1_] : i32
%7 = memref.load %arg5_[%arg1_, %arg3_] : i32
%8 = memref.load %arg6_[%arg3_] : i32
%6 = arith.muli %7, %8 : i32
%4 = arith.addi %5, %6 : i32
memref.store %4, %arg4_[%arg1_] : i32 } }
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) {
call @fn_507(%arg1_top_p0, %arg0_top_p0, %arg3_top_p0, %arg5_top_p0, %loop-1_p0, %arg4_top_p0, %loop-0_p0) : (i32, i32, i32, i32, i32, i32, i32) -> ()
%14 = linalg.transpose %arg0_top_p0 : i32
call @fn_507(%arg3_top_p0, %14, %arg2_top_p0, %arg4_top_p0, %loop-2_p0, %arg5_top_p0, %loop-3_p0) : (i32, i32, i32, i32, i32, i32, i32) -> ()
return
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) {
scf.for %arg5_top_p1 = %c0 to %c64 step %c1 {
scf.for %arg6_top_p1 = %c0 to %c64 step %c1 {
%23 = memref.load %arg1_top_p1[%arg6_top_p1] : i32
%25 = memref.load %arg4_top_p1[%arg5_top_p1] : i32
%27 = memref.load %arg0_top_p1[%arg5_top_p1] : i32
%26 = memref.load %27[%arg6_top_p1] : i32
%24 = arith.muli %25, %26 : i32
%22 = arith.addi %23, %24 : i32
memref.store %22, %arg1_top_p1[%arg6_top_p1] : i32
%30 = memref.load %arg2_top_p1[%arg5_top_p1] : i32
%33 = memref.load %arg0_top_p1[%arg5_top_p1] : i32
%32 = memref.load %33[%arg6_top_p1] : i32
%34 = memref.load %arg3_top_p1[%arg6_top_p1] : i32
%31 = arith.muli %32, %34 : i32
%29 = arith.addi %30, %31 : i32
memref.store %29, %arg2_top_p1[%arg5_top_p1] : i32 } }
return
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32) {
scf.for %arg8_top_p2 = %c0 to %c64 step %c1 {
scf.for %arg9_top_p2 = %c0 to %c64 step %c1 {
%42 = memref.load %arg6_top_p2[%arg8_top_p2] : i32
%46 = memref.load %arg2_top_p2[%arg8_top_p2] : i32
%45 = memref.load %46[%arg9_top_p2] : i32
%44 = arith.muli %arg0_top_p2, %45 : i32
%47 = memref.load %arg4_top_p2[%arg9_top_p2] : i32
%43 = arith.muli %44, %47 : i32
%41 = arith.addi %42, %43 : i32
memref.store %41, %arg6_top_p2[%arg8_top_p2] : i32 } }
scf.for %arg8_top_p2 = %c0 to %c64 step %c1 {
scf.for %arg9_top_p2 = %c0 to %c64 step %c1 {
%52 = memref.load %arg7_top_p2[%arg8_top_p2] : i32
%56 = memref.load %arg3_top_p2[%arg8_top_p2] : i32
%55 = memref.load %56[%arg9_top_p2] : i32
%54 = arith.muli %arg1_top_p2, %55 : i32
%57 = memref.load %arg4_top_p2[%arg9_top_p2] : i32
%53 = arith.muli %54, %57 : i32
%51 = arith.addi %52, %53 : i32
memref.store %51, %arg7_top_p2[%arg8_top_p2] : i32 } }
scf.for %arg8_top_p2 = %c0 to %c64 step %c1 {
%61 = memref.load %arg6_top_p2[%arg8_top_p2] : i32
%62 = memref.load %arg7_top_p2[%arg8_top_p2] : i32
%60 = arith.addi %61, %62 : i32
memref.store %60, %arg5_top_p2[%arg8_top_p2] : i32 }
return
}
call @fn_507(%arg2_top_p3, %arg4_top_p3, %arg0_top_p3, %arg6_top_p3, %loop-1_p3, %arg5_top_p3, %loop-0_p3) : (i32, i32, i32, i32, i32, i32, i32) -> ()
%68 = linalg.transpose %arg4_top_p3 : i32
call @fn_507(%arg3_top_p3, %68, %arg1_top_p3, %arg6_top_p3, %loop-3_p3, %arg5_top_p3, %loop-2_p3) : (i32, i32, i32, i32, i32, i32, i32) -> ()
return
}