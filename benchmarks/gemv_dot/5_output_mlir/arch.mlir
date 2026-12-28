module {
  func.func private @fn_16(%arg0: memref<12xi32>, %arg1: index, %arg2: memref<12xi32>, %arg3: index, %arg4: memref<16xi32>) {
    %c1 = arith.constant 1 : index
    %c6 = arith.constant 6 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c6 step %c1 {
      %v2 = memref.load %arg4[%arg3] : memref<16xi32>
      %v3 = arith.addi %arg1, %i1 : index
      %v4 = memref.load %arg2[%v3] : memref<12xi32>
      %v5 = arith.addi %arg1, %i1 : index
      %v6 = memref.load %arg0[%v5] : memref<12xi32>
      %v7 = arith.muli %v4, %v6 : i32
      %v8 = arith.addi %v2, %v7 : i32
      memref.store %v8, %arg4[%arg3] : memref<16xi32>
    }
    return
  }
  func.func private @fn_0(%arg0: memref<16xi32>, %arg1: memref<12xi32>, %arg2: memref<12xi32>) {
    %c0 = arith.constant 0 : index
    func.call @fn_16(%arg2, %c0, %arg1, %c0, %arg0) : (memref<12xi32>, index, memref<12xi32>, index, memref<16xi32>) -> ()
    return
  }
  func.func private @row_get_16x12(%arg0: memref<16x12xi32>, %i: index, %arg2: memref<12xi32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %cn = arith.constant 12 : index
    scf.for %t = %c0 to %cn step %c1 {
      %v = memref.load %arg0[%i, %t] : memref<16x12xi32>
      memref.store %v, %arg2[%t] : memref<12xi32>
    }
    return
  }
  func.func private @fn_2(%arg0: memref<16xi32>, %arg1: memref<16x12xi32>, %arg2: memref<12xi32>) {
    %sl3 = memref.alloca() : memref<12xi32>
    %c6 = arith.constant 6 : index
    %c12 = arith.constant 12 : index
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c16 step %c1 {
      scf.for %i2 = %c0 to %c12 step %c6 {
        func.call @row_get_16x12(%arg1, %i1, %sl3) : (memref<16x12xi32>, index, memref<12xi32>) -> ()
        func.call @fn_16(%arg2, %i2, %sl3, %i1, %arg0) : (memref<12xi32>, index, memref<12xi32>, index, memref<16xi32>) -> ()
      }
    }
    return
  }
  func.func @top_p0(%arg0: memref<16xi32>, %arg1: memref<12xi32>, %arg2: memref<12xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_0(%arg0, %arg1, %arg2) : (memref<16xi32>, memref<12xi32>, memref<12xi32>) -> ()
    return
  }
  func.func @top_p1(%arg0: memref<16xi32>, %arg1: memref<16x12xi32>, %arg2: memref<12xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_2(%arg0, %arg1, %arg2) : (memref<16xi32>, memref<16x12xi32>, memref<12xi32>) -> ()
    return
  }
  func.func @top(%a0_0: memref<16xi32>, %a0_1: memref<12xi32>, %a0_2: memref<12xi32>, %a1_0: memref<16xi32>, %a1_1: memref<16x12xi32>, %a1_2: memref<12xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @top_p0(%a0_0, %a0_1, %a0_2) : (memref<16xi32>, memref<12xi32>, memref<12xi32>) -> ()
    func.call @top_p1(%a1_0, %a1_1, %a1_2) : (memref<16xi32>, memref<16x12xi32>, memref<12xi32>) -> ()
    return
  }
}
