module {
  func.func private @fn_0(%arg0: memref<16x2048xi32>, %arg1: memref<16x2048xi32>) {
    %c1_i32 = arith.constant 1 : i32
    %c2048_i32 = arith.constant 2048 : i32
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    scf.for %arg2 = %c0 to %c16 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c2048 = arith.constant 2048 : index
      %c1_1 = arith.constant 1 : index
      %0 = scf.for %arg3 = %c0_0 to %c2048 step %c1_1 iter_args(%arg4 = %c0_i32) -> (i32) {
        %5 = memref.load %arg0[%arg2, %arg3] : memref<16x2048xi32>
        %6 = arith.addi %arg4, %5 : i32
        scf.yield %6 : i32
      }
      %1 = arith.divsi %0, %c2048_i32 : i32
      %c0_2 = arith.constant 0 : index
      %c2048_3 = arith.constant 2048 : index
      %c1_4 = arith.constant 1 : index
      %2 = scf.for %arg3 = %c0_2 to %c2048_3 step %c1_4 iter_args(%arg4 = %c0_i32) -> (i32) {
        %5 = memref.load %arg0[%arg2, %arg3] : memref<16x2048xi32>
        %6 = arith.subi %5, %1 : i32
        %7 = arith.muli %6, %6 : i32
        %8 = arith.addi %arg4, %7 : i32
        scf.yield %8 : i32
      }
      %3 = arith.divsi %2, %c2048_i32 : i32
      %4 = arith.addi %3, %c1_i32 : i32
      %c0_5 = arith.constant 0 : index
      %c2048_6 = arith.constant 2048 : index
      %c1_7 = arith.constant 1 : index
      scf.for %arg3 = %c0_5 to %c2048_6 step %c1_7 {
        %5 = memref.load %arg0[%arg2, %arg3] : memref<16x2048xi32>
        %6 = arith.subi %5, %1 : i32
        %7 = arith.divsi %6, %4 : i32
        memref.store %7, %arg1[%arg2, %arg3] : memref<16x2048xi32>
      }
    }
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
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    scf.for %arg2 = %c0 to %c16 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c2048 = arith.constant 2048 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg3 = %c0_0 to %c2048 step %c1_1 {
        %0 = memref.load %arg0[%arg2, %arg3] : memref<16x2048xi32>
        %1 = arith.cmpi sgt, %0, %c0_i32 : i32
        %2 = arith.select %1, %0, %c0_i32 : i32
        memref.store %2, %arg1[%arg2, %arg3] : memref<16x2048xi32>
      }
    }
    return
  }
  func.func private @fn_3(%arg0: memref<16x512xi32>, %arg1: memref<512x2048xi32>, %arg2: memref<16x2048xi32>, %arg3: memref<16x2048xi32>, %arg4: memref<16x2048xi32>) {
    func.call @fn_53(%arg3, %arg1, %arg0, %arg2) : (memref<16x2048xi32>, memref<512x2048xi32>, memref<16x512xi32>, memref<16x2048xi32>) -> ()
    func.call @fn_1(%arg3, %arg4) : (memref<16x2048xi32>, memref<16x2048xi32>) -> ()
    return
  }
  func.func private @fn_2(%arg0: memref<16x2048xi32>, %arg1: memref<16x2048xi32>) {
    %false = arith.constant false
    %c256_i32 = arith.constant 256 : i32
    %c32_i32 = arith.constant 32 : i32
    %c128_i32 = arith.constant 128 : i32
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    scf.for %arg2 = %c0 to %c16 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c2048 = arith.constant 2048 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg3 = %c0_0 to %c2048 step %c1_1 {
        %0 = memref.load %arg0[%arg2, %arg3] : memref<16x2048xi32>
        %1 = arith.muli %0, %c32_i32 : i32
        %2 = arith.addi %1, %c128_i32 : i32
        %3 = arith.cmpi slt, %2, %c0_i32 : i32
        %4 = arith.select %3, %c0_i32, %2 : i32
        %5 = scf.if %3 -> (i1) {
          scf.yield %false : i1
        } else {
          %7 = arith.cmpi sgt, %2, %c256_i32 : i32
          scf.yield %7 : i1
        }
        %6 = arith.select %5, %c256_i32, %4 : i32
        memref.store %6, %arg1[%arg2, %arg3] : memref<16x2048xi32>
      }
    }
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
