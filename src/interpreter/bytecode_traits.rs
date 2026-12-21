// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-traits.h

use crate::lib::array::array;
use crate::src::interpreter::bytecode_operands::{
    ImplicitRegisterUse, OperandSize, OperandType, OperandTypeInfo, implicit_register_use, operand_scale,
};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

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
    * if OperandTypeInfoTraitsFixedUnsignedByte::IS_SCALABLE { operand_scale::DOUBLE as i32 } else { 1 };

pub const OPERAND_SCALER_SIZE_QUADRUPLE: i32 = OperandTypeInfoTraitsFixedUnsignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsFixedUnsignedByte::IS_SCALABLE { operand_scale::QUADRUPLE as i32 } else { 1 };

pub const OPERAND_SCALER_SIZE_SINGLE: i32 = OperandTypeInfoTraitsFixedUnsignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsFixedUnsignedByte::IS_SCALABLE { operand_scale::SINGLE as i32 } else { 1 };

pub const OPERAND_SCALER_SIZE_DOUBLE_2: i32 = OperandTypeInfoTraitsScalableUnsignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsScalableUnsignedByte::IS_SCALABLE { operand_scale::DOUBLE as i32 } else { 1 };

pub const OPERAND_SCALER_SIZE_QUADRUPLE_2: i32 = OperandTypeInfoTraitsScalableUnsignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsScalableUnsignedByte::IS_SCALABLE { operand_scale::QUADRUPLE as i32 } else { 1 };

pub const OPERAND_SCALER_SIZE_SINGLE_2: i32 = OperandTypeInfoTraitsScalableUnsignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsScalableUnsignedByte::IS_SCALABLE { operand_scale::SINGLE as i32 } else { 1 };

pub const OPERAND_SCALER_SIZE_DOUBLE_3: i32 = OperandTypeInfoTraitsFixedUnsignedShort::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsFixedUnsignedShort::IS_SCALABLE { operand_scale::DOUBLE as i32 } else { 1 };

pub const OPERAND_SCALER_SIZE_QUADRUPLE_3: i32 = OperandTypeInfoTraitsFixedUnsignedShort::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsFixedUnsignedShort::IS_SCALABLE { operand_scale::QUADRUPLE as i32 } else { 1 };

pub const OPERAND_SCALER_SIZE_SINGLE_3: i32 = OperandTypeInfoTraitsFixedUnsignedShort::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsFixedUnsignedShort::IS_SCALABLE { operand_scale::SINGLE as i32 } else { 1 };

pub const OPERAND_SCALER_SIZE_DOUBLE_4: i32 = OperandTypeInfoTraitsScalableSignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsScalableSignedByte::IS_SCALABLE { operand_scale::DOUBLE as i32 } else { 1 };

pub const OPERAND_SCALER_SIZE_QUADRUPLE_4: i32 = OperandTypeInfoTraitsScalableSignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsScalableSignedByte::IS_SCALABLE { operand_scale::QUADRUPLE as i32 } else { 1 };

pub const OPERAND_SCALER_SIZE_SINGLE_4: i32 = OperandTypeInfoTraitsScalableSignedByte::UNSCALED_SIZE as i32
    * if OperandTypeInfoTraitsScalableSignedByte::IS_SCALABLE { operand_scale::SINGLE as i32 } else { 1 };

pub const OPERAND_SIZE: OperandSize = OperandSize::Byte;

pub const OPERAND_SIZE_2: OperandSize = OperandSize::Short;

pub const OPERAND_SIZE_QUADRUPLE: OperandSize = OperandSize::Quad;

pub const OPERAND_SIZE_NONE: OperandSize = OperandSize::None;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits<
    const IMPLICIT_REGISTER_USE: u8,
    const OPERANDS0: u8,
    const OPERANDS1: u8,
    const OPERANDS2: u8,
    const OPERANDS3: u8,
> {
    pub _empty: u8,
}

pub type BytecodeTraitsClobberAccumulator = BytecodeTraits<
    { implicit_register_use::CLOBBER_ACCUMULATOR },
    { OperandType::RuntimeId as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::RegOutPair as u8 },
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits3<
    const IMPLICIT_REGISTER_USE: u8,
    const OPERANDS0: u8,
    const OPERANDS1: u8,
    const OPERANDS2: u8,
> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits1<const IMPLICIT_REGISTER_USE: u8, const OPERANDS0: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits2<const IMPLICIT_REGISTER_USE: u8, const OPERANDS0: u8, const OPERANDS1: u8> {
    pub _empty: u8,
}

pub type BytecodeTraitsReadAccumulatorReg = BytecodeTraits<
    { implicit_register_use::READ_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Flag8 as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsReadAccumulatorRegList = BytecodeTraits<
    { implicit_register_use::READ_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::UImm as u8 },
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraitsReg<const IMPLICIT_REGISTER_USE: u8, const OPERANDS1: u8, const OPERANDS2: u8> {
    pub _empty: u8,
}

pub type BytecodeTraitsReadAndClobberAccumulator = BytecodeTraits<
    { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Flag8 as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsReadWriteAccumulatorRegReg = BytecodeTraits<
    { implicit_register_use::READ_WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsReadWriteAccumulatorRegReg_2 = BytecodeTraits<
    { implicit_register_use::READ_WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
>;

pub type BytecodeTraitsReadWriteAccumulatorRegRegList = BytecodeTraits<
    { implicit_register_use::READ_WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsReadWriteAccumulatorRuntimeId = BytecodeTraits<
    { implicit_register_use::READ_WRITE_ACCUMULATOR },
    { OperandType::RuntimeId as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
>;

pub type BytecodeTraitsWriteAccumulatorReg = BytecodeTraits<
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsWriteAccumulatorRegPair = BytecodeTraits<
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::RegPair as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeTraitsWriteAccumulatorRegCount = BytecodeTraits<
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::FeedbackSlot as u8 },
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

impl BytecodeTraitsClobberAccumulator {
    pub const SINGLE_SCALE_SIZE_CLOBBER_ACCUMULATOR: i32 = 1
        + OPERAND_SCALER_SIZE_SINGLE_3
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_2
        + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE_CLOBBER_ACCUMULATOR: i32 = 1
        + OPERAND_SCALER_SIZE_DOUBLE_3
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_2
        + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE_CLOBBER_ACCUMULATOR: i32 = 1
        + OPERAND_SCALER_SIZE_QUADRUPLE_3
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_2
        + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl
    BytecodeTraits3<
        { implicit_register_use::CLOBBER_ACCUMULATOR },
        { OperandType::UImm as u8 },
        { OperandType::Imm as u8 },
        { OperandType::FeedbackSlot as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_IMM: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_IMM: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_IMM: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraits1<{ implicit_register_use::NONE }, { OperandType::AbortReason as u8 }> {
    pub const SINGLE_SCALE_SIZE_ABORT_REASON: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE_ABORT_REASON: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE_ABORT_REASON: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

impl
    BytecodeTraits3<
        { implicit_register_use::NONE },
        { OperandType::ConstantPoolIndex as u8 },
        { OperandType::Reg as u8 },
        { OperandType::Reg as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_REG_CONSTANT_POOL_INDEX: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE_REG_CONSTANT_POOL_INDEX: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE_REG_CONSTANT_POOL_INDEX: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

pub const SINGLE_SCALE_SIZE_CONSTANT_POOL_INDEX: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_2;

impl BytecodeTraits1<{ implicit_register_use::NONE }, { OperandType::CoverageSlot as u8 }> {
    pub const SINGLE_SCALE_SIZE_COVERAGE_SLOT: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_COVERAGE_SLOT: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_COVERAGE_SLOT: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl
    BytecodeTraits3<
        { implicit_register_use::NONE },
        { OperandType::Reg as u8 },
        { OperandType::ConstantPoolIndex as u8 },
        { OperandType::UImm as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_CONSTANT_POOL_INDEX: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_CONSTANT_POOL_INDEX: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_CONSTANT_POOL_INDEX: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl
    BytecodeTraits3<
        { implicit_register_use::NONE },
        { OperandType::Reg as u8 },
        { OperandType::Reg as u8 },
        { OperandType::RegOutPair as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_REG_REG_NONE: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE_REG_REG_NONE: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE_REG_REG_NONE: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl BytecodeTraits2<{ implicit_register_use::NONE }, { OperandType::Reg as u8 }, { OperandType::RegOut as u8 }> {
    pub const SINGLE_SCALE_SIZE_REG_OUT: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE_REG_OUT: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE_REG_OUT: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

pub const SINGLE_SCALE_SIZE_REG: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4;

impl BytecodeTraits1<{ implicit_register_use::NONE }, { OperandType::RegInOut as u8 }> {
    pub const SINGLE_SCALE_SIZE_REG_IN_OUT: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE_REG_IN_OUT: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE_REG_IN_OUT: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl
    BytecodeTraits3<
        { implicit_register_use::NONE },
        { OperandType::UImm as u8 },
        { OperandType::Reg as u8 },
        { OperandType::Reg as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_REG_U_IMM: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE_REG_U_IMM: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE_REG_U_IMM: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

pub const SINGLE_SCALE_SIZE_U_IMM: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_2;

impl
    BytecodeTraits3<
        { implicit_register_use::READ_ACCUMULATOR },
        { OperandType::ConstantPoolIndex as u8 },
        { OperandType::UImm as u8 },
        { OperandType::Imm as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_U_IMM: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE_U_IMM: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE_U_IMM: i32 =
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

impl BytecodeTraitsReadAccumulatorRegList {
    pub const SINGLE_SCALE_SIZE_READ_ACCUMULATOR: i32 = 1
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_2
        + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_READ_ACCUMULATOR: i32 = 1
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_2
        + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_READ_ACCUMULATOR: i32 = 1
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_2
        + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraits1<{ implicit_register_use::READ_ACCUMULATOR }, { OperandType::RegOut as u8 }> {
    pub const SINGLE_SCALE_SIZE_REG_OUT: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE_REG_OUT: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE_REG_OUT: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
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

impl
    BytecodeTraits2<
        { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
        { OperandType::RegOutList as u8 },
        { OperandType::RegCount as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_REG_COUNT: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_REG_COUNT: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_REG_COUNT: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl
    BytecodeTraits2<
        { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
        { OperandType::RegOutTriple as u8 },
        { OperandType::FeedbackSlot as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_FEEDBACK_SLOT: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_FEEDBACK_SLOT: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_FEEDBACK_SLOT: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl
    BytecodeTraits2<
        { implicit_register_use::READ_WRITE_ACCUMULATOR },
        { OperandType::ConstantPoolIndex as u8 },
        { OperandType::Flag8 as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_FLAG8: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE_FLAG8: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE_FLAG8: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

impl BytecodeTraits1<{ implicit_register_use::READ_WRITE_ACCUMULATOR }, { OperandType::EmbeddedFeedback as u8 }> {
    pub const SINGLE_SCALE_SIZE_EMBEDDED_FEEDBACK: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE_EMBEDDED_FEEDBACK: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE_EMBEDDED_FEEDBACK: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

pub const SINGLE_SCALE_SIZE_FEEDBACK_SLOT: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_2;

impl BytecodeTraits1<{ implicit_register_use::READ_WRITE_ACCUMULATOR }, { OperandType::Flag8 as u8 }> {
    pub const SINGLE_SCALE_SIZE_FLAG8: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE_FLAG8: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE_FLAG8: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

impl
    BytecodeTraits2<
        { implicit_register_use::READ_WRITE_ACCUMULATOR },
        { OperandType::Imm as u8 },
        { OperandType::EmbeddedFeedback as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_EMBEDDED_FEEDBACK_IMM: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE_EMBEDDED_FEEDBACK_IMM: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE_EMBEDDED_FEEDBACK_IMM: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

impl
    BytecodeTraits2<
        { implicit_register_use::READ_WRITE_ACCUMULATOR },
        { OperandType::Reg as u8 },
        { OperandType::EmbeddedFeedback as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_EMBEDDED_FEEDBACK_REG: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE_EMBEDDED_FEEDBACK_REG: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE_EMBEDDED_FEEDBACK_REG: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

impl
    BytecodeTraits3<
        { implicit_register_use::READ_WRITE_ACCUMULATOR },
        { OperandType::Reg as u8 },
        { OperandType::FeedbackSlot as u8 },
        { OperandType::Flag8 as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_FEEDBACK_SLOT_FLAG8_READ_WRITE_ACCUMULATOR: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE_FEEDBACK_SLOT_FLAG8_READ_WRITE_ACCUMULATOR: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE_FEEDBACK_SLOT_FLAG8_READ_WRITE_ACCUMULATOR: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

pub const SINGLE_SCALE_SIZE_FEEDBACK_SLOT_REG: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

pub const SINGLE_SCALE_SIZE_REG_REG: i32 = 1
    + OPERAND_SCALER_SIZE_SINGLE_4
    + OPERAND_SCALER_SIZE_SINGLE_4
    + OPERAND_SCALER_SIZE_SINGLE_4
    + OPERAND_SCALER_SIZE_SINGLE_2;

impl BytecodeTraitsReadWriteAccumulatorRegReg_2 {
    pub const SINGLE_SCALE_SIZE_READ_WRITE_ACCUMULATOR_REG: i32 = 1
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE_READ_WRITE_ACCUMULATOR_REG: i32 = 1
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE_READ_WRITE_ACCUMULATOR_REG: i32 = 1
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl
    BytecodeTraits3<
        { implicit_register_use::READ_WRITE_ACCUMULATOR },
        { OperandType::Reg as u8 },
        { OperandType::Reg as u8 },
        { OperandType::Reg as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_REG_REG_READ_WRITE_ACCUMULATOR: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE_REG_REG_READ_WRITE_ACCUMULATOR: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE_REG_REG_READ_WRITE_ACCUMULATOR: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl
    BytecodeTraits2<
        { implicit_register_use::READ_WRITE_ACCUMULATOR },
        { OperandType::Reg as u8 },
        { OperandType::Reg as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_REG: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE_REG: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE_REG: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

pub const SINGLE_SCALE_SIZE_REG_LIST: i32 = 1
    + OPERAND_SCALER_SIZE_SINGLE_4
    + OPERAND_SCALER_SIZE_SINGLE_4
    + OPERAND_SCALER_SIZE_SINGLE_2
    + OPERAND_SCALER_SIZE_SINGLE_2;

impl BytecodeTraitsReadWriteAccumulatorRuntimeId {
    pub const SINGLE_SCALE_SIZE_READ_WRITE_ACCUMULATOR_RUNTIME_ID: i32 = 1
        + OPERAND_SCALER_SIZE_SINGLE_3
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE_READ_WRITE_ACCUMULATOR_RUNTIME_ID: i32 = 1
        + OPERAND_SCALER_SIZE_DOUBLE_3
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE_READ_WRITE_ACCUMULATOR_RUNTIME_ID: i32 = 1
        + OPERAND_SCALER_SIZE_QUADRUPLE_3
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl
    BytecodeTraits3<
        { implicit_register_use::READ_WRITE_ACCUMULATOR },
        { OperandType::RuntimeId as u8 },
        { OperandType::Reg as u8 },
        { OperandType::Reg as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_REG_RUNTIME_ID: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_3 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE_REG_RUNTIME_ID: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_3 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE_REG_RUNTIME_ID: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_3 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl
    BytecodeTraits3<
        { implicit_register_use::WRITE_ACCUMULATOR },
        { OperandType::ConstantPoolIndex as u8 },
        { OperandType::ContextSlot as u8 },
        { OperandType::UImm as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_CONTEXT_SLOT: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_CONTEXT_SLOT: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_CONTEXT_SLOT: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl
    BytecodeTraits3<
        { implicit_register_use::WRITE_ACCUMULATOR },
        { OperandType::ConstantPoolIndex as u8 },
        { OperandType::FeedbackSlot as u8 },
        { OperandType::Flag16 as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_FEEDBACK_SLOT_FLAG16: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_3;

    pub const DOUBLE_SCALE_SIZE_FEEDBACK_SLOT_FLAG16: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_3;

    pub const QUADRUPLE_SCALE_SIZE_FEEDBACK_SLOT_FLAG16: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_3;
}

impl
    BytecodeTraits3<
        { implicit_register_use::WRITE_ACCUMULATOR },
        { OperandType::ConstantPoolIndex as u8 },
        { OperandType::FeedbackSlot as u8 },
        { OperandType::Flag8 as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_FEEDBACK_SLOT_FLAG8_WRITE_ACCUMULATOR: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE;

    pub const DOUBLE_SCALE_SIZE_FEEDBACK_SLOT_FLAG8_WRITE_ACCUMULATOR: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE;

    pub const QUADRUPLE_SCALE_SIZE_FEEDBACK_SLOT_FLAG8_WRITE_ACCUMULATOR: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE;
}

impl
    BytecodeTraits3<
        { implicit_register_use::WRITE_ACCUMULATOR },
        { OperandType::ConstantPoolIndex as u8 },
        { OperandType::FeedbackSlot as u8 },
        { OperandType::UImm as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_FEEDBACK_SLOT_U_IMM: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_FEEDBACK_SLOT_U_IMM: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_FEEDBACK_SLOT_U_IMM: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl
    BytecodeTraits2<
        { implicit_register_use::WRITE_ACCUMULATOR },
        { OperandType::ConstantPoolIndex as u8 },
        { OperandType::UImm as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_U_IMM: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_U_IMM: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_U_IMM: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl BytecodeTraits1<{ implicit_register_use::WRITE_ACCUMULATOR }, { OperandType::Imm as u8 }> {
    pub const SINGLE_SCALE_SIZE_IMM: i32 = 1 + OPERAND_SCALER_SIZE_SINGLE_4;

    pub const DOUBLE_SCALE_SIZE_IMM: i32 = 1 + OPERAND_SCALER_SIZE_DOUBLE_4;

    pub const QUADRUPLE_SCALE_SIZE_IMM: i32 = 1 + OPERAND_SCALER_SIZE_QUADRUPLE_4;
}

impl
    BytecodeTraits3<
        { implicit_register_use::WRITE_ACCUMULATOR },
        { OperandType::IntrinsicId as u8 },
        { OperandType::RegList as u8 },
        { OperandType::RegCount as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_REG_LIST_INTRINSIC_ID: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_REG_LIST_INTRINSIC_ID: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_REG_LIST_INTRINSIC_ID: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl
    BytecodeTraits3<
        { implicit_register_use::WRITE_ACCUMULATOR },
        { OperandType::NativeContextIndex as u8 },
        { OperandType::RegList as u8 },
        { OperandType::RegCount as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_REG_LIST_NATIVE_CONTEXT_INDEX: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_REG_LIST_NATIVE_CONTEXT_INDEX: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_REG_LIST_NATIVE_CONTEXT_INDEX: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl
    BytecodeTraits2<
        { implicit_register_use::WRITE_ACCUMULATOR },
        { OperandType::Reg as u8 },
        { OperandType::ConstantPoolIndex as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_CONSTANT_POOL_INDEX: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_CONSTANT_POOL_INDEX: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_CONSTANT_POOL_INDEX: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl
    BytecodeTraits3<
        { implicit_register_use::WRITE_ACCUMULATOR },
        { OperandType::Reg as u8 },
        { OperandType::FeedbackSlot as u8 },
        { OperandType::FeedbackSlot as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_FEEDBACK_SLOT_FEEDBACK_SLOT: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_FEEDBACK_SLOT_FEEDBACK_SLOT: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_FEEDBACK_SLOT_FEEDBACK_SLOT: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl
    BytecodeTraits3<
        { implicit_register_use::WRITE_ACCUMULATOR },
        { OperandType::Reg as u8 },
        { OperandType::Flag8 as u8 },
        { OperandType::FeedbackSlot as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_FLAG8: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_FLAG8: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_FLAG8: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl
    BytecodeTraitsReg<
        { implicit_register_use::WRITE_ACCUMULATOR },
        { OperandType::Reg as u8 },
        { OperandType::Reg as u8 },
    >
{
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

impl BytecodeTraitsWriteAccumulatorRegPair {
    pub const SINGLE_SCALE_SIZE_WRITE_ACCUMULATOR: i32 = 1
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_4
        + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_WRITE_ACCUMULATOR: i32 = 1
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_4
        + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_WRITE_ACCUMULATOR: i32 = 1
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_4
        + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl
    BytecodeTraits3<
        { implicit_register_use::WRITE_ACCUMULATOR },
        { OperandType::Reg as u8 },
        { OperandType::RegOutList as u8 },
        { OperandType::RegCount as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_REG_OUT_LIST: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_REG_OUT_LIST: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_REG_OUT_LIST: i32 =
        1 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_4 + OPERAND_SCALER_SIZE_QUADRUPLE_2;
}

impl
    BytecodeTraits3<
        { implicit_register_use::WRITE_ACCUMULATOR },
        { OperandType::RuntimeId as u8 },
        { OperandType::RegList as u8 },
        { OperandType::RegCount as u8 },
    >
{
    pub const SINGLE_SCALE_SIZE_REG_LIST_RUNTIME_ID: i32 =
        1 + OPERAND_SCALER_SIZE_SINGLE_3 + OPERAND_SCALER_SIZE_SINGLE_4 + OPERAND_SCALER_SIZE_SINGLE_2;

    pub const DOUBLE_SCALE_SIZE_REG_LIST_RUNTIME_ID: i32 =
        1 + OPERAND_SCALER_SIZE_DOUBLE_3 + OPERAND_SCALER_SIZE_DOUBLE_4 + OPERAND_SCALER_SIZE_DOUBLE_2;

    pub const QUADRUPLE_SCALE_SIZE_REG_LIST_RUNTIME_ID: i32 =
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

pub const IMPLICIT_REGISTER_USE_CLOBBER_ACCUMULATOR: ImplicitRegisterUse = implicit_register_use::CLOBBER_ACCUMULATOR;

pub const IMPLICIT_REGISTER_USE_NONE: ImplicitRegisterUse = implicit_register_use::NONE;

pub const IMPLICIT_REGISTER_USE_READ_ACCUMULATOR: ImplicitRegisterUse = implicit_register_use::READ_ACCUMULATOR;

pub const IMPLICIT_REGISTER_USE_READ_AND_CLOBBER_ACCUMULATOR: ImplicitRegisterUse =
    implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR;

pub const IMPLICIT_REGISTER_USE_READ_WRITE_ACCUMULATOR: ImplicitRegisterUse =
    implicit_register_use::READ_WRITE_ACCUMULATOR;

pub const IMPLICIT_REGISTER_USE_WRITE_ACCUMULATOR: ImplicitRegisterUse = implicit_register_use::WRITE_ACCUMULATOR;

pub const OPERAND_COUNT_4: i32 = 4;

pub const OPERAND_COUNT_3: i32 = 3;

pub const OPERAND_COUNT: i32 = 1;

pub const OPERAND_COUNT_2: i32 = 2;

pub const OPERAND_COUNT_REG: i32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits0<const IMPLICIT_REGISTER_USE: u8> {
    pub _empty: u8,
}

pub const SINGLE_SCALE_SIZE: i32 = 1;

pub const DOUBLE_SCALE_SIZE: i32 = 1;

pub const QUADRUPLE_SCALE_SIZE: i32 = 1;

impl BytecodeTraits0<{ implicit_register_use::CLOBBER_ACCUMULATOR }> {
    pub const IMPLICIT_REGISTER_USE_CLOBBER_ACCUMULATOR: ImplicitRegisterUse =
        implicit_register_use::CLOBBER_ACCUMULATOR;
}

impl BytecodeTraits0<{ implicit_register_use::NONE }> {
    pub const IMPLICIT_REGISTER_USE_NONE: ImplicitRegisterUse = implicit_register_use::NONE;
}

impl BytecodeTraits0<{ implicit_register_use::READ_ACCUMULATOR }> {
    pub const IMPLICIT_REGISTER_USE_READ_ACCUMULATOR: ImplicitRegisterUse = implicit_register_use::READ_ACCUMULATOR;
}

impl BytecodeTraits0<{ implicit_register_use::READ_ACCUMULATOR_WRITE_SHORT_STAR }> {
    pub const IMPLICIT_REGISTER_USE_READ_ACCUMULATOR_WRITE_SHORT_STAR: ImplicitRegisterUse =
        implicit_register_use::READ_ACCUMULATOR_WRITE_SHORT_STAR;
}

impl BytecodeTraits0<{ implicit_register_use::READ_WRITE_ACCUMULATOR }> {
    pub const IMPLICIT_REGISTER_USE_READ_WRITE_ACCUMULATOR: ImplicitRegisterUse =
        implicit_register_use::READ_WRITE_ACCUMULATOR;
}

impl BytecodeTraits0<{ implicit_register_use::WRITE_ACCUMULATOR }> {
    pub const IMPLICIT_REGISTER_USE_WRITE_ACCUMULATOR: ImplicitRegisterUse = implicit_register_use::WRITE_ACCUMULATOR;
}

pub const BYTECODE_TRAITS_OPERAND_COUNT: i32 = 0;
