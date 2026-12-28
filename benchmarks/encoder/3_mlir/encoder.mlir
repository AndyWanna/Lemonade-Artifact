module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.endianness", "little">, #dlti.dl_entry<i64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f80, dense<128> : vector<2xi32>>, #dlti.dl_entry<i1, dense<8> : vector<2xi32>>, #dlti.dl_entry<i8, dense<8> : vector<2xi32>>, #dlti.dl_entry<i16, dense<16> : vector<2xi32>>, #dlti.dl_entry<i32, dense<32> : vector<2xi32>>, #dlti.dl_entry<f16, dense<16> : vector<2xi32>>, #dlti.dl_entry<f64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f128, dense<128> : vector<2xi32>>>, llvm.data_layout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128", llvm.target_triple = "x86_64-unknown-linux-gnu", "polygeist.target-cpu" = "x86-64", "polygeist.target-features" = "+cx8,+fxsr,+mmx,+sse,+sse2,+x87", "polygeist.tune-cpu" = "generic"} {
  func.func @softmax_1(%arg0: memref<32x32xi32>, %arg1: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    %0 = memref.load %arg0[%c0, %c0_0] : memref<32x32xi32>
    %1 = arith.addi %0, %arg1 : i32
    %c0_1 = arith.constant 0 : index
    %c0_2 = arith.constant 0 : index
    memref.store %1, %arg0[%c0_1, %c0_2] : memref<32x32xi32>
    return
  }
  func.func @softmax_2(%arg0: memref<16x16xi32>, %arg1: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    %0 = memref.load %arg0[%c0, %c0_0] : memref<16x16xi32>
    %1 = arith.addi %0, %arg1 : i32
    %c0_1 = arith.constant 0 : index
    %c0_2 = arith.constant 0 : index
    memref.store %1, %arg0[%c0_1, %c0_2] : memref<16x16xi32>
    return
  }
  func.func @softmax_3(%arg0: memref<8x8xi32>, %arg1: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    %0 = memref.load %arg0[%c0, %c0_0] : memref<8x8xi32>
    %1 = arith.addi %0, %arg1 : i32
    %c0_1 = arith.constant 0 : index
    %c0_2 = arith.constant 0 : index
    memref.store %1, %arg0[%c0_1, %c0_2] : memref<8x8xi32>
    return
  }
  func.func @single_head_attn_1(%arg0: memref<32x32xi32>, %arg1: memref<32x32xi32>, %arg2: memref<32x8xi32>, %arg3: memref<32x32xi32>, %arg4: memref<32x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c32_i32 = arith.constant 32 : i32
    %c0 = arith.constant 0 : index
    %c32 = arith.constant 32 : index
    %c1 = arith.constant 1 : index
    scf.for %arg5 = %c0 to %c32 step %c1 {
      %c0_3 = arith.constant 0 : index
      %c32_4 = arith.constant 32 : index
      %c1_5 = arith.constant 1 : index
      scf.for %arg6 = %c0_3 to %c32_4 step %c1_5 {
        %c0_6 = arith.constant 0 : index
        %c32_7 = arith.constant 32 : index
        %c1_8 = arith.constant 1 : index
        scf.for %arg7 = %c0_6 to %c32_7 step %c1_8 {
          %0 = memref.load %arg3[%arg5, %arg6] : memref<32x32xi32>
          %1 = memref.load %arg0[%arg5, %arg7] : memref<32x32xi32>
          %2 = memref.load %arg1[%arg7, %arg6] : memref<32x32xi32>
          %3 = arith.muli %1, %2 : i32
          %4 = arith.addi %0, %3 : i32
          memref.store %4, %arg3[%arg5, %arg6] : memref<32x32xi32>
        }
      }
    }
    call @softmax_1(%arg3, %c32_i32) : (memref<32x32xi32>, i32) -> ()
    %c0_0 = arith.constant 0 : index
    %c32_1 = arith.constant 32 : index
    %c1_2 = arith.constant 1 : index
    scf.for %arg5 = %c0_0 to %c32_1 step %c1_2 {
      %c0_3 = arith.constant 0 : index
      %c8 = arith.constant 8 : index
      %c1_4 = arith.constant 1 : index
      scf.for %arg6 = %c0_3 to %c8 step %c1_4 {
        %c0_5 = arith.constant 0 : index
        %c32_6 = arith.constant 32 : index
        %c1_7 = arith.constant 1 : index
        scf.for %arg7 = %c0_5 to %c32_6 step %c1_7 {
          %0 = memref.load %arg4[%arg5, %arg6] : memref<32x8xi32>
          %1 = memref.load %arg3[%arg5, %arg7] : memref<32x32xi32>
          %2 = memref.load %arg2[%arg7, %arg6] : memref<32x8xi32>
          %3 = arith.muli %1, %2 : i32
          %4 = arith.addi %0, %3 : i32
          memref.store %4, %arg4[%arg5, %arg6] : memref<32x8xi32>
        }
      }
    }
    return
  }
  func.func @single_head_attn_2(%arg0: memref<16x16xi32>, %arg1: memref<16x16xi32>, %arg2: memref<16x8xi32>, %arg3: memref<16x16xi32>, %arg4: memref<16x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c16_i32 = arith.constant 16 : i32
    %c0 = arith.constant 0 : index
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    scf.for %arg5 = %c0 to %c16 step %c1 {
      %c0_3 = arith.constant 0 : index
      %c16_4 = arith.constant 16 : index
      %c1_5 = arith.constant 1 : index
      scf.for %arg6 = %c0_3 to %c16_4 step %c1_5 {
        %c0_6 = arith.constant 0 : index
        %c16_7 = arith.constant 16 : index
        %c1_8 = arith.constant 1 : index
        scf.for %arg7 = %c0_6 to %c16_7 step %c1_8 {
          %0 = memref.load %arg3[%arg5, %arg6] : memref<16x16xi32>
          %1 = memref.load %arg0[%arg5, %arg7] : memref<16x16xi32>
          %2 = memref.load %arg1[%arg7, %arg6] : memref<16x16xi32>
          %3 = arith.muli %1, %2 : i32
          %4 = arith.addi %0, %3 : i32
          memref.store %4, %arg3[%arg5, %arg6] : memref<16x16xi32>
        }
      }
    }
    call @softmax_2(%arg3, %c16_i32) : (memref<16x16xi32>, i32) -> ()
    %c0_0 = arith.constant 0 : index
    %c16_1 = arith.constant 16 : index
    %c1_2 = arith.constant 1 : index
    scf.for %arg5 = %c0_0 to %c16_1 step %c1_2 {
      %c0_3 = arith.constant 0 : index
      %c8 = arith.constant 8 : index
      %c1_4 = arith.constant 1 : index
      scf.for %arg6 = %c0_3 to %c8 step %c1_4 {
        %c0_5 = arith.constant 0 : index
        %c16_6 = arith.constant 16 : index
        %c1_7 = arith.constant 1 : index
        scf.for %arg7 = %c0_5 to %c16_6 step %c1_7 {
          %0 = memref.load %arg4[%arg5, %arg6] : memref<16x8xi32>
          %1 = memref.load %arg3[%arg5, %arg7] : memref<16x16xi32>
          %2 = memref.load %arg2[%arg7, %arg6] : memref<16x8xi32>
          %3 = arith.muli %1, %2 : i32
          %4 = arith.addi %0, %3 : i32
          memref.store %4, %arg4[%arg5, %arg6] : memref<16x8xi32>
        }
      }
    }
    return
  }
  func.func @single_head_attn_3(%arg0: memref<8x8xi32>, %arg1: memref<8x8xi32>, %arg2: memref<8x8xi32>, %arg3: memref<8x8xi32>, %arg4: memref<8x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c8_i32 = arith.constant 8 : i32
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %c1 = arith.constant 1 : index
    scf.for %arg5 = %c0 to %c8 step %c1 {
      %c0_3 = arith.constant 0 : index
      %c8_4 = arith.constant 8 : index
      %c1_5 = arith.constant 1 : index
      scf.for %arg6 = %c0_3 to %c8_4 step %c1_5 {
        %c0_6 = arith.constant 0 : index
        %c8_7 = arith.constant 8 : index
        %c1_8 = arith.constant 1 : index
        scf.for %arg7 = %c0_6 to %c8_7 step %c1_8 {
          %0 = memref.load %arg3[%arg5, %arg6] : memref<8x8xi32>
          %1 = memref.load %arg0[%arg5, %arg7] : memref<8x8xi32>
          %2 = memref.load %arg1[%arg7, %arg6] : memref<8x8xi32>
          %3 = arith.muli %1, %2 : i32
          %4 = arith.addi %0, %3 : i32
          memref.store %4, %arg3[%arg5, %arg6] : memref<8x8xi32>
        }
      }
    }
    call @softmax_3(%arg3, %c8_i32) : (memref<8x8xi32>, i32) -> ()
    %c0_0 = arith.constant 0 : index
    %c8_1 = arith.constant 8 : index
    %c1_2 = arith.constant 1 : index
    scf.for %arg5 = %c0_0 to %c8_1 step %c1_2 {
      %c0_3 = arith.constant 0 : index
      %c8_4 = arith.constant 8 : index
      %c1_5 = arith.constant 1 : index
      scf.for %arg6 = %c0_3 to %c8_4 step %c1_5 {
        %c0_6 = arith.constant 0 : index
        %c8_7 = arith.constant 8 : index
        %c1_8 = arith.constant 1 : index
        scf.for %arg7 = %c0_6 to %c8_7 step %c1_8 {
          %0 = memref.load %arg4[%arg5, %arg6] : memref<8x8xi32>
          %1 = memref.load %arg3[%arg5, %arg7] : memref<8x8xi32>
          %2 = memref.load %arg2[%arg7, %arg6] : memref<8x8xi32>
          %3 = arith.muli %1, %2 : i32
          %4 = arith.addi %0, %3 : i32
          memref.store %4, %arg4[%arg5, %arg6] : memref<8x8xi32>
        }
      }
    }
    return
  }
  func.func @relu_1(%arg0: memref<32x8xi32>, %arg1: memref<32x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c32 = arith.constant 32 : index
    %c1 = arith.constant 1 : index
    scf.for %arg2 = %c0 to %c32 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c8 = arith.constant 8 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg3 = %c0_0 to %c8 step %c1_1 {
        %0 = memref.load %arg0[%arg2, %arg3] : memref<32x8xi32>
        %1 = arith.cmpi sgt, %0, %c0_i32 : i32
        %2 = arith.select %1, %0, %c0_i32 : i32
        memref.store %2, %arg1[%arg2, %arg3] : memref<32x8xi32>
      }
    }
    return
  }
  func.func @relu_2(%arg0: memref<16x8xi32>, %arg1: memref<16x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    scf.for %arg2 = %c0 to %c16 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c8 = arith.constant 8 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg3 = %c0_0 to %c8 step %c1_1 {
        %0 = memref.load %arg0[%arg2, %arg3] : memref<16x8xi32>
        %1 = arith.cmpi sgt, %0, %c0_i32 : i32
        %2 = arith.select %1, %0, %c0_i32 : i32
        memref.store %2, %arg1[%arg2, %arg3] : memref<16x8xi32>
      }
    }
    return
  }
  func.func @relu_3(%arg0: memref<8x8xi32>, %arg1: memref<8x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %c1 = arith.constant 1 : index
    scf.for %arg2 = %c0 to %c8 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c8_1 = arith.constant 8 : index
      %c1_2 = arith.constant 1 : index
      scf.for %arg3 = %c0_0 to %c8_1 step %c1_2 {
        %0 = memref.load %arg0[%arg2, %arg3] : memref<8x8xi32>
        %1 = arith.cmpi sgt, %0, %c0_i32 : i32
        %2 = arith.select %1, %0, %c0_i32 : i32
        memref.store %2, %arg1[%arg2, %arg3] : memref<8x8xi32>
      }
    }
    return
  }
  func.func @top(%arg0: memref<32x32xi32>, %arg1: memref<32x32xi32>, %arg2: memref<32x8xi32>, %arg3: memref<32x32xi32>, %arg4: memref<32x8xi32>, %arg5: memref<16x16xi32>, %arg6: memref<16x16xi32>, %arg7: memref<16x8xi32>, %arg8: memref<16x16xi32>, %arg9: memref<16x8xi32>, %arg10: memref<8x8xi32>, %arg11: memref<8x8xi32>, %arg12: memref<8x8xi32>, %arg13: memref<8x8xi32>, %arg14: memref<8x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @single_head_attn_1(%arg0, %arg1, %arg2, %arg3, %arg4) : (memref<32x32xi32>, memref<32x32xi32>, memref<32x8xi32>, memref<32x32xi32>, memref<32x8xi32>) -> ()
    call @relu_1(%arg4, %arg4) : (memref<32x8xi32>, memref<32x8xi32>) -> ()
    call @single_head_attn_2(%arg5, %arg6, %arg7, %arg8, %arg9) : (memref<16x16xi32>, memref<16x16xi32>, memref<16x8xi32>, memref<16x16xi32>, memref<16x8xi32>) -> ()
    call @relu_2(%arg9, %arg9) : (memref<16x8xi32>, memref<16x8xi32>) -> ()
    call @single_head_attn_3(%arg10, %arg11, %arg12, %arg13, %arg14) : (memref<8x8xi32>, memref<8x8xi32>, memref<8x8xi32>, memref<8x8xi32>, memref<8x8xi32>) -> ()
    call @relu_3(%arg14, %arg14) : (memref<8x8xi32>, memref<8x8xi32>) -> ()
    return
  }
}

