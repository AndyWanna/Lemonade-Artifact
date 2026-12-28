module {
  func.func @d0_matrix_op_a(%arg0: memref<24xi32>, %arg1: memref<8x24xi32>, %arg2: memref<24x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c8 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c24 = arith.constant 24 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg4 = %c0_0 to %c24 step %c1_1 {
        %0 = memref.load %arg1[%arg3, %arg4] : memref<8x24xi32>
        %1 = memref.load %arg2[%arg4, %arg3] : memref<24x8xi32>
        %2 = arith.muli %0, %1 : i32
        %3 = memref.load %arg0[%arg3] : memref<24xi32>
        %4 = arith.addi %3, %2 : i32
        memref.store %4, %arg0[%arg3] : memref<24xi32>
      }
    }
    return
  }
  func.func @d0_top(%arg0: memref<24xi32>, %arg1: memref<8x24xi32>, %arg2: memref<24x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @d0_matrix_op_a(%arg0, %arg1, %arg2) : (memref<24xi32>, memref<8x24xi32>, memref<24x8xi32>) -> ()
    return
  }
  func.func @d1_matrix_op_b(%arg0: memref<15xi32>, %arg1: memref<15x8xi32>, %arg2: memref<8x15xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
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
  func.func @d1_top(%arg0: memref<15xi32>, %arg1: memref<15x8xi32>, %arg2: memref<8x15xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @d1_matrix_op_b(%arg0, %arg1, %arg2) : (memref<15xi32>, memref<15x8xi32>, memref<8x15xi32>) -> ()
    return
  }
  func.func @top(%a0_0: memref<24xi32>, %a0_1: memref<8x24xi32>, %a0_2: memref<24x8xi32>, %a1_0: memref<15xi32>, %a1_1: memref<15x8xi32>, %a1_2: memref<8x15xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @d0_top(%a0_0, %a0_1, %a0_2) : (memref<24xi32>, memref<8x24xi32>, memref<24x8xi32>) -> ()
    func.call @d1_top(%a1_0, %a1_1, %a1_2) : (memref<15xi32>, memref<15x8xi32>, memref<8x15xi32>) -> ()
    return
  }
}
