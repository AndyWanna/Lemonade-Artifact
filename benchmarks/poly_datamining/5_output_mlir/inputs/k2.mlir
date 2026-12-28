module {
  func.func @top(%arg0: i32, %arg1: memref<48x48xi32>, %arg2: memref<48x48xi32>, %arg3: memref<48xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c48 = arith.constant 48 : index
    %c1 = arith.constant 1 : index
    scf.for %arg4 = %c0 to %c48 step %c1 {
      %c0_6 = arith.constant 0 : index
      %c48_7 = arith.constant 48 : index
      %c1_8 = arith.constant 1 : index
      scf.for %arg5 = %c0_6 to %c48_7 step %c1_8 {
        %c0_9 = arith.constant 0 : index
        %0 = arith.cmpi eq, %arg5, %c0_9 : index
        scf.if %0 {
          memref.store %c0_i32, %arg3[%arg4] : memref<48xi32>
        }
        %1 = memref.load %arg3[%arg4] : memref<48xi32>
        %2 = memref.load %arg1[%arg5, %arg4] : memref<48x48xi32>
        %3 = arith.addi %1, %2 : i32
        memref.store %3, %arg3[%arg4] : memref<48xi32>
        %4 = memref.load %arg3[%arg4] : memref<48xi32>
        %5 = arith.divsi %4, %arg0 : i32
        %c0_10 = arith.constant 0 : index
        %c-1 = arith.constant -1 : index
        %6 = arith.muli %arg5, %c-1 : index
        %c47 = arith.constant 47 : index
        %7 = arith.addi %6, %c47 : index
        %8 = arith.cmpi eq, %7, %c0_10 : index
        scf.if %8 {
          memref.store %5, %arg3[%arg4] : memref<48xi32>
        }
      }
    }
    %c0_0 = arith.constant 0 : index
    %c48_1 = arith.constant 48 : index
    %c1_2 = arith.constant 1 : index
    scf.for %arg4 = %c0_0 to %c48_1 step %c1_2 {
      %c0_6 = arith.constant 0 : index
      %c48_7 = arith.constant 48 : index
      %c1_8 = arith.constant 1 : index
      scf.for %arg5 = %c0_6 to %c48_7 step %c1_8 {
        %0 = memref.load %arg1[%arg4, %arg5] : memref<48x48xi32>
        %1 = memref.load %arg3[%arg5] : memref<48xi32>
        %2 = arith.subi %0, %1 : i32
        memref.store %2, %arg1[%arg4, %arg5] : memref<48x48xi32>
      }
    }
    %c0_3 = arith.constant 0 : index
    %c48_4 = arith.constant 48 : index
    %c1_5 = arith.constant 1 : index
    scf.for %arg4 = %c0_3 to %c48_4 step %c1_5 {
      %c0_6 = arith.constant 0 : index
      %c48_7 = arith.constant 48 : index
      %c1_8 = arith.constant 1 : index
      scf.for %arg5 = %c0_6 to %c48_7 step %c1_8 {
        %c0_9 = arith.constant 0 : index
        %c48_10 = arith.constant 48 : index
        %c1_11 = arith.constant 1 : index
        scf.for %arg6 = %c0_9 to %c48_10 step %c1_11 {
          %c0_12 = arith.constant 0 : index
          %c-1 = arith.constant -1 : index
          %0 = arith.muli %arg4, %c-1 : index
          %1 = arith.addi %0, %arg5 : index
          %2 = arith.cmpi sge, %1, %c0_12 : index
          scf.if %2 {
            %c0_13 = arith.constant 0 : index
            %3 = arith.cmpi eq, %arg6, %c0_13 : index
            scf.if %3 {
              memref.store %c0_i32, %arg2[%arg4, %arg5] : memref<48x48xi32>
            }
            %4 = memref.load %arg2[%arg4, %arg5] : memref<48x48xi32>
            %5 = memref.load %arg1[%arg6, %arg4] : memref<48x48xi32>
            %6 = memref.load %arg1[%arg6, %arg5] : memref<48x48xi32>
            %7 = arith.muli %5, %6 : i32
            %8 = arith.addi %4, %7 : i32
            memref.store %8, %arg2[%arg4, %arg5] : memref<48x48xi32>
            %9 = memref.load %arg2[%arg4, %arg5] : memref<48x48xi32>
            %c0_14 = arith.constant 0 : index
            %c-1_15 = arith.constant -1 : index
            %10 = arith.muli %arg6, %c-1_15 : index
            %c47 = arith.constant 47 : index
            %11 = arith.addi %10, %c47 : index
            %12 = arith.cmpi eq, %11, %c0_14 : index
            scf.if %12 {
              memref.store %9, %arg2[%arg5, %arg4] : memref<48x48xi32>
            }
          }
        }
      }
    }
    return
  }
}
