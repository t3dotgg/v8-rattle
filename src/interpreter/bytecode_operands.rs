// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-operands.cc, src/interpreter/bytecode-operands.h

use crate::lib::ostream::{basic_ostream, print_str};
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::logging::unreachable;
#[cfg(feature = "v8")]
use crate::src::base::bounds::is_in_range_operand_type;

pub type OperandScale = u8;
pub mod operand_scale {
    pub const SINGLE: u8 = 1;
    pub const DOUBLE: u8 = 2;
    pub const QUADRUPLE: u8 = 4;
    pub const LAST: u8 = QUADRUPLE;
}

/// Enumeration of the size classes of operand types used by
/// bytecodes. Code relies on being able to cast values to integer
/// types to get the size in bytes.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OperandSize {
    None = 0,
    Byte = 1,
    Short = 2,
    Quad = 4,
}

impl OperandSize {
    pub const Last: Self = Self::Quad;
}

impl OperandSize {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn operand_size(number: u8) -> Self {
        if !matches!(number, 0..=2 | 4) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OperandTypeInfo {
    None,
    ScalableSignedByte,
    ScalableUnsignedByte,
    FixedUnsignedByte,
    FixedUnsignedShort,
}

/// Enumeration of operand types used by bytecodes.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OperandType {
    None,
    Flag8,
    Flag16,
    IntrinsicId,
    RuntimeId,
    NativeContextIndex,
    AbortReason,
    EmbeddedFeedback,
    ConstantPoolIndex,
    FeedbackSlot,
    ContextSlot,
    CoverageSlot,
    UImm,
    RegCount,
    Imm,
    Reg,
    RegList,
    RegPair,
    RegOut,
    RegOutList,
    RegOutPair,
    RegOutTriple,
    RegInOut,
}

impl OperandType {
    /// The COUNT_OPERAND macro will turn this into kLast = -1 +1 +1... which will
    /// evaluate to the same value as the last operand.
    pub const Last: Self = Self::RegInOut;
}

impl OperandType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn operand_type(number: u8) -> Self {
        if !matches!(number, 0..=22) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub type ImplicitRegisterUse = u8;
pub mod implicit_register_use {
    pub const NONE: u8 = 0;
    pub const READ_ACCUMULATOR: u8 = 1 << 0;
    pub const WRITE_ACCUMULATOR: u8 = 1 << 1;
    pub const CLOBBER_ACCUMULATOR: u8 = 1 << 2;
    pub const WRITE_SHORT_STAR: u8 = 1 << 3;
    pub const READ_WRITE_ACCUMULATOR: u8 = READ_ACCUMULATOR | WRITE_ACCUMULATOR;
    pub const READ_AND_CLOBBER_ACCUMULATOR: u8 = READ_ACCUMULATOR | CLOBBER_ACCUMULATOR;
    pub const READ_ACCUMULATOR_WRITE_SHORT_STAR: u8 = READ_ACCUMULATOR | WRITE_SHORT_STAR;
}

#[inline]
pub unsafe fn bitand(lhs: ImplicitRegisterUse, rhs: ImplicitRegisterUse) -> ImplicitRegisterUse { lhs & rhs }

#[inline]
pub unsafe fn bitor(lhs: ImplicitRegisterUse, rhs: ImplicitRegisterUse) -> ImplicitRegisterUse { lhs | rhs }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands {
    pub _empty: u8,
}

impl BytecodeOperands {
    /// The total number of bytecode operand types used.
    pub const OPERAND_TYPE_COUNT: i32 = OperandType::Last as i32 + 1;

    // The total number of bytecode operand scales used.

    pub const OPERAND_SCALE_COUNT: i32 = 3;

    #[inline]
    pub unsafe fn operand_scale_as_index(operand_scale: OperandScale) -> i32 { operand_scale as i32 >> 1 }

    /// Returns true if |implicit_register_use| reads the
    /// accumulator.
    #[inline]
    pub unsafe fn reads_accumulator(implicit_register_use: ImplicitRegisterUse) -> bool {
        bitand(implicit_register_use, implicit_register_use::READ_ACCUMULATOR)
            == implicit_register_use::READ_ACCUMULATOR
    }

    /// Returns true if |implicit_register_use| writes the
    /// accumulator.
    #[inline]
    pub unsafe fn writes_accumulator(implicit_register_use: ImplicitRegisterUse) -> bool {
        bitand(implicit_register_use, implicit_register_use::WRITE_ACCUMULATOR)
            == implicit_register_use::WRITE_ACCUMULATOR
    }

    /// Returns true if |implicit_register_use| clobbers the
    /// accumulator.
    #[inline]
    pub unsafe fn clobbers_accumulator(implicit_register_use: ImplicitRegisterUse) -> bool {
        bitand(implicit_register_use, implicit_register_use::CLOBBER_ACCUMULATOR)
            == implicit_register_use::CLOBBER_ACCUMULATOR
    }

    /// Returns true if |implicit_register_use| writes or clobbers the
    /// accumulator.
    #[inline]
    pub unsafe fn writes_or_clobbers_accumulator(implicit_register_use: ImplicitRegisterUse) -> bool {
        bitand(
            implicit_register_use,
            bitor(implicit_register_use::WRITE_ACCUMULATOR, implicit_register_use::CLOBBER_ACCUMULATOR),
        ) != implicit_register_use::NONE
    }

    /// Returns true if |implicit_register_use| writes to a
    /// register not specified by an operand.
    #[inline]
    pub unsafe fn writes_implicit_register(implicit_register_use: ImplicitRegisterUse) -> bool {
        bitand(implicit_register_use, implicit_register_use::WRITE_SHORT_STAR)
            == implicit_register_use::WRITE_SHORT_STAR
    }

    /// Returns true if |operand_type| is a scalable signed byte.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn is_scalable_signed_byte(operand_type: OperandType) -> bool {
        is_in_range_operand_type(operand_type, OperandType::Imm, OperandType::RegInOut)
    }

    /// Returns true if |operand_type| is a scalable unsigned byte.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn is_scalable_unsigned_byte(operand_type: OperandType) -> bool {
        is_in_range_operand_type(operand_type, OperandType::ConstantPoolIndex, OperandType::RegCount)
    }
}

pub unsafe fn implicit_register_use_to_string(implicit_register_use: ImplicitRegisterUse) -> *const i8 {
    match implicit_register_use {
        implicit_register_use::NONE => return c"None".as_ptr(),
        implicit_register_use::READ_ACCUMULATOR => return c"ReadAccumulator".as_ptr(),
        implicit_register_use::WRITE_ACCUMULATOR => return c"WriteAccumulator".as_ptr(),
        implicit_register_use::CLOBBER_ACCUMULATOR => return c"ClobberAccumulator".as_ptr(),
        implicit_register_use::WRITE_SHORT_STAR => return c"WriteShortStar".as_ptr(),
        implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR => return c"ReadAndClobberAccumulator".as_ptr(),
        implicit_register_use::READ_WRITE_ACCUMULATOR => return c"ReadWriteAccumulator".as_ptr(),
        implicit_register_use::READ_ACCUMULATOR_WRITE_SHORT_STAR => return c"ReadAccumulatorWriteShortStar".as_ptr(),
        _ => {}
    }
    unreachable!()
}

pub unsafe fn operand_type_to_string(operand_type: OperandType) -> *const i8 {
    match operand_type {
        OperandType::None => c"None".as_ptr(),
        OperandType::Flag8 => c"Flag8".as_ptr(),
        OperandType::Flag16 => c"Flag16".as_ptr(),
        OperandType::IntrinsicId => c"IntrinsicId".as_ptr(),
        OperandType::RuntimeId => c"RuntimeId".as_ptr(),
        OperandType::NativeContextIndex => c"NativeContextIndex".as_ptr(),
        OperandType::AbortReason => c"AbortReason".as_ptr(),
        OperandType::EmbeddedFeedback => c"EmbeddedFeedback".as_ptr(),
        OperandType::ConstantPoolIndex => c"ConstantPoolIndex".as_ptr(),
        OperandType::FeedbackSlot => c"FeedbackSlot".as_ptr(),
        OperandType::ContextSlot => c"ContextSlot".as_ptr(),
        OperandType::CoverageSlot => c"CoverageSlot".as_ptr(),
        OperandType::UImm => c"UImm".as_ptr(),
        OperandType::RegCount => c"RegCount".as_ptr(),
        OperandType::Imm => c"Imm".as_ptr(),
        OperandType::Reg => c"Reg".as_ptr(),
        OperandType::RegList => c"RegList".as_ptr(),
        OperandType::RegPair => c"RegPair".as_ptr(),
        OperandType::RegOut => c"RegOut".as_ptr(),
        OperandType::RegOutList => c"RegOutList".as_ptr(),
        OperandType::RegOutPair => c"RegOutPair".as_ptr(),
        OperandType::RegOutTriple => c"RegOutTriple".as_ptr(),
        OperandType::RegInOut => c"RegInOut".as_ptr(),
    }
}

pub unsafe fn operand_scale_to_string(operand_scale: OperandScale) -> *const i8 {
    match operand_scale {
        operand_scale::SINGLE => return c"Single".as_ptr(),
        operand_scale::DOUBLE => return c"Double".as_ptr(),
        operand_scale::QUADRUPLE => return c"Quadruple".as_ptr(),
        _ => {}
    }
    unreachable!()
}

pub unsafe fn operand_size_to_string(operand_size: OperandSize) -> *const i8 {
    match operand_size {
        OperandSize::None => c"None".as_ptr(),
        OperandSize::Byte => c"Byte".as_ptr(),
        OperandSize::Short => c"Short".as_ptr(),
        OperandSize::Quad => c"Quad".as_ptr(),
    }
}

pub unsafe fn print_implicit_register_use(
    os: *mut basic_ostream,
    use_: *const ImplicitRegisterUse,
) -> *mut basic_ostream {
    print_str(os, implicit_register_use_to_string(*use_))
}

pub unsafe fn print_operand_size(os: *mut basic_ostream, operand_size: *const OperandSize) -> *mut basic_ostream {
    print_str(os, operand_size_to_string(*operand_size))
}

pub unsafe fn print_operand_scale(os: *mut basic_ostream, operand_scale: *const OperandScale) -> *mut basic_ostream {
    print_str(os, operand_scale_to_string(*operand_scale))
}

impl PrintOpcode<*const OperandScale> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, operand_scale: *const OperandScale) -> Self {
        print_operand_scale(os, operand_scale)
    }
}

pub unsafe fn print_operand_type(os: *mut basic_ostream, operand_type: *const OperandType) -> *mut basic_ostream {
    print_str(os, operand_type_to_string(*operand_type))
}
