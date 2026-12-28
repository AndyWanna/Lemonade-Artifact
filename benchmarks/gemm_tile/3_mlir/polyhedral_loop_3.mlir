module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.endianness", "little">, #dlti.dl_entry<i64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f80, dense<128> : vector<2xi32>>, #dlti.dl_entry<i1, dense<8> : vector<2xi32>>, #dlti.dl_entry<i8, dense<8> : vector<2xi32>>, #dlti.dl_entry<i16, dense<16> : vector<2xi32>>, #dlti.dl_entry<i32, dense<32> : vector<2xi32>>, #dlti.dl_entry<f16, dense<16> : vector<2xi32>>, #dlti.dl_entry<f64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f128, dense<128> : vector<2xi32>>>, llvm.data_layout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128", llvm.target_triple = "x86_64-unknown-linux-gnu", "polygeist.target-cpu" = "x86-64", "polygeist.target-features" = "+cx8,+fxsr,+mmx,+sse,+sse2,+x87", "polygeist.tune-cpu" = "generic"} {
  func.func @_Z17polyhedral_loop_cPA128_iPA192_iS0_(%arg0: memref<256x128xi32>, %arg1: memref<256x192xi32>, %arg2: memref<192x128xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c256 = arith.constant 256 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c256 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c128 = arith.constant 128 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg4 = %c0_0 to %c128 step %c1_1 {
        %c0_2 = arith.constant 0 : index
        %c192 = arith.constant 192 : index
        %c1_3 = arith.constant 1 : index
        scf.for %arg5 = %c0_2 to %c192 step %c1_3 {
          %0 = memref.load %arg1[%arg3, %arg5] : memref<256x192xi32>
          %1 = memref.load %arg2[%arg5, %arg4] : memref<192x128xi32>
          %2 = arith.muli %0, %1 : i32
          %3 = memref.load %arg0[%arg3, %arg4] : memref<256x128xi32>
          %4 = arith.addi %3, %2 : i32
          memref.store %4, %arg0[%arg3, %arg4] : memref<256x128xi32>
        }
      }
    }
    return
  }
  func.func @_Z3topPA128_iPA192_iS0_(%arg0: memref<256x128xi32>, %arg1: memref<256x192xi32>, %arg2: memref<192x128xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @_Z17polyhedral_loop_cPA128_iPA192_iS0_(%arg0, %arg1, %arg2) : (memref<256x128xi32>, memref<256x192xi32>, memref<192x128xi32>) -> ()
    return
  }
}

