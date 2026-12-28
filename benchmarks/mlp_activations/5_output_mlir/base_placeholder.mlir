module {
  func.func @l1_batchnorm(%arg0: memref<16x2048xi32>, %arg1: memref<16x2048xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    %0 = memref.load %arg0[%c0, %c0_0] : memref<16x2048xi32>
    %c0_1 = arith.constant 0 : index
    %c0_2 = arith.constant 0 : index
    memref.store %0, %arg1[%c0_1, %c0_2] : memref<16x2048xi32>
    return
  }
  func.func @l2_relu(%arg0: memref<16x2048xi32>, %arg1: memref<16x2048xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %0 = memref.load %arg0[%c0, %c1] : memref<16x2048xi32>
    %c0_0 = arith.constant 0 : index
    %c1_1 = arith.constant 1 : index
    memref.store %0, %arg1[%c0_0, %c1_1] : memref<16x2048xi32>
    return
  }
  func.func @l4_sigmoid(%arg0: memref<16x2048xi32>, %arg1: memref<16x2048xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c2 = arith.constant 2 : index
    %0 = memref.load %arg0[%c0, %c2] : memref<16x2048xi32>
    %c0_0 = arith.constant 0 : index
    %c2_1 = arith.constant 2 : index
    memref.store %0, %arg1[%c0_0, %c2_1] : memref<16x2048xi32>
    return
  }
  func.func @dnn_chain_1(%arg0: memref<16x512xi32>, %arg1: memref<512x2048xi32>, %arg2: memref<16x2048xi32>, %arg3: memref<16x2048xi32>, %arg4: memref<16x2048xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    scf.for %arg5 = %c0 to %c16 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c2048 = arith.constant 2048 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg6 = %c0_0 to %c2048 step %c1_1 {
        %c0_2 = arith.constant 0 : index
        %c512 = arith.constant 512 : index
        %c1_3 = arith.constant 1 : index
        scf.for %arg7 = %c0_2 to %c512 step %c1_3 {
          %0 = memref.load %arg2[%arg5, %arg6] : memref<16x2048xi32>
          %1 = memref.load %arg0[%arg5, %arg7] : memref<16x512xi32>
          %2 = memref.load %arg1[%arg7, %arg6] : memref<512x2048xi32>
          %3 = arith.muli %1, %2 : i32
          %4 = arith.addi %0, %3 : i32
          memref.store %4, %arg2[%arg5, %arg6] : memref<16x2048xi32>
        }
      }
    }
    call @l1_batchnorm(%arg2, %arg3) : (memref<16x2048xi32>, memref<16x2048xi32>) -> ()
    call @l2_relu(%arg3, %arg4) : (memref<16x2048xi32>, memref<16x2048xi32>) -> ()
    return
  }
  func.func @dnn_chain_2(%arg0: memref<16x512xi32>, %arg1: memref<512x2048xi32>, %arg2: memref<16x2048xi32>, %arg3: memref<16x2048xi32>, %arg4: memref<16x2048xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    scf.for %arg5 = %c0 to %c16 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c2048 = arith.constant 2048 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg6 = %c0_0 to %c2048 step %c1_1 {
        %c0_2 = arith.constant 0 : index
        %c512 = arith.constant 512 : index
        %c1_3 = arith.constant 1 : index
        scf.for %arg7 = %c0_2 to %c512 step %c1_3 {
          %0 = memref.load %arg2[%arg5, %arg6] : memref<16x2048xi32>
          %1 = memref.load %arg0[%arg5, %arg7] : memref<16x512xi32>
          %2 = memref.load %arg1[%arg7, %arg6] : memref<512x2048xi32>
          %3 = arith.muli %1, %2 : i32
          %4 = arith.addi %0, %3 : i32
          memref.store %4, %arg2[%arg5, %arg6] : memref<16x2048xi32>
        }
      }
    }
    call @l1_batchnorm(%arg2, %arg3) : (memref<16x2048xi32>, memref<16x2048xi32>) -> ()
    call @l4_sigmoid(%arg3, %arg4) : (memref<16x2048xi32>, memref<16x2048xi32>) -> ()
    return
  }
  func.func @top(%arg0: memref<16x512xi32>, %arg1: memref<512x2048xi32>, %arg2: memref<16x2048xi32>, %arg3: memref<16x2048xi32>, %arg4: memref<16x2048xi32>, %arg5: memref<16x512xi32>, %arg6: memref<512x2048xi32>, %arg7: memref<16x2048xi32>, %arg8: memref<16x2048xi32>, %arg9: memref<16x2048xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @dnn_chain_1(%arg0, %arg1, %arg2, %arg3, %arg4) : (memref<16x512xi32>, memref<512x2048xi32>, memref<16x2048xi32>, memref<16x2048xi32>, memref<16x2048xi32>) -> ()
    call @dnn_chain_2(%arg5, %arg6, %arg7, %arg8, %arg9) : (memref<16x512xi32>, memref<512x2048xi32>, memref<16x2048xi32>, memref<16x2048xi32>, memref<16x2048xi32>) -> ()
    return
  }
}
