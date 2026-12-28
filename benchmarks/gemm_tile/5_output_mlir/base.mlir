module {
  func.func @d0_polyhedral_loop_a(%arg0: memref<96x192xi32>, %arg1: memref<96x128xi32>, %arg2: memref<128x192xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c96 = arith.constant 96 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c96 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c192 = arith.constant 192 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg4 = %c0_0 to %c192 step %c1_1 {
        %c0_2 = arith.constant 0 : index
        %c128 = arith.constant 128 : index
        %c1_3 = arith.constant 1 : index
        scf.for %arg5 = %c0_2 to %c128 step %c1_3 {
          %0 = memref.load %arg1[%arg3, %arg5] : memref<96x128xi32>
          %1 = memref.load %arg2[%arg5, %arg4] : memref<128x192xi32>
          %2 = arith.muli %0, %1 : i32
          %3 = memref.load %arg0[%arg3, %arg4] : memref<96x192xi32>
          %4 = arith.addi %3, %2 : i32
          memref.store %4, %arg0[%arg3, %arg4] : memref<96x192xi32>
        }
      }
    }
    return
  }
  func.func @d0_top(%arg0: memref<96x192xi32>, %arg1: memref<96x128xi32>, %arg2: memref<128x192xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @d0_polyhedral_loop_a(%arg0, %arg1, %arg2) : (memref<96x192xi32>, memref<96x128xi32>, memref<128x192xi32>) -> ()
    return
  }
  func.func @d1_polyhedral_loop_b(%arg0: memref<128x256xi32>, %arg1: memref<128x96xi32>, %arg2: memref<96x256xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c128 = arith.constant 128 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c128 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c256 = arith.constant 256 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg4 = %c0_0 to %c256 step %c1_1 {
        %c0_2 = arith.constant 0 : index
        %c96 = arith.constant 96 : index
        %c1_3 = arith.constant 1 : index
        scf.for %arg5 = %c0_2 to %c96 step %c1_3 {
          %0 = memref.load %arg1[%arg3, %arg5] : memref<128x96xi32>
          %1 = memref.load %arg2[%arg5, %arg4] : memref<96x256xi32>
          %2 = arith.muli %0, %1 : i32
          %3 = memref.load %arg0[%arg3, %arg4] : memref<128x256xi32>
          %4 = arith.addi %3, %2 : i32
          memref.store %4, %arg0[%arg3, %arg4] : memref<128x256xi32>
        }
      }
    }
    return
  }
  func.func @d1_top(%arg0: memref<128x256xi32>, %arg1: memref<128x96xi32>, %arg2: memref<96x256xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @d1_polyhedral_loop_b(%arg0, %arg1, %arg2) : (memref<128x256xi32>, memref<128x96xi32>, memref<96x256xi32>) -> ()
    return
  }
  func.func @d2_polyhedral_loop_c(%arg0: memref<256x128xi32>, %arg1: memref<256x192xi32>, %arg2: memref<192x128xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c256 = arith.constant 256 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %c256 step %c1 {
      %c0_0 = arith.constant 0 : index
      %c128 = arith.constant 128 : index
      %c1_1 = arith.constant 1 : index
      scf.for %arg4 = %c0_0 to %c128 step %c1_1 {
        %c0_2 = arith.constant 0 : index
        %c192 = arith.constant 192 : index
        %c1_3 = arith.constant 1 : index
        scf.for %arg5 = %c0_2 to %c192 step %c1_3 {
          %0 = memref.load %arg1[%arg3, %arg5] : memref<256x192xi32>
          %1 = memref.load %arg2[%arg5, %arg4] : memref<192x128xi32>
          %2 = arith.muli %0, %1 : i32
          %3 = memref.load %arg0[%arg3, %arg4] : memref<256x128xi32>
          %4 = arith.addi %3, %2 : i32
          memref.store %4, %arg0[%arg3, %arg4] : memref<256x128xi32>
        }
      }
    }
    return
  }
  func.func @d2_top(%arg0: memref<256x128xi32>, %arg1: memref<256x192xi32>, %arg2: memref<192x128xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    call @d2_polyhedral_loop_c(%arg0, %arg1, %arg2) : (memref<256x128xi32>, memref<256x192xi32>, memref<192x128xi32>) -> ()
    return
  }
  func.func @top(%a0_0: memref<96x192xi32>, %a0_1: memref<96x128xi32>, %a0_2: memref<128x192xi32>, %a1_0: memref<128x256xi32>, %a1_1: memref<128x96xi32>, %a1_2: memref<96x256xi32>, %a2_0: memref<256x128xi32>, %a2_1: memref<256x192xi32>, %a2_2: memref<192x128xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @d0_top(%a0_0, %a0_1, %a0_2) : (memref<96x192xi32>, memref<96x128xi32>, memref<128x192xi32>) -> ()
    func.call @d1_top(%a1_0, %a1_1, %a1_2) : (memref<128x256xi32>, memref<128x96xi32>, memref<96x256xi32>) -> ()
    func.call @d2_top(%a2_0, %a2_1, %a2_2) : (memref<256x128xi32>, memref<256x192xi32>, memref<192x128xi32>) -> ()
    return
  }
}
