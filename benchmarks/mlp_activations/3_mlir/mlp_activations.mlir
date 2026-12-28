module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.endianness", "little">, #dlti.dl_entry<i64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f80, dense<128> : vector<2xi32>>, #dlti.dl_entry<i1, dense<8> : vector<2xi32>>, #dlti.dl_entry<i8, dense<8> : vector<2xi32>>, #dlti.dl_entry<i16, dense<16> : vector<2xi32>>, #dlti.dl_entry<i32, dense<32> : vector<2xi32>>, #dlti.dl_entry<f16, dense<16> : vector<2xi32>>, #dlti.dl_entry<f64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f128, dense<128> : vector<2xi32>>>, llvm.data_layout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128", llvm.target_triple = "x86_64-unknown-linux-gnu", "polygeist.target-cpu" = "x86-64", "polygeist.target-features" = "+cx8,+fxsr,+mmx,+sse,+sse2,+x87", "polygeist.tune-cpu" = "generic"} {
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

