module {
  func.func @arith_c(%arg0: memref<1xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %0 = arith.muli %arg2, %arg1 : i32
    %1 = arith.addi %arg3, %0 : i32
    %2 = arith.muli %arg1, %1 : i32
    %3 = arith.addi %arg4, %2 : i32
    %4 = arith.muli %arg5, %3 : i32
    %c0 = arith.constant 0 : index
    memref.store %4, %arg0[%c0] : memref<1xi32>
    return
  }
  func.func @top(%arg0: memref<1xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @arith_c(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) : (memref<1xi32>, i32, i32, i32, i32, i32) -> ()
    return
  }
}
