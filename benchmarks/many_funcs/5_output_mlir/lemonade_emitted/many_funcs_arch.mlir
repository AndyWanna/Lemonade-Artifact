module {
  func.func private @fn_43(%arg0: memref<8xi32>, %arg1: index, %arg2: memref<24x8xi32>, %arg3: index, %arg4: memref<24xi32>) {
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      scf.for %i2 = %c0 to %c8 step %c1 {
        %v3 = arith.addi %arg3, %i1 : index
        %v4 = memref.load %arg4[%v3] : memref<24xi32>
        %v5 = arith.addi %arg3, %i1 : index
        %v6 = arith.addi %arg1, %i2 : index
        %v7 = memref.load %arg2[%v5, %v6] : memref<24x8xi32>
        %v8 = arith.addi %arg1, %i2 : index
        %v9 = memref.load %arg0[%v8] : memref<8xi32>
        %v10 = arith.muli %v7, %v9 : i32
        %v11 = arith.addi %v4, %v10 : i32
        %v12 = arith.addi %arg3, %i1 : index
        memref.store %v11, %arg4[%v12] : memref<24xi32>
      }
    }
    return
  }
  func.func private @fn_43_v1(%arg0: memref<16xi32>, %arg1: index, %arg2: memref<16x16xi32>, %arg3: index, %arg4: memref<16xi32>) {
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      scf.for %i2 = %c0 to %c8 step %c1 {
        %v3 = arith.addi %arg3, %i1 : index
        %v4 = memref.load %arg4[%v3] : memref<16xi32>
        %v5 = arith.addi %arg3, %i1 : index
        %v6 = arith.addi %arg1, %i2 : index
        %v7 = memref.load %arg2[%v5, %v6] : memref<16x16xi32>
        %v8 = arith.addi %arg1, %i2 : index
        %v9 = memref.load %arg0[%v8] : memref<16xi32>
        %v10 = arith.muli %v7, %v9 : i32
        %v11 = arith.addi %v4, %v10 : i32
        %v12 = arith.addi %arg3, %i1 : index
        memref.store %v11, %arg4[%v12] : memref<16xi32>
      }
    }
    return
  }
  func.func @top_p0(%arg0: memref<24xi32>, %arg1: memref<24x8xi32>, %arg2: memref<8xi32>, %arg3: memref<16xi32>, %arg4: memref<16x16xi32>, %arg5: memref<16xi32>, %arg6: memref<8xi32>, %arg7: memref<1xi32>, %arg8: memref<8xi32>, %arg9: memref<8xi32>, %arg10: memref<8xi32>, %arg11: memref<8xi32>, %arg12: memref<1xi32>, %arg13: memref<8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %c8 = arith.constant 8 : index
    %c24 = arith.constant 24 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c24 step %c8 {
      func.call @fn_43(%arg2, %c0, %arg1, %i1, %arg0) : (memref<8xi32>, index, memref<24x8xi32>, index, memref<24xi32>) -> ()
    }
    scf.for %i2 = %c0 to %c16 step %c8 {
      scf.for %i3 = %c0 to %c16 step %c8 {
        func.call @fn_43_v1(%arg5, %i3, %arg4, %i2, %arg3) : (memref<16xi32>, index, memref<16x16xi32>, index, memref<16xi32>) -> ()
      }
    }
    scf.for %i4 = %c0 to %c8 step %c1 {
      %v5 = arith.muli %i4, %i4 : index
      %v6 = arith.index_cast %v5 : index to i32
      memref.store %v6, %arg6[%i4] : memref<8xi32>
    }
    scf.for %i7 = %c0 to %c8 step %c1 {
      %v8 = memref.load %arg7[%c0] : memref<1xi32>
      %v9 = memref.load %arg8[%i7] : memref<8xi32>
      %v10 = arith.addi %v8, %v9 : i32
      memref.store %v10, %arg7[%c0] : memref<1xi32>
    }
    scf.for %i11 = %c0 to %c8 step %c1 {
      %v12 = memref.load %arg10[%i11] : memref<8xi32>
      memref.store %v12, %arg9[%i11] : memref<8xi32>
    }
    scf.for %i13 = %c0 to %c8 step %c1 {
      memref.store %c0_i32, %arg11[%i13] : memref<8xi32>
    }
    scf.for %i14 = %c0 to %c8 step %c1 {
      %v15 = memref.load %arg12[%c0] : memref<1xi32>
      %v16 = memref.load %arg13[%i14] : memref<8xi32>
      %v17 = arith.addi %v15, %v16 : i32
      memref.store %v17, %arg12[%c0] : memref<1xi32>
    }
    return
  }
}
