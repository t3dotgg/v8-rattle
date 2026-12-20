// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-traits.h

use crate::lib::array::array;
use crate::src::interpreter::bytecode_operands::{ImplicitRegisterUse, OperandSize, OperandType, OperandTypeInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeInfoTraitsFixedUnsignedByte {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeInfoTraitsFixedUnsignedShort {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeInfoTraitsNone {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeInfoTraitsScalableSignedByte {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeInfoTraitsScalableUnsignedByte {
    pub _empty: u8,
}

impl OperandTypeInfoTraitsFixedUnsignedByte {
    pub const IS_SCALABLE: bool = false;

    pub const IS_UNSIGNED: bool = true;

    pub const UNSCALED_SIZE: OperandSize = OperandSize::Byte;
}

impl OperandTypeInfoTraitsFixedUnsignedShort {
    pub const IS_SCALABLE: bool = false;

    pub const IS_UNSIGNED: bool = true;

    pub const UNSCALED_SIZE: OperandSize = OperandSize::Short;
}

impl OperandTypeInfoTraitsNone {
    pub const IS_UNSIGNED: bool = false;
}

impl OperandTypeInfoTraitsScalableSignedByte {
    pub const IS_SCALABLE: bool = true;

    pub const IS_UNSIGNED: bool = false;

    pub const UNSCALED_SIZE: OperandSize = OperandSize::Byte;
}

impl OperandTypeInfoTraitsScalableUnsignedByte {
    pub const IS_SCALABLE: bool = true;

    pub const IS_UNSIGNED: bool = true;

    pub const UNSCALED_SIZE: OperandSize = OperandSize::Byte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsAbortReason {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsConstantPoolIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsContextSlot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsCoverageSlot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsEmbeddedFeedback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsFeedbackSlot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsFlag16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsFlag8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsImm {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsIntrinsicId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsNativeContextIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsReg {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsRegCount {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsRegInOut {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsRegList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsRegOut {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsRegOutList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsRegOutPair {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsRegOutTriple {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsRegPair {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsRuntimeId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraitsUImm {
    pub _empty: u8,
}

impl OperandTraitsAbortReason {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::FixedUnsignedByte;
}

impl OperandTraitsConstantPoolIndex {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::ScalableUnsignedByte;
}

impl OperandTraitsContextSlot {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::ScalableUnsignedByte;
}

impl OperandTraitsCoverageSlot {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::ScalableUnsignedByte;
}

impl OperandTraitsEmbeddedFeedback {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::FixedUnsignedByte;
}

impl OperandTraitsFeedbackSlot {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::ScalableUnsignedByte;
}

impl OperandTraitsFlag16 {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::FixedUnsignedShort;
}

impl OperandTraitsFlag8 {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::FixedUnsignedByte;
}

impl OperandTraitsImm {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::ScalableSignedByte;
}

impl OperandTraitsIntrinsicId {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::FixedUnsignedByte;
}

impl OperandTraitsNativeContextIndex {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::FixedUnsignedByte;
}

impl OperandTraitsReg {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::ScalableSignedByte;
}

impl OperandTraitsRegCount {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::ScalableUnsignedByte;
}

impl OperandTraitsRegInOut {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::ScalableSignedByte;
}

impl OperandTraitsRegList {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::ScalableSignedByte;
}

impl OperandTraitsRegOut {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::ScalableSignedByte;
}

impl OperandTraitsRegOutList {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::ScalableSignedByte;
}

impl OperandTraitsRegOutPair {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::ScalableSignedByte;
}

impl OperandTraitsRegOutTriple {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::ScalableSignedByte;
}

impl OperandTraitsRegPair {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::ScalableSignedByte;
}

impl OperandTraitsRuntimeId {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::FixedUnsignedShort;
}

impl OperandTraitsUImm {
    pub const OPERAND_TYPE_INFO: OperandTypeInfo = OperandTypeInfo::ScalableUnsignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler<const OPERAND_TYPE: u8, const OPERAND_SCALE: u8> {
    pub _empty: u8,
}

pub const OPERAND_SCALER_SIZE_DOUBLE: i32 = OperandTypeInfoTraitsFixedUnsignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsFixedUnsignedByte::IS_SCALABLE { 2 } else { 1 };

pub const OPERAND_SCALER_SIZE_QUADRUPLE: i32 = OperandTypeInfoTraitsFixedUnsignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsFixedUnsignedByte::IS_SCALABLE { 4 } else { 1 };

pub const OPERAND_SCALER_SIZE_SINGLE: i32 = OperandTypeInfoTraitsFixedUnsignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsFixedUnsignedByte::IS_SCALABLE { 1 } else { 1 };

pub const OPERAND_SCALER_SIZE_DOUBLE_2: i32 = OperandTypeInfoTraitsScalableUnsignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsScalableUnsignedByte::IS_SCALABLE { 2 } else { 1 };

pub const OPERAND_SCALER_SIZE_QUADRUPLE_2: i32 = OperandTypeInfoTraitsScalableUnsignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsScalableUnsignedByte::IS_SCALABLE { 4 } else { 1 };

pub const OPERAND_SCALER_SIZE_SINGLE_2: i32 = OperandTypeInfoTraitsScalableUnsignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsScalableUnsignedByte::IS_SCALABLE { 1 } else { 1 };

pub const OPERAND_SCALER_SIZE_DOUBLE_3: i32 = OperandTypeInfoTraitsFixedUnsignedShort::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsFixedUnsignedShort::IS_SCALABLE { 2 } else { 1 };

pub const OPERAND_SCALER_SIZE_QUADRUPLE_3: i32 = OperandTypeInfoTraitsFixedUnsignedShort::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsFixedUnsignedShort::IS_SCALABLE { 4 } else { 1 };

pub const OPERAND_SCALER_SIZE_SINGLE_3: i32 = OperandTypeInfoTraitsFixedUnsignedShort::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsFixedUnsignedShort::IS_SCALABLE { 1 } else { 1 };

pub const OPERAND_SCALER_SIZE_DOUBLE_4: i32 = OperandTypeInfoTraitsScalableSignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsScalableSignedByte::IS_SCALABLE { 2 } else { 1 };

pub const OPERAND_SCALER_SIZE_QUADRUPLE_4: i32 = OperandTypeInfoTraitsScalableSignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsScalableSignedByte::IS_SCALABLE { 4 } else { 1 };

pub const OPERAND_SCALER_SIZE_SINGLE_4: i32 = OperandTypeInfoTraitsScalableSignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsScalableSignedByte::IS_SCALABLE { 1 } else { 1 };

pub const OPERAND_SIZE: OperandSize = OperandSize::Byte;

pub const OPERAND_SIZE_2: OperandSize = OperandSize::Short;

pub const OPERAND_SIZE_QUADRUPLE: OperandSize = OperandSize::Quad;

pub const OPERAND_SIZE_NONE: OperandSize = OperandSize::None;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3<
    const IMPLICIT_REGISTER_USE: u8,
    const OPERANDS0: u8,
    const OPERANDS1: u8,
    const OPERANDS2: u8,
    const OPERANDS3: u8,
> {
    pub _empty: u8,
}

pub type BytecodeTraitsRegListClobberAccumulator = BytecodeTraits_3<
    4,
    { OperandType::RuntimeId as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::RegOutPair as u8 },
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits<
    const IMPLICIT_REGISTER_USE: u8,
    const OPERANDS0: u8,
    const OPERANDS1: u8,
    const OPERANDS2: u8,
> {
    pub _empty: u8,
}

pub type BytecodeTraitsImm =
    BytecodeTraits<4, { OperandType::UImm as u8 }, { OperandType::Imm as u8 }, { OperandType::FeedbackSlot as u8 }>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_4<const IMPLICIT_REGISTER_USE: u8, const OPERANDS0: u8> {
    pub _empty: u8,
}

pub type BytecodeTraitsRegRegConstantPoolIndex =
    BytecodeTraits<0, { OperandType::ConstantPoolIndex as u8 }, { OperandType::Reg as u8 }, { OperandType::Reg as u8 }>;

pub type BytecodeTraitsConstantPoolIndexNone = BytecodeTraits<
    0,
    { OperandType::Reg as u8 },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeTraitsRegRegOutPair =
    BytecodeTraits<0, { OperandType::Reg as u8 }, { OperandType::Reg as u8 }, { OperandType::RegOutPair as u8 }>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2<const IMPLICIT_REGISTER_USE: u8, const OPERANDS0: u8, const OPERANDS1: u8> {
    pub _empty: u8,
}

pub type BytecodeTraitsRegOut = BytecodeTraits_2<0, { OperandType::Reg as u8 }, { OperandType::RegOut as u8 }>;

pub type BytecodeTraitsRegRegUImm =
    BytecodeTraits<0, { OperandType::UImm as u8 }, { OperandType::Reg as u8 }, { OperandType::Reg as u8 }>;

pub type BytecodeTraitsUImmReadAccumulatorConstantPoolIndex = BytecodeTraits<
    1,
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::UImm as u8 },
    { OperandType::Imm as u8 },
>;

pub type BytecodeTraitsUImmReadAccumulatorImm =
    BytecodeTraits_2<1, { OperandType::Imm as u8 }, { OperandType::UImm as u8 }>;

pub type BytecodeTraitsContextSlotReadAccumulator =
    BytecodeTraits<1, { OperandType::Reg as u8 }, { OperandType::ContextSlot as u8 }, { OperandType::UImm as u8 }>;

pub type BytecodeTraitsRegFlag8ReadAccumulator = BytecodeTraits_3<
    1,
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Flag8 as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsRegListReadAccumulator = BytecodeTraits_3<
    1,
    { OperandType::Reg as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeTraitsFeedbackSlotReadAndClobberAccumulator =
    BytecodeTraits_2<5, { OperandType::ConstantPoolIndex as u8 }, { OperandType::FeedbackSlot as u8 }>;

pub type BytecodeTraitsConstantPoolIndexReadAndClobberAccumulator = BytecodeTraits<
    5,
    { OperandType::Reg as u8 },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraitsReg<const IMPLICIT_REGISTER_USE: u8, const OPERANDS1: u8, const OPERANDS2: u8> {
    pub _empty: u8,
}

pub type BytecodeTraitsContextSlotReadAndClobberAccumulator =
    BytecodeTraitsReg<5, { OperandType::ContextSlot as u8 }, { OperandType::UImm as u8 }>;

pub type BytecodeTraitsRegFeedbackSlotReadAndClobberAccumulator =
    BytecodeTraits<5, { OperandType::Reg as u8 }, { OperandType::Reg as u8 }, { OperandType::FeedbackSlot as u8 }>;

pub type BytecodeTraitsRegFlag8ReadAndClobberAccumulator = BytecodeTraits_3<
    5,
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Flag8 as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsRegCount =
    BytecodeTraits_2<5, { OperandType::RegOutList as u8 }, { OperandType::RegCount as u8 }>;

pub type BytecodeTraitsFeedbackSlotReadAndClobberAccumulator_2 =
    BytecodeTraits_2<5, { OperandType::RegOutTriple as u8 }, { OperandType::FeedbackSlot as u8 }>;

pub type BytecodeTraitsFlag8ReadWriteAccumulator =
    BytecodeTraits_2<3, { OperandType::ConstantPoolIndex as u8 }, { OperandType::Flag8 as u8 }>;

pub type BytecodeTraitsEmbeddedFeedbackImm =
    BytecodeTraits_2<3, { OperandType::Imm as u8 }, { OperandType::EmbeddedFeedback as u8 }>;

pub type BytecodeTraitsConstantPoolIndexReadWriteAccumulator = BytecodeTraits<
    3,
    { OperandType::Reg as u8 },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsEmbeddedFeedbackReg =
    BytecodeTraits_2<3, { OperandType::Reg as u8 }, { OperandType::EmbeddedFeedback as u8 }>;

pub type BytecodeTraitsFeedbackSlotFlag8ReadWriteAccumulator =
    BytecodeTraits<3, { OperandType::Reg as u8 }, { OperandType::FeedbackSlot as u8 }, { OperandType::Flag8 as u8 }>;

pub type BytecodeTraitsFeedbackSlotReadWriteAccumulator =
    BytecodeTraits_2<3, { OperandType::Reg as u8 }, { OperandType::FeedbackSlot as u8 }>;

pub type BytecodeTraitsRegRegReg = BytecodeTraits_3<
    3,
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsRegRegReg_2 = BytecodeTraits_3<
    3,
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
>;

pub type BytecodeTraitsRegRegReg_3 =
    BytecodeTraits<3, { OperandType::Reg as u8 }, { OperandType::Reg as u8 }, { OperandType::Reg as u8 }>;

pub type BytecodeTraitsReg_2 = BytecodeTraits_2<3, { OperandType::Reg as u8 }, { OperandType::Reg as u8 }>;

pub type BytecodeTraitsRegListReadWriteAccumulator = BytecodeTraits_3<
    3,
    { OperandType::Reg as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsRegRegRuntimeId = BytecodeTraits_3<
    3,
    { OperandType::RuntimeId as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
>;

pub type BytecodeTraitsRegRegRuntimeId_2 =
    BytecodeTraits<3, { OperandType::RuntimeId as u8 }, { OperandType::Reg as u8 }, { OperandType::Reg as u8 }>;

pub type BytecodeTraitsContextSlotWriteAccumulatorConstantPoolIndex = BytecodeTraits<
    2,
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::ContextSlot as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeTraitsFeedbackSlotFlag16 = BytecodeTraits<
    2,
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
    { OperandType::Flag16 as u8 },
>;

pub type BytecodeTraitsFeedbackSlotFlag8WriteAccumulator = BytecodeTraits<
    2,
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
    { OperandType::Flag8 as u8 },
>;

pub type BytecodeTraitsFeedbackSlotUImm = BytecodeTraits<
    2,
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeTraitsFeedbackSlotWriteAccumulator =
    BytecodeTraits_2<2, { OperandType::ConstantPoolIndex as u8 }, { OperandType::FeedbackSlot as u8 }>;

pub type BytecodeTraitsUImmWriteAccumulatorConstantPoolIndex =
    BytecodeTraits_2<2, { OperandType::ConstantPoolIndex as u8 }, { OperandType::UImm as u8 }>;

pub type BytecodeTraitsUImmWriteAccumulatorImm =
    BytecodeTraits_2<2, { OperandType::Imm as u8 }, { OperandType::UImm as u8 }>;

pub type BytecodeTraitsRegListWriteAccumulatorIntrinsicId = BytecodeTraits<
    2,
    { OperandType::IntrinsicId as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
>;

pub type BytecodeTraitsRegListWriteAccumulatorNativeContextIndex = BytecodeTraits<
    2,
    { OperandType::NativeContextIndex as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
>;

pub type BytecodeTraitsConstantPoolIndexWriteAccumulatorFeedbackSlot = BytecodeTraits<
    2,
    { OperandType::Reg as u8 },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsConstantPoolIndexWriteAccumulator =
    BytecodeTraits_2<2, { OperandType::Reg as u8 }, { OperandType::ConstantPoolIndex as u8 }>;

pub type BytecodeTraitsContextSlotWriteAccumulatorReg =
    BytecodeTraitsReg<2, { OperandType::ContextSlot as u8 }, { OperandType::UImm as u8 }>;

pub type BytecodeTraitsContextSlotWriteAccumulatorReg_2 =
    BytecodeTraits<2, { OperandType::Reg as u8 }, { OperandType::ContextSlot as u8 }, { OperandType::UImm as u8 }>;

pub type BytecodeTraitsFeedbackSlotFeedbackSlot = BytecodeTraits<
    2,
    { OperandType::Reg as u8 },
    { OperandType::FeedbackSlot as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsFeedbackSlotWriteAccumulator_2 =
    BytecodeTraits_2<2, { OperandType::Reg as u8 }, { OperandType::FeedbackSlot as u8 }>;

pub type BytecodeTraitsFlag8WriteAccumulator =
    BytecodeTraits<2, { OperandType::Reg as u8 }, { OperandType::Flag8 as u8 }, { OperandType::FeedbackSlot as u8 }>;

pub type BytecodeTraitsRegFeedbackSlotWriteAccumulator =
    BytecodeTraits<2, { OperandType::Reg as u8 }, { OperandType::Reg as u8 }, { OperandType::FeedbackSlot as u8 }>;

pub type BytecodeTraitsRegRegReg_4 = BytecodeTraits_3<
    2,
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsRegRegReg_5 = BytecodeTraitsReg<2, { OperandType::Reg as u8 }, { OperandType::Reg as u8 }>;

pub type BytecodeTraitsRegRegPair = BytecodeTraits_3<
    2,
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::RegPair as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsRegListWriteAccumulatorReg = BytecodeTraits_3<
    2,
    { OperandType::Reg as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsRegOutList =
    BytecodeTraits<2, { OperandType::Reg as u8 }, { OperandType::RegOutList as u8 }, { OperandType::RegCount as u8 }>;

pub type BytecodeTraitsRegListWriteAccumulatorRuntimeId = BytecodeTraits<
    2,
    { OperandType::RuntimeId as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
>;

pub static OPERAND_TYPES_RUNTIME_ID_CLOBBER_ACCUMULATOR: rt::Const<[OperandType; 4]> =
    rt::Const::new([OperandType::RuntimeId, OperandType::RegList, OperandType::RegCount, OperandType::RegOutPair]);

pub static OPERAND_TYPES_U_IMM_CLOBBER_ACCUMULATOR: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::UImm, OperandType::Imm, OperandType::FeedbackSlot]);

pub static OPERAND_TYPES_ABORT_REASON: rt::Const<[OperandType; 1]> = rt::Const::new([OperandType::AbortReason]);

pub static OPERAND_TYPES_CONSTANT_POOL_INDEX_REG: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::ConstantPoolIndex, OperandType::Reg, OperandType::Reg]);

pub static OPERAND_TYPES_CONSTANT_POOL_INDEX_NONE: rt::Const<[OperandType; 1]> =
    rt::Const::new([OperandType::ConstantPoolIndex]);

pub static OPERAND_TYPES_COVERAGE_SLOT: rt::Const<[OperandType; 1]> = rt::Const::new([OperandType::CoverageSlot]);

pub static OPERAND_TYPES_REG_CONSTANT_POOL_INDEX_NONE: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::Reg, OperandType::ConstantPoolIndex, OperandType::UImm]);

pub static OPERAND_TYPES_REG_REG_REG_OUT_PAIR: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::Reg, OperandType::Reg, OperandType::RegOutPair]);

pub static OPERAND_TYPES_REG_REG_OUT: rt::Const<[OperandType; 2]> =
    rt::Const::new([OperandType::Reg, OperandType::RegOut]);

pub static OPERAND_TYPES_REG_NONE: rt::Const<[OperandType; 1]> = rt::Const::new([OperandType::Reg]);

pub static OPERAND_TYPES_REG_IN_OUT: rt::Const<[OperandType; 1]> = rt::Const::new([OperandType::RegInOut]);

pub static OPERAND_TYPES_U_IMM_NONE_REG: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::UImm, OperandType::Reg, OperandType::Reg]);

pub static OPERAND_TYPES_U_IMM_NONE: rt::Const<[OperandType; 1]> = rt::Const::new([OperandType::UImm]);

pub static OPERAND_TYPES_CONSTANT_POOL_INDEX_U_IMM_READ_ACCUMULATOR: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::ConstantPoolIndex, OperandType::UImm, OperandType::Imm]);

pub static OPERAND_TYPES_CONSTANT_POOL_INDEX_READ_ACCUMULATOR: rt::Const<[OperandType; 1]> =
    rt::Const::new([OperandType::ConstantPoolIndex]);

pub static OPERAND_TYPES_CONTEXT_SLOT_READ_ACCUMULATOR: rt::Const<[OperandType; 1]> =
    rt::Const::new([OperandType::ContextSlot]);

pub static OPERAND_TYPES_IMM: rt::Const<[OperandType; 2]> = rt::Const::new([OperandType::Imm, OperandType::UImm]);

pub static OPERAND_TYPES_REG_CONTEXT_SLOT: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::Reg, OperandType::ContextSlot, OperandType::UImm]);

pub static OPERAND_TYPES_REG_REG_FLAG8: rt::Const<[OperandType; 4]> =
    rt::Const::new([OperandType::Reg, OperandType::Reg, OperandType::Flag8, OperandType::FeedbackSlot]);

pub static OPERAND_TYPES_REG_REG_LIST_READ_ACCUMULATOR: rt::Const<[OperandType; 4]> =
    rt::Const::new([OperandType::Reg, OperandType::RegList, OperandType::RegCount, OperandType::UImm]);

pub static OPERAND_TYPES_REG_OUT: rt::Const<[OperandType; 1]> = rt::Const::new([OperandType::RegOut]);

pub static OPERAND_TYPES_U_IMM_READ_ACCUMULATOR: rt::Const<[OperandType; 1]> = rt::Const::new([OperandType::UImm]);

pub static OPERAND_TYPES_CONSTANT_POOL_INDEX_FEEDBACK_SLOT: rt::Const<[OperandType; 2]> =
    rt::Const::new([OperandType::ConstantPoolIndex, OperandType::FeedbackSlot]);

pub static OPERAND_TYPES_REG_CONSTANT_POOL_INDEX: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::Reg, OperandType::ConstantPoolIndex, OperandType::FeedbackSlot]);

pub static OPERAND_TYPES_REG_CONTEXT_SLOT_REG: rt::Const<[OperandType; 5]> = rt::Const::new([
    OperandType::Reg,
    OperandType::ContextSlot,
    OperandType::UImm,
    OperandType::Reg,
    OperandType::FeedbackSlot,
]);

pub static OPERAND_TYPES_REG_REG_FEEDBACK_SLOT: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::Reg, OperandType::Reg, OperandType::FeedbackSlot]);

pub static OPERAND_TYPES_REG_OUT_LIST: rt::Const<[OperandType; 2]> =
    rt::Const::new([OperandType::RegOutList, OperandType::RegCount]);

pub static OPERAND_TYPES_REG_OUT_TRIPLE: rt::Const<[OperandType; 2]> =
    rt::Const::new([OperandType::RegOutTriple, OperandType::FeedbackSlot]);

pub static OPERAND_TYPES_CONSTANT_POOL_INDEX_FLAG8: rt::Const<[OperandType; 2]> =
    rt::Const::new([OperandType::ConstantPoolIndex, OperandType::Flag8]);

pub static OPERAND_TYPES_EMBEDDED_FEEDBACK: rt::Const<[OperandType; 1]> =
    rt::Const::new([OperandType::EmbeddedFeedback]);

pub static OPERAND_TYPES_FEEDBACK_SLOT_READ_WRITE_ACCUMULATOR: rt::Const<[OperandType; 1]> =
    rt::Const::new([OperandType::FeedbackSlot]);

pub static OPERAND_TYPES_FLAG8: rt::Const<[OperandType; 1]> = rt::Const::new([OperandType::Flag8]);

pub static OPERAND_TYPES_IMM_READ_WRITE_ACCUMULATOR: rt::Const<[OperandType; 2]> =
    rt::Const::new([OperandType::Imm, OperandType::EmbeddedFeedback]);

pub static OPERAND_TYPES_REG_EMBEDDED_FEEDBACK: rt::Const<[OperandType; 2]> =
    rt::Const::new([OperandType::Reg, OperandType::EmbeddedFeedback]);

pub static OPERAND_TYPES_REG_FEEDBACK_SLOT_READ_WRITE_ACCUMULATOR: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::Reg, OperandType::FeedbackSlot, OperandType::Flag8]);

pub static OPERAND_TYPES_REG_FEEDBACK_SLOT: rt::Const<[OperandType; 2]> =
    rt::Const::new([OperandType::Reg, OperandType::FeedbackSlot]);

pub static OPERAND_TYPES_REG_REG_REG: rt::Const<[OperandType; 4]> =
    rt::Const::new([OperandType::Reg, OperandType::Reg, OperandType::Reg, OperandType::FeedbackSlot]);

pub static OPERAND_TYPES_REG_REG_REG_2: rt::Const<[OperandType; 4]> =
    rt::Const::new([OperandType::Reg, OperandType::Reg, OperandType::Reg, OperandType::Reg]);

pub static OPERAND_TYPES_REG_REG_REG_3: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::Reg, OperandType::Reg, OperandType::Reg]);

pub static OPERAND_TYPES_REG_REG: rt::Const<[OperandType; 2]> = rt::Const::new([OperandType::Reg, OperandType::Reg]);

pub static OPERAND_TYPES_REG_REG_LIST: rt::Const<[OperandType; 4]> =
    rt::Const::new([OperandType::Reg, OperandType::RegList, OperandType::RegCount, OperandType::FeedbackSlot]);

pub static OPERAND_TYPES_REG_READ_WRITE_ACCUMULATOR: rt::Const<[OperandType; 1]> = rt::Const::new([OperandType::Reg]);

pub static OPERAND_TYPES_RUNTIME_ID_READ_WRITE_ACCUMULATOR_REG: rt::Const<[OperandType; 4]> =
    rt::Const::new([OperandType::RuntimeId, OperandType::Reg, OperandType::Reg, OperandType::Reg]);

pub static OPERAND_TYPES_RUNTIME_ID_READ_WRITE_ACCUMULATOR: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::RuntimeId, OperandType::Reg, OperandType::Reg]);

pub static OPERAND_TYPES_CONSTANT_POOL_INDEX_CONTEXT_SLOT: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::ConstantPoolIndex, OperandType::ContextSlot, OperandType::UImm]);

pub static OPERAND_TYPES_CONSTANT_POOL_INDEX_FEEDBACK_SLOT_FLAG16: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::ConstantPoolIndex, OperandType::FeedbackSlot, OperandType::Flag16]);

pub static OPERAND_TYPES_CONSTANT_POOL_INDEX_FEEDBACK_SLOT_FLAG8: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::ConstantPoolIndex, OperandType::FeedbackSlot, OperandType::Flag8]);

pub static OPERAND_TYPES_CONSTANT_POOL_INDEX_FEEDBACK_SLOT_U_IMM: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::ConstantPoolIndex, OperandType::FeedbackSlot, OperandType::UImm]);

pub static OPERAND_TYPES_CONSTANT_POOL_INDEX_U_IMM_WRITE_ACCUMULATOR: rt::Const<[OperandType; 2]> =
    rt::Const::new([OperandType::ConstantPoolIndex, OperandType::UImm]);

pub static OPERAND_TYPES_CONSTANT_POOL_INDEX_WRITE_ACCUMULATOR: rt::Const<[OperandType; 1]> =
    rt::Const::new([OperandType::ConstantPoolIndex]);

pub static OPERAND_TYPES_CONTEXT_SLOT_WRITE_ACCUMULATOR: rt::Const<[OperandType; 1]> =
    rt::Const::new([OperandType::ContextSlot]);

pub static OPERAND_TYPES_FEEDBACK_SLOT_WRITE_ACCUMULATOR: rt::Const<[OperandType; 1]> =
    rt::Const::new([OperandType::FeedbackSlot]);

pub static OPERAND_TYPES_IMM_WRITE_ACCUMULATOR: rt::Const<[OperandType; 1]> = rt::Const::new([OperandType::Imm]);

pub static OPERAND_TYPES_INTRINSIC_ID: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::IntrinsicId, OperandType::RegList, OperandType::RegCount]);

pub static OPERAND_TYPES_NATIVE_CONTEXT_INDEX: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::NativeContextIndex, OperandType::RegList, OperandType::RegCount]);

pub static OPERAND_TYPES_REG_CONSTANT_POOL_INDEX_WRITE_ACCUMULATOR: rt::Const<[OperandType; 2]> =
    rt::Const::new([OperandType::Reg, OperandType::ConstantPoolIndex]);

pub static OPERAND_TYPES_REG_FEEDBACK_SLOT_WRITE_ACCUMULATOR: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::Reg, OperandType::FeedbackSlot, OperandType::FeedbackSlot]);

pub static OPERAND_TYPES_REG_FLAG8: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::Reg, OperandType::Flag8, OperandType::FeedbackSlot]);

pub static OPERAND_TYPES_REG_REG_REG_4: rt::Const<[OperandType; 5]> =
    rt::Const::new([OperandType::Reg, OperandType::Reg, OperandType::Reg, OperandType::Reg, OperandType::FeedbackSlot]);

pub static OPERAND_TYPES_REG_REG_REG_PAIR: rt::Const<[OperandType; 4]> =
    rt::Const::new([OperandType::Reg, OperandType::Reg, OperandType::RegPair, OperandType::FeedbackSlot]);

pub static OPERAND_TYPES_REG_REG_OUT_LIST: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::Reg, OperandType::RegOutList, OperandType::RegCount]);

pub static OPERAND_TYPES_REG_WRITE_ACCUMULATOR: rt::Const<[OperandType; 1]> = rt::Const::new([OperandType::Reg]);

pub static OPERAND_TYPES_RUNTIME_ID_WRITE_ACCUMULATOR: rt::Const<[OperandType; 3]> =
    rt::Const::new([OperandType::RuntimeId, OperandType::RegList, OperandType::RegCount]);

pub static OPERAND_TYPE_INFOS_RUNTIME_ID_CLOBBER_ACCUMULATOR: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraitsRuntimeId::OPERAND_TYPE_INFO,
    OperandTraitsRegList::OPERAND_TYPE_INFO,
    OperandTraitsRegCount::OPERAND_TYPE_INFO,
    OperandTraitsRegOutPair::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_U_IMM_CLOBBER_ACCUMULATOR: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsUImm::OPERAND_TYPE_INFO,
    OperandTraitsImm::OPERAND_TYPE_INFO,
    OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_ABORT_REASON: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsAbortReason::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_CONSTANT_POOL_INDEX_REG: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsConstantPoolIndex::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_CONSTANT_POOL_INDEX_NONE: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsConstantPoolIndex::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_COVERAGE_SLOT: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsCoverageSlot::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_REG_CONSTANT_POOL_INDEX_NONE: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsConstantPoolIndex::OPERAND_TYPE_INFO,
    OperandTraitsUImm::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_REG_REG_OUT_PAIR: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsRegOutPair::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_REG_OUT: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraitsReg::OPERAND_TYPE_INFO, OperandTraitsRegOut::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_REG_NONE: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsReg::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_REG_IN_OUT: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsRegInOut::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_U_IMM_NONE_REG: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsUImm::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_U_IMM_NONE: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsUImm::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_CONSTANT_POOL_INDEX_U_IMM_READ_ACCUMULATOR: rt::Const<[OperandTypeInfo; 3]> =
    rt::Const::new([
        OperandTraitsConstantPoolIndex::OPERAND_TYPE_INFO,
        OperandTraitsUImm::OPERAND_TYPE_INFO,
        OperandTraitsImm::OPERAND_TYPE_INFO,
    ]);

pub static OPERAND_TYPE_INFOS_CONSTANT_POOL_INDEX_READ_ACCUMULATOR: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsConstantPoolIndex::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_CONTEXT_SLOT_READ_ACCUMULATOR: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsContextSlot::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_IMM: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraitsImm::OPERAND_TYPE_INFO, OperandTraitsUImm::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_REG_CONTEXT_SLOT: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsContextSlot::OPERAND_TYPE_INFO,
    OperandTraitsUImm::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_REG_FLAG8: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsFlag8::OPERAND_TYPE_INFO,
    OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_REG_LIST_READ_ACCUMULATOR: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsRegList::OPERAND_TYPE_INFO,
    OperandTraitsRegCount::OPERAND_TYPE_INFO,
    OperandTraitsUImm::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_OUT: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsRegOut::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_U_IMM_READ_ACCUMULATOR: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsUImm::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_CONSTANT_POOL_INDEX_FEEDBACK_SLOT: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraitsConstantPoolIndex::OPERAND_TYPE_INFO, OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_REG_CONSTANT_POOL_INDEX: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsConstantPoolIndex::OPERAND_TYPE_INFO,
    OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_CONTEXT_SLOT_REG: rt::Const<[OperandTypeInfo; 5]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsContextSlot::OPERAND_TYPE_INFO,
    OperandTraitsUImm::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_REG_FEEDBACK_SLOT: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_OUT_LIST: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraitsRegOutList::OPERAND_TYPE_INFO, OperandTraitsRegCount::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_REG_OUT_TRIPLE: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraitsRegOutTriple::OPERAND_TYPE_INFO, OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_CONSTANT_POOL_INDEX_FLAG8: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraitsConstantPoolIndex::OPERAND_TYPE_INFO, OperandTraitsFlag8::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_EMBEDDED_FEEDBACK: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsEmbeddedFeedback::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_FEEDBACK_SLOT_READ_WRITE_ACCUMULATOR: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_FLAG8: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsFlag8::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_IMM_READ_WRITE_ACCUMULATOR: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraitsImm::OPERAND_TYPE_INFO, OperandTraitsEmbeddedFeedback::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_REG_EMBEDDED_FEEDBACK: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraitsReg::OPERAND_TYPE_INFO, OperandTraitsEmbeddedFeedback::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_REG_FEEDBACK_SLOT_READ_WRITE_ACCUMULATOR: rt::Const<[OperandTypeInfo; 3]> =
    rt::Const::new([
        OperandTraitsReg::OPERAND_TYPE_INFO,
        OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
        OperandTraitsFlag8::OPERAND_TYPE_INFO,
    ]);

pub static OPERAND_TYPE_INFOS_REG_FEEDBACK_SLOT: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraitsReg::OPERAND_TYPE_INFO, OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_REG_REG_REG: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_REG_REG_2: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_REG_REG_3: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_REG: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraitsReg::OPERAND_TYPE_INFO, OperandTraitsReg::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_REG_REG_LIST: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsRegList::OPERAND_TYPE_INFO,
    OperandTraitsRegCount::OPERAND_TYPE_INFO,
    OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_READ_WRITE_ACCUMULATOR: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsReg::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_RUNTIME_ID_READ_WRITE_ACCUMULATOR_REG: rt::Const<[OperandTypeInfo; 4]> =
    rt::Const::new([
        OperandTraitsRuntimeId::OPERAND_TYPE_INFO,
        OperandTraitsReg::OPERAND_TYPE_INFO,
        OperandTraitsReg::OPERAND_TYPE_INFO,
        OperandTraitsReg::OPERAND_TYPE_INFO,
    ]);

pub static OPERAND_TYPE_INFOS_RUNTIME_ID_READ_WRITE_ACCUMULATOR: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsRuntimeId::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_CONSTANT_POOL_INDEX_CONTEXT_SLOT: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsConstantPoolIndex::OPERAND_TYPE_INFO,
    OperandTraitsContextSlot::OPERAND_TYPE_INFO,
    OperandTraitsUImm::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_CONSTANT_POOL_INDEX_FEEDBACK_SLOT_FLAG16: rt::Const<[OperandTypeInfo; 3]> =
    rt::Const::new([
        OperandTraitsConstantPoolIndex::OPERAND_TYPE_INFO,
        OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
        OperandTraitsFlag16::OPERAND_TYPE_INFO,
    ]);

pub static OPERAND_TYPE_INFOS_CONSTANT_POOL_INDEX_FEEDBACK_SLOT_FLAG8: rt::Const<[OperandTypeInfo; 3]> =
    rt::Const::new([
        OperandTraitsConstantPoolIndex::OPERAND_TYPE_INFO,
        OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
        OperandTraitsFlag8::OPERAND_TYPE_INFO,
    ]);

pub static OPERAND_TYPE_INFOS_CONSTANT_POOL_INDEX_FEEDBACK_SLOT_U_IMM: rt::Const<[OperandTypeInfo; 3]> =
    rt::Const::new([
        OperandTraitsConstantPoolIndex::OPERAND_TYPE_INFO,
        OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
        OperandTraitsUImm::OPERAND_TYPE_INFO,
    ]);

pub static OPERAND_TYPE_INFOS_CONSTANT_POOL_INDEX_U_IMM_WRITE_ACCUMULATOR: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraitsConstantPoolIndex::OPERAND_TYPE_INFO, OperandTraitsUImm::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_CONSTANT_POOL_INDEX_WRITE_ACCUMULATOR: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsConstantPoolIndex::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_CONTEXT_SLOT_WRITE_ACCUMULATOR: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsContextSlot::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_FEEDBACK_SLOT_WRITE_ACCUMULATOR: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_IMM_WRITE_ACCUMULATOR: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsImm::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_INTRINSIC_ID: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsIntrinsicId::OPERAND_TYPE_INFO,
    OperandTraitsRegList::OPERAND_TYPE_INFO,
    OperandTraitsRegCount::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_NATIVE_CONTEXT_INDEX: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsNativeContextIndex::OPERAND_TYPE_INFO,
    OperandTraitsRegList::OPERAND_TYPE_INFO,
    OperandTraitsRegCount::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_CONSTANT_POOL_INDEX_WRITE_ACCUMULATOR: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraitsReg::OPERAND_TYPE_INFO, OperandTraitsConstantPoolIndex::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_REG_FEEDBACK_SLOT_WRITE_ACCUMULATOR: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
    OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_FLAG8: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsFlag8::OPERAND_TYPE_INFO,
    OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_REG_REG_4: rt::Const<[OperandTypeInfo; 5]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_REG_REG_PAIR: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsRegPair::OPERAND_TYPE_INFO,
    OperandTraitsFeedbackSlot::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_REG_OUT_LIST: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsReg::OPERAND_TYPE_INFO,
    OperandTraitsRegOutList::OPERAND_TYPE_INFO,
    OperandTraitsRegCount::OPERAND_TYPE_INFO,
]);

pub static OPERAND_TYPE_INFOS_REG_WRITE_ACCUMULATOR: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraitsReg::OPERAND_TYPE_INFO]);

pub static OPERAND_TYPE_INFOS_RUNTIME_ID_WRITE_ACCUMULATOR: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraitsRuntimeId::OPERAND_TYPE_INFO,
    OperandTraitsRegList::OPERAND_TYPE_INFO,
    OperandTraitsRegCount::OPERAND_TYPE_INFO,
]);

pub static SINGLE_SCALE_OPERAND_SIZES_RUNTIME_ID_2: rt::Const<[OperandSize; 4]> =
    rt::Const::new([OPERAND_SIZE_2, OPERAND_SIZE, OPERAND_SIZE, OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_2: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OPERAND_SIZE, OPERAND_SIZE, OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_ABORT_REASON: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_CONSTANT_POOL_INDEX_NONE: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_COVERAGE_SLOT: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES: rt::Const<[OperandSize; 2]> = rt::Const::new([OPERAND_SIZE, OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_REG_NONE: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_REG_IN_OUT: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_U_IMM_NONE: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_CONSTANT_POOL_INDEX_READ_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_CONTEXT_SLOT_READ_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_REG: rt::Const<[OperandSize; 4]> =
    rt::Const::new([OPERAND_SIZE, OPERAND_SIZE, OPERAND_SIZE, OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_REG_OUT: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_U_IMM_READ_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_REG_REG: rt::Const<[OperandSize; 5]> =
    rt::Const::new([OPERAND_SIZE, OPERAND_SIZE, OPERAND_SIZE, OPERAND_SIZE, OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_EMBEDDED_FEEDBACK: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_FEEDBACK_SLOT_READ_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_FLAG8: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_REG_READ_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_RUNTIME_ID: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OPERAND_SIZE_2, OPERAND_SIZE, OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_CONSTANT_POOL_INDEX_WRITE_ACCUMULATOR_FEEDBACK_SLOT: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OPERAND_SIZE, OPERAND_SIZE, OPERAND_SIZE_2]);

pub static SINGLE_SCALE_OPERAND_SIZES_CONSTANT_POOL_INDEX_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_CONTEXT_SLOT_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_FEEDBACK_SLOT_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_IMM: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE]);

pub static SINGLE_SCALE_OPERAND_SIZES_REG_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE]);

pub static DOUBLE_SCALE_OPERAND_SIZES_3: rt::Const<[OperandSize; 4]> =
    rt::Const::new([OPERAND_SIZE_2, OPERAND_SIZE_2, OPERAND_SIZE_2, OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_2: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OPERAND_SIZE_2, OPERAND_SIZE_2, OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_ABORT_REASON: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE]);

pub static DOUBLE_SCALE_OPERAND_SIZES_CONSTANT_POOL_INDEX_NONE: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_COVERAGE_SLOT: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES: rt::Const<[OperandSize; 2]> = rt::Const::new([OPERAND_SIZE_2, OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_REG_NONE: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_REG_IN_OUT: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_U_IMM_NONE: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_CONSTANT_POOL_INDEX_READ_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_CONTEXT_SLOT_READ_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_REG_REG: rt::Const<[OperandSize; 4]> =
    rt::Const::new([OPERAND_SIZE_2, OPERAND_SIZE_2, OPERAND_SIZE, OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_REG_OUT: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_U_IMM_READ_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_REG: rt::Const<[OperandSize; 5]> =
    rt::Const::new([OPERAND_SIZE_2, OPERAND_SIZE_2, OPERAND_SIZE_2, OPERAND_SIZE_2, OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_READ_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OPERAND_SIZE_2, OPERAND_SIZE]);

pub static DOUBLE_SCALE_OPERAND_SIZES_EMBEDDED_FEEDBACK: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE]);

pub static DOUBLE_SCALE_OPERAND_SIZES_FEEDBACK_SLOT_READ_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_FLAG8_2: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE]);

pub static DOUBLE_SCALE_OPERAND_SIZES_FLAG8: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OPERAND_SIZE_2, OPERAND_SIZE_2, OPERAND_SIZE]);

pub static DOUBLE_SCALE_OPERAND_SIZES_REG_READ_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_CONSTANT_POOL_INDEX_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_CONTEXT_SLOT_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_FEEDBACK_SLOT_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_IMM: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_REG_COUNT: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OPERAND_SIZE, OPERAND_SIZE_2, OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_REG_WRITE_ACCUMULATOR_FLAG8: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OPERAND_SIZE_2, OPERAND_SIZE, OPERAND_SIZE_2]);

pub static DOUBLE_SCALE_OPERAND_SIZES_REG_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_2]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_RUNTIME_ID_2: rt::Const<[OperandSize; 4]> =
    rt::Const::new([OPERAND_SIZE_2, OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_2: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_ABORT_REASON: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_CONSTANT_POOL_INDEX_NONE: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_COVERAGE_SLOT: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_REG_NONE: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_REG_IN_OUT: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_U_IMM_NONE: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_CONSTANT_POOL_INDEX_READ_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_CONTEXT_SLOT_READ_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_REG_FEEDBACK_SLOT: rt::Const<[OperandSize; 4]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE, OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_REG: rt::Const<[OperandSize; 4]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_REG_OUT: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_U_IMM_READ_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_REG_REG: rt::Const<[OperandSize; 5]> = rt::Const::new([
    OPERAND_SIZE_QUADRUPLE,
    OPERAND_SIZE_QUADRUPLE,
    OPERAND_SIZE_QUADRUPLE,
    OPERAND_SIZE_QUADRUPLE,
    OPERAND_SIZE_QUADRUPLE,
]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_READ_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_EMBEDDED_FEEDBACK: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_FEEDBACK_SLOT_READ_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_FLAG8_2: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_FLAG8: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_REG_READ_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_RUNTIME_ID: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OPERAND_SIZE_2, OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_CONSTANT_POOL_INDEX_WRITE_ACCUMULATOR_FEEDBACK_SLOT: rt::Const<
    [OperandSize; 3],
> = rt::Const::new([OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE_2]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_CONSTANT_POOL_INDEX_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_CONTEXT_SLOT_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_FEEDBACK_SLOT_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_IMM: rt::Const<[OperandSize; 1]> = rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_REG_COUNT: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OPERAND_SIZE, OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_REG_WRITE_ACCUMULATOR_FLAG8: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE, OPERAND_SIZE, OPERAND_SIZE_QUADRUPLE]);

pub static QUADRUPLE_SCALE_OPERAND_SIZES_REG_WRITE_ACCUMULATOR: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OPERAND_SIZE_QUADRUPLE]);

pub static SINGLE_SCALE_OPERAND_OFFSETS_RUNTIME_ID_2: rt::Const<array<i32, 5>> =
    rt::Const::new(array::<i32, 5> { __elems: [1, 3, 4, 5, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_2: rt::Const<array<i32, 4>> =
    rt::Const::new(array::<i32, 4> { __elems: [1, 2, 3, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_ABORT_REASON: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_CONSTANT_POOL_INDEX_NONE: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_COVERAGE_SLOT: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS: rt::Const<array<i32, 3>> =
    rt::Const::new(array::<i32, 3> { __elems: [1, 2, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_REG_NONE: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_REG_IN_OUT: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_U_IMM_NONE: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_CONSTANT_POOL_INDEX_READ_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_CONTEXT_SLOT_READ_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_REG: rt::Const<array<i32, 5>> =
    rt::Const::new(array::<i32, 5> { __elems: [1, 2, 3, 4, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_REG_OUT: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_U_IMM_READ_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_REG_REG: rt::Const<array<i32, 6>> =
    rt::Const::new(array::<i32, 6> { __elems: [1, 2, 3, 4, 5, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_EMBEDDED_FEEDBACK: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_FEEDBACK_SLOT_READ_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_FLAG8: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_REG_READ_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_RUNTIME_ID: rt::Const<array<i32, 4>> =
    rt::Const::new(array::<i32, 4> { __elems: [1, 3, 4, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_CONSTANT_POOL_INDEX_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_CONTEXT_SLOT_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_FEEDBACK_SLOT_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_IMM: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static SINGLE_SCALE_OPERAND_OFFSETS_REG_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_3: rt::Const<array<i32, 5>> =
    rt::Const::new(array::<i32, 5> { __elems: [1, 3, 5, 7, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_2: rt::Const<array<i32, 4>> =
    rt::Const::new(array::<i32, 4> { __elems: [1, 3, 5, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_ABORT_REASON: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_CONSTANT_POOL_INDEX_NONE: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_COVERAGE_SLOT: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS: rt::Const<array<i32, 3>> =
    rt::Const::new(array::<i32, 3> { __elems: [1, 3, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_REG_NONE: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_REG_IN_OUT: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_U_IMM_NONE: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_CONSTANT_POOL_INDEX_READ_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_CONTEXT_SLOT_READ_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_REG_REG: rt::Const<array<i32, 5>> =
    rt::Const::new(array::<i32, 5> { __elems: [1, 3, 5, 6, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_REG_OUT: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_U_IMM_READ_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_REG: rt::Const<array<i32, 6>> =
    rt::Const::new(array::<i32, 6> { __elems: [1, 3, 5, 7, 9, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_EMBEDDED_FEEDBACK: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_FEEDBACK_SLOT_READ_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_FLAG8: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_REG_READ_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_CONSTANT_POOL_INDEX_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_CONTEXT_SLOT_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_FEEDBACK_SLOT_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_IMM: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_REG_COUNT: rt::Const<array<i32, 4>> =
    rt::Const::new(array::<i32, 4> { __elems: [1, 2, 4, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_REG_WRITE_ACCUMULATOR_FLAG8: rt::Const<array<i32, 4>> =
    rt::Const::new(array::<i32, 4> { __elems: [1, 3, 4, 0] });

pub static DOUBLE_SCALE_OPERAND_OFFSETS_REG_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_RUNTIME_ID_2: rt::Const<array<i32, 5>> =
    rt::Const::new(array::<i32, 5> { __elems: [1, 3, 7, 11, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_2: rt::Const<array<i32, 4>> =
    rt::Const::new(array::<i32, 4> { __elems: [1, 5, 9, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_ABORT_REASON: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_CONSTANT_POOL_INDEX_NONE: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_COVERAGE_SLOT: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS: rt::Const<array<i32, 3>> =
    rt::Const::new(array::<i32, 3> { __elems: [1, 5, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_REG_NONE: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_REG_IN_OUT: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_U_IMM_NONE: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_CONSTANT_POOL_INDEX_READ_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_CONTEXT_SLOT_READ_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_REG_FEEDBACK_SLOT: rt::Const<array<i32, 5>> =
    rt::Const::new(array::<i32, 5> { __elems: [1, 5, 9, 10, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_REG: rt::Const<array<i32, 5>> =
    rt::Const::new(array::<i32, 5> { __elems: [1, 5, 9, 13, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_REG_OUT: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_U_IMM_READ_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_REG_REG: rt::Const<array<i32, 6>> =
    rt::Const::new(array::<i32, 6> { __elems: [1, 5, 9, 13, 17, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_EMBEDDED_FEEDBACK: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_FEEDBACK_SLOT_READ_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_FLAG8: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_REG_READ_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_RUNTIME_ID: rt::Const<array<i32, 4>> =
    rt::Const::new(array::<i32, 4> { __elems: [1, 3, 7, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_CONSTANT_POOL_INDEX_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_CONTEXT_SLOT_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_FEEDBACK_SLOT_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_IMM: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_REG_COUNT: rt::Const<array<i32, 4>> =
    rt::Const::new(array::<i32, 4> { __elems: [1, 2, 6, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_REG_WRITE_ACCUMULATOR_FLAG8: rt::Const<array<i32, 4>> =
    rt::Const::new(array::<i32, 4> { __elems: [1, 5, 6, 0] });

pub static QUADRUPLE_SCALE_OPERAND_OFFSETS_REG_WRITE_ACCUMULATOR: rt::Const<array<i32, 2>> =
    rt::Const::new(array::<i32, 2> { __elems: [1, 0] });

impl BytecodeTraitsRegListClobberAccumulator {
    pub const SINGLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_SINGLE_3
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_2
        + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_DOUBLE_3
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_2
        + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_QUADRUPLE_3
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_2
        + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl BytecodeTraitsImm {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraits_4<0, { OperandType::AbortReason as u8 }> {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

impl BytecodeTraitsRegRegConstantPoolIndex {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

pub const SINGLE_SCALE_SIZE_CONSTANT_POOL_INDEX: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_2;

impl BytecodeTraits_4<0, { OperandType::CoverageSlot as u8 }> {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraitsConstantPoolIndexNone {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraitsRegRegOutPair {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl BytecodeTraitsRegOut {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

pub const SINGLE_SCALE_SIZE_REG: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4;

impl BytecodeTraits_4<0, { OperandType::RegInOut as u8 }> {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl BytecodeTraitsRegRegUImm {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

pub const SINGLE_SCALE_SIZE_U_IMM: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_2;

impl BytecodeTraitsUImmReadAccumulatorConstantPoolIndex {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

pub const SINGLE_SCALE_SIZE_CONTEXT_SLOT: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_2;

pub const SINGLE_SCALE_SIZE_U_IMM_2: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

pub const SINGLE_SCALE_SIZE_CONTEXT_SLOT_2: i32 =
    1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2;

pub const SINGLE_SCALE_SIZE_REG_FLAG8: i32 = 1
    + OPERAND_SCALER_SIZE_SINGLE_4
    + OPERAND_SCALER_SIZE_SINGLE_4
    + OPERAND_SCALER_SIZE_SINGLE
    + OPERAND_SCALER_SIZE_SINGLE_2;

impl BytecodeTraitsRegListReadAccumulator {
    pub const SINGLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_2
        + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_2
        + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_2
        + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraits_4<1, { OperandType::RegOut as u8 }> {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

pub const SINGLE_SCALE_SIZE_FEEDBACK_SLOT_CONSTANT_POOL_INDEX: i32 =
    1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2;

pub const SINGLE_SCALE_SIZE_CONSTANT_POOL_INDEX_2: i32 =
    1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2;

pub const SINGLE_SCALE_SIZE_CONTEXT_SLOT_REG: i32 = 1
    + OPERAND_SCALER_SIZE_SINGLE_4
    + OPERAND_SCALER_SIZE_SINGLE_2
    + OPERAND_SCALER_SIZE_SINGLE_2
    + OPERAND_SCALER_SIZE_SINGLE_4
    + OPERAND_SCALER_SIZE_SINGLE_2;

pub const SINGLE_SCALE_SIZE_REG_FEEDBACK_SLOT: i32 =
    1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

impl BytecodeTraitsRegCount {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraitsFeedbackSlotReadAndClobberAccumulator_2 {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraitsFlag8ReadWriteAccumulator {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

impl BytecodeTraits_4<3, { OperandType::EmbeddedFeedback as u8 }> {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

pub const SINGLE_SCALE_SIZE_FEEDBACK_SLOT: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_2;

impl BytecodeTraits_4<3, { OperandType::Flag8 as u8 }> {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

impl BytecodeTraitsEmbeddedFeedbackImm {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

impl BytecodeTraitsEmbeddedFeedbackReg {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

impl BytecodeTraitsFeedbackSlotFlag8ReadWriteAccumulator {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

pub const SINGLE_SCALE_SIZE_FEEDBACK_SLOT_REG: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

pub const SINGLE_SCALE_SIZE_REG_REG: i32 = 1
    + OPERAND_SCALER_SIZE_SINGLE_4
    + OPERAND_SCALER_SIZE_SINGLE_4
    + OPERAND_SCALER_SIZE_SINGLE_4
    + OPERAND_SCALER_SIZE_SINGLE_2;

impl BytecodeTraitsRegRegReg_2 {
    pub const SINGLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl BytecodeTraitsRegRegReg_3 {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl BytecodeTraitsReg_2 {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

pub const SINGLE_SCALE_SIZE_REG_LIST: i32 = 1
    + OPERAND_SCALER_SIZE_SINGLE_4
    + OPERAND_SCALER_SIZE_SINGLE_4
    + OPERAND_SCALER_SIZE_SINGLE_2
    + OPERAND_SCALER_SIZE_SINGLE_2;

impl BytecodeTraitsRegRegRuntimeId {
    pub const SINGLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_SINGLE_3
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_DOUBLE_3
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_QUADRUPLE_3
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl BytecodeTraitsRegRegRuntimeId_2 {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_3 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_3 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_3 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl BytecodeTraitsContextSlotWriteAccumulatorConstantPoolIndex {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraitsFeedbackSlotFlag16 {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_3;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_3;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_3;
}

impl BytecodeTraitsFeedbackSlotFlag8WriteAccumulator {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

impl BytecodeTraitsFeedbackSlotUImm {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraitsUImmWriteAccumulatorConstantPoolIndex {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraits_4<2, { OperandType::Imm as u8 }> {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl BytecodeTraitsRegListWriteAccumulatorIntrinsicId {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraitsRegListWriteAccumulatorNativeContextIndex {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraitsConstantPoolIndexWriteAccumulator {
    pub const SINGLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraitsFeedbackSlotFeedbackSlot {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraitsFlag8WriteAccumulator {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraitsRegRegReg_5 {
    pub const SINGLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraitsRegRegPair {
    pub const SINGLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 = 1
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraitsRegOutList {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraitsRegListWriteAccumulatorRuntimeId {
    pub const SINGLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_3 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_3 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_3 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

pub const DOUBLE_SCALE_SIZE_CONSTANT_POOL_INDEX: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_2;

pub const DOUBLE_SCALE_SIZE_REG: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4;

pub const DOUBLE_SCALE_SIZE_U_IMM: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_2;

pub const DOUBLE_SCALE_SIZE_CONTEXT_SLOT: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_2;

pub const DOUBLE_SCALE_SIZE_U_IMM_2: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

pub const DOUBLE_SCALE_SIZE_CONTEXT_SLOT_2: i32 =
    1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2;

pub const DOUBLE_SCALE_SIZE_REG_FLAG8: i32 = 1
    + OPERAND_SCALER_SIZE_DOUBLE_4
    + OPERAND_SCALER_SIZE_DOUBLE_4
    + OPERAND_SCALER_SIZE_DOUBLE
    + OPERAND_SCALER_SIZE_DOUBLE_2;

pub const DOUBLE_SCALE_SIZE_FEEDBACK_SLOT_CONSTANT_POOL_INDEX: i32 =
    1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2;

pub const DOUBLE_SCALE_SIZE_CONSTANT_POOL_INDEX_2: i32 =
    1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2;

pub const DOUBLE_SCALE_SIZE_CONTEXT_SLOT_REG: i32 = 1
    + OPERAND_SCALER_SIZE_DOUBLE_4
    + OPERAND_SCALER_SIZE_DOUBLE_2
    + OPERAND_SCALER_SIZE_DOUBLE_2
    + OPERAND_SCALER_SIZE_DOUBLE_4
    + OPERAND_SCALER_SIZE_DOUBLE_2;

pub const DOUBLE_SCALE_SIZE_REG_FEEDBACK_SLOT: i32 =
    1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

pub const DOUBLE_SCALE_SIZE_FEEDBACK_SLOT: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_2;

pub const DOUBLE_SCALE_SIZE_FEEDBACK_SLOT_REG: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

pub const DOUBLE_SCALE_SIZE_REG_REG: i32 = 1
    + OPERAND_SCALER_SIZE_DOUBLE_4
    + OPERAND_SCALER_SIZE_DOUBLE_4
    + OPERAND_SCALER_SIZE_DOUBLE_4
    + OPERAND_SCALER_SIZE_DOUBLE_2;

pub const DOUBLE_SCALE_SIZE_REG_LIST: i32 = 1
    + OPERAND_SCALER_SIZE_DOUBLE_4
    + OPERAND_SCALER_SIZE_DOUBLE_4
    + OPERAND_SCALER_SIZE_DOUBLE_2
    + OPERAND_SCALER_SIZE_DOUBLE_2;

pub const QUADRUPLE_SCALE_SIZE_CONSTANT_POOL_INDEX: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_2;

pub const QUADRUPLE_SCALE_SIZE_REG: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4;

pub const QUADRUPLE_SCALE_SIZE_U_IMM: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_2;

pub const QUADRUPLE_SCALE_SIZE_CONTEXT_SLOT: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_2;

pub const QUADRUPLE_SCALE_SIZE_U_IMM_2: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;

pub const QUADRUPLE_SCALE_SIZE_CONTEXT_SLOT_2: i32 =
    1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2;

pub const QUADRUPLE_SCALE_SIZE_REG_FLAG8: i32 = 1
    + OPERAND_SCALER_SIZE_QUADRUPLE_4
    + OPERAND_SCALER_SIZE_QUADRUPLE_4
    + OPERAND_SCALER_SIZE_QUADRUPLE
    + OPERAND_SCALER_SIZE_QUADRUPLE_2;

pub const QUADRUPLE_SCALE_SIZE_FEEDBACK_SLOT_CONSTANT_POOL_INDEX: i32 =
    1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2;

pub const QUADRUPLE_SCALE_SIZE_CONSTANT_POOL_INDEX_2: i32 =
    1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2;

pub const QUADRUPLE_SCALE_SIZE_CONTEXT_SLOT_REG: i32 = 1
    + OPERAND_SCALER_SIZE_QUADRUPLE_4
    + OPERAND_SCALER_SIZE_QUADRUPLE_2
    + OPERAND_SCALER_SIZE_QUADRUPLE_2
    + OPERAND_SCALER_SIZE_QUADRUPLE_4
    + OPERAND_SCALER_SIZE_QUADRUPLE_2;

pub const QUADRUPLE_SCALE_SIZE_REG_FEEDBACK_SLOT: i32 =
    1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;

pub const QUADRUPLE_SCALE_SIZE_FEEDBACK_SLOT: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_2;

pub const QUADRUPLE_SCALE_SIZE_FEEDBACK_SLOT_REG: i32 =
    1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;

pub const QUADRUPLE_SCALE_SIZE_REG_REG: i32 = 1
    + OPERAND_SCALER_SIZE_QUADRUPLE_4
    + OPERAND_SCALER_SIZE_QUADRUPLE_4
    + OPERAND_SCALER_SIZE_QUADRUPLE_4
    + OPERAND_SCALER_SIZE_QUADRUPLE_2;

pub const QUADRUPLE_SCALE_SIZE_REG_LIST: i32 = 1
    + OPERAND_SCALER_SIZE_QUADRUPLE_4
    + OPERAND_SCALER_SIZE_QUADRUPLE_4
    + OPERAND_SCALER_SIZE_QUADRUPLE_2
    + OPERAND_SCALER_SIZE_QUADRUPLE_2;

pub const IMPLICIT_REGISTER_USE_CLOBBER_ACCUMULATOR: ImplicitRegisterUse = 4;

pub const IMPLICIT_REGISTER_USE_NONE: ImplicitRegisterUse = 0;

pub const IMPLICIT_REGISTER_USE_READ_ACCUMULATOR: ImplicitRegisterUse = 1;

pub const IMPLICIT_REGISTER_USE_READ_AND_CLOBBER_ACCUMULATOR: ImplicitRegisterUse = 5;

pub const IMPLICIT_REGISTER_USE_READ_WRITE_ACCUMULATOR: ImplicitRegisterUse = 3;

pub const IMPLICIT_REGISTER_USE_WRITE_ACCUMULATOR: ImplicitRegisterUse = 2;

pub const OPERAND_COUNT_4: i32 = 4;

pub const OPERAND_COUNT_3: i32 = 3;

pub const OPERAND_COUNT: i32 = 1;

pub const OPERAND_COUNT_2: i32 = 2;

pub const OPERAND_COUNT_REG: i32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_5<const IMPLICIT_REGISTER_USE: u8> {
    pub _empty: u8,
}

pub const SINGLE_SCALE_SIZE: i32 = 1;

pub const DOUBLE_SCALE_SIZE: i32 = 1;

pub const QUADRUPLE_SCALE_SIZE: i32 = 1;

impl BytecodeTraits_5<4> {
    pub const IMPLICIT_REGISTER_USE: ImplicitRegisterUse = 4;
}

impl BytecodeTraits_5<0> {
    pub const IMPLICIT_REGISTER_USE: ImplicitRegisterUse = 0;
}

impl BytecodeTraits_5<1> {
    pub const IMPLICIT_REGISTER_USE: ImplicitRegisterUse = 1;
}

impl BytecodeTraits_5<9> {
    pub const IMPLICIT_REGISTER_USE: ImplicitRegisterUse = 9;
}

impl BytecodeTraits_5<3> {
    pub const IMPLICIT_REGISTER_USE: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_5<2> {
    pub const IMPLICIT_REGISTER_USE: ImplicitRegisterUse = 2;
}

pub const BYTECODE_TRAITS_OPERAND_COUNT: i32 = 0;
