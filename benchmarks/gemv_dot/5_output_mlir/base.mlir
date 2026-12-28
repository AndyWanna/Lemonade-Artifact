module {
  func.func @d0_dot_vectors_a(%arg0: memref<1xi32>, %arg1: memref<6xi32>, %arg2: memref<6xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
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
  func.func @d0_top(%arg0: memref<1xi32>, %arg1: memref<6xi32>, %arg2: memref<6xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @d0_dot_vectors_a(%arg0, %arg1, %arg2) : (memref<1xi32>, memref<6xi32>, memref<6xi32>) -> ()
    return
  }
  func.func @d1_dot_vectors_b(%arg0: memref<16xi32>, %arg1: memref<16x12xi32>, %arg2: memref<12xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c16 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c12 = arith.constant 12 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg4 = %c0_0 to %c12 step %c1_1 {
        %0 = memref.load %arg1[%arg3, %arg4] : memref<16x12xi32>
        %1 = memref.load %arg2[%arg4] : memref<12xi32>
        %2 = arith.muli %0, %1 : i32
        %3 = memref.load %arg0[%arg3] : memref<16xi32>
        %4 = arith.addi %3, %2 : i32
        memref.store %4, %arg0[%arg3] : memref<16xi32>
      }
    }
    return
  }
  func.func @d1_top(%arg0: memref<16xi32>, %arg1: memref<16x12xi32>, %arg2: memref<12xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @d1_dot_vectors_b(%arg0, %arg1, %arg2) : (memref<16xi32>, memref<16x12xi32>, memref<12xi32>) -> ()
    return
  }
  func.func @top(%a0_0: memref<1xi32>, %a0_1: memref<6xi32>, %a0_2: memref<6xi32>, %a1_0: memref<16xi32>, %a1_1: memref<16x12xi32>, %a1_2: memref<12xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @d0_top(%a0_0, %a0_1, %a0_2) : (memref<1xi32>, memref<6xi32>, memref<6xi32>) -> ()
    func.call @d1_top(%a1_0, %a1_1, %a1_2) : (memref<16xi32>, memref<16x12xi32>, memref<12xi32>) -> ()
    return
  }
}
