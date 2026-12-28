module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.endianness", "little">, #dlti.dl_entry<i64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f80, dense<128> : vector<2xi32>>, #dlti.dl_entry<i1, dense<8> : vector<2xi32>>, #dlti.dl_entry<i8, dense<8> : vector<2xi32>>, #dlti.dl_entry<i16, dense<16> : vector<2xi32>>, #dlti.dl_entry<i32, dense<32> : vector<2xi32>>, #dlti.dl_entry<f16, dense<16> : vector<2xi32>>, #dlti.dl_entry<f64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f128, dense<128> : vector<2xi32>>>, llvm.data_layout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128", llvm.target_triple = "x86_64-unknown-linux-gnu", "polygeist.target-cpu" = "x86-64", "polygeist.target-features" = "+cx8,+fxsr,+mmx,+sse,+sse2,+x87", "polygeist.tune-cpu" = "generic"} {
  func.func @l1_batchnorm(%arg0: memref<16x2048xi32>, %arg1: memref<16x2048xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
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
  func.func @l2_relu(%arg0: memref<16x2048xi32>, %arg1: memref<16x2048xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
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
  func.func @l4_sigmoid(%arg0: memref<16x2048xi32>, %arg1: memref<16x2048xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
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

