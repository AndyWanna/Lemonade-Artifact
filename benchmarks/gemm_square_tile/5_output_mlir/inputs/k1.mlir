module {
  func.func @square_gemm_a(%arg0: memref<8x8xi32>, %arg1: memref<8x8xi32>, %arg2: memref<8x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c8 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c8_1 = arith.constant 8 : index
      %c1_2 = arith.constant 1 : index
      scf.for %arg4 = %c0_0 to %c8_1 step %c1_2 {
        %c0_3 = arith.constant 0 : index
        %c8_4 = arith.constant 8 : index
        %c1_5 = arith.constant 1 : index
        scf.for %arg5 = %c0_3 to %c8_4 step %c1_5 {
          %0 = memref.load %arg1[%arg3, %arg5] : memref<8x8xi32>
          %1 = memref.load %arg2[%arg5, %arg4] : memref<8x8xi32>
          %2 = arith.muli %0, %1 : i32
          %3 = memref.load %arg0[%arg3, %arg4] : memref<8x8xi32>
          %4 = arith.addi %3, %2 : i32
          memref.store %4, %arg0[%arg3, %arg4] : memref<8x8xi32>
        }
      }
    }
    return
  }
  func.func @top(%arg0: memref<8x8xi32>, %arg1: memref<8x8xi32>, %arg2: memref<8x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @square_gemm_a(%arg0, %arg1, %arg2) : (memref<8x8xi32>, memref<8x8xi32>, memref<8x8xi32>) -> ()
    return
  }
}
