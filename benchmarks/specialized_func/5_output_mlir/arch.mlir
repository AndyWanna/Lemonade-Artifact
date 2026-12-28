module {
  func.func private @fn_0(%arg0: memref<1xi32>, %arg1: memref<16x16xi32>, %arg2: memref<16xi32>) {
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c16 step %c1 {
      scf.for %i2 = %c0 to %c16 step %c1 {
        %v3 = memref.load %arg0[%c0] : memref<1xi32>
        %v4 = memref.load %arg1[%i1, %i2] : memref<16x16xi32>
        %v5 = memref.load %arg2[%i1] : memref<16xi32>
        %v6 = memref.load %arg2[%i2] : memref<16xi32>
        %v7 = arith.muli %v5, %v6 : i32
        %v8 = arith.muli %v4, %v7 : i32
        %v9 = arith.addi %v3, %v8 : i32
        memref.store %v9, %arg0[%c0] : memref<1xi32>
      }
    }
    return
  }
  func.func private @fn_45(%arg0: memref<128xi32>, %arg1: memref<128xi32>, %arg2: memref<1xi32>) {
    %c1 = arith.constant 1 : index
    %c128 = arith.constant 128 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c128 step %c1 {
      %v2 = memref.load %arg2[%c0] : memref<1xi32>
      %v3 = memref.load %arg1[%i1] : memref<128xi32>
      %v4 = memref.load %arg0[%i1] : memref<128xi32>
      %v5 = arith.muli %v3, %v4 : i32
      %v6 = arith.index_cast %i1 : index to i32
      %v7 = arith.muli %v6, %v5 : i32
      %v8 = arith.addi %v2, %v7 : i32
      memref.store %v8, %arg2[%c0] : memref<1xi32>
    }
    return
  }
  func.func private @fn_1(%arg0: memref<1xi32>, %arg1: memref<128xi32>, %arg2: memref<128xi32>) {
    func.call @fn_45(%arg2, %arg1, %arg0) : (memref<128xi32>, memref<128xi32>, memref<1xi32>) -> ()
    return
  }
  func.func private @fn_2(%arg0: memref<1xi32>, %arg1: memref<128xi32>, %arg2: memref<128xi32>) {
    func.call @fn_45(%arg2, %arg1, %arg0) : (memref<128xi32>, memref<128xi32>, memref<1xi32>) -> ()
    return
  }
  func.func @top(%arg0: memref<1xi32>, %arg1: memref<16x16xi32>, %arg2: memref<16xi32>, %arg3: memref<1xi32>, %arg4: memref<128xi32>, %arg5: memref<128xi32>, %arg6: memref<1xi32>, %arg7: memref<128xi32>, %arg8: memref<128xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_0(%arg0, %arg1, %arg2) : (memref<1xi32>, memref<16x16xi32>, memref<16xi32>) -> ()
    func.call @fn_1(%arg3, %arg4, %arg5) : (memref<1xi32>, memref<128xi32>, memref<128xi32>) -> ()
    func.call @fn_2(%arg6, %arg7, %arg8) : (memref<1xi32>, memref<128xi32>, memref<128xi32>) -> ()
    return
  }
}
