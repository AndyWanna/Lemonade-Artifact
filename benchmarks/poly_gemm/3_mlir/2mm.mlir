module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.endianness", "little">, #dlti.dl_entry<i64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f80, dense<128> : vector<2xi32>>, #dlti.dl_entry<i1, dense<8> : vector<2xi32>>, #dlti.dl_entry<i8, dense<8> : vector<2xi32>>, #dlti.dl_entry<i16, dense<16> : vector<2xi32>>, #dlti.dl_entry<i32, dense<32> : vector<2xi32>>, #dlti.dl_entry<f16, dense<16> : vector<2xi32>>, #dlti.dl_entry<f64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f128, dense<128> : vector<2xi32>>>, llvm.data_layout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128", llvm.target_triple = "x86_64-unknown-linux-gnu", "polygeist.target-cpu" = "x86-64", "polygeist.target-features" = "+cx8,+fxsr,+mmx,+sse,+sse2,+x87", "polygeist.tune-cpu" = "generic"} {
  func.func @kernel_2mm(%arg0: i32, %arg1: i32, %arg2: memref<64x64xi32>, %arg3: memref<64x64xi32>, %arg4: memref<64x64xi32>, %arg5: memref<64x64xi32>, %arg6: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c64 = arith.constant 64 : index
    %c1 = arith.constant 1 : index
    scf.for %arg7 = %c0 to %c64 step %c1 {
      %c0_3 = arith.constant 0 : index
      %c64_4 = arith.constant 64 : index
      %c1_5 = arith.constant 1 : index
      scf.for %arg8 = %c0_3 to %c64_4 step %c1_5 {
        %c0_6 = arith.constant 0 : index
        %c64_7 = arith.constant 64 : index
        %c1_8 = arith.constant 1 : index
        scf.for %arg9 = %c0_6 to %c64_7 step %c1_8 {
          %c0_9 = arith.constant 0 : index
          %0 = arith.cmpi eq, %arg9, %c0_9 : index
          scf.if %0 {
            memref.store %c0_i32, %arg2[%arg7, %arg8] : memref<64x64xi32>
          }
          %1 = memref.load %arg2[%arg7, %arg8] : memref<64x64xi32>
          %2 = memref.load %arg3[%arg7, %arg9] : memref<64x64xi32>
          %3 = arith.muli %arg0, %2 : i32
          %4 = memref.load %arg4[%arg9, %arg8] : memref<64x64xi32>
          %5 = arith.muli %3, %4 : i32
          %6 = arith.addi %1, %5 : i32
          memref.store %6, %arg2[%arg7, %arg8] : memref<64x64xi32>
        }
      }
    }
    %c0_0 = arith.constant 0 : index
    %c64_1 = arith.constant 64 : index
    %c1_2 = arith.constant 1 : index
    scf.for %arg7 = %c0_0 to %c64_1 step %c1_2 {
      %c0_3 = arith.constant 0 : index
      %c64_4 = arith.constant 64 : index
      %c1_5 = arith.constant 1 : index
      scf.for %arg8 = %c0_3 to %c64_4 step %c1_5 {
        %c0_6 = arith.constant 0 : index
        %c64_7 = arith.constant 64 : index
        %c1_8 = arith.constant 1 : index
        scf.for %arg9 = %c0_6 to %c64_7 step %c1_8 {
          %0 = memref.load %arg6[%arg7, %arg8] : memref<64x64xi32>
          %1 = arith.muli %0, %arg1 : i32
          %c0_9 = arith.constant 0 : index
          %2 = arith.cmpi eq, %arg9, %c0_9 : index
          scf.if %2 {
            memref.store %1, %arg6[%arg7, %arg8] : memref<64x64xi32>
          }
          %3 = memref.load %arg6[%arg7, %arg8] : memref<64x64xi32>
          %4 = memref.load %arg2[%arg7, %arg9] : memref<64x64xi32>
          %5 = memref.load %arg5[%arg9, %arg8] : memref<64x64xi32>
          %6 = arith.muli %4, %5 : i32
          %7 = arith.addi %3, %6 : i32
          memref.store %7, %arg6[%arg7, %arg8] : memref<64x64xi32>
        }
      }
    }
    return
  }
}

