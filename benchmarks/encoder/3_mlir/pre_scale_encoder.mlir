module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.endianness", "little">, #dlti.dl_entry<i64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f80, dense<128> : vector<2xi32>>, #dlti.dl_entry<i1, dense<8> : vector<2xi32>>, #dlti.dl_entry<i8, dense<8> : vector<2xi32>>, #dlti.dl_entry<i16, dense<16> : vector<2xi32>>, #dlti.dl_entry<i32, dense<32> : vector<2xi32>>, #dlti.dl_entry<f16, dense<16> : vector<2xi32>>, #dlti.dl_entry<f64, dense<64> : vector<2xi32>>, #dlti.dl_entry<f128, dense<128> : vector<2xi32>>>, llvm.data_layout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128", llvm.target_triple = "x86_64-unknown-linux-gnu", "polygeist.target-cpu" = "x86-64", "polygeist.target-features" = "+cx8,+fxsr,+mmx,+sse,+sse2,+x87", "polygeist.tune-cpu" = "generic"} {
  func.func @softmax_1(%arg0: memref<32x32xi32>, %arg1: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %0 = affine.load %arg0[0, 0] : memref<32x32xi32>
    %1 = arith.addi %0, %arg1 : i32
    affine.store %1, %arg0[0, 0] : memref<32x32xi32>
    return
  }
  func.func @softmax_2(%arg0: memref<16x16xi32>, %arg1: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %0 = affine.load %arg0[0, 0] : memref<16x16xi32>
    %1 = arith.addi %0, %arg1 : i32
    affine.store %1, %arg0[0, 0] : memref<16x16xi32>
    return
  }
  func.func @softmax_3(%arg0: memref<8x8xi32>, %arg1: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %0 = affine.load %arg0[0, 0] : memref<8x8xi32>
    %1 = arith.addi %0, %arg1 : i32
    affine.store %1, %arg0[0, 0] : memref<8x8xi32>
    return
  }
  func.func @single_head_attn_1(%arg0: memref<32x32xi32>, %arg1: memref<32x32xi32>, %arg2: memref<32x8xi32>, %arg3: memref<32x32xi32>, %arg4: memref<32x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c32_i32 = arith.constant 32 : i32
    affine.for %arg5 = 0 to 32 {
      affine.for %arg6 = 0 to 32 {
        affine.for %arg7 = 0 to 32 {
          %0 = affine.load %arg3[%arg5, %arg6] : memref<32x32xi32>
          %1 = affine.load %arg0[%arg5, %arg7] : memref<32x32xi32>
          %2 = affine.load %arg1[%arg7, %arg6] : memref<32x32xi32>
          %3 = arith.muli %1, %2 : i32
          %4 = arith.addi %0, %3 : i32
          affine.store %4, %arg3[%arg5, %arg6] : memref<32x32xi32>
        }
      }
    }
    call @softmax_1(%arg3, %c32_i32) : (memref<32x32xi32>, i32) -> ()
    affine.for %arg5 = 0 to 32 {
      affine.for %arg6 = 0 to 8 {
        affine.for %arg7 = 0 to 32 {
          %0 = affine.load %arg4[%arg5, %arg6] : memref<32x8xi32>
          %1 = affine.load %arg3[%arg5, %arg7] : memref<32x32xi32>
          %2 = affine.load %arg2[%arg7, %arg6] : memref<32x8xi32>
          %3 = arith.muli %1, %2 : i32
          %4 = arith.addi %0, %3 : i32
          affine.store %4, %arg4[%arg5, %arg6] : memref<32x8xi32>
        }
      }
    }
    return
  }
  func.func @single_head_attn_2(%arg0: memref<16x16xi32>, %arg1: memref<16x16xi32>, %arg2: memref<16x8xi32>, %arg3: memref<16x16xi32>, %arg4: memref<16x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c16_i32 = arith.constant 16 : i32
    affine.for %arg5 = 0 to 16 {
      affine.for %arg6 = 0 to 16 {
        affine.for %arg7 = 0 to 16 {
          %0 = affine.load %arg3[%arg5, %arg6] : memref<16x16xi32>
          %1 = affine.load %arg0[%arg5, %arg7] : memref<16x16xi32>
          %2 = affine.load %arg1[%arg7, %arg6] : memref<16x16xi32>
          %3 = arith.muli %1, %2 : i32
          %4 = arith.addi %0, %3 : i32
          affine.store %4, %arg3[%arg5, %arg6] : memref<16x16xi32>
        }
      }
    }
    call @softmax_2(%arg3, %c16_i32) : (memref<16x16xi32>, i32) -> ()
    affine.for %arg5 = 0 to 16 {
      affine.for %arg6 = 0 to 8 {
        affine.for %arg7 = 0 to 16 {
          %0 = affine.load %arg4[%arg5, %arg6] : memref<16x8xi32>
          %1 = affine.load %arg3[%arg5, %arg7] : memref<16x16xi32>
          %2 = affine.load %arg2[%arg7, %arg6] : memref<16x8xi32>
          %3 = arith.muli %1, %2 : i32
          %4 = arith.addi %0, %3 : i32
          affine.store %4, %arg4[%arg5, %arg6] : memref<16x8xi32>
        }
      }
    }
    return
  }
  func.func @single_head_attn_3(%arg0: memref<8x8xi32>, %arg1: memref<8x8xi32>, %arg2: memref<8x8xi32>, %arg3: memref<8x8xi32>, %arg4: memref<8x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c8_i32 = arith.constant 8 : i32
    affine.for %arg5 = 0 to 8 {
      affine.for %arg6 = 0 to 8 {
        affine.for %arg7 = 0 to 8 {
          %0 = affine.load %arg3[%arg5, %arg6] : memref<8x8xi32>
          %1 = affine.load %arg0[%arg5, %arg7] : memref<8x8xi32>
          %2 = affine.load %arg1[%arg7, %arg6] : memref<8x8xi32>
          %3 = arith.muli %1, %2 : i32
          %4 = arith.addi %0, %3 : i32
          affine.store %4, %arg3[%arg5, %arg6] : memref<8x8xi32>
        }
      }
    }
    call @softmax_3(%arg3, %c8_i32) : (memref<8x8xi32>, i32) -> ()
    affine.for %arg5 = 0 to 8 {
      affine.for %arg6 = 0 to 8 {
        affine.for %arg7 = 0 to 8 {
          %0 = affine.load %arg4[%arg5, %arg6] : memref<8x8xi32>
          %1 = affine.load %arg3[%arg5, %arg7] : memref<8x8xi32>
          %2 = affine.load %arg2[%arg7, %arg6] : memref<8x8xi32>
          %3 = arith.muli %1, %2 : i32
          %4 = arith.addi %0, %3 : i32
          affine.store %4, %arg4[%arg5, %arg6] : memref<8x8xi32>
        }
      }
    }
    return
  }
  func.func @relu_1(%arg0: memref<32x8xi32>, %arg1: memref<32x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    affine.for %arg2 = 0 to 32 {
      affine.for %arg3 = 0 to 8 {
        %0 = affine.load %arg0[%arg2, %arg3] : memref<32x8xi32>
        %1 = arith.cmpi sgt, %0, %c0_i32 : i32
        %2 = scf.if %1 -> (i32) {
          scf.yield %0 : i32
        } else {
          scf.yield %c0_i32 : i32
        }
        affine.store %2, %arg1[%arg2, %arg3] : memref<32x8xi32>
      }
    }
    return
  }
  func.func @relu_2(%arg0: memref<16x8xi32>, %arg1: memref<16x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    affine.for %arg2 = 0 to 16 {
      affine.for %arg3 = 0 to 8 {
        %0 = affine.load %arg0[%arg2, %arg3] : memref<16x8xi32>
        %1 = arith.cmpi sgt, %0, %c0_i32 : i32
        %2 = scf.if %1 -> (i32) {
          scf.yield %0 : i32
        } else {
          scf.yield %c0_i32 : i32
        }
        affine.store %2, %arg1[%arg2, %arg3] : memref<16x8xi32>
      }
    }
    return
  }
  func.func @relu_3(%arg0: memref<8x8xi32>, %arg1: memref<8x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    affine.for %arg2 = 0 to 8 {
      affine.for %arg3 = 0 to 8 {
        %0 = affine.load %arg0[%arg2, %arg3] : memref<8x8xi32>
        %1 = arith.cmpi sgt, %0, %c0_i32 : i32
        %2 = scf.if %1 -> (i32) {
          scf.yield %0 : i32
        } else {
          scf.yield %c0_i32 : i32
        }
        affine.store %2, %arg1[%arg2, %arg3] : memref<8x8xi32>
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
