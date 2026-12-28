module {
  func.func @dot_vectors_a(%arg0: memref<1xi32>, %arg1: memref<6xi32>, %arg2: memref<6xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c6 = arith.constant 6 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c6 step %c1 {
      %0 = memref.load %arg1[%arg3] : memref<6xi32>
      %1 = memref.load %arg2[%arg3] : memref<6xi32>
      %2 = arith.muli %0, %1 : i32
      %c0_0 = arith.constant 0 : index
      %3 = memref.load %arg0[%c0_0] : memref<1xi32>
      %4 = arith.addi %3, %2 : i32
      %c0_1 = arith.constant 0 : index
      memref.store %4, %arg0[%c0_1] : memref<1xi32>
    }
    return
  }
  func.func @top(%arg0: memref<1xi32>, %arg1: memref<6xi32>, %arg2: memref<6xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @dot_vectors_a(%arg0, %arg1, %arg2) : (memref<1xi32>, memref<6xi32>, memref<6xi32>) -> ()
    return
  }
}
