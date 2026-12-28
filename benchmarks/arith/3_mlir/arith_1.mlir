module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.endianness", "little">, #dlti.dl_entry<i64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f80, dense<128> : vector<2xi32>>, #dlti.dl_entry<i1, dense<8> : vector<2xi32>>, #dlti.dl_entry<i8, dense<8> : vector<2xi32>>, #dlti.dl_entry<i16, dense<16> : vector<2xi32>>, #dlti.dl_entry<i32, dense<32> : vector<2xi32>>, #dlti.dl_entry<f16, dense<16> : vector<2xi32>>, #dlti.dl_entry<f64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f128, dense<128> : vector<2xi32>>>, llvm.data_layout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128", llvm.target_triple = "x86_64-unknown-linux-gnu", "polygeist.target-cpu" = "x86-64", "polygeist.target-features" = "+cx8,+fxsr,+mmx,+sse,+sse2,+x87", "polygeist.tune-cpu" = "generic"} {
  func.func @_Z7arith_aPiS_iii(%arg0: memref<2xi32>, %arg1: memref<2xi32>, %arg2: i32, %arg3: i32, %arg4: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %0 = memref.load %arg1[%c0] : memref<2xi32>
    %1 = arith.muli %arg2, %0 : i32
    %2 = arith.addi %1, %arg3 : i32
    %3 = arith.muli %2, %0 : i32
    %4 = arith.addi %3, %arg4 : i32
    %c0_0 = arith.constant 0 : index
    memref.store %4, %arg0[%c0_0] : memref<2xi32>
    %c1 = arith.constant 1 : index
    %5 = memref.load %arg1[%c1] : memref<2xi32>
    %6 = arith.muli %arg2, %5 : i32
    %7 = arith.addi %6, %arg3 : i32
    %8 = arith.muli %7, %5 : i32
    %9 = arith.addi %8, %arg4 : i32
    %c1_1 = arith.constant 1 : index
    memref.store %9, %arg0[%c1_1] : memref<2xi32>
    return
  }
  func.func @_Z3topPiS_iii(%arg0: memref<2xi32>, %arg1: memref<2xi32>, %arg2: i32, %arg3: i32, %arg4: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @_Z7arith_aPiS_iii(%arg0, %arg1, %arg2, %arg3, %arg4) : (memref<2xi32>, memref<2xi32>, i32, i32, i32) -> ()
    return
  }
}

