module {
  func.func @d0_kernel_atax(%arg0: memref<64x64xi32>, %arg1: memref<64xi32>, %arg2: memref<64xi32>, %arg3: memref<64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c64 = arith.constant 64 : index
    %c1 = arith.constant 1 : index
    scf.for %arg4 = %c0 to %c64 step %c1 {
      %c0_3 = arith.constant 0 : index
      %c64_4 = arith.constant 64 : index
      %c1_5 = arith.constant 1 : index
      scf.for %arg5 = %c0_3 to %c64_4 step %c1_5 {
        %0 = memref.load %arg3[%arg4] : memref<64xi32>
        %1 = memref.load %arg0[%arg4, %arg5] : memref<64x64xi32>
        %2 = memref.load %arg1[%arg5] : memref<64xi32>
        %3 = arith.muli %1, %2 : i32
        %4 = arith.addi %0, %3 : i32
        memref.store %4, %arg3[%arg4] : memref<64xi32>
      }
    }
    %c0_0 = arith.constant 0 : index
    %c64_1 = arith.constant 64 : index
    %c1_2 = arith.constant 1 : index
    scf.for %arg4 = %c0_0 to %c64_1 step %c1_2 {
      %c0_3 = arith.constant 0 : index
      %c64_4 = arith.constant 64 : index
      %c1_5 = arith.constant 1 : index
      scf.for %arg5 = %c0_3 to %c64_4 step %c1_5 {
        %0 = memref.load %arg2[%arg5] : memref<64xi32>
        %1 = memref.load %arg0[%arg4, %arg5] : memref<64x64xi32>
        %2 = memref.load %arg3[%arg4] : memref<64xi32>
        %3 = arith.muli %1, %2 : i32
        %4 = arith.addi %0, %3 : i32
        memref.store %4, %arg2[%arg5] : memref<64xi32>
      }
    }
    return
  }
  func.func @d1_kernel_bicg(%arg0: memref<64x64xi32>, %arg1: memref<64xi32>, %arg2: memref<64xi32>, %arg3: memref<64xi32>, %arg4: memref<64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c64 = arith.constant 64 : index
    %c1 = arith.constant 1 : index
    scf.for %arg5 = %c0 to %c64 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c64_1 = arith.constant 64 : index
      %c1_2 = arith.constant 1 : index
      scf.for %arg6 = %c0_0 to %c64_1 step %c1_2 {
        %0 = memref.load %arg1[%arg6] : memref<64xi32>
        %1 = memref.load %arg4[%arg5] : memref<64xi32>
        %2 = memref.load %arg0[%arg5, %arg6] : memref<64x64xi32>
        %3 = arith.muli %1, %2 : i32
        %4 = arith.addi %0, %3 : i32
        memref.store %4, %arg1[%arg6] : memref<64xi32>
        %5 = memref.load %arg2[%arg5] : memref<64xi32>
        %6 = memref.load %arg0[%arg5, %arg6] : memref<64x64xi32>
        %7 = memref.load %arg3[%arg6] : memref<64xi32>
        %8 = arith.muli %6, %7 : i32
        %9 = arith.addi %5, %8 : i32
        memref.store %9, %arg2[%arg5] : memref<64xi32>
      }
    }
    return
  }
  func.func @d2_kernel_gesummv(%arg0: i32, %arg1: i32, %arg2: memref<64x64xi32>, %arg3: memref<64x64xi32>, %arg4: memref<64xi32>, %arg5: memref<64xi32>, %arg6: memref<64xi32>, %arg7: memref<64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c64 = arith.constant 64 : index
    %c1 = arith.constant 1 : index
    scf.for %arg8 = %c0 to %c64 step %c1 {
      %c0_6 = arith.constant 0 : index
      %c64_7 = arith.constant 64 : index
      %c1_8 = arith.constant 1 : index
      scf.for %arg9 = %c0_6 to %c64_7 step %c1_8 {
        %0 = memref.load %arg6[%arg8] : memref<64xi32>
        %1 = memref.load %arg2[%arg8, %arg9] : memref<64x64xi32>
        %2 = arith.muli %arg0, %1 : i32
        %3 = memref.load %arg4[%arg9] : memref<64xi32>
        %4 = arith.muli %2, %3 : i32
        %5 = arith.addi %0, %4 : i32
        memref.store %5, %arg6[%arg8] : memref<64xi32>
      }
    }
    %c0_0 = arith.constant 0 : index
    %c64_1 = arith.constant 64 : index
    %c1_2 = arith.constant 1 : index
    scf.for %arg8 = %c0_0 to %c64_1 step %c1_2 {
      %c0_6 = arith.constant 0 : index
      %c64_7 = arith.constant 64 : index
      %c1_8 = arith.constant 1 : index
      scf.for %arg9 = %c0_6 to %c64_7 step %c1_8 {
        %0 = memref.load %arg7[%arg8] : memref<64xi32>
        %1 = memref.load %arg3[%arg8, %arg9] : memref<64x64xi32>
        %2 = arith.muli %arg1, %1 : i32
        %3 = memref.load %arg4[%arg9] : memref<64xi32>
        %4 = arith.muli %2, %3 : i32
        %5 = arith.addi %0, %4 : i32
        memref.store %5, %arg7[%arg8] : memref<64xi32>
      }
    }
    %c0_3 = arith.constant 0 : index
    %c64_4 = arith.constant 64 : index
    %c1_5 = arith.constant 1 : index
    scf.for %arg8 = %c0_3 to %c64_4 step %c1_5 {
      %0 = memref.load %arg6[%arg8] : memref<64xi32>
      %1 = memref.load %arg7[%arg8] : memref<64xi32>
      %2 = arith.addi %0, %1 : i32
      memref.store %2, %arg5[%arg8] : memref<64xi32>
    }
    return
  }
  func.func @d3_kernel_mvt(%arg0: memref<64xi32>, %arg1: memref<64xi32>, %arg2: memref<64xi32>, %arg3: memref<64xi32>, %arg4: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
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
  func.func @top(%a0_0: memref<64x64xi32>, %a0_1: memref<64xi32>, %a0_2: memref<64xi32>, %a0_3: memref<64xi32>, %a1_0: memref<64x64xi32>, %a1_1: memref<64xi32>, %a1_2: memref<64xi32>, %a1_3: memref<64xi32>, %a1_4: memref<64xi32>, %a2_0: i32, %a2_1: i32, %a2_2: memref<64x64xi32>, %a2_3: memref<64x64xi32>, %a2_4: memref<64xi32>, %a2_5: memref<64xi32>, %a2_6: memref<64xi32>, %a2_7: memref<64xi32>, %a3_0: memref<64xi32>, %a3_1: memref<64xi32>, %a3_2: memref<64xi32>, %a3_3: memref<64xi32>, %a3_4: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @d0_kernel_atax(%a0_0, %a0_1, %a0_2, %a0_3) : (memref<64x64xi32>, memref<64xi32>, memref<64xi32>, memref<64xi32>) -> ()
    func.call @d1_kernel_bicg(%a1_0, %a1_1, %a1_2, %a1_3, %a1_4) : (memref<64x64xi32>, memref<64xi32>, memref<64xi32>, memref<64xi32>, memref<64xi32>) -> ()
    func.call @d2_kernel_gesummv(%a2_0, %a2_1, %a2_2, %a2_3, %a2_4, %a2_5, %a2_6, %a2_7) : (i32, i32, memref<64x64xi32>, memref<64x64xi32>, memref<64xi32>, memref<64xi32>, memref<64xi32>, memref<64xi32>) -> ()
    func.call @d3_kernel_mvt(%a3_0, %a3_1, %a3_2, %a3_3, %a3_4) : (memref<64xi32>, memref<64xi32>, memref<64xi32>, memref<64xi32>, memref<64x64xi32>) -> ()
    return
  }
}
