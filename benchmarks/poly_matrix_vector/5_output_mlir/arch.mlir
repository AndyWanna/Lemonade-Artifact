module {
  func.func private @fn_507(%arg0: memref<64xi32>, %arg1: memref<64x64xi32>, %arg2: memref<64xi32>) {
    %c1 = arith.constant 1 : index
    %c64 = arith.constant 64 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c64 step %c1 {
      scf.for %i2 = %c0 to %c64 step %c1 {
        %v3 = memref.load %arg2[%i1] : memref<64xi32>
        %v4 = memref.load %arg1[%i1, %i2] : memref<64x64xi32>
        %v5 = memref.load %arg0[%i2] : memref<64xi32>
        %v6 = arith.muli %v4, %v5 : i32
        %v7 = arith.addi %v3, %v6 : i32
        memref.store %v7, %arg2[%i1] : memref<64xi32>
      }
    }
    return
  }
  func.func private @transpose_64x64(%arg0: memref<64x64xi32>, %arg1: memref<64x64xi32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %cr = arith.constant 64 : index
    %cc = arith.constant 64 : index
    scf.for %i = %c0 to %cr step %c1 {
      scf.for %j = %c0 to %cc step %c1 {
        %v = memref.load %arg0[%i, %j] : memref<64x64xi32>
        memref.store %v, %arg1[%j, %i] : memref<64x64xi32>
      }
    }
    return
  }
  func.func @top_p0(%arg0: memref<64x64xi32>, %arg1: memref<64xi32>, %arg2: memref<64xi32>, %arg3: memref<64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %tr1 = memref.alloca() : memref<64x64xi32>
    func.call @fn_507(%arg1, %arg0, %arg3) : (memref<64xi32>, memref<64x64xi32>, memref<64xi32>) -> ()
    func.call @transpose_64x64(%arg0, %tr1) : (memref<64x64xi32>, memref<64x64xi32>) -> ()
    func.call @fn_507(%arg3, %tr1, %arg2) : (memref<64xi32>, memref<64x64xi32>, memref<64xi32>) -> ()
    return
  }
  func.func @top_p1(%arg0: memref<64x64xi32>, %arg1: memref<64xi32>, %arg2: memref<64xi32>, %arg3: memref<64xi32>, %arg4: memref<64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c1 = arith.constant 1 : index
    %c64 = arith.constant 64 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c64 step %c1 {
      scf.for %i2 = %c0 to %c64 step %c1 {
        %v3 = memref.load %arg1[%i2] : memref<64xi32>
        %v4 = memref.load %arg4[%i1] : memref<64xi32>
        %v5 = memref.load %arg0[%i1, %i2] : memref<64x64xi32>
        %v6 = arith.muli %v4, %v5 : i32
        %v7 = arith.addi %v3, %v6 : i32
        memref.store %v7, %arg1[%i2] : memref<64xi32>
        %v8 = memref.load %arg2[%i1] : memref<64xi32>
        %v9 = memref.load %arg0[%i1, %i2] : memref<64x64xi32>
        %v10 = memref.load %arg3[%i2] : memref<64xi32>
        %v11 = arith.muli %v9, %v10 : i32
        %v12 = arith.addi %v8, %v11 : i32
        memref.store %v12, %arg2[%i1] : memref<64xi32>
      }
    }
    return
  }
  func.func @top_p2(%arg0: i32, %arg1: i32, %arg2: memref<64x64xi32>, %arg3: memref<64x64xi32>, %arg4: memref<64xi32>, %arg5: memref<64xi32>, %arg6: memref<64xi32>, %arg7: memref<64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c1 = arith.constant 1 : index
    %c64 = arith.constant 64 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c64 step %c1 {
      scf.for %i2 = %c0 to %c64 step %c1 {
        %v3 = memref.load %arg6[%i1] : memref<64xi32>
        %v4 = memref.load %arg2[%i1, %i2] : memref<64x64xi32>
        %v5 = arith.muli %arg0, %v4 : i32
        %v6 = memref.load %arg4[%i2] : memref<64xi32>
        %v7 = arith.muli %v5, %v6 : i32
        %v8 = arith.addi %v3, %v7 : i32
        memref.store %v8, %arg6[%i1] : memref<64xi32>
      }
    }
    scf.for %i9 = %c0 to %c64 step %c1 {
      scf.for %i10 = %c0 to %c64 step %c1 {
        %v11 = memref.load %arg7[%i9] : memref<64xi32>
        %v12 = memref.load %arg3[%i9, %i10] : memref<64x64xi32>
        %v13 = arith.muli %arg1, %v12 : i32
        %v14 = memref.load %arg4[%i10] : memref<64xi32>
        %v15 = arith.muli %v13, %v14 : i32
        %v16 = arith.addi %v11, %v15 : i32
        memref.store %v16, %arg7[%i9] : memref<64xi32>
      }
    }
    scf.for %i17 = %c0 to %c64 step %c1 {
      %v18 = memref.load %arg6[%i17] : memref<64xi32>
      %v19 = memref.load %arg7[%i17] : memref<64xi32>
      %v20 = arith.addi %v18, %v19 : i32
      memref.store %v20, %arg5[%i17] : memref<64xi32>
    }
    return
  }
  func.func @top_p3(%arg0: memref<64xi32>, %arg1: memref<64xi32>, %arg2: memref<64xi32>, %arg3: memref<64xi32>, %arg4: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %tr1 = memref.alloca() : memref<64x64xi32>
    func.call @fn_507(%arg2, %arg4, %arg0) : (memref<64xi32>, memref<64x64xi32>, memref<64xi32>) -> ()
    func.call @transpose_64x64(%arg4, %tr1) : (memref<64x64xi32>, memref<64x64xi32>) -> ()
    func.call @fn_507(%arg3, %tr1, %arg1) : (memref<64xi32>, memref<64x64xi32>, memref<64xi32>) -> ()
    return
  }
  func.func @top(%a0_0: memref<64x64xi32>, %a0_1: memref<64xi32>, %a0_2: memref<64xi32>, %a0_3: memref<64xi32>, %a1_0: memref<64x64xi32>, %a1_1: memref<64xi32>, %a1_2: memref<64xi32>, %a1_3: memref<64xi32>, %a1_4: memref<64xi32>, %a2_0: i32, %a2_1: i32, %a2_2: memref<64x64xi32>, %a2_3: memref<64x64xi32>, %a2_4: memref<64xi32>, %a2_5: memref<64xi32>, %a2_6: memref<64xi32>, %a2_7: memref<64xi32>, %a3_0: memref<64xi32>, %a3_1: memref<64xi32>, %a3_2: memref<64xi32>, %a3_3: memref<64xi32>, %a3_4: memref<64x64xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @top_p0(%a0_0, %a0_1, %a0_2, %a0_3) : (memref<64x64xi32>, memref<64xi32>, memref<64xi32>, memref<64xi32>) -> ()
    func.call @top_p1(%a1_0, %a1_1, %a1_2, %a1_3, %a1_4) : (memref<64x64xi32>, memref<64xi32>, memref<64xi32>, memref<64xi32>, memref<64xi32>) -> ()
    func.call @top_p2(%a2_0, %a2_1, %a2_2, %a2_3, %a2_4, %a2_5, %a2_6, %a2_7) : (i32, i32, memref<64x64xi32>, memref<64x64xi32>, memref<64xi32>, memref<64xi32>, memref<64xi32>, memref<64xi32>) -> ()
    func.call @top_p3(%a3_0, %a3_1, %a3_2, %a3_3, %a3_4) : (memref<64xi32>, memref<64xi32>, memref<64xi32>, memref<64xi32>, memref<64x64xi32>) -> ()
    return
  }
}
