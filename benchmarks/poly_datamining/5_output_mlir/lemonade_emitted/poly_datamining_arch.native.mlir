func.func @fn_1(%arg0: i32) {
%c1 = arith.constant 1 : i32
%2 = arith.addi %arg0_f_0_p0, %c1 : i32
return
}
func.func @fn_138(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) {
%c0 = arith.constant 0 : i32
%c48 = arith.constant 48 : i32
scf.for %arg1_ = %c0 to %c48 step %c1 {
scf.for %arg3_ = %c0 to %c48 step %c1 {
%9 = arith.cmpi eq, %arg3_, %c0 : i32
scf.if %9 {
memref.store %c0, %arg4_[%arg1_] : i32 }
%13 = memref.load %arg4_[%arg1_] : i32
%14 = memref.load %arg5_[%arg3_, %arg1_] : i32
%12 = arith.addi %13, %14 : i32
memref.store %12, %arg4_[%arg1_] : i32
%16 = memref.load %arg4_[%arg1_] : i32
%15 = arith.divsi %16, %arg6_ : i32
%20 = arith.subi %c0, %arg3_ : i32
%c47 = arith.constant 47 : i32
%19 = arith.addi %20, %c47 : i32
%18 = arith.cmpi eq, %19, %c0 : i32
scf.if %18 {
%23 = memref.load %arg4_[%arg1_] : i32
%22 = arith.divsi %23, %arg6_ : i32
memref.store %22, %arg4_[%arg1_] : i32 } } }
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) {
call @fn_138(%arg0_top_p0, %arg1_top_p0, %arg3_top_p0, %arg6_top_p0, %loop-1_p0, %arg5_top_p0, %loop-0_p0) : (i32, i32, i32, i32, i32, i32, i32) -> ()
scf.for %arg5_top_p0 = %c0 to %c48 step %c1 {
memref.store %c0, %arg4_top_p0[%arg5_top_p0] : i32
scf.for %arg6_top_p0 = %c0 to %c48 step %c1 {
%34 = memref.load %arg4_top_p0[%arg5_top_p0] : i32
%37 = memref.load %arg1_top_p0[%arg6_top_p0, %arg5_top_p0] : i32
%38 = memref.load %arg3_top_p0[%arg5_top_p0] : i32
%36 = arith.subi %37, %38 : i32
%40 = memref.load %arg1_top_p0[%arg6_top_p0, %arg5_top_p0] : i32
%41 = memref.load %arg3_top_p0[%arg5_top_p0] : i32
%39 = arith.subi %40, %41 : i32
%35 = arith.muli %36, %39 : i32
%33 = arith.addi %34, %35 : i32
memref.store %33, %arg4_top_p0[%arg5_top_p0] : i32 }
%44 = memref.load %arg4_top_p0[%arg5_top_p0] : i32
%43 = arith.divsi %44, %arg0_top_p0 : i32
memref.store %43, %arg4_top_p0[%arg5_top_p0] : i32
%47 = memref.load %arg4_top_p0[%arg5_top_p0] : i32
call @fn_1(%47) : (i32) -> ()
memref.store %46, %arg4_top_p0[%arg5_top_p0] : i32
%50 = memref.load %arg4_top_p0[%arg5_top_p0] : i32
%49 = arith.cmpi sle, %50, %c0 : i32
scf.if %49 {
memref.store %c1, %arg4_top_p0[%arg5_top_p0] : i32 } }
scf.for %arg5_top_p0 = %c0 to %c48 step %c1 {
scf.for %arg6_top_p0 = %c0 to %c48 step %c1 {
%57 = memref.load %arg1_top_p0[%arg5_top_p0, %arg6_top_p0] : i32
%58 = memref.load %arg3_top_p0[%arg6_top_p0] : i32
%56 = arith.subi %57, %58 : i32
call @fn_1(%arg0_top_p0) : (i32) -> ()
%63 = memref.load %arg4_top_p0[%arg6_top_p0] : i32
%61 = arith.muli %62, %63 : i32
%60 = arith.cmpi eq, %61, %c0 : i32
%66 = memref.load %arg4_top_p0[%arg6_top_p0] : i32
%64 = arith.muli %65, %66 : i32
%59 = arith.select %60, %c1, %64 : i32
%55 = arith.divsi %56, %59 : i32
memref.store %55, %arg1_top_p0[%arg5_top_p0, %arg6_top_p0] : i32 } }
memref.store %c1, %arg2_top_p0[%c47, %c47] : i32
return
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) {
call @fn_138(%arg0_top_p1, %arg1_top_p1, %arg3_top_p1, %arg5_top_p1, %loop-1_p1, %arg4_top_p1, %loop-0_p1) : (i32, i32, i32, i32, i32, i32, i32) -> ()
scf.for %arg4_top_p1 = %c0 to %c48 step %c1 {
scf.for %arg5_top_p1 = %c0 to %c48 step %c1 {
%76 = memref.load %arg1_top_p1[%arg4_top_p1, %arg5_top_p1] : i32
%77 = memref.load %arg3_top_p1[%arg5_top_p1] : i32
%75 = arith.subi %76, %77 : i32
memref.store %75, %arg1_top_p1[%arg4_top_p1, %arg5_top_p1] : i32 } }
scf.for %arg4_top_p1 = %c0 to %c48 step %c1 {
scf.for %arg5_top_p1 = %c0 to %c48 step %c1 {
scf.for %arg6_top_p1 = %c0 to %c48 step %c1 {
%84 = arith.subi %c0, %arg4_top_p1 : i32
%83 = arith.addi %84, %arg5_top_p1 : i32
%82 = arith.cmpi sge, %83, %c0 : i32
scf.if %82 {
%87 = arith.cmpi eq, %arg6_top_p1, %c0 : i32
scf.if %87 {
memref.store %c0, %arg2_top_p1[%arg4_top_p1, %arg5_top_p1] : i32 }
%91 = memref.load %arg2_top_p1[%arg4_top_p1, %arg5_top_p1] : i32
%93 = memref.load %arg1_top_p1[%arg6_top_p1, %arg4_top_p1] : i32
%94 = memref.load %arg1_top_p1[%arg6_top_p1, %arg5_top_p1] : i32
%92 = arith.muli %93, %94 : i32
%90 = arith.addi %91, %92 : i32
memref.store %90, %arg2_top_p1[%arg4_top_p1, %arg5_top_p1] : i32
%95 = memref.load %arg2_top_p1[%arg4_top_p1, %arg5_top_p1] : i32
%99 = arith.subi %c0, %arg6_top_p1 : i32
%98 = arith.addi %99, %c47 : i32
%97 = arith.cmpi eq, %98, %c0 : i32
scf.if %97 {
%101 = memref.load %arg2_top_p1[%arg4_top_p1, %arg5_top_p1] : i32
memref.store %101, %arg2_top_p1[%arg5_top_p1, %arg4_top_p1] : i32 } } } } }
return
}