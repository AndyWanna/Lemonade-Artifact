module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.endianness", "little">, #dlti.dl_entry<i64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f80, dense<128> : vector<2xi32>>, #dlti.dl_entry<i1, dense<8> : vector<2xi32>>, #dlti.dl_entry<i8, dense<8> : vector<2xi32>>, #dlti.dl_entry<i16, dense<16> : vector<2xi32>>, #dlti.dl_entry<i32, dense<32> : vector<2xi32>>, #dlti.dl_entry<f16, dense<16> : vector<2xi32>>, #dlti.dl_entry<f64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f128, dense<128> : vector<2xi32>>>, llvm.data_layout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128", llvm.target_triple = "x86_64-unknown-linux-gnu", "polygeist.target-cpu" = "x86-64", "polygeist.target-features" = "+cx8,+fxsr,+mmx,+sse,+sse2,+x87", "polygeist.tune-cpu" = "generic"} {
  func.func @_Z10linear_GCNPiPA128_iS_S_(%arg0: memref<128xi32>, %arg1: memref<1x128xi32>, %arg2: memref<1xi32>, %arg3: memref<1xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c128 = arith.constant 128 : index
    %c1 = arith.constant 1 : index
    scf.for %arg4 = %c0 to %c128 step %c1 {
      %1 = memref.load %arg0[%arg4] : memref<128xi32>
      %c0_2 = arith.constant 0 : index
      %2 = memref.load %arg1[%c0_2, %arg4] : memref<1x128xi32>
      %3 = arith.muli %1, %2 : i32
      %c0_3 = arith.constant 0 : index
      %4 = memref.load %arg2[%c0_3] : memref<1xi32>
      %5 = arith.addi %4, %3 : i32
      %c0_4 = arith.constant 0 : index
      memref.store %5, %arg2[%c0_4] : memref<1xi32>
    }
    %c0_0 = arith.constant 0 : index
    %0 = memref.load %arg2[%c0_0] : memref<1xi32>
    %c0_1 = arith.constant 0 : index
    memref.store %0, %arg3[%c0_1] : memref<1xi32>
    return
  }
  func.func @_Z3topPiPA128_iS_S_i(%arg0: memref<128xi32>, %arg1: memref<128x128xi32>, %arg2: memref<128xi32>, %arg3: memref<128xi32>, %arg4: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c128 = arith.constant 128 : index
    %c1 = arith.constant 1 : index
    scf.for %arg5 = %c0 to %c128 step %c1 {
      %c0_3 = arith.constant 0 : index
      %c128_4 = arith.constant 128 : index
      %c1_5 = arith.constant 1 : index
      scf.for %arg6 = %c0_3 to %c128_4 step %c1_5 {
        %1 = memref.load %arg0[%arg6] : memref<128xi32>
        %2 = memref.load %arg1[%arg5, %arg6] : memref<128x128xi32>
        %3 = arith.muli %1, %2 : i32
        %4 = memref.load %arg2[%arg5] : memref<128xi32>
        %5 = arith.addi %4, %3 : i32
        memref.store %5, %arg2[%arg5] : memref<128xi32>
      }
    }
    %0 = arith.cmpi ne, %arg4, %c0_i32 : i32
    %c0_0 = arith.constant 0 : index
    %c128_1 = arith.constant 128 : index
    %c1_2 = arith.constant 1 : index
    scf.for %arg5 = %c0_0 to %c128_1 step %c1_2 {
      scf.if %0 {
        %2 = memref.load %arg2[%arg5] : memref<128xi32>
        %3 = arith.cmpi slt, %2, %c0_i32 : i32
        scf.if %3 {
          memref.store %c0_i32, %arg2[%arg5] : memref<128xi32>
        }
      }
      %1 = memref.load %arg2[%arg5] : memref<128xi32>
      memref.store %1, %arg3[%arg5] : memref<128xi32>
    }
    return
  }
}

