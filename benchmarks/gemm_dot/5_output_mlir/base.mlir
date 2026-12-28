module {
  func.func @d0_matmul_dot_a(%arg0: memref<32x8xi32>, %arg1: memref<32x24xi32>, %arg2: memref<24x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c32 = arith.constant 32 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c32 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c8 = arith.constant 8 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg4 = %c0_0 to %c8 step %c1_1 {
        %c0_2 = arith.constant 0 : index
        %c24 = arith.constant 24 : index
        %c1_3 = arith.constant 1 : index
        scf.for %arg5 = %c0_2 to %c24 step %c1_3 {
          %0 = memref.load %arg1[%arg3, %arg5] : memref<32x24xi32>
          %1 = memref.load %arg2[%arg5, %arg4] : memref<24x8xi32>
          %2 = arith.muli %0, %1 : i32
          %3 = memref.load %arg0[%arg3, %arg4] : memref<32x8xi32>
          %4 = arith.addi %3, %2 : i32
          memref.store %4, %arg0[%arg3, %arg4] : memref<32x8xi32>
        }
      }
    }
    return
  }
  func.func @d0_top(%arg0: memref<32x8xi32>, %arg1: memref<32x24xi32>, %arg2: memref<24x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @d0_matmul_dot_a(%arg0, %arg1, %arg2) : (memref<32x8xi32>, memref<32x24xi32>, memref<24x8xi32>) -> ()
    return
  }
  func.func @d1_matmul_dot_b(%arg0: memref<1xi32>, %arg1: memref<6xi32>, %arg2: memref<6xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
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
  func.func @d1_top(%arg0: memref<1xi32>, %arg1: memref<6xi32>, %arg2: memref<6xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @d1_matmul_dot_b(%arg0, %arg1, %arg2) : (memref<1xi32>, memref<6xi32>, memref<6xi32>) -> ()
    return
  }
  func.func @top(%a0_0: memref<32x8xi32>, %a0_1: memref<32x24xi32>, %a0_2: memref<24x8xi32>, %a1_0: memref<1xi32>, %a1_1: memref<6xi32>, %a1_2: memref<6xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @d0_top(%a0_0, %a0_1, %a0_2) : (memref<32x8xi32>, memref<32x24xi32>, memref<24x8xi32>) -> ()
    func.call @d1_top(%a1_0, %a1_1, %a1_2) : (memref<1xi32>, memref<6xi32>, memref<6xi32>) -> ()
    return
  }
}
