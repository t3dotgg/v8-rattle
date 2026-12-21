// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-operands.cc, src/interpreter/bytecode-operands.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::base::logging::unreachable;
use crate::src::compiler::operator::OpShl;
#[cfg(feature = "v8")]
use crate::src::base::bounds::is_in_range_operand_type;
use rt::{Place as _, Ptr, Text as _};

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
    pub const LAST: Self = Self::Quad;
}

impl OperandSize {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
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
    pub const LAST: Self = Self::RegInOut;
}

impl OperandType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::LAST as u8 {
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
    pub const OPERAND_TYPE_COUNT: i32 = OperandType::LAST as i32 + 1;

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

pub unsafe fn implicit_register_use_to_string(implicit_register_use: ImplicitRegisterUse) -> Ptr<i8> {
    match implicit_register_use {
        implicit_register_use::NONE => return c"None".p(),
        implicit_register_use::READ_ACCUMULATOR => return c"ReadAccumulator".p(),
        implicit_register_use::WRITE_ACCUMULATOR => return c"WriteAccumulator".p(),
        implicit_register_use::CLOBBER_ACCUMULATOR => return c"ClobberAccumulator".p(),
        implicit_register_use::WRITE_SHORT_STAR => return c"WriteShortStar".p(),
        implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR => return c"ReadAndClobberAccumulator".p(),
        implicit_register_use::READ_WRITE_ACCUMULATOR => return c"ReadWriteAccumulator".p(),
        implicit_register_use::READ_ACCUMULATOR_WRITE_SHORT_STAR => return c"ReadAccumulatorWriteShortStar".p(),
        _ => {}
    }
    unreachable!()
}

pub unsafe fn operand_type_to_string(operand_type: OperandType) -> Ptr<i8> {
    match operand_type {
        OperandType::None => c"None".p(),
        OperandType::Flag8 => c"Flag8".p(),
        OperandType::Flag16 => c"Flag16".p(),
        OperandType::IntrinsicId => c"IntrinsicId".p(),
        OperandType::RuntimeId => c"RuntimeId".p(),
        OperandType::NativeContextIndex => c"NativeContextIndex".p(),
        OperandType::AbortReason => c"AbortReason".p(),
        OperandType::EmbeddedFeedback => c"EmbeddedFeedback".p(),
        OperandType::ConstantPoolIndex => c"ConstantPoolIndex".p(),
        OperandType::FeedbackSlot => c"FeedbackSlot".p(),
        OperandType::ContextSlot => c"ContextSlot".p(),
        OperandType::CoverageSlot => c"CoverageSlot".p(),
        OperandType::UImm => c"UImm".p(),
        OperandType::RegCount => c"RegCount".p(),
        OperandType::Imm => c"Imm".p(),
        OperandType::Reg => c"Reg".p(),
        OperandType::RegList => c"RegList".p(),
        OperandType::RegPair => c"RegPair".p(),
        OperandType::RegOut => c"RegOut".p(),
        OperandType::RegOutList => c"RegOutList".p(),
        OperandType::RegOutPair => c"RegOutPair".p(),
        OperandType::RegOutTriple => c"RegOutTriple".p(),
        OperandType::RegInOut => c"RegInOut".p(),
    }
}

pub unsafe fn operand_scale_to_string(operand_scale: OperandScale) -> Ptr<i8> {
    match operand_scale {
        operand_scale::SINGLE => return c"Single".p(),
        operand_scale::DOUBLE => return c"Double".p(),
        operand_scale::QUADRUPLE => return c"Quadruple".p(),
        _ => {}
    }
    unreachable!()
}

pub unsafe fn operand_size_to_string(operand_size: OperandSize) -> Ptr<i8> {
    match operand_size {
        OperandSize::None => c"None".p(),
        OperandSize::Byte => c"Byte".p(),
        OperandSize::Short => c"Short".p(),
        OperandSize::Quad => c"Quad".p(),
    }
}

pub unsafe fn print_implicit_register_use(os: Ptr<ostream>, use_: Ptr<ImplicitRegisterUse>) -> Ptr<ostream> {
    print_str(os, implicit_register_use_to_string(*use_))
}

pub unsafe fn print_operand_size(os: Ptr<ostream>, operand_size: Ptr<OperandSize>) -> Ptr<ostream> {
    print_str(os, operand_size_to_string(*operand_size))
}

pub unsafe fn print_operand_scale(os: Ptr<ostream>, operand_scale: Ptr<OperandScale>) -> Ptr<ostream> {
    print_str(os, operand_scale_to_string(*operand_scale))
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<OperandScale>>: op_shl(os: Self, operand_scale: Ptr<OperandScale>) -> Self = print_operand_scale);

pub unsafe fn print_operand_type(os: Ptr<ostream>, operand_type: Ptr<OperandType>) -> Ptr<ostream> {
    print_str(os, operand_type_to_string(*operand_type))
}
