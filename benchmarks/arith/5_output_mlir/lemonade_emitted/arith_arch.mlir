module {
  func.func private @fn_8(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) -> i32 {
    %v1 = arith.muli %arg3, %arg2 : i32
    %v2 = arith.addi %v1, %arg1 : i32
    %v3 = arith.muli %v2, %arg2 : i32
    %v4 = arith.addi %v3, %arg0 : i32
    return %v4 : i32
  }
  func.func private @fn_8_v1(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) -> i32 {
    %v1 = arith.muli %arg3, %arg2 : i32
    %v2 = arith.addi %v1, %arg1 : i32
    %v3 = arith.muli %v2, %arg2 : i32
    %v4 = arith.addi %v3, %arg0 : i32
    return %v4 : i32
  }
  func.func @top_p0(%arg0: memref<2xi32>, %arg1: memref<2xi32>, %arg2: i32, %arg3: i32, %arg4: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c1 = arith.constant 1 : index
    %c0 = arith.constant 0 : index
    %v1 = memref.load %arg1[%c0] : memref<2xi32>
    %v2 = func.call @fn_8(%arg4, %arg3, %v1, %arg2) : (i32, i32, i32, i32) -> i32
    memref.store %v2, %arg0[%c0] : memref<2xi32>
    %v3 = memref.load %arg1[%c1] : memref<2xi32>
    %v4 = func.call @fn_8(%arg4, %arg3, %v3, %arg2) : (i32, i32, i32, i32) -> i32
    memref.store %v4, %arg0[%c1] : memref<2xi32>
    return
  }
  func.func @top_p1(%arg0: memref<1xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %v1 = func.call @fn_8_v1(%arg4, %arg3, %arg1, %arg2) : (i32, i32, i32, i32) -> i32
    memref.store %v1, %arg0[%c0] : memref<1xi32>
    return
  }
  func.func @top_p2(%arg0: memref<1xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %v1 = func.call @fn_8_v1(%arg4, %arg3, %arg1, %arg2) : (i32, i32, i32, i32) -> i32
    %v2 = arith.muli %arg5, %v1 : i32
    memref.store %v2, %arg0[%c0] : memref<1xi32>
    return
  }
}
