module {
  func.func private @fn_13(%arg0: memref<24x15xi32>, %arg1: index, %arg2: memref<15x24xi32>, %arg3: index, %arg4: memref<24xi32>) {
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      %v2 = memref.load %arg4[%arg3] : memref<24xi32>
      %v3 = arith.addi %arg1, %i1 : index
      %v4 = memref.load %arg2[%arg3, %v3] : memref<15x24xi32>
      %v5 = arith.addi %arg1, %i1 : index
      %v6 = memref.load %arg0[%v5, %arg3] : memref<24x15xi32>
      %v7 = arith.muli %v4, %v6 : i32
      %v8 = arith.addi %v2, %v7 : i32
      memref.store %v8, %arg4[%arg3] : memref<24xi32>
    }
    return
  }
  func.func private @fn_0(%arg0: memref<24xi32>, %arg1: memref<15x24xi32>, %arg2: memref<24x15xi32>) {
    %c24 = arith.constant 24 : index
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      scf.for %i2 = %c0 to %c24 step %c8 {
        func.call @fn_13(%arg2, %i2, %arg1, %i1, %arg0) : (memref<24x15xi32>, index, memref<15x24xi32>, index, memref<24xi32>) -> ()
      }
    }
    return
  }
  func.func private @fn_2(%arg0: memref<24xi32>, %arg1: memref<15x24xi32>, %arg2: memref<24x15xi32>) {
    %c1 = arith.constant 1 : index
    %c15 = arith.constant 15 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c15 step %c1 {
      func.call @fn_13(%arg2, %c0, %arg1, %i1, %arg0) : (memref<24x15xi32>, index, memref<15x24xi32>, index, memref<24xi32>) -> ()
    }
    return
  }
  func.func @top_p0(%arg0: memref<24xi32>, %arg1: memref<15x24xi32>, %arg2: memref<24x15xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_0(%arg0, %arg1, %arg2) : (memref<24xi32>, memref<15x24xi32>, memref<24x15xi32>) -> ()
    return
  }
  func.func @top_p1(%arg0: memref<24xi32>, %arg1: memref<15x24xi32>, %arg2: memref<24x15xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_2(%arg0, %arg1, %arg2) : (memref<24xi32>, memref<15x24xi32>, memref<24x15xi32>) -> ()
    return
  }
  func.func @top(%a0_0: memref<24xi32>, %a0_1: memref<15x24xi32>, %a0_2: memref<24x15xi32>, %a1_0: memref<24xi32>, %a1_1: memref<15x24xi32>, %a1_2: memref<24x15xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @top_p0(%a0_0, %a0_1, %a0_2) : (memref<24xi32>, memref<15x24xi32>, memref<24x15xi32>) -> ()
    func.call @top_p1(%a1_0, %a1_1, %a1_2) : (memref<24xi32>, memref<15x24xi32>, memref<24x15xi32>) -> ()
    return
  }
}
