module {
  func.func private @fn_0(%arg0: memref<16x2048xi32>, %arg1: memref<16x2048xi32>) {
    %c0 = arith.constant 0 : index
    %v1 = memref.load %arg0[%c0, %c0] : memref<16x2048xi32>
    memref.store %v1, %arg1[%c0, %c0] : memref<16x2048xi32>
    return
  }
  func.func private @fn_53(%arg0: memref<16x2048xi32>, %arg1: memref<512x2048xi32>, %arg2: memref<16x512xi32>, %arg3: memref<16x2048xi32>) {
    %c512 = arith.constant 512 : index
    %c2048 = arith.constant 2048 : index
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c16 step %c1 {
      scf.for %i2 = %c0 to %c2048 step %c1 {
        scf.for %i3 = %c0 to %c512 step %c1 {
          %v4 = memref.load %arg3[%i1, %i2] : memref<16x2048xi32>
          %v5 = memref.load %arg2[%i1, %i3] : memref<16x512xi32>
          %v6 = memref.load %arg1[%i3, %i2] : memref<512x2048xi32>
          %v7 = arith.muli %v5, %v6 : i32
          %v8 = arith.addi %v4, %v7 : i32
          memref.store %v8, %arg3[%i1, %i2] : memref<16x2048xi32>
        }
      }
    }
    func.call @fn_0(%arg3, %arg0) : (memref<16x2048xi32>, memref<16x2048xi32>) -> ()
    return
  }
  func.func private @fn_1(%arg0: memref<16x2048xi32>, %arg1: memref<16x2048xi32>) {
    %c1 = arith.constant 1 : index
    %c0 = arith.constant 0 : index
    %v1 = memref.load %arg0[%c0, %c1] : memref<16x2048xi32>
    memref.store %v1, %arg1[%c0, %c1] : memref<16x2048xi32>
    return
  }
  func.func private @fn_3(%arg0: memref<16x512xi32>, %arg1: memref<512x2048xi32>, %arg2: memref<16x2048xi32>, %arg3: memref<16x2048xi32>, %arg4: memref<16x2048xi32>) {
    func.call @fn_53(%arg3, %arg1, %arg0, %arg2) : (memref<16x2048xi32>, memref<512x2048xi32>, memref<16x512xi32>, memref<16x2048xi32>) -> ()
    func.call @fn_1(%arg3, %arg4) : (memref<16x2048xi32>, memref<16x2048xi32>) -> ()
    return
  }
  func.func private @fn_2(%arg0: memref<16x2048xi32>, %arg1: memref<16x2048xi32>) {
    %c2 = arith.constant 2 : index
    %c0 = arith.constant 0 : index
    %v1 = memref.load %arg0[%c0, %c2] : memref<16x2048xi32>
    memref.store %v1, %arg1[%c0, %c2] : memref<16x2048xi32>
    return
  }
  func.func private @fn_4(%arg0: memref<16x512xi32>, %arg1: memref<512x2048xi32>, %arg2: memref<16x2048xi32>, %arg3: memref<16x2048xi32>, %arg4: memref<16x2048xi32>) {
    func.call @fn_53(%arg3, %arg1, %arg0, %arg2) : (memref<16x2048xi32>, memref<512x2048xi32>, memref<16x512xi32>, memref<16x2048xi32>) -> ()
    func.call @fn_2(%arg3, %arg4) : (memref<16x2048xi32>, memref<16x2048xi32>) -> ()
    return
  }
  func.func @top(%arg0: memref<16x512xi32>, %arg1: memref<512x2048xi32>, %arg2: memref<16x2048xi32>, %arg3: memref<16x2048xi32>, %arg4: memref<16x2048xi32>, %arg5: memref<16x512xi32>, %arg6: memref<512x2048xi32>, %arg7: memref<16x2048xi32>, %arg8: memref<16x2048xi32>, %arg9: memref<16x2048xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_3(%arg0, %arg1, %arg2, %arg3, %arg4) : (memref<16x512xi32>, memref<512x2048xi32>, memref<16x2048xi32>, memref<16x2048xi32>, memref<16x2048xi32>) -> ()
    func.call @fn_4(%arg5, %arg6, %arg7, %arg8, %arg9) : (memref<16x512xi32>, memref<512x2048xi32>, memref<16x2048xi32>, memref<16x2048xi32>, memref<16x2048xi32>) -> ()
    return
  }
}
