func.func @fn_8(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) {
%4 = arith.muli %arg0_, %arg1_ : i32
%3 = arith.addi %4, %arg2_ : i32
%2 = arith.muli %3, %arg1_ : i32
%1 = arith.addi %2, %arg3_ : i32
}
func.func @fn_0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) {
%c0 = arith.constant 0 : i32
%9 = memref.load %arg1_f_0_p0[%c0] : i32
call @fn_8(%arg4_f_0_p0, %arg3_f_0_p0, %9, %arg2_f_0_p0) : (i32, i32, i32, i32) -> ()
memref.store %8, %arg0_f_0_p0[%c0] : i32
%c1 = arith.constant 1 : i32
%12 = memref.load %arg1_f_0_p0[%c1] : i32
call @fn_8(%arg4_f_0_p0, %arg3_f_0_p0, %12, %arg2_f_0_p0) : (i32, i32, i32, i32) -> ()
memref.store %11, %arg0_f_0_p0[%c1] : i32
return
}
func.func @fn_2(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) {
call @fn_8(%arg4_f_0_p1, %arg3_f_0_p1, %arg1_f_0_p1, %arg2_f_0_p1) : (i32, i32, i32, i32) -> ()
memref.store %17, %arg0_f_0_p1[%c0] : i32
return
}
func.func @fn_4(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) {
call @fn_8(%arg4_f_0_p2, %arg3_f_0_p2, %arg1_f_0_p2, %arg2_f_0_p2) : (i32, i32, i32, i32) -> ()
%22 = arith.muli %arg5_f_0_p2, %23 : i32
memref.store %22, %arg0_f_0_p2[%c0] : i32
return
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) {
call @fn_0(%arg0_top_p0, %arg1_top_p0, %arg2_top_p0, %arg3_top_p0, %arg4_top_p0) : (i32, i32, i32, i32, i32) -> ()
return
}
call @fn_2(%arg0_top_p1, %arg1_top_p1, %arg2_top_p1, %arg3_top_p1, %arg4_top_p1) : (i32, i32, i32, i32, i32) -> ()
return
}
func.func @top(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) {
call @fn_4(%arg0_top_p2, %arg1_top_p2, %arg2_top_p2, %arg3_top_p2, %arg4_top_p2, %arg5_top_p2) : (i32, i32, i32, i32, i32, i32) -> ()
return
}