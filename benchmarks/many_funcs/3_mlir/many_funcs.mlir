module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.endianness", "little">, #dlti.dl_entry<i64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f80, dense<128> : vector<2xi32>>, #dlti.dl_entry<i1, dense<8> : vector<2xi32>>, #dlti.dl_entry<i8, dense<8> : vector<2xi32>>, #dlti.dl_entry<i16, dense<16> : vector<2xi32>>, #dlti.dl_entry<i32, dense<32> : vector<2xi32>>, #dlti.dl_entry<f16, dense<16> : vector<2xi32>>, #dlti.dl_entry<f64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f128, dense<128> : vector<2xi32>>>, llvm.data_layout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128", llvm.target_triple = "x86_64-unknown-linux-gnu", "polygeist.target-cpu" = "x86-64", "polygeist.target-features" = "+cx8,+fxsr,+mmx,+sse,+sse2,+x87", "polygeist.tune-cpu" = "generic"} {
  func.func @_Z12many_funcs_1PiPA8_iS_(%arg0: memref<24xi32>, %arg1: memref<24x8xi32>, %arg2: memref<8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c24 = arith.constant 24 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c24 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c8 = arith.constant 8 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg4 = %c0_0 to %c8 step %c1_1 {
        %0 = memref.load %arg1[%arg3, %arg4] : memref<24x8xi32>
        %1 = memref.load %arg2[%arg4] : memref<8xi32>
        %2 = arith.muli %0, %1 : i32
        %3 = memref.load %arg0[%arg3] : memref<24xi32>
        %4 = arith.addi %3, %2 : i32
        memref.store %4, %arg0[%arg3] : memref<24xi32>
      }
    }
    return
  }
  func.func @_Z12many_funcs_2PiPA16_iS_(%arg0: memref<16xi32>, %arg1: memref<16x16xi32>, %arg2: memref<16xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c16 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c16_1 = arith.constant 16 : index
      %c1_2 = arith.constant 1 : index
      scf.for %arg4 = %c0_0 to %c16_1 step %c1_2 {
        %0 = memref.load %arg1[%arg3, %arg4] : memref<16x16xi32>
        %1 = memref.load %arg2[%arg4] : memref<16xi32>
        %2 = arith.muli %0, %1 : i32
        %3 = memref.load %arg0[%arg3] : memref<16xi32>
        %4 = arith.addi %3, %2 : i32
        memref.store %4, %arg0[%arg3] : memref<16xi32>
      }
    }
    return
  }
  func.func @_Z12many_funcs_3Pi(%arg0: memref<8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %c1 = arith.constant 1 : index
    scf.for %arg1 = %c0 to %c8 step %c1 {
      %0 = arith.index_cast %arg1 : index to i32
      %1 = arith.muli %0, %0 : i32
      memref.store %1, %arg0[%arg1] : memref<8xi32>
    }
    return
  }
  func.func @_Z12many_funcs_4PiS_(%arg0: memref<1xi32>, %arg1: memref<8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %c1 = arith.constant 1 : index
    scf.for %arg2 = %c0 to %c8 step %c1 {
      %0 = memref.load %arg1[%arg2] : memref<8xi32>
      %c0_0 = arith.constant 0 : index
      %1 = memref.load %arg0[%c0_0] : memref<1xi32>
      %2 = arith.addi %1, %0 : i32
      %c0_1 = arith.constant 0 : index
      memref.store %2, %arg0[%c0_1] : memref<1xi32>
    }
    return
  }
  func.func @_Z12many_funcs_5PiS_(%arg0: memref<8xi32>, %arg1: memref<8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %c1 = arith.constant 1 : index
    scf.for %arg2 = %c0 to %c8 step %c1 {
      %0 = memref.load %arg1[%arg2] : memref<8xi32>
      memref.store %0, %arg0[%arg2] : memref<8xi32>
    }
    return
  }
  func.func @_Z12many_funcs_6Pi(%arg0: memref<8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %c1 = arith.constant 1 : index
    scf.for %arg1 = %c0 to %c8 step %c1 {
      memref.store %c0_i32, %arg0[%arg1] : memref<8xi32>
    }
    return
  }
  func.func @_Z12many_funcs_7PiS_(%arg0: memref<1xi32>, %arg1: memref<8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %c1 = arith.constant 1 : index
    scf.for %arg2 = %c0 to %c8 step %c1 {
      %0 = memref.load %arg1[%arg2] : memref<8xi32>
      %c0_0 = arith.constant 0 : index
      %1 = memref.load %arg0[%c0_0] : memref<1xi32>
      %2 = arith.addi %1, %0 : i32
      %c0_1 = arith.constant 0 : index
      memref.store %2, %arg0[%c0_1] : memref<1xi32>
    }
    return
  }
  func.func @_Z3topPiPA8_iS_S_PA16_iS_S_S_S_S_S_S_S_S_(%arg0: memref<24xi32>, %arg1: memref<24x8xi32>, %arg2: memref<8xi32>, %arg3: memref<16xi32>, %arg4: memref<16x16xi32>, %arg5: memref<16xi32>, %arg6: memref<8xi32>, %arg7: memref<1xi32>, %arg8: memref<8xi32>, %arg9: memref<8xi32>, %arg10: memref<8xi32>, %arg11: memref<8xi32>, %arg12: memref<1xi32>, %arg13: memref<8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @_Z12many_funcs_1PiPA8_iS_(%arg0, %arg1, %arg2) : (memref<24xi32>, memref<24x8xi32>, memref<8xi32>) -> ()
    call @_Z12many_funcs_2PiPA16_iS_(%arg3, %arg4, %arg5) : (memref<16xi32>, memref<16x16xi32>, memref<16xi32>) -> ()
    call @_Z12many_funcs_3Pi(%arg6) : (memref<8xi32>) -> ()
    call @_Z12many_funcs_4PiS_(%arg7, %arg8) : (memref<1xi32>, memref<8xi32>) -> ()
    call @_Z12many_funcs_5PiS_(%arg9, %arg10) : (memref<8xi32>, memref<8xi32>) -> ()
    call @_Z12many_funcs_6Pi(%arg11) : (memref<8xi32>) -> ()
    call @_Z12many_funcs_7PiS_(%arg12, %arg13) : (memref<1xi32>, memref<8xi32>) -> ()
    return
  }
}

