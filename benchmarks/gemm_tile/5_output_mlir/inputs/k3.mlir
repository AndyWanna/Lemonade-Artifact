module {
  func.func @polyhedral_loop_c(%arg0: memref<256x128xi32>, %arg1: memref<256x192xi32>, %arg2: memref<192x128xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c256 = arith.constant 256 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c256 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c128 = arith.constant 128 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg4 = %c0_0 to %c128 step %c1_1 {
        %c0_2 = arith.constant 0 : index
        %c192 = arith.constant 192 : index
        %c1_3 = arith.constant 1 : index
        scf.for %arg5 = %c0_2 to %c192 step %c1_3 {
          %0 = memref.load %arg1[%arg3, %arg5] : memref<256x192xi32>
          %1 = memref.load %arg2[%arg5, %arg4] : memref<192x128xi32>
          %2 = arith.muli %0, %1 : i32
          %3 = memref.load %arg0[%arg3, %arg4] : memref<256x128xi32>
          %4 = arith.addi %3, %2 : i32
          memref.store %4, %arg0[%arg3, %arg4] : memref<256x128xi32>
        }
      }
    }
    return
  }
  func.func @top(%arg0: memref<256x128xi32>, %arg1: memref<256x192xi32>, %arg2: memref<192x128xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @polyhedral_loop_c(%arg0, %arg1, %arg2) : (memref<256x128xi32>, memref<256x192xi32>, memref<192x128xi32>) -> ()
    return
  }
}
