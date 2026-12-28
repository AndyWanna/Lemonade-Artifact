module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.endianness", "little">, #dlti.dl_entry<i64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f80, dense<128> : vector<2xi32>>, #dlti.dl_entry<i1, dense<8> : vector<2xi32>>, #dlti.dl_entry<i8, dense<8> : vector<2xi32>>, #dlti.dl_entry<i16, dense<16> : vector<2xi32>>, #dlti.dl_entry<i32, dense<32> : vector<2xi32>>, #dlti.dl_entry<f16, dense<16> : vector<2xi32>>, #dlti.dl_entry<f64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f128, dense<128> : vector<2xi32>>>, llvm.data_layout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128", llvm.target_triple = "x86_64-unknown-linux-gnu", "polygeist.target-cpu" = "x86-64", "polygeist.target-features" = "+cx8,+fxsr,+mmx,+sse,+sse2,+x87", "polygeist.tune-cpu" = "generic"} {
  func.func @_Z18specialized_func_1PiPA16_iS_(%arg0: memref<1xi32>, %arg1: memref<16x16xi32>, %arg2: memref<16xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c16 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c16_1 = arith.constant 16 : index
      %c1_2 = arith.constant 1 : index
      scf.for %arg4 = %c0_0 to %c16_1 step %c1_2 {
        %0 = memref.load %arg1[%arg3, %arg4] : memref<16x16xi32>
        %1 = memref.load %arg2[%arg3] : memref<16xi32>
        %2 = memref.load %arg2[%arg4] : memref<16xi32>
        %3 = arith.muli %1, %2 : i32
        %4 = arith.muli %0, %3 : i32
        %c0_3 = arith.constant 0 : index
        %5 = memref.load %arg0[%c0_3] : memref<1xi32>
        %6 = arith.addi %5, %4 : i32
        %c0_4 = arith.constant 0 : index
        memref.store %6, %arg0[%c0_4] : memref<1xi32>
      }
    }
    return
  }
  func.func @_Z18specialized_func_2PiS_S_(%arg0: memref<1xi32>, %arg1: memref<128xi32>, %arg2: memref<128xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c128 = arith.constant 128 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c128 step %c1 {
      %0 = arith.index_cast %arg3 : index to i32
      %1 = memref.load %arg1[%arg3] : memref<128xi32>
      %2 = memref.load %arg2[%arg3] : memref<128xi32>
      %3 = arith.muli %1, %2 : i32
      %4 = arith.muli %0, %3 : i32
      %c0_0 = arith.constant 0 : index
      %5 = memref.load %arg0[%c0_0] : memref<1xi32>
      %6 = arith.addi %5, %4 : i32
      %c0_1 = arith.constant 0 : index
      memref.store %6, %arg0[%c0_1] : memref<1xi32>
    }
    return
  }
  func.func @_Z18specialized_func_3PiS_S_(%arg0: memref<1xi32>, %arg1: memref<128xi32>, %arg2: memref<128xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c128 = arith.constant 128 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c128 step %c1 {
      %0 = arith.index_cast %arg3 : index to i32
      %1 = memref.load %arg1[%arg3] : memref<128xi32>
      %2 = memref.load %arg2[%arg3] : memref<128xi32>
      %3 = arith.muli %1, %2 : i32
      %4 = arith.muli %0, %3 : i32
      %c0_0 = arith.constant 0 : index
      %5 = memref.load %arg0[%c0_0] : memref<1xi32>
      %6 = arith.addi %5, %4 : i32
      %c0_1 = arith.constant 0 : index
      memref.store %6, %arg0[%c0_1] : memref<1xi32>
    }
    return
  }
  func.func @_Z3topPiPA16_iS_S_S_S_S_S_S_(%arg0: memref<1xi32>, %arg1: memref<16x16xi32>, %arg2: memref<16xi32>, %arg3: memref<1xi32>, %arg4: memref<128xi32>, %arg5: memref<128xi32>, %arg6: memref<1xi32>, %arg7: memref<128xi32>, %arg8: memref<128xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @_Z18specialized_func_1PiPA16_iS_(%arg0, %arg1, %arg2) : (memref<1xi32>, memref<16x16xi32>, memref<16xi32>) -> ()
    call @_Z18specialized_func_2PiS_S_(%arg3, %arg4, %arg5) : (memref<1xi32>, memref<128xi32>, memref<128xi32>) -> ()
    call @_Z18specialized_func_3PiS_S_(%arg6, %arg7, %arg8) : (memref<1xi32>, memref<128xi32>, memref<128xi32>) -> ()
    return
  }
}

