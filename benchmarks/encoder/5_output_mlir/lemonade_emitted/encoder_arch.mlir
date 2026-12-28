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
  func.func private @fn_2958_v1(%arg0: memref<32x8xi32>, %arg1: index, %arg2: memref<32x32xi32>, %arg3: index, %arg4: index, %arg5: memref<32x8xi32>) {
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      scf.for %i2 = %c0 to %c8 step %c1 {
        scf.for %i3 = %c0 to %c8 step %c1 {
          %v4 = arith.addi %arg4, %i1 : index
          %v5 = arith.addi %arg3, %i2 : index
          %v6 = memref.load %arg5[%v4, %v5] : memref<32x8xi32>
          %v7 = arith.addi %arg4, %i1 : index
          %v8 = arith.addi %arg1, %i3 : index
          %v9 = memref.load %arg2[%v7, %v8] : memref<32x32xi32>
          %v10 = arith.addi %arg1, %i3 : index
          %v11 = arith.addi %arg3, %i2 : index
          %v12 = memref.load %arg0[%v10, %v11] : memref<32x8xi32>
          %v13 = arith.muli %v9, %v12 : i32
          %v14 = arith.addi %v6, %v13 : i32
          %v15 = arith.addi %arg4, %i1 : index
          %v16 = arith.addi %arg3, %i2 : index
          memref.store %v14, %arg5[%v15, %v16] : memref<32x8xi32>
        }
      }
    }
    return
  }
  func.func private @fn_2958_v2(%arg0: memref<8x8xi32>, %arg1: index, %arg2: memref<8x8xi32>, %arg3: index, %arg4: index, %arg5: memref<8x8xi32>) {
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      scf.for %i2 = %c0 to %c8 step %c1 {
        scf.for %i3 = %c0 to %c8 step %c1 {
          %v4 = arith.addi %arg4, %i1 : index
          %v5 = arith.addi %arg3, %i2 : index
          %v6 = memref.load %arg5[%v4, %v5] : memref<8x8xi32>
          %v7 = arith.addi %arg4, %i1 : index
          %v8 = arith.addi %arg1, %i3 : index
          %v9 = memref.load %arg2[%v7, %v8] : memref<8x8xi32>
          %v10 = arith.addi %arg1, %i3 : index
          %v11 = arith.addi %arg3, %i2 : index
          %v12 = memref.load %arg0[%v10, %v11] : memref<8x8xi32>
          %v13 = arith.muli %v9, %v12 : i32
          %v14 = arith.addi %v6, %v13 : i32
          %v15 = arith.addi %arg4, %i1 : index
          %v16 = arith.addi %arg3, %i2 : index
          memref.store %v14, %arg5[%v15, %v16] : memref<8x8xi32>
        }
      }
    }
    return
  }
  func.func @top_p0(%arg0: memref<32x32xi32>, %arg1: memref<32x32xi32>, %arg2: memref<32x8xi32>, %arg3: memref<32x32xi32>, %arg4: memref<32x8xi32>, %arg5: memref<32x32xi32>, %arg6: memref<32x32xi32>, %arg7: memref<32x8xi32>, %arg8: memref<32x32xi32>, %arg9: memref<32x8xi32>, %arg10: memref<8x8xi32>, %arg11: memref<8x8xi32>, %arg12: memref<8x8xi32>, %arg13: memref<8x8xi32>, %arg14: memref<8x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c8_i32 = arith.constant 8 : i32
    %c16_i32 = arith.constant 16 : i32
    %c16 = arith.constant 16 : index
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c32_i32 = arith.constant 32 : i32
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
    %v4 = memref.load %arg3[%c0, %c0] : memref<32x32xi32>
    %v5 = arith.addi %v4, %c32_i32 : i32
    memref.store %v5, %arg3[%c0, %c0] : memref<32x32xi32>
    scf.for %i6 = %c0 to %c32 step %c8 {
      scf.for %i7 = %c0 to %c32 step %c8 {
        func.call @fn_2958_v1(%arg2, %i7, %arg3, %c0, %i6, %arg4) : (memref<32x8xi32>, index, memref<32x32xi32>, index, index, memref<32x8xi32>) -> ()
      }
    }
    scf.for %i8 = %c0 to %c32 step %c1 {
      scf.for %i9 = %c0 to %c8 step %c1 {
        %v10 = memref.load %arg4[%i8, %i9] : memref<32x8xi32>
        %v11 = arith.cmpi sgt, %v10, %c0_i32 : i32
        %v12 = memref.load %arg4[%i8, %i9] : memref<32x8xi32>
        %v13 = arith.select %v11, %v12, %c0_i32 : i32
        memref.store %v13, %arg4[%i8, %i9] : memref<32x8xi32>
      }
    }
    scf.for %i14 = %c0 to %c16 step %c8 {
      scf.for %i15 = %c0 to %c16 step %c8 {
        scf.for %i16 = %c0 to %c16 step %c8 {
          func.call @fn_2958(%arg6, %i16, %arg5, %i15, %i14, %arg8) : (memref<32x32xi32>, index, memref<32x32xi32>, index, index, memref<32x32xi32>) -> ()
        }
      }
    }
    %v17 = memref.load %arg8[%c0, %c0] : memref<32x32xi32>
    %v18 = arith.addi %v17, %c16_i32 : i32
    memref.store %v18, %arg8[%c0, %c0] : memref<32x32xi32>
    scf.for %i19 = %c0 to %c16 step %c8 {
      scf.for %i20 = %c0 to %c16 step %c8 {
        func.call @fn_2958_v1(%arg7, %i20, %arg8, %c0, %i19, %arg9) : (memref<32x8xi32>, index, memref<32x32xi32>, index, index, memref<32x8xi32>) -> ()
      }
    }
    scf.for %i21 = %c0 to %c16 step %c1 {
      scf.for %i22 = %c0 to %c8 step %c1 {
        %v23 = memref.load %arg9[%i21, %i22] : memref<32x8xi32>
        %v24 = arith.cmpi sgt, %v23, %c0_i32 : i32
        %v25 = memref.load %arg9[%i21, %i22] : memref<32x8xi32>
        %v26 = arith.select %v24, %v25, %c0_i32 : i32
        memref.store %v26, %arg9[%i21, %i22] : memref<32x8xi32>
      }
    }
    func.call @fn_2958_v2(%arg11, %c0, %arg10, %c0, %c0, %arg13) : (memref<8x8xi32>, index, memref<8x8xi32>, index, index, memref<8x8xi32>) -> ()
    %v27 = memref.load %arg13[%c0, %c0] : memref<8x8xi32>
    %v28 = arith.addi %v27, %c8_i32 : i32
    memref.store %v28, %arg13[%c0, %c0] : memref<8x8xi32>
    func.call @fn_2958_v2(%arg12, %c0, %arg13, %c0, %c0, %arg14) : (memref<8x8xi32>, index, memref<8x8xi32>, index, index, memref<8x8xi32>) -> ()
    scf.for %i29 = %c0 to %c8 step %c1 {
      scf.for %i30 = %c0 to %c8 step %c1 {
        %v31 = memref.load %arg14[%i29, %i30] : memref<8x8xi32>
        %v32 = arith.cmpi sgt, %v31, %c0_i32 : i32
        %v33 = memref.load %arg14[%i29, %i30] : memref<8x8xi32>
        %v34 = arith.select %v32, %v33, %c0_i32 : i32
        memref.store %v34, %arg14[%i29, %i30] : memref<8x8xi32>
      }
    }
    return
  }
}
