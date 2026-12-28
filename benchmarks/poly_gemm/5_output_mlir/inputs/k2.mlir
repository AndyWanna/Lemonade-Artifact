module {
  func.func @kernel_3mm(%arg0: memref<64x64xi32>, %arg1: memref<64x64xi32>, %arg2: memref<64x64xi32>, %arg3: memref<64x64xi32>, %arg4: memref<64x64xi32>, %arg5: memref<64x64xi32>, %arg6: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c64 = arith.constant 64 : index
    %c1 = arith.constant 1 : index
    scf.for %arg7 = %c0 to %c64 step %c1 {
      %c0_6 = arith.constant 0 : index
      %c64_7 = arith.constant 64 : index
      %c1_8 = arith.constant 1 : index
      scf.for %arg8 = %c0_6 to %c64_7 step %c1_8 {
        %c0_9 = arith.constant 0 : index
        %c64_10 = arith.constant 64 : index
        %c1_11 = arith.constant 1 : index
        scf.for %arg9 = %c0_9 to %c64_10 step %c1_11 {
          %c0_12 = arith.constant 0 : index
          %0 = arith.cmpi eq, %arg9, %c0_12 : index
          scf.if %0 {
            memref.store %c0_i32, %arg0[%arg7, %arg8] : memref<64x64xi32>
          }
          %1 = memref.load %arg0[%arg7, %arg8] : memref<64x64xi32>
          %2 = memref.load %arg1[%arg7, %arg9] : memref<64x64xi32>
          %3 = memref.load %arg2[%arg9, %arg8] : memref<64x64xi32>
          %4 = arith.muli %2, %3 : i32
          %5 = arith.addi %1, %4 : i32
          memref.store %5, %arg0[%arg7, %arg8] : memref<64x64xi32>
        }
      }
    }
    %c0_0 = arith.constant 0 : index
    %c64_1 = arith.constant 64 : index
    %c1_2 = arith.constant 1 : index
    scf.for %arg7 = %c0_0 to %c64_1 step %c1_2 {
      %c0_6 = arith.constant 0 : index
      %c64_7 = arith.constant 64 : index
      %c1_8 = arith.constant 1 : index
      scf.for %arg8 = %c0_6 to %c64_7 step %c1_8 {
        %c0_9 = arith.constant 0 : index
        %c64_10 = arith.constant 64 : index
        %c1_11 = arith.constant 1 : index
        scf.for %arg9 = %c0_9 to %c64_10 step %c1_11 {
          %c0_12 = arith.constant 0 : index
          %0 = arith.cmpi eq, %arg9, %c0_12 : index
          scf.if %0 {
            memref.store %c0_i32, %arg3[%arg7, %arg8] : memref<64x64xi32>
          }
          %1 = memref.load %arg3[%arg7, %arg8] : memref<64x64xi32>
          %2 = memref.load %arg4[%arg7, %arg9] : memref<64x64xi32>
          %3 = memref.load %arg5[%arg9, %arg8] : memref<64x64xi32>
          %4 = arith.muli %2, %3 : i32
          %5 = arith.addi %1, %4 : i32
          memref.store %5, %arg3[%arg7, %arg8] : memref<64x64xi32>
        }
      }
    }
    %c0_3 = arith.constant 0 : index
    %c64_4 = arith.constant 64 : index
    %c1_5 = arith.constant 1 : index
    scf.for %arg7 = %c0_3 to %c64_4 step %c1_5 {
      %c0_6 = arith.constant 0 : index
      %c64_7 = arith.constant 64 : index
      %c1_8 = arith.constant 1 : index
      scf.for %arg8 = %c0_6 to %c64_7 step %c1_8 {
        %c0_9 = arith.constant 0 : index
        %c64_10 = arith.constant 64 : index
        %c1_11 = arith.constant 1 : index
        scf.for %arg9 = %c0_9 to %c64_10 step %c1_11 {
          %c0_12 = arith.constant 0 : index
          %0 = arith.cmpi eq, %arg9, %c0_12 : index
          scf.if %0 {
            memref.store %c0_i32, %arg6[%arg7, %arg8] : memref<64x64xi32>
          }
          %1 = memref.load %arg6[%arg7, %arg8] : memref<64x64xi32>
          %2 = memref.load %arg0[%arg7, %arg9] : memref<64x64xi32>
          %3 = memref.load %arg3[%arg9, %arg8] : memref<64x64xi32>
          %4 = arith.muli %2, %3 : i32
          %5 = arith.addi %1, %4 : i32
          memref.store %5, %arg6[%arg7, %arg8] : memref<64x64xi32>
        }
      }
    }
    return
  }
  func.func @top(%a0_0: memref<64x64xi32>, %a0_1: memref<64x64xi32>, %a0_2: memref<64x64xi32>, %a0_3: memref<64x64xi32>, %a0_4: memref<64x64xi32>, %a0_5: memref<64x64xi32>, %a0_6: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @kernel_3mm(%a0_0, %a0_1, %a0_2, %a0_3, %a0_4, %a0_5, %a0_6) : (memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>) -> ()
    return
  }
}
