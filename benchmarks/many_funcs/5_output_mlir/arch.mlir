module {
  func.func private @fn_43(%arg0: memref<16xi32>, %arg1: index, %arg2: memref<24x16xi32>, %arg3: index, %arg4: memref<24xi32>) {
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      scf.for %i2 = %c0 to %c8 step %c1 {
        %v3 = arith.addi %arg3, %i1 : index
        %v4 = memref.load %arg4[%v3] : memref<24xi32>
        %v5 = arith.addi %arg3, %i1 : index
        %v6 = arith.addi %arg1, %i2 : index
        %v7 = memref.load %arg2[%v5, %v6] : memref<24x16xi32>
        %v8 = arith.addi %arg1, %i2 : index
        %v9 = memref.load %arg0[%v8] : memref<16xi32>
        %v10 = arith.muli %v7, %v9 : i32
        %v11 = arith.addi %v4, %v10 : i32
        %v12 = arith.addi %arg3, %i1 : index
        memref.store %v11, %arg4[%v12] : memref<24xi32>
      }
    }
    return
  }
  func.func private @fn_0(%arg0: memref<24xi32>, %arg1: memref<24x16xi32>, %arg2: memref<16xi32>) {
    %c8 = arith.constant 8 : index
    %c24 = arith.constant 24 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c24 step %c8 {
      func.call @fn_43(%arg2, %c0, %arg1, %i1, %arg0) : (memref<16xi32>, index, memref<24x16xi32>, index, memref<24xi32>) -> ()
    }
    return
  }
  func.func private @fn_1(%arg0: memref<24xi32>, %arg1: memref<24x16xi32>, %arg2: memref<16xi32>) {
    %c8 = arith.constant 8 : index
    %c16 = arith.constant 16 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c16 step %c8 {
      scf.for %i2 = %c0 to %c16 step %c8 {
        func.call @fn_43(%arg2, %i2, %arg1, %i1, %arg0) : (memref<16xi32>, index, memref<24x16xi32>, index, memref<24xi32>) -> ()
      }
    }
    return
  }
  func.func private @fn_2(%arg0: memref<8xi32>) {
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      %v2 = arith.muli %i1, %i1 : index
      %v3 = arith.index_cast %v2 : index to i32
      memref.store %v3, %arg0[%i1] : memref<8xi32>
    }
    return
  }
  func.func private @fn_3(%arg0: memref<1xi32>, %arg1: memref<8xi32>) {
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      %v2 = memref.load %arg0[%c0] : memref<1xi32>
      %v3 = memref.load %arg1[%i1] : memref<8xi32>
      %v4 = arith.addi %v2, %v3 : i32
      memref.store %v4, %arg0[%c0] : memref<1xi32>
    }
    return
  }
  func.func private @fn_4(%arg0: memref<8xi32>, %arg1: memref<8xi32>) {
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      %v2 = memref.load %arg1[%i1] : memref<8xi32>
      memref.store %v2, %arg0[%i1] : memref<8xi32>
    }
    return
  }
  func.func private @fn_5(%arg0: memref<8xi32>) {
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      memref.store %c0_i32, %arg0[%i1] : memref<8xi32>
    }
    return
  }
  func.func private @fn_6(%arg0: memref<1xi32>, %arg1: memref<8xi32>) {
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      %v2 = memref.load %arg0[%c0] : memref<1xi32>
      %v3 = memref.load %arg1[%i1] : memref<8xi32>
      %v4 = arith.addi %v2, %v3 : i32
      memref.store %v4, %arg0[%c0] : memref<1xi32>
    }
    return
  }
  func.func @top(%arg0: memref<24xi32>, %arg1: memref<24x16xi32>, %arg2: memref<16xi32>, %arg3: memref<24xi32>, %arg4: memref<24x16xi32>, %arg5: memref<16xi32>, %arg6: memref<8xi32>, %arg7: memref<1xi32>, %arg8: memref<8xi32>, %arg9: memref<8xi32>, %arg10: memref<8xi32>, %arg11: memref<8xi32>, %arg12: memref<1xi32>, %arg13: memref<8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_0(%arg0, %arg1, %arg2) : (memref<24xi32>, memref<24x16xi32>, memref<16xi32>) -> ()
    func.call @fn_1(%arg3, %arg4, %arg5) : (memref<24xi32>, memref<24x16xi32>, memref<16xi32>) -> ()
    func.call @fn_2(%arg6) : (memref<8xi32>) -> ()
    func.call @fn_3(%arg7, %arg8) : (memref<1xi32>, memref<8xi32>) -> ()
    func.call @fn_4(%arg9, %arg10) : (memref<8xi32>, memref<8xi32>) -> ()
    func.call @fn_5(%arg11) : (memref<8xi32>) -> ()
    func.call @fn_6(%arg12, %arg13) : (memref<1xi32>, memref<8xi32>) -> ()
    return
  }
}
