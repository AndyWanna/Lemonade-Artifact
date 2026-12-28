module {
  func.func private @fn_127(%arg0: memref<8x8xi32>, %arg1: index, %arg2: memref<8x8xi32>, %arg3: index, %arg4: index, %arg5: memref<8x8xi32>) {
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      scf.for %i2 = %c0 to %c8 step %c1 {
        scf.for %i3 = %c0 to %c8 step %c1 {
          %v4 = arith.addi %arg4, %i1 : index
          %v5 = arith.addi %arg3, %i2 : index
          %v6 = memref.load %arg5[%v4, %v5] : memref<8x8xi32>
          %v7 = arith.addi %arg4, %i1 : index
          %v8 = arith.addi %arg1, %i3 : index
          %v9 = memref.load %arg2[%v7, %v8] : memref<8x8xi32>
          %v10 = arith.addi %arg1, %i3 : index
          %v11 = arith.addi %arg3, %i2 : index
          %v12 = memref.load %arg0[%v10, %v11] : memref<8x8xi32>
          %v13 = arith.muli %v9, %v12 : i32
          %v14 = arith.addi %v6, %v13 : i32
          %v15 = arith.addi %arg4, %i1 : index
          %v16 = arith.addi %arg3, %i2 : index
          memref.store %v14, %arg5[%v15, %v16] : memref<8x8xi32>
        }
      }
    }
    return
  }
  func.func private @fn_127_v1(%arg0: memref<24x24xi32>, %arg1: index, %arg2: memref<24x24xi32>, %arg3: index, %arg4: index, %arg5: memref<24x24xi32>) {
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c8 step %c1 {
      scf.for %i2 = %c0 to %c8 step %c1 {
        scf.for %i3 = %c0 to %c8 step %c1 {
          %v4 = arith.addi %arg4, %i1 : index
          %v5 = arith.addi %arg3, %i2 : index
          %v6 = memref.load %arg5[%v4, %v5] : memref<24x24xi32>
          %v7 = arith.addi %arg4, %i1 : index
          %v8 = arith.addi %arg1, %i3 : index
          %v9 = memref.load %arg2[%v7, %v8] : memref<24x24xi32>
          %v10 = arith.addi %arg1, %i3 : index
          %v11 = arith.addi %arg3, %i2 : index
          %v12 = memref.load %arg0[%v10, %v11] : memref<24x24xi32>
          %v13 = arith.muli %v9, %v12 : i32
          %v14 = arith.addi %v6, %v13 : i32
          %v15 = arith.addi %arg4, %i1 : index
          %v16 = arith.addi %arg3, %i2 : index
          memref.store %v14, %arg5[%v15, %v16] : memref<24x24xi32>
        }
      }
    }
    return
  }
  func.func @top_p0(%arg0: memref<8x8xi32>, %arg1: memref<8x8xi32>, %arg2: memref<8x8xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    func.call @fn_127(%arg0, %c0, %arg1, %c0, %c0, %arg2) : (memref<8x8xi32>, index, memref<8x8xi32>, index, index, memref<8x8xi32>) -> ()
    return
  }
  func.func @top_p1(%arg0: memref<24x24xi32>, %arg1: memref<24x24xi32>, %arg2: memref<24x24xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c8 = arith.constant 8 : index
    %c24 = arith.constant 24 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c24 step %c8 {
      scf.for %i2 = %c0 to %c24 step %c8 {
        scf.for %i3 = %c0 to %c24 step %c8 {
          func.call @fn_127_v1(%arg0, %i3, %arg1, %i2, %i1, %arg2) : (memref<24x24xi32>, index, memref<24x24xi32>, index, index, memref<24x24xi32>) -> ()
        }
      }
    }
    return
  }
}
