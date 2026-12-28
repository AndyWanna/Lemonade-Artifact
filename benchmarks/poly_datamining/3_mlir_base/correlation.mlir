module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.endianness", "little">, #dlti.dl_entry<i64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f80, dense<128> : vector<2xi32>>, #dlti.dl_entry<i1, dense<8> : vector<2xi32>>, #dlti.dl_entry<i8, dense<8> : vector<2xi32>>, #dlti.dl_entry<i16, dense<16> : vector<2xi32>>, #dlti.dl_entry<i32, dense<32> : vector<2xi32>>, #dlti.dl_entry<f16, dense<16> : vector<2xi32>>, #dlti.dl_entry<f64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f128, dense<128> : vector<2xi32>>>, llvm.data_layout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128", llvm.target_triple = "x86_64-unknown-linux-gnu", "polygeist.target-cpu" = "x86-64", "polygeist.target-features" = "+cx8,+fxsr,+mmx,+sse,+sse2,+x87", "polygeist.tune-cpu" = "generic"} {
  func.func @top(%arg0: i32, %arg1: memref<48x48xi32>, %arg2: memref<48x48xi32>, %arg3: memref<48xi32>, %arg4: memref<48xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c1_i32 = arith.constant 1 : i32
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c48 = arith.constant 48 : index
    %c1 = arith.constant 1 : index
    scf.for %arg5 = %c0 to %c48 step %c1 {
      %c0_7 = arith.constant 0 : index
      %c48_8 = arith.constant 48 : index
      %c1_9 = arith.constant 1 : index
      scf.for %arg6 = %c0_7 to %c48_8 step %c1_9 {
        %c0_10 = arith.constant 0 : index
        %0 = arith.cmpi eq, %arg6, %c0_10 : index
        scf.if %0 {
          memref.store %c0_i32, %arg3[%arg5] : memref<48xi32>
        }
        %1 = memref.load %arg3[%arg5] : memref<48xi32>
        %2 = memref.load %arg1[%arg6, %arg5] : memref<48x48xi32>
        %3 = arith.addi %1, %2 : i32
        memref.store %3, %arg3[%arg5] : memref<48xi32>
        %4 = memref.load %arg3[%arg5] : memref<48xi32>
        %5 = arith.divsi %4, %arg0 : i32
        %c0_11 = arith.constant 0 : index
        %c-1 = arith.constant -1 : index
        %6 = arith.muli %arg6, %c-1 : index
        %c47_12 = arith.constant 47 : index
        %7 = arith.addi %6, %c47_12 : index
        %8 = arith.cmpi eq, %7, %c0_11 : index
        scf.if %8 {
          memref.store %5, %arg3[%arg5] : memref<48xi32>
        }
      }
    }
    %c0_0 = arith.constant 0 : index
    %c48_1 = arith.constant 48 : index
    %c1_2 = arith.constant 1 : index
    scf.for %arg5 = %c0_0 to %c48_1 step %c1_2 {
      memref.store %c0_i32, %arg4[%arg5] : memref<48xi32>
      %c0_7 = arith.constant 0 : index
      %c48_8 = arith.constant 48 : index
      %c1_9 = arith.constant 1 : index
      scf.for %arg6 = %c0_7 to %c48_8 step %c1_9 {
        %4 = memref.load %arg1[%arg6, %arg5] : memref<48x48xi32>
        %5 = memref.load %arg3[%arg5] : memref<48xi32>
        %6 = arith.subi %4, %5 : i32
        %7 = memref.load %arg4[%arg5] : memref<48xi32>
        %8 = arith.muli %6, %6 : i32
        %9 = arith.addi %7, %8 : i32
        memref.store %9, %arg4[%arg5] : memref<48xi32>
      }
      %0 = memref.load %arg4[%arg5] : memref<48xi32>
      %1 = arith.divsi %0, %arg0 : i32
      memref.store %1, %arg4[%arg5] : memref<48xi32>
      %2 = func.call @polybench_isqrt(%1) : (i32) -> i32
      memref.store %2, %arg4[%arg5] : memref<48xi32>
      %3 = arith.cmpi sle, %2, %c0_i32 : i32
      scf.if %3 {
        memref.store %c1_i32, %arg4[%arg5] : memref<48xi32>
      }
    }
    %c0_3 = arith.constant 0 : index
    %c48_4 = arith.constant 48 : index
    %c1_5 = arith.constant 1 : index
    scf.for %arg5 = %c0_3 to %c48_4 step %c1_5 {
      %c0_7 = arith.constant 0 : index
      %c48_8 = arith.constant 48 : index
      %c1_9 = arith.constant 1 : index
      scf.for %arg6 = %c0_7 to %c48_8 step %c1_9 {
        %0 = func.call @polybench_isqrt(%arg0) : (i32) -> i32
        %1 = memref.load %arg4[%arg6] : memref<48xi32>
        %2 = arith.muli %0, %1 : i32
        %3 = arith.cmpi eq, %2, %c0_i32 : i32
        %4 = arith.select %3, %c1_i32, %2 : i32
        %5 = memref.load %arg1[%arg5, %arg6] : memref<48x48xi32>
        %6 = memref.load %arg3[%arg6] : memref<48xi32>
        %7 = arith.subi %5, %6 : i32
        %8 = arith.divsi %7, %4 : i32
        memref.store %8, %arg1[%arg5, %arg6] : memref<48x48xi32>
      }
    }
    %c47 = arith.constant 47 : index
    %c47_6 = arith.constant 47 : index
    memref.store %c1_i32, %arg2[%c47, %c47_6] : memref<48x48xi32>
    return
  }
  func.func private @polybench_isqrt(%arg0: i32) -> i32 attributes {llvm.linkage = #llvm.linkage<internal>} {
    %c46340_i32 = arith.constant 46340 : i32
    %c15_i32 = arith.constant 15 : i32
    %c1_i32 = arith.constant 1 : i32
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    %0 = scf.for %arg1 = %c0 to %c16 step %c1 iter_args(%arg2 = %c0_i32) -> (i32) {
      %1 = arith.index_cast %arg1 : index to i32
      %2 = arith.subi %c15_i32, %1 : i32
      %3 = arith.shli %c1_i32, %2 : i32
      %4 = arith.ori %arg2, %3 : i32
      %5 = arith.cmpi sle, %4, %c46340_i32 : i32
      %6 = scf.if %5 -> (i32) {
        %7 = arith.muli %4, %4 : i32
        %8 = arith.cmpi sle, %7, %arg0 : i32
        %9 = arith.select %8, %4, %arg2 : i32
        scf.yield %9 : i32
      } else {
        scf.yield %arg2 : i32
      }
      scf.yield %6 : i32
    }
    return %0 : i32
  }
}

