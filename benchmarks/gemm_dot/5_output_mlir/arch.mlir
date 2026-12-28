module {
  func.func private @col_get_24x8(%arg0: memref<24x8xi32>, %i: index, %arg2: memref<24xi32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %cn = arith.constant 24 : index
    scf.for %t = %c0 to %cn step %c1 {
      %v = memref.load %arg0[%t, %i] : memref<24x8xi32>
      memref.store %v, %arg2[%t] : memref<24xi32>
    }
    return
  }
  func.func private @row_get_32x24(%arg0: memref<32x24xi32>, %i: index, %arg2: memref<24xi32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %cn = arith.constant 24 : index
    scf.for %t = %c0 to %cn step %c1 {
      %v = memref.load %arg0[%i, %t] : memref<32x24xi32>
      memref.store %v, %arg2[%t] : memref<24xi32>
    }
    return
  }
  func.func private @row_get_32x8(%arg0: memref<32x8xi32>, %i: index, %arg2: memref<8xi32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %cn = arith.constant 8 : index
    scf.for %t = %c0 to %cn step %c1 {
      %v = memref.load %arg0[%i, %t] : memref<32x8xi32>
      memref.store %v, %arg2[%t] : memref<8xi32>
    }
    return
  }
  func.func private @row_put_32x8(%arg0: memref<8xi32>, %i: index, %arg2: memref<32x8xi32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %cn = arith.constant 8 : index
    scf.for %t = %c0 to %cn step %c1 {
      %v = memref.load %arg0[%t] : memref<8xi32>
      memref.store %v, %arg2[%i, %t] : memref<32x8xi32>
    }
    return
  }
  func.func private @fn_74(%arg0: memref<24xi32>, %arg1: index, %arg2: memref<24xi32>, %arg3: index, %arg4: memref<8xi32>) {
    %c1 = arith.constant 1 : index
    %c6 = arith.constant 6 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c6 step %c1 {
      %v2 = memref.load %arg4[%arg3] : memref<8xi32>
      %v3 = arith.addi %arg1, %i1 : index
      %v4 = memref.load %arg2[%v3] : memref<24xi32>
      %v5 = arith.addi %arg1, %i1 : index
      %v6 = memref.load %arg0[%v5] : memref<24xi32>
      %v7 = arith.muli %v4, %v6 : i32
      %v8 = arith.addi %v2, %v7 : i32
      memref.store %v8, %arg4[%arg3] : memref<8xi32>
    }
    return
  }
  func.func private @fn_0(%arg0: memref<32x8xi32>, %arg1: memref<32x24xi32>, %arg2: memref<24x8xi32>) {
    %sl6 = memref.alloca() : memref<8xi32>
    %sl5 = memref.alloca() : memref<24xi32>
    %sl4 = memref.alloca() : memref<24xi32>
    %c6 = arith.constant 6 : index
    %c24 = arith.constant 24 : index
    %c8 = arith.constant 8 : index
    %c1 = arith.constant 1 : index
    %c32 = arith.constant 32 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c32 step %c1 {
      scf.for %i2 = %c0 to %c8 step %c1 {
        scf.for %i3 = %c0 to %c24 step %c6 {
          func.call @col_get_24x8(%arg2, %i2, %sl4) : (memref<24x8xi32>, index, memref<24xi32>) -> ()
          func.call @row_get_32x24(%arg1, %i1, %sl5) : (memref<32x24xi32>, index, memref<24xi32>) -> ()
          func.call @row_get_32x8(%arg0, %i1, %sl6) : (memref<32x8xi32>, index, memref<8xi32>) -> ()
          func.call @fn_74(%sl4, %i3, %sl5, %i2, %sl6) : (memref<24xi32>, index, memref<24xi32>, index, memref<8xi32>) -> ()
          func.call @row_put_32x8(%sl6, %i1, %arg0) : (memref<8xi32>, index, memref<32x8xi32>) -> ()
        }
      }
    }
    return
  }
  func.func private @fn_2(%arg0: memref<8xi32>, %arg1: memref<24xi32>, %arg2: memref<24xi32>) {
    %c0 = arith.constant 0 : index
    func.call @fn_74(%arg2, %c0, %arg1, %c0, %arg0) : (memref<24xi32>, index, memref<24xi32>, index, memref<8xi32>) -> ()
    return
  }
  func.func @top_p0(%arg0: memref<32x8xi32>, %arg1: memref<32x24xi32>, %arg2: memref<24x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_0(%arg0, %arg1, %arg2) : (memref<32x8xi32>, memref<32x24xi32>, memref<24x8xi32>) -> ()
    return
  }
  func.func @top_p1(%arg0: memref<8xi32>, %arg1: memref<24xi32>, %arg2: memref<24xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_2(%arg0, %arg1, %arg2) : (memref<8xi32>, memref<24xi32>, memref<24xi32>) -> ()
    return
  }
  func.func @top(%a0_0: memref<32x8xi32>, %a0_1: memref<32x24xi32>, %a0_2: memref<24x8xi32>, %a1_0: memref<8xi32>, %a1_1: memref<24xi32>, %a1_2: memref<24xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @top_p0(%a0_0, %a0_1, %a0_2) : (memref<32x8xi32>, memref<32x24xi32>, memref<24x8xi32>) -> ()
    func.call @top_p1(%a1_0, %a1_1, %a1_2) : (memref<8xi32>, memref<24xi32>, memref<24xi32>) -> ()
    return
  }
}
