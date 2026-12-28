module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.endianness", "little">, #dlti.dl_entry<i64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f80, dense<128> : vector<2xi32>>, #dlti.dl_entry<i1, dense<8> : vector<2xi32>>, #dlti.dl_entry<i8, dense<8> : vector<2xi32>>, #dlti.dl_entry<i16, dense<16> : vector<2xi32>>, #dlti.dl_entry<i32, dense<32> : vector<2xi32>>, #dlti.dl_entry<f16, dense<16> : vector<2xi32>>, #dlti.dl_entry<f64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f128, dense<128> : vector<2xi32>>>, llvm.data_layout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128", llvm.target_triple = "x86_64-unknown-linux-gnu", "polygeist.target-cpu" = "x86-64", "polygeist.target-features" = "+cx8,+fxsr,+mmx,+sse,+sse2,+x87", "polygeist.tune-cpu" = "generic"} {
  func.func @_Z7arith_cPiiiiii(%arg0: memref<1xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %0 = arith.muli %arg2, %arg1 : i32
    %1 = arith.addi %arg3, %0 : i32
    %2 = arith.muli %arg1, %1 : i32
    %3 = arith.addi %arg4, %2 : i32
    %4 = arith.muli %arg5, %3 : i32
    %c0 = arith.constant 0 : index
    memref.store %4, %arg0[%c0] : memref<1xi32>
    return
  }
  func.func @_Z3topPiiiiii(%arg0: memref<1xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @_Z7arith_cPiiiiii(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) : (memref<1xi32>, i32, i32, i32, i32, i32) -> ()
    return
  }
}

