module {
  func.func private @fn_138(%arg0: i32, %arg1: memref<48x48xi32>, %arg2: memref<48xi32>) {
    %c47_i32 = arith.constant 47 : i32
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c48 = arith.constant 48 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c48 step %c1 {
      scf.for %i2 = %c0 to %c48 step %c1 {
        %v3 = arith.index_cast %c0_i32 : i32 to index
        %v4 = arith.cmpi eq, %i2, %v3 : index
        scf.if %v4 {
          memref.store %c0_i32, %arg2[%i1] : memref<48xi32>
        }
        %v5 = memref.load %arg2[%i1] : memref<48xi32>
        %v6 = memref.load %arg1[%i2, %i1] : memref<48x48xi32>
        %v7 = arith.addi %v5, %v6 : i32
        memref.store %v7, %arg2[%i1] : memref<48xi32>
        %v8 = arith.subi %c0, %i2 : index
        %v9 = arith.index_cast %v8 : index to i32
        %v10 = arith.addi %v9, %c47_i32 : i32
        %v11 = arith.cmpi eq, %v10, %c0_i32 : i32
        scf.if %v11 {
          %v12 = memref.load %arg2[%i1] : memref<48xi32>
          %v13 = arith.divsi %v12, %arg0 : i32
          memref.store %v13, %arg2[%i1] : memref<48xi32>
        }
      }
    }
    return
  }
  func.func private @fn_1(%arg0: i32) -> i32 {
    %c46340_i32 = arith.constant 46340 : i32
    %c15_i32 = arith.constant 15 : i32
    %c1_i32 = arith.constant 1 : i32
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    %0 = scf.for %arg1 = %c0 to %c16 step %c1 iter_args(%arg2 = %c0_i32) -> (i32) {
      %1 = arith.index_cast %arg1 : index to i32
      %2 = arith.subi %c15_i32, %1 : i32
      %3 = arith.shli %c1_i32, %2 : i32
      %4 = arith.ori %arg2, %3 : i32
      %5 = arith.cmpi sle, %4, %c46340_i32 : i32
      %6 = scf.if %5 -> (i32) {
        %7 = arith.muli %4, %4 : i32
        %8 = arith.cmpi sle, %7, %arg0 : i32
        %9 = arith.select %8, %4, %arg2 : i32
        scf.yield %9 : i32
      } else {
        scf.yield %arg2 : i32
      }
      scf.yield %6 : i32
    }
    return %0 : i32
  }
  func.func @top_p0(%arg0: i32, %arg1: memref<48x48xi32>, %arg2: memref<48x48xi32>, %arg3: memref<48xi32>, %arg4: memref<48xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c47 = arith.constant 47 : index
    %c1_i32 = arith.constant 1 : i32
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c48 = arith.constant 48 : index
    %c0 = arith.constant 0 : index
    func.call @fn_138(%arg0, %arg1, %arg3) : (i32, memref<48x48xi32>, memref<48xi32>) -> ()
    scf.for %i1 = %c0 to %c48 step %c1 {
      memref.store %c0_i32, %arg4[%i1] : memref<48xi32>
      scf.for %i2 = %c0 to %c48 step %c1 {
        %v3 = memref.load %arg4[%i1] : memref<48xi32>
        %v4 = memref.load %arg1[%i2, %i1] : memref<48x48xi32>
        %v5 = memref.load %arg3[%i1] : memref<48xi32>
        %v6 = arith.subi %v4, %v5 : i32
        %v7 = memref.load %arg1[%i2, %i1] : memref<48x48xi32>
        %v8 = memref.load %arg3[%i1] : memref<48xi32>
        %v9 = arith.subi %v7, %v8 : i32
        %v10 = arith.muli %v6, %v9 : i32
        %v11 = arith.addi %v3, %v10 : i32
        memref.store %v11, %arg4[%i1] : memref<48xi32>
      }
      %v12 = memref.load %arg4[%i1] : memref<48xi32>
      %v13 = arith.divsi %v12, %arg0 : i32
      memref.store %v13, %arg4[%i1] : memref<48xi32>
      %v14 = memref.load %arg4[%i1] : memref<48xi32>
      %v15 = func.call @fn_1(%v14) : (i32) -> i32
      memref.store %v15, %arg4[%i1] : memref<48xi32>
      %v16 = memref.load %arg4[%i1] : memref<48xi32>
      %v17 = arith.cmpi sle, %v16, %c0_i32 : i32
      scf.if %v17 {
        memref.store %c1_i32, %arg4[%i1] : memref<48xi32>
      }
    }
    scf.for %i18 = %c0 to %c48 step %c1 {
      scf.for %i19 = %c0 to %c48 step %c1 {
        %v20 = memref.load %arg1[%i18, %i19] : memref<48x48xi32>
        %v21 = memref.load %arg3[%i19] : memref<48xi32>
        %v22 = arith.subi %v20, %v21 : i32
        %v23 = func.call @fn_1(%arg0) : (i32) -> i32
        %v24 = memref.load %arg4[%i19] : memref<48xi32>
        %v25 = arith.muli %v23, %v24 : i32
        %v26 = arith.cmpi eq, %v25, %c0_i32 : i32
        %v27 = func.call @fn_1(%arg0) : (i32) -> i32
        %v28 = memref.load %arg4[%i19] : memref<48xi32>
        %v29 = arith.muli %v27, %v28 : i32
        %v30 = arith.select %v26, %c1_i32, %v29 : i32
        %v31 = arith.divsi %v22, %v30 : i32
        memref.store %v31, %arg1[%i18, %i19] : memref<48x48xi32>
      }
    }
    memref.store %c1_i32, %arg2[%c47, %c47] : memref<48x48xi32>
    return
  }
  func.func @top_p1(%arg0: i32, %arg1: memref<48x48xi32>, %arg2: memref<48x48xi32>, %arg3: memref<48xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c47_i32 = arith.constant 47 : i32
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c48 = arith.constant 48 : index
    %c0 = arith.constant 0 : index
    func.call @fn_138(%arg0, %arg1, %arg3) : (i32, memref<48x48xi32>, memref<48xi32>) -> ()
    scf.for %i1 = %c0 to %c48 step %c1 {
      scf.for %i2 = %c0 to %c48 step %c1 {
        %v3 = memref.load %arg1[%i1, %i2] : memref<48x48xi32>
        %v4 = memref.load %arg3[%i2] : memref<48xi32>
        %v5 = arith.subi %v3, %v4 : i32
        memref.store %v5, %arg1[%i1, %i2] : memref<48x48xi32>
      }
    }
    scf.for %i6 = %c0 to %c48 step %c1 {
      scf.for %i7 = %c0 to %c48 step %c1 {
        scf.for %i8 = %c0 to %c48 step %c1 {
          %v9 = arith.subi %c0, %i6 : index
          %v10 = arith.addi %v9, %i7 : index
          %v11 = arith.index_cast %c0_i32 : i32 to index
          %v12 = arith.cmpi sge, %v10, %v11 : index
          scf.if %v12 {
            %v13 = arith.index_cast %c0_i32 : i32 to index
            %v14 = arith.cmpi eq, %i8, %v13 : index
            scf.if %v14 {
              memref.store %c0_i32, %arg2[%i6, %i7] : memref<48x48xi32>
            }
            %v15 = memref.load %arg2[%i6, %i7] : memref<48x48xi32>
            %v16 = memref.load %arg1[%i8, %i6] : memref<48x48xi32>
            %v17 = memref.load %arg1[%i8, %i7] : memref<48x48xi32>
            %v18 = arith.muli %v16, %v17 : i32
            %v19 = arith.addi %v15, %v18 : i32
            memref.store %v19, %arg2[%i6, %i7] : memref<48x48xi32>
            %v20 = arith.subi %c0, %i8 : index
            %v21 = arith.index_cast %v20 : index to i32
            %v22 = arith.addi %v21, %c47_i32 : i32
            %v23 = arith.cmpi eq, %v22, %c0_i32 : i32
            scf.if %v23 {
              %v24 = memref.load %arg2[%i6, %i7] : memref<48x48xi32>
              memref.store %v24, %arg2[%i7, %i6] : memref<48x48xi32>
            }
          }
        }
      }
    }
    return
  }
  func.func @top(%a0_0: i32, %a0_1: memref<48x48xi32>, %a0_2: memref<48x48xi32>, %a0_3: memref<48xi32>, %a0_4: memref<48xi32>, %a1_0: i32, %a1_1: memref<48x48xi32>, %a1_2: memref<48x48xi32>, %a1_3: memref<48xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @top_p0(%a0_0, %a0_1, %a0_2, %a0_3, %a0_4) : (i32, memref<48x48xi32>, memref<48x48xi32>, memref<48xi32>, memref<48xi32>) -> ()
    func.call @top_p1(%a1_0, %a1_1, %a1_2, %a1_3) : (i32, memref<48x48xi32>, memref<48x48xi32>, memref<48xi32>) -> ()
    return
  }
}
