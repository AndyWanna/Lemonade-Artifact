module {
  func.func @kernel_gemm(%arg0: i32, %arg1: i32, %arg2: memref<64x64xi32>, %arg3: memref<64x64xi32>, %arg4: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c64 = arith.constant 64 : index
    %c1 = arith.constant 1 : index
    scf.for %arg5 = %c0 to %c64 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c64_1 = arith.constant 64 : index
      %c1_2 = arith.constant 1 : index
      scf.for %arg6 = %c0_0 to %c64_1 step %c1_2 {
        %c0_3 = arith.constant 0 : index
        %c64_4 = arith.constant 64 : index
        %c1_5 = arith.constant 1 : index
        scf.for %arg7 = %c0_3 to %c64_4 step %c1_5 {
          %0 = memref.load %arg2[%arg5, %arg6] : memref<64x64xi32>
          %1 = arith.muli %0, %arg1 : i32
          %c0_6 = arith.constant 0 : index
          %2 = arith.cmpi eq, %arg7, %c0_6 : index
          scf.if %2 {
            memref.store %1, %arg2[%arg5, %arg6] : memref<64x64xi32>
          }
          %3 = memref.load %arg2[%arg5, %arg6] : memref<64x64xi32>
          %4 = memref.load %arg3[%arg5, %arg7] : memref<64x64xi32>
          %5 = arith.muli %arg0, %4 : i32
          %6 = memref.load %arg4[%arg7, %arg6] : memref<64x64xi32>
          %7 = arith.muli %5, %6 : i32
          %8 = arith.addi %3, %7 : i32
          memref.store %8, %arg2[%arg5, %arg6] : memref<64x64xi32>
        }
      }
    }
    return
  }
  func.func @top(%a0_0: i32, %a0_1: i32, %a0_2: memref<64x64xi32>, %a0_3: memref<64x64xi32>, %a0_4: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @kernel_gemm(%a0_0, %a0_1, %a0_2, %a0_3, %a0_4) : (i32, i32, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>) -> ()
    return
  }
}
