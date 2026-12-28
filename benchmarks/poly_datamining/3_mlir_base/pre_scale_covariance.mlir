#map = affine_map<(d0) -> (d0)>
module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.endianness", "little">, #dlti.dl_entry<i64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f80, dense<128> : vector<2xi32>>, #dlti.dl_entry<i1, dense<8> : vector<2xi32>>, #dlti.dl_entry<i8, dense<8> : vector<2xi32>>, #dlti.dl_entry<i16, dense<16> : vector<2xi32>>, #dlti.dl_entry<i32, dense<32> : vector<2xi32>>, #dlti.dl_entry<f16, dense<16> : vector<2xi32>>, #dlti.dl_entry<f64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f128, dense<128> : vector<2xi32>>>, llvm.data_layout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128", llvm.target_triple = "x86_64-unknown-linux-gnu", "polygeist.target-cpu" = "x86-64", "polygeist.target-features" = "+cx8,+fxsr,+mmx,+sse,+sse2,+x87", "polygeist.tune-cpu" = "generic"} {
  func.func @top(%arg0: i32, %arg1: memref<48x48xi32>, %arg2: memref<48x48xi32>, %arg3: memref<48xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    affine.for %arg4 = 0 to 48 {
      affine.store %c0_i32, %arg3[%arg4] : memref<48xi32>
      affine.for %arg5 = 0 to 48 {
        %2 = affine.load %arg3[%arg4] : memref<48xi32>
        %3 = affine.load %arg1[%arg5, %arg4] : memref<48x48xi32>
        %4 = arith.addi %2, %3 : i32
        affine.store %4, %arg3[%arg4] : memref<48xi32>
      }
      %0 = affine.load %arg3[%arg4] : memref<48xi32>
      %1 = arith.divsi %0, %arg0 : i32
      affine.store %1, %arg3[%arg4] : memref<48xi32>
    }
    affine.for %arg4 = 0 to 48 {
      affine.for %arg5 = 0 to 48 {
        %0 = affine.load %arg1[%arg4, %arg5] : memref<48x48xi32>
        %1 = affine.load %arg3[%arg5] : memref<48xi32>
        %2 = arith.subi %0, %1 : i32
        affine.store %2, %arg1[%arg4, %arg5] : memref<48x48xi32>
      }
    }
    affine.for %arg4 = 0 to 48 {
      affine.for %arg5 = #map(%arg4) to 48 {
        affine.store %c0_i32, %arg2[%arg4, %arg5] : memref<48x48xi32>
        affine.for %arg6 = 0 to 48 {
          %1 = affine.load %arg2[%arg4, %arg5] : memref<48x48xi32>
          %2 = affine.load %arg1[%arg6, %arg4] : memref<48x48xi32>
          %3 = affine.load %arg1[%arg6, %arg5] : memref<48x48xi32>
          %4 = arith.muli %2, %3 : i32
          %5 = arith.addi %1, %4 : i32
          affine.store %5, %arg2[%arg4, %arg5] : memref<48x48xi32>
        }
        %0 = affine.load %arg2[%arg4, %arg5] : memref<48x48xi32>
        affine.store %0, %arg2[%arg5, %arg4] : memref<48x48xi32>
      }
    }
    return
  }
}
