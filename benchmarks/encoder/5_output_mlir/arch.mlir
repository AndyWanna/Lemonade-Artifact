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
    %arg1_cast = arith.index_cast %arg1 : index to i32
    %c65535_i32 = arith.constant 65535 : i32
    %c8_i32 = arith.constant 8 : i32
    %c256_i32 = arith.constant 256 : i32
    %c9_i32 = arith.constant 9 : i32
    %c4096_i32 = arith.constant 4096 : i32
    %c65536_i32 = arith.constant 65536 : i32
    %c0_i32 = arith.constant 0 : i32
    %c16_i32 = arith.constant 16 : i32
    %c1_i32 = arith.constant 1 : i32
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %c1_0 = arith.constant 1 : index
    %0 = scf.for %arg2 = %c1 to %c16 step %c1_0 iter_args(%arg3 = %c1_i32) -> (i32) {
      %3 = arith.index_cast %arg2 : index to i32
      %4 = arith.muli %3, %3 : i32
      %5 = arith.cmpi sle, %4, %arg1_cast : i32
      %6 = arith.select %5, %3, %arg3 : i32
      scf.yield %6 : i32
    }
    %1 = arith.addi %0, %c65535_i32 : i32
    %2 = arith.divsi %1, %0 : i32
    %c0 = arith.constant 0 : index
    %c32 = arith.constant 32 : index
    %c1_1 = arith.constant 1 : index
    scf.for %arg2 = %c0 to %c32 step %c1_1 {
      %c0_2 = arith.constant 0 : index
      %3 = memref.load %arg0[%arg2, %c0_2] : memref<32x32xi32>
      %c0_3 = arith.constant 0 : index
      %c32_4 = arith.constant 32 : index
      %c1_5 = arith.constant 1 : index
      %4 = scf.for %arg3 = %c0_3 to %c32_4 step %c1_5 iter_args(%arg4 = %3) -> (i32) {
        %9 = memref.load %arg0[%arg2, %arg3] : memref<32x32xi32>
        %10 = arith.cmpi sgt, %9, %arg4 : i32
        %11 = arith.select %10, %9, %arg4 : i32
        scf.yield %11 : i32
      }
      %c0_6 = arith.constant 0 : index
      %c32_7 = arith.constant 32 : index
      %c1_8 = arith.constant 1 : index
      %5 = scf.for %arg3 = %c0_6 to %c32_7 step %c1_8 iter_args(%arg4 = %c0_i32) -> (i32) {
        %9 = memref.load %arg0[%arg2, %arg3] : memref<32x32xi32>
        %10 = arith.subi %4, %9 : i32
        %11 = arith.cmpi slt, %10, %c4096_i32 : i32
        %12 = arith.select %11, %10, %c4096_i32 : i32
        %13 = arith.muli %12, %2 : i32
        %14 = arith.shrsi %13, %c16_i32 : i32
        %15 = arith.cmpi slt, %14, %c9_i32 : i32
        %16 = scf.if %15 -> (i32) {
          %18 = arith.shrsi %c256_i32, %14 : i32
          scf.yield %18 : i32
        } else {
          scf.yield %c0_i32 : i32
        }
        memref.store %16, %arg0[%arg2, %arg3] : memref<32x32xi32>
        %17 = arith.addi %arg4, %16 : i32
        scf.yield %17 : i32
      }
      %6 = arith.cmpi eq, %5, %c0_i32 : i32
      %7 = arith.select %6, %c1_i32, %5 : i32
      %8 = arith.divsi %c65536_i32, %7 : i32
      %c0_9 = arith.constant 0 : index
      %c32_10 = arith.constant 32 : index
      %c1_11 = arith.constant 1 : index
      scf.for %arg3 = %c0_9 to %c32_10 step %c1_11 {
        %9 = memref.load %arg0[%arg2, %arg3] : memref<32x32xi32>
        %10 = arith.muli %9, %8 : i32
        %11 = arith.shrsi %10, %c8_i32 : i32
        memref.store %11, %arg0[%arg2, %arg3] : memref<32x32xi32>
      }
    }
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
    %arg1_cast = arith.index_cast %arg1 : index to i32
    %c65535_i32 = arith.constant 65535 : i32
    %c8_i32 = arith.constant 8 : i32
    %c256_i32 = arith.constant 256 : i32
    %c9_i32 = arith.constant 9 : i32
    %c4096_i32 = arith.constant 4096 : i32
    %c65536_i32 = arith.constant 65536 : i32
    %c0_i32 = arith.constant 0 : i32
    %c16_i32 = arith.constant 16 : i32
    %c1_i32 = arith.constant 1 : i32
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %c1_0 = arith.constant 1 : index
    %0 = scf.for %arg2 = %c1 to %c16 step %c1_0 iter_args(%arg3 = %c1_i32) -> (i32) {
      %3 = arith.index_cast %arg2 : index to i32
      %4 = arith.muli %3, %3 : i32
      %5 = arith.cmpi sle, %4, %arg1_cast : i32
      %6 = arith.select %5, %3, %arg3 : i32
      scf.yield %6 : i32
    }
    %1 = arith.addi %0, %c65535_i32 : i32
    %2 = arith.divsi %1, %0 : i32
    %c0 = arith.constant 0 : index
    %c16_1 = arith.constant 16 : index
    %c1_2 = arith.constant 1 : index
    scf.for %arg2 = %c0 to %c16_1 step %c1_2 {
      %c0_3 = arith.constant 0 : index
      %3 = memref.load %arg0[%arg2, %c0_3] : memref<32x32xi32>
      %c0_4 = arith.constant 0 : index
      %c16_5 = arith.constant 16 : index
      %c1_6 = arith.constant 1 : index
      %4 = scf.for %arg3 = %c0_4 to %c16_5 step %c1_6 iter_args(%arg4 = %3) -> (i32) {
        %9 = memref.load %arg0[%arg2, %arg3] : memref<32x32xi32>
        %10 = arith.cmpi sgt, %9, %arg4 : i32
        %11 = arith.select %10, %9, %arg4 : i32
        scf.yield %11 : i32
      }
      %c0_7 = arith.constant 0 : index
      %c16_8 = arith.constant 16 : index
      %c1_9 = arith.constant 1 : index
      %5 = scf.for %arg3 = %c0_7 to %c16_8 step %c1_9 iter_args(%arg4 = %c0_i32) -> (i32) {
        %9 = memref.load %arg0[%arg2, %arg3] : memref<32x32xi32>
        %10 = arith.subi %4, %9 : i32
        %11 = arith.cmpi slt, %10, %c4096_i32 : i32
        %12 = arith.select %11, %10, %c4096_i32 : i32
        %13 = arith.muli %12, %2 : i32
        %14 = arith.shrsi %13, %c16_i32 : i32
        %15 = arith.cmpi slt, %14, %c9_i32 : i32
        %16 = scf.if %15 -> (i32) {
          %18 = arith.shrsi %c256_i32, %14 : i32
          scf.yield %18 : i32
        } else {
          scf.yield %c0_i32 : i32
        }
        memref.store %16, %arg0[%arg2, %arg3] : memref<32x32xi32>
        %17 = arith.addi %arg4, %16 : i32
        scf.yield %17 : i32
      }
      %6 = arith.cmpi eq, %5, %c0_i32 : i32
      %7 = arith.select %6, %c1_i32, %5 : i32
      %8 = arith.divsi %c65536_i32, %7 : i32
      %c0_10 = arith.constant 0 : index
      %c16_11 = arith.constant 16 : index
      %c1_12 = arith.constant 1 : index
      scf.for %arg3 = %c0_10 to %c16_11 step %c1_12 {
        %9 = memref.load %arg0[%arg2, %arg3] : memref<32x32xi32>
        %10 = arith.muli %9, %8 : i32
        %11 = arith.shrsi %10, %c8_i32 : i32
        memref.store %11, %arg0[%arg2, %arg3] : memref<32x32xi32>
      }
    }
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
    %arg1_cast = arith.index_cast %arg1 : index to i32
    %c65535_i32 = arith.constant 65535 : i32
    %c256_i32 = arith.constant 256 : i32
    %c9_i32 = arith.constant 9 : i32
    %c4096_i32 = arith.constant 4096 : i32
    %c8_i32 = arith.constant 8 : i32
    %c65536_i32 = arith.constant 65536 : i32
    %c0_i32 = arith.constant 0 : i32
    %c16_i32 = arith.constant 16 : i32
    %c1_i32 = arith.constant 1 : i32
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %c1_0 = arith.constant 1 : index
    %0 = scf.for %arg2 = %c1 to %c16 step %c1_0 iter_args(%arg3 = %c1_i32) -> (i32) {
      %3 = arith.index_cast %arg2 : index to i32
      %4 = arith.muli %3, %3 : i32
      %5 = arith.cmpi sle, %4, %arg1_cast : i32
      %6 = arith.select %5, %3, %arg3 : i32
      scf.yield %6 : i32
    }
    %1 = arith.addi %0, %c65535_i32 : i32
    %2 = arith.divsi %1, %0 : i32
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %c1_1 = arith.constant 1 : index
    scf.for %arg2 = %c0 to %c8 step %c1_1 {
      %c0_2 = arith.constant 0 : index
      %3 = memref.load %arg0[%arg2, %c0_2] : memref<32x32xi32>
      %c0_3 = arith.constant 0 : index
      %c8_4 = arith.constant 8 : index
      %c1_5 = arith.constant 1 : index
      %4 = scf.for %arg3 = %c0_3 to %c8_4 step %c1_5 iter_args(%arg4 = %3) -> (i32) {
        %9 = memref.load %arg0[%arg2, %arg3] : memref<32x32xi32>
        %10 = arith.cmpi sgt, %9, %arg4 : i32
        %11 = arith.select %10, %9, %arg4 : i32
        scf.yield %11 : i32
      }
      %c0_6 = arith.constant 0 : index
      %c8_7 = arith.constant 8 : index
      %c1_8 = arith.constant 1 : index
      %5 = scf.for %arg3 = %c0_6 to %c8_7 step %c1_8 iter_args(%arg4 = %c0_i32) -> (i32) {
        %9 = memref.load %arg0[%arg2, %arg3] : memref<32x32xi32>
        %10 = arith.subi %4, %9 : i32
        %11 = arith.cmpi slt, %10, %c4096_i32 : i32
        %12 = arith.select %11, %10, %c4096_i32 : i32
        %13 = arith.muli %12, %2 : i32
        %14 = arith.shrsi %13, %c16_i32 : i32
        %15 = arith.cmpi slt, %14, %c9_i32 : i32
        %16 = scf.if %15 -> (i32) {
          %18 = arith.shrsi %c256_i32, %14 : i32
          scf.yield %18 : i32
        } else {
          scf.yield %c0_i32 : i32
        }
        memref.store %16, %arg0[%arg2, %arg3] : memref<32x32xi32>
        %17 = arith.addi %arg4, %16 : i32
        scf.yield %17 : i32
      }
      %6 = arith.cmpi eq, %5, %c0_i32 : i32
      %7 = arith.select %6, %c1_i32, %5 : i32
      %8 = arith.divsi %c65536_i32, %7 : i32
      %c0_9 = arith.constant 0 : index
      %c8_10 = arith.constant 8 : index
      %c1_11 = arith.constant 1 : index
      scf.for %arg3 = %c0_9 to %c8_10 step %c1_11 {
        %9 = memref.load %arg0[%arg2, %arg3] : memref<32x32xi32>
        %10 = arith.muli %9, %8 : i32
        %11 = arith.shrsi %10, %c8_i32 : i32
        memref.store %11, %arg0[%arg2, %arg3] : memref<32x32xi32>
      }
    }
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
