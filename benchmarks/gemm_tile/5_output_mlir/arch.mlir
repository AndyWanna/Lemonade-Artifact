module {
  func.func private @fn_119(%arg0: memref<192x256xi32>, %arg1: index, %arg2: memref<256x192xi32>, %arg3: index, %arg4: index, %arg5: memref<256x256xi32>) {
    %c32 = arith.constant 32 : index
    %c1 = arith.constant 1 : index
    %c64 = arith.constant 64 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c64 step %c1 {
      scf.for %i2 = %c0 to %c32 step %c1 {
        scf.for %i3 = %c0 to %c32 step %c1 {
          %v4 = arith.addi %arg4, %i2 : index
          %v5 = arith.addi %arg3, %i1 : index
          %v6 = memref.load %arg5[%v4, %v5] : memref<256x256xi32>
          %v7 = arith.addi %arg4, %i2 : index
          %v8 = arith.addi %arg1, %i3 : index
          %v9 = memref.load %arg2[%v7, %v8] : memref<256x192xi32>
          %v10 = arith.addi %arg1, %i3 : index
          %v11 = arith.addi %arg3, %i1 : index
          %v12 = memref.load %arg0[%v10, %v11] : memref<192x256xi32>
          %v13 = arith.muli %v9, %v12 : i32
          %v14 = arith.addi %v6, %v13 : i32
          %v15 = arith.addi %arg4, %i2 : index
          %v16 = arith.addi %arg3, %i1 : index
          memref.store %v14, %arg5[%v15, %v16] : memref<256x256xi32>
        }
      }
    }
    return
  }
  func.func private @fn_0(%arg0: memref<256x256xi32>, %arg1: memref<256x192xi32>, %arg2: memref<192x256xi32>) {
    %c128 = arith.constant 128 : index
    %c32 = arith.constant 32 : index
    %c96 = arith.constant 96 : index
    %c64 = arith.constant 64 : index
    %c192 = arith.constant 192 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c192 step %c64 {
      scf.for %i2 = %c0 to %c96 step %c32 {
        scf.for %i3 = %c0 to %c128 step %c32 {
          func.call @fn_119(%arg2, %i3, %arg1, %i1, %i2, %arg0) : (memref<192x256xi32>, index, memref<256x192xi32>, index, index, memref<256x256xi32>) -> ()
        }
      }
    }
    return
  }
  func.func private @fn_2(%arg0: memref<256x256xi32>, %arg1: memref<256x192xi32>, %arg2: memref<192x256xi32>) {
    %c96 = arith.constant 96 : index
    %c32 = arith.constant 32 : index
    %c128 = arith.constant 128 : index
    %c64 = arith.constant 64 : index
    %c256 = arith.constant 256 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c256 step %c64 {
      scf.for %i2 = %c0 to %c128 step %c32 {
        scf.for %i3 = %c0 to %c96 step %c32 {
          func.call @fn_119(%arg2, %i3, %arg1, %i1, %i2, %arg0) : (memref<192x256xi32>, index, memref<256x192xi32>, index, index, memref<256x256xi32>) -> ()
        }
      }
    }
    return
  }
  func.func private @fn_4(%arg0: memref<256x256xi32>, %arg1: memref<256x192xi32>, %arg2: memref<192x256xi32>) {
    %c192 = arith.constant 192 : index
    %c32 = arith.constant 32 : index
    %c256 = arith.constant 256 : index
    %c64 = arith.constant 64 : index
    %c128 = arith.constant 128 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c128 step %c64 {
      scf.for %i2 = %c0 to %c256 step %c32 {
        scf.for %i3 = %c0 to %c192 step %c32 {
          func.call @fn_119(%arg2, %i3, %arg1, %i1, %i2, %arg0) : (memref<192x256xi32>, index, memref<256x192xi32>, index, index, memref<256x256xi32>) -> ()
        }
      }
    }
    return
  }
  func.func @top_p0(%arg0: memref<256x256xi32>, %arg1: memref<256x192xi32>, %arg2: memref<192x256xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_0(%arg0, %arg1, %arg2) : (memref<256x256xi32>, memref<256x192xi32>, memref<192x256xi32>) -> ()
    return
  }
  func.func @top_p1(%arg0: memref<256x256xi32>, %arg1: memref<256x192xi32>, %arg2: memref<192x256xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_2(%arg0, %arg1, %arg2) : (memref<256x256xi32>, memref<256x192xi32>, memref<192x256xi32>) -> ()
    return
  }
  func.func @top_p2(%arg0: memref<256x256xi32>, %arg1: memref<256x192xi32>, %arg2: memref<192x256xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_4(%arg0, %arg1, %arg2) : (memref<256x256xi32>, memref<256x192xi32>, memref<192x256xi32>) -> ()
    return
  }
  func.func @top(%a0_0: memref<256x256xi32>, %a0_1: memref<256x192xi32>, %a0_2: memref<192x256xi32>, %a1_0: memref<256x256xi32>, %a1_1: memref<256x192xi32>, %a1_2: memref<192x256xi32>, %a2_0: memref<256x256xi32>, %a2_1: memref<256x192xi32>, %a2_2: memref<192x256xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @top_p0(%a0_0, %a0_1, %a0_2) : (memref<256x256xi32>, memref<256x192xi32>, memref<192x256xi32>) -> ()
    func.call @top_p1(%a1_0, %a1_1, %a1_2) : (memref<256x256xi32>, memref<256x192xi32>, memref<192x256xi32>) -> ()
    func.call @top_p2(%a2_0, %a2_1, %a2_2) : (memref<256x256xi32>, memref<256x192xi32>, memref<192x256xi32>) -> ()
    return
  }
}
