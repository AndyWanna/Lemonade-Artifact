module {
  func.func @kernel_mvt(%arg0: memref<64xi32>, %arg1: memref<64xi32>, %arg2: memref<64xi32>, %arg3: memref<64xi32>, %arg4: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c64 = arith.constant 64 : index
    %c1 = arith.constant 1 : index
    scf.for %arg5 = %c0 to %c64 step %c1 {
      %c0_3 = arith.constant 0 : index
      %c64_4 = arith.constant 64 : index
      %c1_5 = arith.constant 1 : index
      scf.for %arg6 = %c0_3 to %c64_4 step %c1_5 {
        %0 = memref.load %arg0[%arg5] : memref<64xi32>
        %1 = memref.load %arg4[%arg5, %arg6] : memref<64x64xi32>
        %2 = memref.load %arg2[%arg6] : memref<64xi32>
        %3 = arith.muli %1, %2 : i32
        %4 = arith.addi %0, %3 : i32
        memref.store %4, %arg0[%arg5] : memref<64xi32>
      }
    }
    %c0_0 = arith.constant 0 : index
    %c64_1 = arith.constant 64 : index
    %c1_2 = arith.constant 1 : index
    scf.for %arg5 = %c0_0 to %c64_1 step %c1_2 {
      %c0_3 = arith.constant 0 : index
      %c64_4 = arith.constant 64 : index
      %c1_5 = arith.constant 1 : index
      scf.for %arg6 = %c0_3 to %c64_4 step %c1_5 {
        %0 = memref.load %arg1[%arg5] : memref<64xi32>
        %1 = memref.load %arg4[%arg6, %arg5] : memref<64x64xi32>
        %2 = memref.load %arg3[%arg6] : memref<64xi32>
        %3 = arith.muli %1, %2 : i32
        %4 = arith.addi %0, %3 : i32
        memref.store %4, %arg1[%arg5] : memref<64xi32>
      }
    }
    return
  }
  func.func @top(%a0_0: memref<64xi32>, %a0_1: memref<64xi32>, %a0_2: memref<64xi32>, %a0_3: memref<64xi32>, %a0_4: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @kernel_mvt(%a0_0, %a0_1, %a0_2, %a0_3, %a0_4) : (memref<64xi32>, memref<64xi32>, memref<64xi32>, memref<64xi32>, memref<64x64xi32>) -> ()
    return
  }
}
