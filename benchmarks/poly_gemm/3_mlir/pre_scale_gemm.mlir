module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.endianness", "little">, #dlti.dl_entry<i64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f80, dense<128> : vector<2xi32>>, #dlti.dl_entry<i1, dense<8> : vector<2xi32>>, #dlti.dl_entry<i8, dense<8> : vector<2xi32>>, #dlti.dl_entry<i16, dense<16> : vector<2xi32>>, #dlti.dl_entry<i32, dense<32> : vector<2xi32>>, #dlti.dl_entry<f16, dense<16> : vector<2xi32>>, #dlti.dl_entry<f64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f128, dense<128> : vector<2xi32>>>, llvm.data_layout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128", llvm.target_triple = "x86_64-unknown-linux-gnu", "polygeist.target-cpu" = "x86-64", "polygeist.target-features" = "+cx8,+fxsr,+mmx,+sse,+sse2,+x87", "polygeist.tune-cpu" = "generic"} {
  func.func @kernel_gemm(%arg0: i32, %arg1: i32, %arg2: memref<64x64xi32>, %arg3: memref<64x64xi32>, %arg4: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    affine.for %arg5 = 0 to 64 {
      affine.for %arg6 = 0 to 64 {
        %0 = affine.load %arg2[%arg5, %arg6] : memref<64x64xi32>
        %1 = arith.muli %0, %arg1 : i32
        affine.store %1, %arg2[%arg5, %arg6] : memref<64x64xi32>
        affine.for %arg7 = 0 to 64 {
          %2 = affine.load %arg2[%arg5, %arg6] : memref<64x64xi32>
          %3 = affine.load %arg3[%arg5, %arg7] : memref<64x64xi32>
          %4 = arith.muli %arg0, %3 : i32
          %5 = affine.load %arg4[%arg7, %arg6] : memref<64x64xi32>
          %6 = arith.muli %4, %5 : i32
          %7 = arith.addi %2, %6 : i32
          affine.store %7, %arg2[%arg5, %arg6] : memref<64x64xi32>
        }
      }
    }
    return
  }
}
