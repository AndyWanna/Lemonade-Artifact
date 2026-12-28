module {
  func.func private @fn_2958(%arg0: memref<32x32xi32>, %arg1: index, %arg2: memref<32x32xi32>, %arg3: index, %arg4: index, %arg5: memref<32x32xi32>) {
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      scf.for %i2 = %c0 to %c8 step %c1 {
        scf.for %i3 = %c0 to %c8 step %c1 {
          %v4 = arith.addi %arg4, %i1 : index
          %v5 = arith.addi %arg3, %i2 : index
          %v6 = memref.load %arg5[%v4, %v5] : memref<32x32xi32>
          %v7 = arith.addi %arg4, %i1 : index
          %v8 = arith.addi %arg1, %i3 : index
          %v9 = memref.load %arg2[%v7, %v8] : memref<32x32xi32>
          %v10 = arith.addi %arg1, %i3 : index
          %v11 = arith.addi %arg3, %i2 : index
          %v12 = memref.load %arg0[%v10, %v11] : memref<32x32xi32>
          %v13 = arith.muli %v9, %v12 : i32
          %v14 = arith.addi %v6, %v13 : i32
          %v15 = arith.addi %arg4, %i1 : index
          %v16 = arith.addi %arg3, %i2 : index
          memref.store %v14, %arg5[%v15, %v16] : memref<32x32xi32>
        }
      }
    }
    return
  }
  func.func private @fn_0(%arg0: memref<32x32xi32>, %arg1: index) {
    %c0 = arith.constant 0 : index
    %v1 = memref.load %arg0[%c0, %c0] : memref<32x32xi32>
    %v2 = arith.index_cast %arg1 : index to i32
    %v3 = arith.addi %v1, %v2 : i32
    memref.store %v3, %arg0[%c0, %c0] : memref<32x32xi32>
    return
  }
  func.func private @fn_3(%arg0: memref<32x32xi32>, %arg1: memref<32x32xi32>, %arg2: memref<32x32xi32>, %arg3: memref<32x32xi32>, %arg4: memref<32x32xi32>) {
    %c8 = arith.constant 8 : index
    %c32 = arith.constant 32 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c32 step %c8 {
      scf.for %i2 = %c0 to %c32 step %c8 {
        scf.for %i3 = %c0 to %c32 step %c8 {
          func.call @fn_2958(%arg1, %i3, %arg0, %i2, %i1, %arg3) : (memref<32x32xi32>, index, memref<32x32xi32>, index, index, memref<32x32xi32>) -> ()
        }
      }
    }
    func.call @fn_0(%arg3, %c32) : (memref<32x32xi32>, index) -> ()
    scf.for %i4 = %c0 to %c32 step %c8 {
      scf.for %i5 = %c0 to %c32 step %c8 {
        func.call @fn_2958(%arg2, %i5, %arg3, %c0, %i4, %arg4) : (memref<32x32xi32>, index, memref<32x32xi32>, index, index, memref<32x32xi32>) -> ()
      }
    }
    return
  }
  func.func private @fn_6(%arg0: memref<32x32xi32>, %arg1: memref<32x32xi32>) {
    %c0_i32 = arith.constant 0 : i32
    %c8 = arith.constant 8 : index
    %c1 = arith.constant 1 : index
    %c32 = arith.constant 32 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c32 step %c1 {
      scf.for %i2 = %c0 to %c8 step %c1 {
        %v3 = memref.load %arg0[%i1, %i2] : memref<32x32xi32>
        %v4 = arith.cmpi sgt, %v3, %c0_i32 : i32
        %v5 = memref.load %arg0[%i1, %i2] : memref<32x32xi32>
        %v6 = arith.select %v4, %v5, %c0_i32 : i32
        memref.store %v6, %arg1[%i1, %i2] : memref<32x32xi32>
      }
    }
    return
  }
  func.func private @fn_1(%arg0: memref<32x32xi32>, %arg1: index) {
    %c0 = arith.constant 0 : index
    %v1 = memref.load %arg0[%c0, %c0] : memref<32x32xi32>
    %v2 = arith.index_cast %arg1 : index to i32
    %v3 = arith.addi %v1, %v2 : i32
    memref.store %v3, %arg0[%c0, %c0] : memref<32x32xi32>
    return
  }
  func.func private @fn_4(%arg0: memref<32x32xi32>, %arg1: memref<32x32xi32>, %arg2: memref<32x32xi32>, %arg3: memref<32x32xi32>, %arg4: memref<32x32xi32>) {
    %c8 = arith.constant 8 : index
    %c16 = arith.constant 16 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c16 step %c8 {
      scf.for %i2 = %c0 to %c16 step %c8 {
        scf.for %i3 = %c0 to %c16 step %c8 {
          func.call @fn_2958(%arg1, %i3, %arg0, %i2, %i1, %arg3) : (memref<32x32xi32>, index, memref<32x32xi32>, index, index, memref<32x32xi32>) -> ()
        }
      }
    }
    func.call @fn_1(%arg3, %c16) : (memref<32x32xi32>, index) -> ()
    scf.for %i4 = %c0 to %c16 step %c8 {
      scf.for %i5 = %c0 to %c16 step %c8 {
        func.call @fn_2958(%arg2, %i5, %arg3, %c0, %i4, %arg4) : (memref<32x32xi32>, index, memref<32x32xi32>, index, index, memref<32x32xi32>) -> ()
      }
    }
    return
  }
  func.func private @fn_7(%arg0: memref<32x32xi32>, %arg1: memref<32x32xi32>) {
    %c0_i32 = arith.constant 0 : i32
    %c8 = arith.constant 8 : index
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c16 step %c1 {
      scf.for %i2 = %c0 to %c8 step %c1 {
        %v3 = memref.load %arg0[%i1, %i2] : memref<32x32xi32>
        %v4 = arith.cmpi sgt, %v3, %c0_i32 : i32
        %v5 = memref.load %arg0[%i1, %i2] : memref<32x32xi32>
        %v6 = arith.select %v4, %v5, %c0_i32 : i32
        memref.store %v6, %arg1[%i1, %i2] : memref<32x32xi32>
      }
    }
    return
  }
  func.func private @fn_2(%arg0: memref<32x32xi32>, %arg1: index) {
    %c0 = arith.constant 0 : index
    %v1 = memref.load %arg0[%c0, %c0] : memref<32x32xi32>
    %v2 = arith.index_cast %arg1 : index to i32
    %v3 = arith.addi %v1, %v2 : i32
    memref.store %v3, %arg0[%c0, %c0] : memref<32x32xi32>
    return
  }
  func.func private @fn_5(%arg0: memref<32x32xi32>, %arg1: memref<32x32xi32>, %arg2: memref<32x32xi32>, %arg3: memref<32x32xi32>, %arg4: memref<32x32xi32>) {
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    func.call @fn_2958(%arg1, %c0, %arg0, %c0, %c0, %arg3) : (memref<32x32xi32>, index, memref<32x32xi32>, index, index, memref<32x32xi32>) -> ()
    func.call @fn_2(%arg3, %c8) : (memref<32x32xi32>, index) -> ()
    func.call @fn_2958(%arg2, %c0, %arg3, %c0, %c0, %arg4) : (memref<32x32xi32>, index, memref<32x32xi32>, index, index, memref<32x32xi32>) -> ()
    return
  }
  func.func private @fn_8(%arg0: memref<32x32xi32>, %arg1: memref<32x32xi32>) {
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      scf.for %i2 = %c0 to %c8 step %c1 {
        %v3 = memref.load %arg0[%i1, %i2] : memref<32x32xi32>
        %v4 = arith.cmpi sgt, %v3, %c0_i32 : i32
        %v5 = memref.load %arg0[%i1, %i2] : memref<32x32xi32>
        %v6 = arith.select %v4, %v5, %c0_i32 : i32
        memref.store %v6, %arg1[%i1, %i2] : memref<32x32xi32>
      }
    }
    return
  }
  func.func @top(%arg0: memref<32x32xi32>, %arg1: memref<32x32xi32>, %arg2: memref<32x32xi32>, %arg3: memref<32x32xi32>, %arg4: memref<32x32xi32>, %arg5: memref<32x32xi32>, %arg6: memref<32x32xi32>, %arg7: memref<32x32xi32>, %arg8: memref<32x32xi32>, %arg9: memref<32x32xi32>, %arg10: memref<32x32xi32>, %arg11: memref<32x32xi32>, %arg12: memref<32x32xi32>, %arg13: memref<32x32xi32>, %arg14: memref<32x32xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_3(%arg0, %arg1, %arg2, %arg3, %arg4) : (memref<32x32xi32>, memref<32x32xi32>, memref<32x32xi32>, memref<32x32xi32>, memref<32x32xi32>) -> ()
    func.call @fn_6(%arg4, %arg4) : (memref<32x32xi32>, memref<32x32xi32>) -> ()
    func.call @fn_4(%arg5, %arg6, %arg7, %arg8, %arg9) : (memref<32x32xi32>, memref<32x32xi32>, memref<32x32xi32>, memref<32x32xi32>, memref<32x32xi32>) -> ()
    func.call @fn_7(%arg9, %arg9) : (memref<32x32xi32>, memref<32x32xi32>) -> ()
    func.call @fn_5(%arg10, %arg11, %arg12, %arg13, %arg14) : (memref<32x32xi32>, memref<32x32xi32>, memref<32x32xi32>, memref<32x32xi32>, memref<32x32xi32>) -> ()
    func.call @fn_8(%arg14, %arg14) : (memref<32x32xi32>, memref<32x32xi32>) -> ()
    return
  }
}
