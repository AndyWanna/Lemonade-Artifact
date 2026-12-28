module {
  func.func private @fn_43(%arg0: memref<128x128xi32>, %arg1: memref<128xi32>, %arg2: index, %arg3: memref<128xi32>) {
    %c1 = arith.constant 1 : index
    %c128 = arith.constant 128 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c128 step %c1 {
      %v2 = memref.load %arg3[%arg2] : memref<128xi32>
      %v3 = memref.load %arg1[%i1] : memref<128xi32>
      %v4 = memref.load %arg0[%arg2, %i1] : memref<128x128xi32>
      %v5 = arith.muli %v3, %v4 : i32
      %v6 = arith.addi %v2, %v5 : i32
      memref.store %v6, %arg3[%arg2] : memref<128xi32>
    }
    return
  }
  func.func private @fn_1(%arg0: memref<128xi32>, %arg1: memref<128x128xi32>, %arg2: memref<128xi32>, %arg3: memref<1xi32>) {
    %c0 = arith.constant 0 : index
    func.call @fn_43(%arg1, %arg0, %c0, %arg2) : (memref<128x128xi32>, memref<128xi32>, index, memref<128xi32>) -> ()
    %v1 = memref.load %arg2[%c0] : memref<128xi32>
    memref.store %v1, %arg3[%c0] : memref<1xi32>
    return
  }
  func.func @top_p0(%arg0: memref<16xi32>, %arg1: memref<1x16xi32>, %arg2: memref<1xi32>, %arg3: memref<1xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %c0 = arith.constant 0 : index
    %v1 = memref.load %arg2[%c0] : memref<1xi32>
    memref.store %v1, %arg3[%c0] : memref<1xi32>
    scf.for %i2 = %c0 to %c16 step %c1 {
      %v3 = memref.load %arg3[%c0] : memref<1xi32>
      %v4 = memref.load %arg0[%i2] : memref<16xi32>
      %v5 = memref.load %arg1[%c0, %i2] : memref<1x16xi32>
      %v6 = arith.muli %v4, %v5 : i32
      %v7 = arith.addi %v3, %v6 : i32
      memref.store %v7, %arg3[%c0] : memref<1xi32>
    }
    return
  }
  func.func @top_p1(%arg0: memref<128xi32>, %arg1: memref<128x128xi32>, %arg2: memref<128xi32>, %arg3: memref<128xi32>, %arg4: i32) attributes {llvm.linkage = #llvm.linkage<external>} {
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c128 = arith.constant 128 : index
    %c0 = arith.constant 0 : index
    scf.for %i1 = %c0 to %c128 step %c1 {
      func.call @fn_43(%arg1, %arg0, %i1, %arg2) : (memref<128x128xi32>, memref<128xi32>, index, memref<128xi32>) -> ()
    }
    scf.for %i2 = %c0 to %c128 step %c1 {
      %v3 = arith.cmpi ne, %arg4, %c0_i32 : i32
      scf.if %v3 {
        %v4 = memref.load %arg2[%i2] : memref<128xi32>
        %v5 = arith.cmpi slt, %v4, %c0_i32 : i32
        scf.if %v5 {
          memref.store %c0_i32, %arg2[%i2] : memref<128xi32>
        }
      }
      %v6 = memref.load %arg2[%i2] : memref<128xi32>
      memref.store %v6, %arg3[%i2] : memref<128xi32>
    }
    return
  }
  func.func @top(%a0_0: memref<16xi32>, %a0_1: memref<1x16xi32>, %a0_2: memref<1xi32>, %a0_3: memref<1xi32>, %a1_0: memref<128xi32>, %a1_1: memref<128x128xi32>, %a1_2: memref<128xi32>, %a1_3: memref<128xi32>, %a1_4: i32, %a2_0: memref<128xi32>, %a2_1: memref<128x128xi32>, %a2_2: memref<128xi32>, %a2_3: memref<1xi32>) attributes {llvm.linkage = #llvm.linkage<external>} {
    func.call @top_p0(%a0_0, %a0_1, %a0_2, %a0_3) : (memref<16xi32>, memref<1x16xi32>, memref<1xi32>, memref<1xi32>) -> ()
    func.call @top_p1(%a1_0, %a1_1, %a1_2, %a1_3, %a1_4) : (memref<128xi32>, memref<128x128xi32>, memref<128xi32>, memref<128xi32>, i32) -> ()
    func.call @fn_1(%a2_0, %a2_1, %a2_2, %a2_3) : (memref<128xi32>, memref<128x128xi32>, memref<128xi32>, memref<1xi32>) -> ()
    return
  }
}
