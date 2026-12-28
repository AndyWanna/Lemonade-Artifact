module {
  func.func @d0_arith_a(%arg0: memref<2xi32>, %arg1: memref<2xi32>, %arg2: i32, %arg3: i32, %arg4: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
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
  func.func @d0_top(%arg0: memref<2xi32>, %arg1: memref<2xi32>, %arg2: i32, %arg3: i32, %arg4: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @d0_arith_a(%arg0, %arg1, %arg2, %arg3, %arg4) : (memref<2xi32>, memref<2xi32>, i32, i32, i32) -> ()
    return
  }
  func.func @d1_arith_b(%arg0: memref<1xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %0 = arith.muli %arg2, %arg1 : i32
    %1 = arith.muli %0, %arg1 : i32
    %2 = arith.muli %arg3, %arg1 : i32
    %3 = arith.addi %1, %2 : i32
    %4 = arith.addi %3, %arg4 : i32
    %c0 = arith.constant 0 : index
    memref.store %4, %arg0[%c0] : memref<1xi32>
    return
  }
  func.func @d1_top(%arg0: memref<1xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @d1_arith_b(%arg0, %arg1, %arg2, %arg3, %arg4) : (memref<1xi32>, i32, i32, i32, i32) -> ()
    return
  }
  func.func @d2_arith_c(%arg0: memref<1xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %0 = arith.muli %arg2, %arg1 : i32
    %1 = arith.addi %arg3, %0 : i32
    %2 = arith.muli %arg1, %1 : i32
    %3 = arith.addi %arg4, %2 : i32
    %4 = arith.muli %arg5, %3 : i32
    %c0 = arith.constant 0 : index
    memref.store %4, %arg0[%c0] : memref<1xi32>
    return
  }
  func.func @d2_top(%arg0: memref<1xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @d2_arith_c(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) : (memref<1xi32>, i32, i32, i32, i32, i32) -> ()
    return
  }
  func.func @top(%a0_0: memref<2xi32>, %a0_1: memref<2xi32>, %a0_2: i32, %a0_3: i32, %a0_4: i32, %a1_0: memref<1xi32>, %a1_1: i32, %a1_2: i32, %a1_3: i32, %a1_4: i32, %a2_0: memref<1xi32>, %a2_1: i32, %a2_2: i32, %a2_3: i32, %a2_4: i32, %a2_5: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @d0_top(%a0_0, %a0_1, %a0_2, %a0_3, %a0_4) : (memref<2xi32>, memref<2xi32>, i32, i32, i32) -> ()
    func.call @d1_top(%a1_0, %a1_1, %a1_2, %a1_3, %a1_4) : (memref<1xi32>, i32, i32, i32, i32) -> ()
    func.call @d2_top(%a2_0, %a2_1, %a2_2, %a2_3, %a2_4, %a2_5) : (memref<1xi32>, i32, i32, i32, i32, i32) -> ()
    return
  }
}
