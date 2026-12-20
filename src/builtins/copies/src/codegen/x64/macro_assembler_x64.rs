// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/x64/macro-assembler-x64.h

use crate::src::base::bit_field::{BitField_CodeKind_0_4, BitField_FunctionKind_0_5};
use crate::src::codegen::x64::assembler_x64::{Assembler, Immediate};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::Register;

impl MacroAssembler {
    #[inline]
    pub unsafe fn DecodeField_BitField_CodeKind_0_4(this: *mut Self, reg: Register) {
        if MacroAssembler_DecodeField_BitField_CodeKind_0_4_shift != 0 {
            Assembler::shrq_Register(
                this as *mut Assembler,
                reg,
                Immediate::new(MacroAssembler_DecodeField_BitField_CodeKind_0_4_shift),
            );
        }
        Assembler::andq_Register_Immediate(
            this as *mut Assembler,
            reg,
            Immediate::new(MacroAssembler_DecodeField_BitField_CodeKind_0_4_mask),
        );
    }

    #[inline]
    pub unsafe fn DecodeField_BitField_FunctionKind_0_5(this: *mut Self, reg: Register) {
        if MacroAssembler_DecodeField_BitField_FunctionKind_0_5_shift != 0 {
            Assembler::shrq_Register(
                this as *mut Assembler,
                reg,
                Immediate::new(MacroAssembler_DecodeField_BitField_FunctionKind_0_5_shift),
            );
        }
        Assembler::andq_Register_Immediate(
            this as *mut Assembler,
            reg,
            Immediate::new(MacroAssembler_DecodeField_BitField_FunctionKind_0_5_mask),
        );
    }
}

pub const MacroAssembler_DecodeField_BitField_FunctionKind_0_5_shift: i32 = BitField_FunctionKind_0_5::kShift;

pub const MacroAssembler_DecodeField_BitField_CodeKind_0_4_shift: i32 = BitField_CodeKind_0_4::kShift;

pub const MacroAssembler_DecodeField_BitField_CodeKind_0_4_mask: i32 =
    (BitField_CodeKind_0_4::kMask >> BitField_CodeKind_0_4::kShift) as i32;

pub const MacroAssembler_DecodeField_BitField_FunctionKind_0_5_mask: i32 =
    (BitField_FunctionKind_0_5::kMask >> BitField_FunctionKind_0_5::kShift) as i32;
