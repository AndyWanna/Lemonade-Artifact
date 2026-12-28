module {
  func.func private @fn_255(%arg0: memref<64x64xi32>, %arg1: memref<64x64xi32>, %arg2: memref<64x64xi32>) {
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c64 = arith.constant 64 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c64 step %c1 {
      scf.for %i2 = %c0 to %c64 step %c1 {
        scf.for %i3 = %c0 to %c64 step %c1 {
          %v4 = arith.index_cast %c0_i32 : i32 to index
          %v5 = arith.cmpi eq, %i3, %v4 : index
          scf.if %v5 {
            memref.store %c0_i32, %arg2[%i1, %i2] : memref<64x64xi32>
          }
          %v6 = memref.load %arg2[%i1, %i2] : memref<64x64xi32>
          %v7 = memref.load %arg1[%i1, %i3] : memref<64x64xi32>
          %v8 = memref.load %arg0[%i3, %i2] : memref<64x64xi32>
          %v9 = arith.muli %v7, %v8 : i32
          %v10 = arith.addi %v6, %v9 : i32
          memref.store %v10, %arg2[%i1, %i2] : memref<64x64xi32>
        }
      }
    }
    return
  }
  func.func @top_p0(%arg0: i32, %arg1: i32, %arg2: memref<64x64xi32>, %arg3: memref<64x64xi32>, %arg4: memref<64x64xi32>, %arg5: memref<64x64xi32>, %arg6: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c64 = arith.constant 64 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c64 step %c1 {
      scf.for %i2 = %c0 to %c64 step %c1 {
        scf.for %i3 = %c0 to %c64 step %c1 {
          %v4 = arith.index_cast %c0_i32 : i32 to index
          %v5 = arith.cmpi eq, %i3, %v4 : index
          scf.if %v5 {
            memref.store %c0_i32, %arg2[%i1, %i2] : memref<64x64xi32>
          }
          %v6 = memref.load %arg2[%i1, %i2] : memref<64x64xi32>
          %v7 = memref.load %arg3[%i1, %i3] : memref<64x64xi32>
          %v8 = arith.muli %arg0, %v7 : i32
          %v9 = memref.load %arg4[%i3, %i2] : memref<64x64xi32>
          %v10 = arith.muli %v8, %v9 : i32
          %v11 = arith.addi %v6, %v10 : i32
          memref.store %v11, %arg2[%i1, %i2] : memref<64x64xi32>
        }
      }
    }
    scf.for %i12 = %c0 to %c64 step %c1 {
      scf.for %i13 = %c0 to %c64 step %c1 {
        scf.for %i14 = %c0 to %c64 step %c1 {
          %v15 = arith.index_cast %c0_i32 : i32 to index
          %v16 = arith.cmpi eq, %i14, %v15 : index
          scf.if %v16 {
            %v17 = memref.load %arg6[%i12, %i13] : memref<64x64xi32>
            %v18 = arith.muli %v17, %arg1 : i32
            memref.store %v18, %arg6[%i12, %i13] : memref<64x64xi32>
          }
          %v19 = memref.load %arg6[%i12, %i13] : memref<64x64xi32>
          %v20 = memref.load %arg2[%i12, %i14] : memref<64x64xi32>
          %v21 = memref.load %arg5[%i14, %i13] : memref<64x64xi32>
          %v22 = arith.muli %v20, %v21 : i32
          %v23 = arith.addi %v19, %v22 : i32
          memref.store %v23, %arg6[%i12, %i13] : memref<64x64xi32>
        }
      }
    }
    return
  }
  func.func @top_p1(%arg0: memref<64x64xi32>, %arg1: memref<64x64xi32>, %arg2: memref<64x64xi32>, %arg3: memref<64x64xi32>, %arg4: memref<64x64xi32>, %arg5: memref<64x64xi32>, %arg6: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_255(%arg2, %arg1, %arg0) : (memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>) -> ()
    func.call @fn_255(%arg5, %arg4, %arg3) : (memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>) -> ()
    func.call @fn_255(%arg3, %arg0, %arg6) : (memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>) -> ()
    return
  }
  func.func @top_p2(%arg0: i32, %arg1: i32, %arg2: memref<64x64xi32>, %arg3: memref<64x64xi32>, %arg4: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c64 = arith.constant 64 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c64 step %c1 {
      scf.for %i2 = %c0 to %c64 step %c1 {
        scf.for %i3 = %c0 to %c64 step %c1 {
          %v4 = arith.index_cast %c0_i32 : i32 to index
          %v5 = arith.cmpi eq, %i3, %v4 : index
          scf.if %v5 {
            %v6 = memref.load %arg2[%i1, %i2] : memref<64x64xi32>
            %v7 = arith.muli %v6, %arg1 : i32
            memref.store %v7, %arg2[%i1, %i2] : memref<64x64xi32>
          }
          %v8 = memref.load %arg2[%i1, %i2] : memref<64x64xi32>
          %v9 = memref.load %arg3[%i1, %i3] : memref<64x64xi32>
          %v10 = arith.muli %arg0, %v9 : i32
          %v11 = memref.load %arg4[%i3, %i2] : memref<64x64xi32>
          %v12 = arith.muli %v10, %v11 : i32
          %v13 = arith.addi %v8, %v12 : i32
          memref.store %v13, %arg2[%i1, %i2] : memref<64x64xi32>
        }
      }
    }
    return
  }
  func.func @top(%a0_0: i32, %a0_1: i32, %a0_2: memref<64x64xi32>, %a0_3: memref<64x64xi32>, %a0_4: memref<64x64xi32>, %a0_5: memref<64x64xi32>, %a0_6: memref<64x64xi32>, %a1_0: memref<64x64xi32>, %a1_1: memref<64x64xi32>, %a1_2: memref<64x64xi32>, %a1_3: memref<64x64xi32>, %a1_4: memref<64x64xi32>, %a1_5: memref<64x64xi32>, %a1_6: memref<64x64xi32>, %a2_0: i32, %a2_1: i32, %a2_2: memref<64x64xi32>, %a2_3: memref<64x64xi32>, %a2_4: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @top_p0(%a0_0, %a0_1, %a0_2, %a0_3, %a0_4, %a0_5, %a0_6) : (i32, i32, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>) -> ()
    func.call @top_p1(%a1_0, %a1_1, %a1_2, %a1_3, %a1_4, %a1_5, %a1_6) : (memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>) -> ()
    func.call @top_p2(%a2_0, %a2_1, %a2_2, %a2_3, %a2_4) : (i32, i32, memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>) -> ()
    return
  }
}
