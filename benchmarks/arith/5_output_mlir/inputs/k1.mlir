module {
  func.func @arith_a(%arg0: memref<2xi32>, %arg1: memref<2xi32>, %arg2: i32, %arg3: i32, %arg4: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %0 = memref.load %arg1[%c0] : memref<2xi32>
    %1 = arith.muli %arg2, %0 : i32
    %2 = arith.addi %1, %arg3 : i32
    %3 = arith.muli %2, %0 : i32
    %4 = arith.addi %3, %arg4 : i32
    %c0_0 = arith.constant 0 : index
    memref.store %4, %arg0[%c0_0] : memref<2xi32>
    %c1 = arith.constant 1 : index
    %5 = memref.load %arg1[%c1] : memref<2xi32>
    %6 = arith.muli %arg2, %5 : i32
    %7 = arith.addi %6, %arg3 : i32
    %8 = arith.muli %7, %5 : i32
    %9 = arith.addi %8, %arg4 : i32
    %c1_1 = arith.constant 1 : index
    memref.store %9, %arg0[%c1_1] : memref<2xi32>
    return
  }
  func.func @top(%arg0: memref<2xi32>, %arg1: memref<2xi32>, %arg2: i32, %arg3: i32, %arg4: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @arith_a(%arg0, %arg1, %arg2, %arg3, %arg4) : (memref<2xi32>, memref<2xi32>, i32, i32, i32) -> ()
    return
  }
}
