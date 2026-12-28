module {
  func.func @d0_kernel_2mm(%arg0: i32, %arg1: i32, %arg2: memref<64x64xi32>, %arg3: memref<64x64xi32>, %arg4: memref<64x64xi32>, %arg5: memref<64x64xi32>, %arg6: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c64 = arith.constant 64 : index
    %c1 = arith.constant 1 : index
    scf.for %arg7 = %c0 to %c64 step %c1 {
      %c0_3 = arith.constant 0 : index
      %c64_4 = arith.constant 64 : index
      %c1_5 = arith.constant 1 : index
      scf.for %arg8 = %c0_3 to %c64_4 step %c1_5 {
        %c0_6 = arith.constant 0 : index
        %c64_7 = arith.constant 64 : index
        %c1_8 = arith.constant 1 : index
        scf.for %arg9 = %c0_6 to %c64_7 step %c1_8 {
          %c0_9 = arith.constant 0 : index
          %0 = arith.cmpi eq, %arg9, %c0_9 : index
          scf.if %0 {
            memref.store %c0_i32, %arg2[%arg7, %arg8] : memref<64x64xi32>
          }
          %1 = memref.load %arg2[%arg7, %arg8] : memref<64x64xi32>
          %2 = memref.load %arg3[%arg7, %arg9] : memref<64x64xi32>
          %3 = arith.muli %arg0, %2 : i32
          %4 = memref.load %arg4[%arg9, %arg8] : memref<64x64xi32>
          %5 = arith.muli %3, %4 : i32
          %6 = arith.addi %1, %5 : i32
          memref.store %6, %arg2[%arg7, %arg8] : memref<64x64xi32>
        }
      }
    }
    %c0_0 = arith.constant 0 : index
    %c64_1 = arith.constant 64 : index
    %c1_2 = arith.constant 1 : index
    scf.for %arg7 = %c0_0 to %c64_1 step %c1_2 {
      %c0_3 = arith.constant 0 : index
      %c64_4 = arith.constant 64 : index
      %c1_5 = arith.constant 1 : index
      scf.for %arg8 = %c0_3 to %c64_4 step %c1_5 {
        %c0_6 = arith.constant 0 : index
        %c64_7 = arith.constant 64 : index
        %c1_8 = arith.constant 1 : index
        scf.for %arg9 = %c0_6 to %c64_7 step %c1_8 {
          %0 = memref.load %arg6[%arg7, %arg8] : memref<64x64xi32>
          %1 = arith.muli %0, %arg1 : i32
          %c0_9 = arith.constant 0 : index
          %2 = arith.cmpi eq, %arg9, %c0_9 : index
          scf.if %2 {
            memref.store %1, %arg6[%arg7, %arg8] : memref<64x64xi32>
          }
          %3 = memref.load %arg6[%arg7, %arg8] : memref<64x64xi32>
          %4 = memref.load %arg2[%arg7, %arg9] : memref<64x64xi32>
          %5 = memref.load %arg5[%arg9, %arg8] : memref<64x64xi32>
          %6 = arith.muli %4, %5 : i32
          %7 = arith.addi %3, %6 : i32
          memref.store %7, %arg6[%arg7, %arg8] : memref<64x64xi32>
        }
      }
    }
    return
  }
  func.func @d1_kernel_3mm(%arg0: memref<64x64xi32>, %arg1: memref<64x64xi32>, %arg2: memref<64x64xi32>, %arg3: memref<64x64xi32>, %arg4: memref<64x64xi32>, %arg5: memref<64x64xi32>, %arg6: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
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
  func.func @d2_kernel_gemm(%arg0: i32, %arg1: i32, %arg2: memref<64x64xi32>, %arg3: memref<64x64xi32>, %arg4: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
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
  func.func @top(%a0_0: i32, %a0_1: i32, %a0_2: memref<64x64xi32>, %a0_3: memref<64x64xi32>, %a0_4: memref<64x64xi32>, %a0_5: memref<64x64xi32>, %a0_6: memref<64x64xi32>, %a1_0: memref<64x64xi32>, %a1_1: memref<64x64xi32>, %a1_2: memref<64x64xi32>, %a1_3: memref<64x64xi32>, %a1_4: memref<64x64xi32>, %a1_5: memref<64x64xi32>, %a1_6: memref<64x64xi32>, %a2_0: i32, %a2_1: i32, %a2_2: memref<64x64xi32>, %a2_3: memref<64x64xi32>, %a2_4: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @d0_kernel_2mm(%a0_0, %a0_1, %a0_2, %a0_3, %a0_4, %a0_5, %a0_6) : (i32, i32, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>) -> ()
    func.call @d1_kernel_3mm(%a1_0, %a1_1, %a1_2, %a1_3, %a1_4, %a1_5, %a1_6) : (memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>) -> ()
    func.call @d2_kernel_gemm(%a2_0, %a2_1, %a2_2, %a2_3, %a2_4) : (i32, i32, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>) -> ()
    return
  }
}
