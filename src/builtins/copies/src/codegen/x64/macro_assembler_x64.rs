// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/x64/macro-assembler-x64.h

use crate::src::base::bit_field::{BitField_CodeKind_0_4, BitField_FunctionKind_0_5, base_kShift_185f4};

pub const MacroAssembler_DecodeField_BitField_FunctionKind_0_5_shift: i32 = base_kShift_185f4;

pub const MacroAssembler_DecodeField_BitField_CodeKind_0_4_shift: i32 = base_kShift_185f4;

pub const MacroAssembler_DecodeField_BitField_CodeKind_0_4_mask: i32 =
    (BitField_CodeKind_0_4::base_kMask_1c511 >> base_kShift_185f4) as i32;

pub const MacroAssembler_DecodeField_BitField_FunctionKind_0_5_mask: i32 =
    (BitField_FunctionKind_0_5::base_kMask_ab845 >> base_kShift_185f4) as i32;
