// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-operands.cc, src/interpreter/bytecode-operands.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;
#[cfg(feature = "v8")]
use crate::src::base::bounds::base_IsInRange_T_T_T_20_971a3;

pub unsafe fn ImplicitRegisterUseToString(implicit_register_use: ImplicitRegisterUse) -> *const i8 {
    match implicit_register_use {
        implicit_register_use::kNone => return c"None".as_ptr(),
        implicit_register_use::kReadAccumulator => return c"ReadAccumulator".as_ptr(),
        implicit_register_use::kWriteAccumulator => return c"WriteAccumulator".as_ptr(),
        implicit_register_use::kClobberAccumulator => return c"ClobberAccumulator".as_ptr(),
        implicit_register_use::kWriteShortStar => return c"WriteShortStar".as_ptr(),
        implicit_register_use::kReadAndClobberAccumulator => return c"ReadAndClobberAccumulator".as_ptr(),
        implicit_register_use::kReadWriteAccumulator => return c"ReadWriteAccumulator".as_ptr(),
        implicit_register_use::kReadAccumulatorWriteShortStar => return c"ReadAccumulatorWriteShortStar".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn OperandTypeToString(operand_type: OperandType) -> *const i8 {
    match operand_type {
        operand_type::kNone => return c"None".as_ptr(),
        operand_type::kFlag8 => return c"Flag8".as_ptr(),
        operand_type::kFlag16 => return c"Flag16".as_ptr(),
        operand_type::kIntrinsicId => return c"IntrinsicId".as_ptr(),
        operand_type::kRuntimeId => return c"RuntimeId".as_ptr(),
        operand_type::kNativeContextIndex => return c"NativeContextIndex".as_ptr(),
        operand_type::kAbortReason => return c"AbortReason".as_ptr(),
        operand_type::kEmbeddedFeedback => return c"EmbeddedFeedback".as_ptr(),
        operand_type::kConstantPoolIndex => return c"ConstantPoolIndex".as_ptr(),
        operand_type::kFeedbackSlot => return c"FeedbackSlot".as_ptr(),
        operand_type::kContextSlot => return c"ContextSlot".as_ptr(),
        operand_type::kCoverageSlot => return c"CoverageSlot".as_ptr(),
        operand_type::kUImm => return c"UImm".as_ptr(),
        operand_type::kRegCount => return c"RegCount".as_ptr(),
        operand_type::kImm => return c"Imm".as_ptr(),
        operand_type::kReg => return c"Reg".as_ptr(),
        operand_type::kRegList => return c"RegList".as_ptr(),
        operand_type::kRegPair => return c"RegPair".as_ptr(),
        operand_type::kRegOut => return c"RegOut".as_ptr(),
        operand_type::kRegOutList => return c"RegOutList".as_ptr(),
        operand_type::kRegOutPair => return c"RegOutPair".as_ptr(),
        operand_type::kRegOutTriple => return c"RegOutTriple".as_ptr(),
        operand_type::kRegInOut => return c"RegInOut".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn OperandScaleToString(operand_scale: OperandScale) -> *const i8 {
    match operand_scale {
        operand_scale::kSingle => return c"Single".as_ptr(),
        operand_scale::kDouble => return c"Double".as_ptr(),
        operand_scale::kQuadruple => return c"Quadruple".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn OperandSizeToString(operand_size: OperandSize) -> *const i8 {
    match operand_size {
        operand_size::kNone => return c"None".as_ptr(),
        operand_size::kByte => return c"Byte".as_ptr(),
        operand_size::kShort => return c"Short".as_ptr(),
        operand_size::kQuad => return c"Quad".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl_ImplicitRegisterUse_ref(os: *mut ostream, use_: *const ImplicitRegisterUse) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, ImplicitRegisterUseToString(*use_))
}

pub unsafe fn op_shl(os: *mut ostream, operand_size: *const OperandSize) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, OperandSizeToString(*operand_size))
}

pub unsafe fn op_shl_OperandScale_ref(os: *mut ostream, operand_scale: *const OperandScale) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, OperandScaleToString(*operand_scale))
}

pub unsafe fn op_shl_OperandType_ref(os: *mut ostream, operand_type: *const OperandType) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, OperandTypeToString(*operand_type))
}

pub type OperandScale = u8;
pub mod operand_scale {
    pub const kSingle: u8 = 1;
    pub const kDouble: u8 = 2;
    pub const kQuadruple: u8 = 4;
    pub const kLast: u8 = kQuadruple;
}

/// Enumeration of the size classes of operand types used by
/// bytecodes. Code relies on being able to cast values to integer
/// types to get the size in bytes.
pub type OperandSize = u8;
pub mod operand_size {
    pub const kNone: u8 = 0;
    pub const kByte: u8 = 1;
    pub const kShort: u8 = 2;
    pub const kQuad: u8 = 4;
    pub const kLast: u8 = kQuad;
}

pub type OperandTypeInfo = u8;
pub mod operand_type_info {
    pub const kNone: u8 = 0;
    pub const kScalableSignedByte: u8 = 1;
    pub const kScalableUnsignedByte: u8 = 2;
    pub const kFixedUnsignedByte: u8 = 3;
    pub const kFixedUnsignedShort: u8 = 4;
}

/// Enumeration of operand types used by bytecodes.
pub type OperandType = u8;
pub mod operand_type {
    pub const kNone: u8 = 0;
    pub const kFlag8: u8 = 1;
    pub const kFlag16: u8 = 2;
    pub const kIntrinsicId: u8 = 3;
    pub const kRuntimeId: u8 = 4;
    pub const kNativeContextIndex: u8 = 5;
    pub const kAbortReason: u8 = 6;
    pub const kEmbeddedFeedback: u8 = 7;
    pub const kConstantPoolIndex: u8 = 8;
    pub const kFeedbackSlot: u8 = 9;
    pub const kContextSlot: u8 = 10;
    pub const kCoverageSlot: u8 = 11;
    pub const kUImm: u8 = 12;
    pub const kRegCount: u8 = 13;
    pub const kImm: u8 = 14;
    pub const kReg: u8 = 15;
    pub const kRegList: u8 = 16;
    pub const kRegPair: u8 = 17;
    pub const kRegOut: u8 = 18;
    pub const kRegOutList: u8 = 19;
    pub const kRegOutPair: u8 = 20;
    pub const kRegOutTriple: u8 = 21;
    pub const kRegInOut: u8 = 22;
    /// The COUNT_OPERAND macro will turn this into kLast = -1 +1 +1... which will
    /// evaluate to the same value as the last operand.
    pub const kLast: u8 = 22;
}

pub type ImplicitRegisterUse = u8;
pub mod implicit_register_use {
    pub const kNone: u8 = 0;
    pub const kReadAccumulator: u8 = 1 << 0;
    pub const kWriteAccumulator: u8 = 1 << 1;
    pub const kClobberAccumulator: u8 = 1 << 2;
    pub const kWriteShortStar: u8 = 1 << 3;
    pub const kReadWriteAccumulator: u8 = kReadAccumulator | kWriteAccumulator;
    pub const kReadAndClobberAccumulator: u8 = kReadAccumulator | kClobberAccumulator;
    pub const kReadAccumulatorWriteShortStar: u8 = kReadAccumulator | kWriteShortStar;
}

#[inline]
pub unsafe fn op_and(lhs: ImplicitRegisterUse, rhs: ImplicitRegisterUse) -> ImplicitRegisterUse { lhs & rhs }

#[inline]
pub unsafe fn op_or(lhs: ImplicitRegisterUse, rhs: ImplicitRegisterUse) -> ImplicitRegisterUse { lhs | rhs }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands {
    pub _empty: u8,
}

impl BytecodeOperands {
    /// The total number of bytecode operand types used.
    pub const kOperandTypeCount: i32 = operand_type::kLast as i32 + 1;

    // The total number of bytecode operand scales used.

    pub const kOperandScaleCount: i32 = 3;

    #[inline]
    pub unsafe fn OperandScaleAsIndex(operand_scale: OperandScale) -> i32 { operand_scale as i32 >> 1 }

    /// Returns true if |implicit_register_use| reads the
    /// accumulator.
    #[inline]
    pub unsafe fn ReadsAccumulator(implicit_register_use: ImplicitRegisterUse) -> bool {
        op_and(implicit_register_use, implicit_register_use::kReadAccumulator)
            == implicit_register_use::kReadAccumulator
    }

    /// Returns true if |implicit_register_use| writes the
    /// accumulator.
    #[inline]
    pub unsafe fn WritesAccumulator(implicit_register_use: ImplicitRegisterUse) -> bool {
        op_and(implicit_register_use, implicit_register_use::kWriteAccumulator)
            == implicit_register_use::kWriteAccumulator
    }

    /// Returns true if |implicit_register_use| clobbers the
    /// accumulator.
    #[inline]
    pub unsafe fn ClobbersAccumulator(implicit_register_use: ImplicitRegisterUse) -> bool {
        op_and(implicit_register_use, implicit_register_use::kClobberAccumulator)
            == implicit_register_use::kClobberAccumulator
    }

    /// Returns true if |implicit_register_use| writes or clobbers the
    /// accumulator.
    #[inline]
    pub unsafe fn WritesOrClobbersAccumulator(implicit_register_use: ImplicitRegisterUse) -> bool {
        op_and(
            implicit_register_use,
            op_or(implicit_register_use::kWriteAccumulator, implicit_register_use::kClobberAccumulator),
        ) != implicit_register_use::kNone
    }

    /// Returns true if |implicit_register_use| writes to a
    /// register not specified by an operand.
    #[inline]
    pub unsafe fn WritesImplicitRegister(implicit_register_use: ImplicitRegisterUse) -> bool {
        op_and(implicit_register_use, implicit_register_use::kWriteShortStar) == implicit_register_use::kWriteShortStar
    }

    /// Returns true if |operand_type| is a scalable signed byte.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn IsScalableSignedByte(operand_type: OperandType) -> bool {
        base_IsInRange_T_T_T_20_971a3(operand_type, operand_type::kImm, operand_type::kRegInOut)
    }

    /// Returns true if |operand_type| is a scalable unsigned byte.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn IsScalableUnsignedByte(operand_type: OperandType) -> bool {
        base_IsInRange_T_T_T_20_971a3(operand_type, operand_type::kConstantPoolIndex, operand_type::kRegCount)
    }
}
