module {
  func.func @d0_top(%arg0: memref<16xi32>, %arg1: memref<1x16xi32>, %arg2: memref<1xi32>, %arg3: memref<1xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %0 = memref.load %arg2[%c0] : memref<1xi32>
    %c0_0 = arith.constant 0 : index
    memref.store %0, %arg3[%c0_0] : memref<1xi32>
    %c0_1 = arith.constant 0 : index
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    scf.for %arg4 = %c0_1 to %c16 step %c1 {
      %1 = memref.load %arg0[%arg4] : memref<16xi32>
      %c0_2 = arith.constant 0 : index
      %2 = memref.load %arg1[%c0_2, %arg4] : memref<1x16xi32>
      %3 = arith.muli %1, %2 : i32
      %c0_3 = arith.constant 0 : index
      %4 = memref.load %arg3[%c0_3] : memref<1xi32>
      %5 = arith.addi %4, %3 : i32
      %c0_4 = arith.constant 0 : index
      memref.store %5, %arg3[%c0_4] : memref<1xi32>
    }
    return
  }
  func.func @d1_linear_GCN(%arg0: memref<128xi32>, %arg1: memref<1x128xi32>, %arg2: memref<1xi32>, %arg3: memref<1xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0 = arith.constant 0 : index
    %c128 = arith.constant 128 : index
    %c1 = arith.constant 1 : index
    scf.for %arg4 = %c0 to %c128 step %c1 {
      %1 = memref.load %arg0[%arg4] : memref<128xi32>
      %c0_2 = arith.constant 0 : index
      %2 = memref.load %arg1[%c0_2, %arg4] : memref<1x128xi32>
      %3 = arith.muli %1, %2 : i32
      %c0_3 = arith.constant 0 : index
      %4 = memref.load %arg2[%c0_3] : memref<1xi32>
      %5 = arith.addi %4, %3 : i32
      %c0_4 = arith.constant 0 : index
      memref.store %5, %arg2[%c0_4] : memref<1xi32>
    }
    %c0_0 = arith.constant 0 : index
    %0 = memref.load %arg2[%c0_0] : memref<1xi32>
    %c0_1 = arith.constant 0 : index
    memref.store %0, %arg3[%c0_1] : memref<1xi32>
    return
  }
  func.func @d1_top(%arg0: memref<128xi32>, %arg1: memref<128x128xi32>, %arg2: memref<128xi32>, %arg3: memref<128xi32>, %arg4: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c128 = arith.constant 128 : index
    %c1 = arith.constant 1 : index
    scf.for %arg5 = %c0 to %c128 step %c1 {
      %c0_3 = arith.constant 0 : index
      %c128_4 = arith.constant 128 : index
      %c1_5 = arith.constant 1 : index
      scf.for %arg6 = %c0_3 to %c128_4 step %c1_5 {
        %1 = memref.load %arg0[%arg6] : memref<128xi32>
        %2 = memref.load %arg1[%arg5, %arg6] : memref<128x128xi32>
        %3 = arith.muli %1, %2 : i32
        %4 = memref.load %arg2[%arg5] : memref<128xi32>
        %5 = arith.addi %4, %3 : i32
        memref.store %5, %arg2[%arg5] : memref<128xi32>
      }
    }
    %0 = arith.cmpi ne, %arg4, %c0_i32 : i32
    %c0_0 = arith.constant 0 : index
    %c128_1 = arith.constant 128 : index
    %c1_2 = arith.constant 1 : index
    scf.for %arg5 = %c0_0 to %c128_1 step %c1_2 {
      scf.if %0 {
        %2 = memref.load %arg2[%arg5] : memref<128xi32>
        %3 = arith.cmpi slt, %2, %c0_i32 : i32
        scf.if %3 {
          memref.store %c0_i32, %arg2[%arg5] : memref<128xi32>
        }
      }
      %1 = memref.load %arg2[%arg5] : memref<128xi32>
      memref.store %1, %arg3[%arg5] : memref<128xi32>
    }
    return
  }
  func.func @top(%a0_0: memref<16xi32>, %a0_1: memref<1x16xi32>, %a0_2: memref<1xi32>, %a0_3: memref<1xi32>, %a1_0: memref<128xi32>, %a1_1: memref<128x128xi32>, %a1_2: memref<128xi32>, %a1_3: memref<128xi32>, %a1_4: i32, %a2_0: memref<128xi32>, %a2_1: memref<1x128xi32>, %a2_2: memref<1xi32>, %a2_3: memref<1xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @d0_top(%a0_0, %a0_1, %a0_2, %a0_3) : (memref<16xi32>, memref<1x16xi32>, memref<1xi32>, memref<1xi32>) -> ()
    func.call @d1_top(%a1_0, %a1_1, %a1_2, %a1_3, %a1_4) : (memref<128xi32>, memref<128x128xi32>, memref<128xi32>, memref<128xi32>, i32) -> ()
    func.call @d1_linear_GCN(%a2_0, %a2_1, %a2_2, %a2_3) : (memref<128xi32>, memref<1x128xi32>, memref<1xi32>, memref<1xi32>) -> ()
    return
  }
}
