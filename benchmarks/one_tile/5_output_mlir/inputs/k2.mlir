module {
  func.func @matrix_op_b(%arg0: memref<15xi32>, %arg1: memref<15x8xi32>, %arg2: memref<8x15xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c8 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c15 = arith.constant 15 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg4 = %c0_0 to %c15 step %c1_1 {
        %0 = memref.load %arg1[%arg4, %arg3] : memref<15x8xi32>
        %1 = memref.load %arg2[%arg3, %arg4] : memref<8x15xi32>
        %2 = arith.muli %0, %1 : i32
        %3 = memref.load %arg0[%arg4] : memref<15xi32>
        %4 = arith.addi %3, %2 : i32
        memref.store %4, %arg0[%arg4] : memref<15xi32>
      }
    }
    return
  }
  func.func @top(%arg0: memref<15xi32>, %arg1: memref<15x8xi32>, %arg2: memref<8x15xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @matrix_op_b(%arg0, %arg1, %arg2) : (memref<15xi32>, memref<15x8xi32>, memref<8x15xi32>) -> ()
    return
  }
}
