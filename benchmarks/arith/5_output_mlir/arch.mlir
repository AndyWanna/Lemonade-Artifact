module {
  func.func private @fn_8(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) -> i32 {
    %v1 = arith.muli %arg3, %arg2 : i32
    %v2 = arith.addi %v1, %arg1 : i32
    %v3 = arith.muli %v2, %arg2 : i32
    %v4 = arith.addi %v3, %arg0 : i32
    return %v4 : i32
  }
  func.func private @fn_0(%arg0: memref<2xi32>, %arg1: memref<2xi32>, %arg2: i32, %arg3: i32, %arg4: i32) {
    %c1 = arith.constant 1 : index
    %c0 = arith.constant 0 : index
    %v1 = memref.load %arg1[%c0] : memref<2xi32>
    %v2 = func.call @fn_8(%arg4, %arg3, %v1, %arg2) : (i32, i32, i32, i32) -> i32
    memref.store %v2, %arg0[%c0] : memref<2xi32>
    %v3 = memref.load %arg1[%c1] : memref<2xi32>
    %v4 = func.call @fn_8(%arg4, %arg3, %v3, %arg2) : (i32, i32, i32, i32) -> i32
    memref.store %v4, %arg0[%c1] : memref<2xi32>
    return
  }
  func.func private @fn_2(%arg0: memref<1xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) {
    %c0 = arith.constant 0 : index
    %v1 = func.call @fn_8(%arg4, %arg3, %arg1, %arg2) : (i32, i32, i32, i32) -> i32
    memref.store %v1, %arg0[%c0] : memref<1xi32>
    return
  }
  func.func private @fn_4(%arg0: memref<1xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) {
    %c0 = arith.constant 0 : index
    %v1 = func.call @fn_8(%arg4, %arg3, %arg1, %arg2) : (i32, i32, i32, i32) -> i32
    %v2 = arith.muli %arg5, %v1 : i32
    memref.store %v2, %arg0[%c0] : memref<1xi32>
    return
  }
  func.func @top_p0(%arg0: memref<2xi32>, %arg1: memref<2xi32>, %arg2: i32, %arg3: i32, %arg4: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_0(%arg0, %arg1, %arg2, %arg3, %arg4) : (memref<2xi32>, memref<2xi32>, i32, i32, i32) -> ()
    return
  }
  func.func @top_p1(%arg0: memref<1xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_2(%arg0, %arg1, %arg2, %arg3, %arg4) : (memref<1xi32>, i32, i32, i32, i32) -> ()
    return
  }
  func.func @top_p2(%arg0: memref<1xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @fn_4(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) : (memref<1xi32>, i32, i32, i32, i32, i32) -> ()
    return
  }
  func.func @top(%a0_0: memref<2xi32>, %a0_1: memref<2xi32>, %a0_2: i32, %a0_3: i32, %a0_4: i32, %a1_0: memref<1xi32>, %a1_1: i32, %a1_2: i32, %a1_3: i32, %a1_4: i32, %a2_0: memref<1xi32>, %a2_1: i32, %a2_2: i32, %a2_3: i32, %a2_4: i32, %a2_5: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @top_p0(%a0_0, %a0_1, %a0_2, %a0_3, %a0_4) : (memref<2xi32>, memref<2xi32>, i32, i32, i32) -> ()
    func.call @top_p1(%a1_0, %a1_1, %a1_2, %a1_3, %a1_4) : (memref<1xi32>, i32, i32, i32, i32) -> ()
    func.call @top_p2(%a2_0, %a2_1, %a2_2, %a2_3, %a2_4, %a2_5) : (memref<1xi32>, i32, i32, i32, i32, i32) -> ()
    return
  }
}
