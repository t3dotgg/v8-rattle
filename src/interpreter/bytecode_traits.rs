// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-traits.h

use crate::lib::array::__Cr_array_b7f31;
use crate::src::interpreter::bytecode_operands::{
    ImplicitRegisterUse, OperandSize, OperandType, OperandTypeInfo, operand_size, operand_type_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeInfoTraits_3 {
    pub _empty: u8,
}

impl OperandTypeInfoTraits_3 {
    pub const kIsScalable: bool = false;

    pub const kIsUnsigned: bool = true;

    pub const kUnscaledSize: OperandSize = operand_size::kByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeInfoTraits_4 {
    pub _empty: u8,
}

impl OperandTypeInfoTraits_4 {
    pub const kIsScalable: bool = false;

    pub const kIsUnsigned: bool = true;

    pub const kUnscaledSize: OperandSize = operand_size::kShort;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeInfoTraits_0 {
    pub _empty: u8,
}

impl OperandTypeInfoTraits_0 {
    pub const kIsScalable: bool = false;

    pub const kIsUnsigned: bool = false;

    pub const kUnscaledSize: OperandSize = operand_size::kNone;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeInfoTraits_1 {
    pub _empty: u8,
}

impl OperandTypeInfoTraits_1 {
    pub const kIsScalable: bool = true;

    pub const kIsUnsigned: bool = false;

    pub const kUnscaledSize: OperandSize = operand_size::kByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeInfoTraits_2 {
    pub _empty: u8,
}

impl OperandTypeInfoTraits_2 {
    pub const kIsScalable: bool = true;

    pub const kIsUnsigned: bool = true;

    pub const kUnscaledSize: OperandSize = operand_size::kByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_6 {
    pub _empty: u8,
}

impl OperandTraits_6 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kFixedUnsignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_8 {
    pub _empty: u8,
}

impl OperandTraits_8 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kScalableUnsignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_10 {
    pub _empty: u8,
}

impl OperandTraits_10 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kScalableUnsignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_11 {
    pub _empty: u8,
}

impl OperandTraits_11 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kScalableUnsignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_7 {
    pub _empty: u8,
}

impl OperandTraits_7 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kFixedUnsignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_9 {
    pub _empty: u8,
}

impl OperandTraits_9 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kScalableUnsignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_2 {
    pub _empty: u8,
}

impl OperandTraits_2 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kFixedUnsignedShort;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_1 {
    pub _empty: u8,
}

impl OperandTraits_1 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kFixedUnsignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_14 {
    pub _empty: u8,
}

impl OperandTraits_14 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kScalableSignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_3 {
    pub _empty: u8,
}

impl OperandTraits_3 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kFixedUnsignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_5 {
    pub _empty: u8,
}

impl OperandTraits_5 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kFixedUnsignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_15 {
    pub _empty: u8,
}

impl OperandTraits_15 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kScalableSignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_13 {
    pub _empty: u8,
}

impl OperandTraits_13 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kScalableUnsignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_22 {
    pub _empty: u8,
}

impl OperandTraits_22 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kScalableSignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_16 {
    pub _empty: u8,
}

impl OperandTraits_16 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kScalableSignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_18 {
    pub _empty: u8,
}

impl OperandTraits_18 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kScalableSignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_19 {
    pub _empty: u8,
}

impl OperandTraits_19 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kScalableSignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_20 {
    pub _empty: u8,
}

impl OperandTraits_20 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kScalableSignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_21 {
    pub _empty: u8,
}

impl OperandTraits_21 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kScalableSignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_17 {
    pub _empty: u8,
}

impl OperandTraits_17 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kScalableSignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_4 {
    pub _empty: u8,
}

impl OperandTraits_4 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kFixedUnsignedShort;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTraits_12 {
    pub _empty: u8,
}

impl OperandTraits_12 {
    pub const kOperandTypeInfo: OperandTypeInfo = operand_type_info::kScalableUnsignedByte;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler<const operand_type: u8, const operand_scale: u8> {
    pub _empty: u8,
}

pub const interpreter_kSize_78637: i32 =
    OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 2 } else { 1 };

pub const interpreter_kSize_b6941: i32 =
    OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 4 } else { 1 };

pub const interpreter_kSize_eac98: i32 =
    OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 1 } else { 1 };

pub const interpreter_kSize_90cdd: i32 =
    OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 2 } else { 1 };

pub const interpreter_kSize_3464f: i32 =
    OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 4 } else { 1 };

pub const interpreter_kSize_8f4e0: i32 =
    OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 1 } else { 1 };

pub const interpreter_kSize_18412: i32 =
    OperandTypeInfoTraits_4::kUnscaledSize as i32 * if OperandTypeInfoTraits_4::kIsScalable { 2 } else { 1 };

pub const interpreter_kSize_37564: i32 =
    OperandTypeInfoTraits_4::kUnscaledSize as i32 * if OperandTypeInfoTraits_4::kIsScalable { 4 } else { 1 };

pub const interpreter_kSize_75f28: i32 =
    OperandTypeInfoTraits_4::kUnscaledSize as i32 * if OperandTypeInfoTraits_4::kIsScalable { 1 } else { 1 };

pub const interpreter_kSize_ea5b8: i32 =
    OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 2 } else { 1 };

pub const interpreter_kSize_eb758: i32 =
    OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 4 } else { 1 };

pub const interpreter_kSize_acc59: i32 =
    OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 1 } else { 1 };

impl OperandScaler<0, 2> {
    pub const interpreter_kSize_613c7: i32 =
        OperandTypeInfoTraits_0::kUnscaledSize as i32 * if OperandTypeInfoTraits_0::kIsScalable { 2 } else { 1 };

    pub const interpreter_kOperandSize_2c709: OperandSize = Self::interpreter_kSize_613c7 as OperandSize;
}

impl OperandScaler<0, 4> {
    pub const interpreter_kSize_75b5b: i32 =
        OperandTypeInfoTraits_0::kUnscaledSize as i32 * if OperandTypeInfoTraits_0::kIsScalable { 4 } else { 1 };

    pub const interpreter_kOperandSize_bb2f5: OperandSize = Self::interpreter_kSize_75b5b as OperandSize;
}

impl OperandScaler<0, 1> {
    pub const interpreter_kSize_7620f: i32 =
        OperandTypeInfoTraits_0::kUnscaledSize as i32 * if OperandTypeInfoTraits_0::kIsScalable { 1 } else { 1 };

    pub const interpreter_kOperandSize_a5300: OperandSize = Self::interpreter_kSize_7620f as OperandSize;
}

impl OperandScaler<6, 2> {
    pub const interpreter_kOperandSize_0c8b1: OperandSize = interpreter_kSize_78637 as OperandSize;
}

impl OperandScaler<6, 4> {
    pub const interpreter_kOperandSize_a6b5c: OperandSize = interpreter_kSize_b6941 as OperandSize;
}

impl OperandScaler<6, 1> {
    pub const interpreter_kOperandSize_5ac4c: OperandSize = interpreter_kSize_eac98 as OperandSize;
}

impl OperandScaler<8, 2> {
    pub const interpreter_kOperandSize_8ad0d: OperandSize = interpreter_kSize_90cdd as OperandSize;
}

impl OperandScaler<8, 4> {
    pub const interpreter_kOperandSize_1fe2d: OperandSize = interpreter_kSize_3464f as OperandSize;
}

impl OperandScaler<8, 1> {
    pub const interpreter_kOperandSize_81e13: OperandSize = interpreter_kSize_8f4e0 as OperandSize;
}

impl OperandScaler<10, 2> {
    pub const interpreter_kOperandSize_11555: OperandSize = interpreter_kSize_90cdd as OperandSize;
}

impl OperandScaler<10, 4> {
    pub const interpreter_kOperandSize_5d0b6: OperandSize = interpreter_kSize_3464f as OperandSize;
}

impl OperandScaler<10, 1> {
    pub const interpreter_kOperandSize_37deb: OperandSize = interpreter_kSize_8f4e0 as OperandSize;
}

impl OperandScaler<11, 2> {
    pub const interpreter_kOperandSize_dcaad: OperandSize = interpreter_kSize_90cdd as OperandSize;
}

impl OperandScaler<11, 4> {
    pub const interpreter_kOperandSize_d366c: OperandSize = interpreter_kSize_3464f as OperandSize;
}

impl OperandScaler<11, 1> {
    pub const interpreter_kOperandSize_31815: OperandSize = interpreter_kSize_8f4e0 as OperandSize;
}

impl OperandScaler<7, 2> {
    pub const interpreter_kOperandSize_4d304: OperandSize = interpreter_kSize_78637 as OperandSize;
}

impl OperandScaler<7, 4> {
    pub const interpreter_kOperandSize_b5654: OperandSize = interpreter_kSize_b6941 as OperandSize;
}

impl OperandScaler<7, 1> {
    pub const interpreter_kOperandSize_17967: OperandSize = interpreter_kSize_eac98 as OperandSize;
}

impl OperandScaler<9, 2> {
    pub const interpreter_kOperandSize_a797d: OperandSize = interpreter_kSize_90cdd as OperandSize;
}

impl OperandScaler<9, 4> {
    pub const interpreter_kOperandSize_9d501: OperandSize = interpreter_kSize_3464f as OperandSize;
}

impl OperandScaler<9, 1> {
    pub const interpreter_kOperandSize_853b6: OperandSize = interpreter_kSize_8f4e0 as OperandSize;
}

impl OperandScaler<2, 2> {
    pub const interpreter_kOperandSize_1c456: OperandSize = interpreter_kSize_18412 as OperandSize;
}

impl OperandScaler<2, 4> {
    pub const interpreter_kOperandSize_f107a: OperandSize = interpreter_kSize_37564 as OperandSize;
}

impl OperandScaler<2, 1> {
    pub const interpreter_kOperandSize_21e3d: OperandSize = interpreter_kSize_75f28 as OperandSize;
}

impl OperandScaler<1, 2> {
    pub const interpreter_kOperandSize_fa3be: OperandSize = interpreter_kSize_78637 as OperandSize;
}

impl OperandScaler<1, 4> {
    pub const interpreter_kOperandSize_a24db: OperandSize = interpreter_kSize_b6941 as OperandSize;
}

impl OperandScaler<1, 1> {
    pub const interpreter_kOperandSize_a8791: OperandSize = interpreter_kSize_eac98 as OperandSize;
}

impl OperandScaler<14, 2> {
    pub const interpreter_kOperandSize_d79bf: OperandSize = interpreter_kSize_ea5b8 as OperandSize;
}

impl OperandScaler<14, 4> {
    pub const interpreter_kOperandSize_b70d4: OperandSize = interpreter_kSize_eb758 as OperandSize;
}

impl OperandScaler<14, 1> {
    pub const interpreter_kOperandSize_4bd63: OperandSize = interpreter_kSize_acc59 as OperandSize;
}

impl OperandScaler<3, 2> {
    pub const interpreter_kOperandSize_35c93: OperandSize = interpreter_kSize_78637 as OperandSize;
}

impl OperandScaler<3, 4> {
    pub const interpreter_kOperandSize_2c3bd: OperandSize = interpreter_kSize_b6941 as OperandSize;
}

impl OperandScaler<3, 1> {
    pub const interpreter_kOperandSize_9a2e1: OperandSize = interpreter_kSize_eac98 as OperandSize;
}

impl OperandScaler<5, 2> {
    pub const interpreter_kOperandSize_a2086: OperandSize = interpreter_kSize_78637 as OperandSize;
}

impl OperandScaler<5, 4> {
    pub const interpreter_kOperandSize_de640: OperandSize = interpreter_kSize_b6941 as OperandSize;
}

impl OperandScaler<5, 1> {
    pub const interpreter_kOperandSize_d020b: OperandSize = interpreter_kSize_eac98 as OperandSize;
}

impl OperandScaler<15, 2> {
    pub const interpreter_kOperandSize_8a452: OperandSize = interpreter_kSize_ea5b8 as OperandSize;
}

impl OperandScaler<15, 4> {
    pub const interpreter_kOperandSize_f3e1f: OperandSize = interpreter_kSize_eb758 as OperandSize;
}

impl OperandScaler<15, 1> {
    pub const interpreter_kOperandSize_b3a6a: OperandSize = interpreter_kSize_acc59 as OperandSize;
}

impl OperandScaler<13, 2> {
    pub const interpreter_kOperandSize_3c94d: OperandSize = interpreter_kSize_90cdd as OperandSize;
}

impl OperandScaler<13, 4> {
    pub const interpreter_kOperandSize_5aada: OperandSize = interpreter_kSize_3464f as OperandSize;
}

impl OperandScaler<13, 1> {
    pub const interpreter_kOperandSize_705fb: OperandSize = interpreter_kSize_8f4e0 as OperandSize;
}

impl OperandScaler<22, 2> {
    pub const interpreter_kOperandSize_70b2e: OperandSize = interpreter_kSize_ea5b8 as OperandSize;
}

impl OperandScaler<22, 4> {
    pub const interpreter_kOperandSize_aead6: OperandSize = interpreter_kSize_eb758 as OperandSize;
}

impl OperandScaler<22, 1> {
    pub const interpreter_kOperandSize_6f161: OperandSize = interpreter_kSize_acc59 as OperandSize;
}

impl OperandScaler<16, 2> {
    pub const interpreter_kOperandSize_e1588: OperandSize = interpreter_kSize_ea5b8 as OperandSize;
}

impl OperandScaler<16, 4> {
    pub const interpreter_kOperandSize_51b82: OperandSize = interpreter_kSize_eb758 as OperandSize;
}

impl OperandScaler<16, 1> {
    pub const interpreter_kOperandSize_7efb8: OperandSize = interpreter_kSize_acc59 as OperandSize;
}

impl OperandScaler<18, 2> {
    pub const interpreter_kOperandSize_be689: OperandSize = interpreter_kSize_ea5b8 as OperandSize;
}

impl OperandScaler<18, 4> {
    pub const interpreter_kOperandSize_f6183: OperandSize = interpreter_kSize_eb758 as OperandSize;
}

impl OperandScaler<18, 1> {
    pub const interpreter_kOperandSize_d447d: OperandSize = interpreter_kSize_acc59 as OperandSize;
}

impl OperandScaler<19, 2> {
    pub const interpreter_kOperandSize_d6383: OperandSize = interpreter_kSize_ea5b8 as OperandSize;
}

impl OperandScaler<19, 4> {
    pub const interpreter_kOperandSize_e7ac5: OperandSize = interpreter_kSize_eb758 as OperandSize;
}

impl OperandScaler<19, 1> {
    pub const interpreter_kOperandSize_1edf3: OperandSize = interpreter_kSize_acc59 as OperandSize;
}

impl OperandScaler<20, 2> {
    pub const interpreter_kOperandSize_46de1: OperandSize = interpreter_kSize_ea5b8 as OperandSize;
}

impl OperandScaler<20, 4> {
    pub const interpreter_kOperandSize_f97e7: OperandSize = interpreter_kSize_eb758 as OperandSize;
}

impl OperandScaler<20, 1> {
    pub const interpreter_kOperandSize_066c5: OperandSize = interpreter_kSize_acc59 as OperandSize;
}

impl OperandScaler<21, 2> {
    pub const interpreter_kOperandSize_224ad: OperandSize = interpreter_kSize_ea5b8 as OperandSize;
}

impl OperandScaler<21, 4> {
    pub const interpreter_kOperandSize_92b92: OperandSize = interpreter_kSize_eb758 as OperandSize;
}

impl OperandScaler<21, 1> {
    pub const interpreter_kOperandSize_9c81f: OperandSize = interpreter_kSize_acc59 as OperandSize;
}

impl OperandScaler<17, 2> {
    pub const interpreter_kOperandSize_6cf33: OperandSize = interpreter_kSize_ea5b8 as OperandSize;
}

impl OperandScaler<17, 4> {
    pub const interpreter_kOperandSize_319e9: OperandSize = interpreter_kSize_eb758 as OperandSize;
}

impl OperandScaler<17, 1> {
    pub const interpreter_kOperandSize_5bc7e: OperandSize = interpreter_kSize_acc59 as OperandSize;
}

impl OperandScaler<4, 2> {
    pub const interpreter_kOperandSize_4a46d: OperandSize = interpreter_kSize_18412 as OperandSize;
}

impl OperandScaler<4, 4> {
    pub const interpreter_kOperandSize_56c7c: OperandSize = interpreter_kSize_37564 as OperandSize;
}

impl OperandScaler<4, 1> {
    pub const interpreter_kOperandSize_1b1b4: OperandSize = interpreter_kSize_75f28 as OperandSize;
}

impl OperandScaler<12, 2> {
    pub const interpreter_kOperandSize_02864: OperandSize = interpreter_kSize_90cdd as OperandSize;
}

impl OperandScaler<12, 4> {
    pub const interpreter_kOperandSize_15425: OperandSize = interpreter_kSize_3464f as OperandSize;
}

impl OperandScaler<12, 1> {
    pub const interpreter_kOperandSize_67dcc: OperandSize = interpreter_kSize_8f4e0 as OperandSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct interpreter_BytecodeTraits_1ae3f<
    const implicit_register_use: u8,
    const operands0: u8,
    const operands1: u8,
    const operands2: u8,
    const operands3: u8,
> {
    pub _empty: u8,
}

pub type BytecodeTraits_4_4_16_13_20 = interpreter_BytecodeTraits_1ae3f<4, 4, 16, 13, 20>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct interpreter_BytecodeTraits_22d1d<
    const implicit_register_use: u8,
    const operands0: u8,
    const operands1: u8,
    const operands2: u8,
> {
    pub _empty: u8,
}

pub type BytecodeTraits_4_12_14_9 = interpreter_BytecodeTraits_22d1d<4, 12, 14, 9>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct interpreter_BytecodeTraits_d28ad<const implicit_register_use: u8, const operands0: u8> {
    pub _empty: u8,
}

pub type BytecodeTraits_0_8_15_15 = interpreter_BytecodeTraits_22d1d<0, 8, 15, 15>;

pub type BytecodeTraits_0_15_8_12 = interpreter_BytecodeTraits_22d1d<0, 15, 8, 12>;

pub type BytecodeTraits_0_15_15_20 = interpreter_BytecodeTraits_22d1d<0, 15, 15, 20>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct interpreter_BytecodeTraits_42d2b<const implicit_register_use: u8, const operands0: u8, const operands1: u8> {
    pub _empty: u8,
}

pub type BytecodeTraits_0_15_18 = interpreter_BytecodeTraits_42d2b<0, 15, 18>;

pub type BytecodeTraits_0_12_15_15 = interpreter_BytecodeTraits_22d1d<0, 12, 15, 15>;

pub type BytecodeTraits_1_8_12_14 = interpreter_BytecodeTraits_22d1d<1, 8, 12, 14>;

pub type BytecodeTraits_1_14_12 = interpreter_BytecodeTraits_42d2b<1, 14, 12>;

pub type BytecodeTraits_1_15_10_12 = interpreter_BytecodeTraits_22d1d<1, 15, 10, 12>;

pub type BytecodeTraits_1_15_15_1_9 = interpreter_BytecodeTraits_1ae3f<1, 15, 15, 1, 9>;

pub type BytecodeTraits_1_15_16_13_12 = interpreter_BytecodeTraits_1ae3f<1, 15, 16, 13, 12>;

pub type BytecodeTraits_5_8_9 = interpreter_BytecodeTraits_42d2b<5, 8, 9>;

pub type BytecodeTraits_5_15_8_9 = interpreter_BytecodeTraits_22d1d<5, 15, 8, 9>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct interpreter_BytecodeTraits_5d10b<const implicit_register_use: u8, const operands1: u8, const operands2: u8> {
    pub _empty: u8,
}

pub type BytecodeTraits_5_15_10_12_15_9 = interpreter_BytecodeTraits_5d10b<5, 10, 12>;

pub type BytecodeTraits_5_15_15_9 = interpreter_BytecodeTraits_22d1d<5, 15, 15, 9>;

pub type BytecodeTraits_5_15_15_1_9 = interpreter_BytecodeTraits_1ae3f<5, 15, 15, 1, 9>;

pub type BytecodeTraits_5_19_13 = interpreter_BytecodeTraits_42d2b<5, 19, 13>;

pub type BytecodeTraits_5_21_9 = interpreter_BytecodeTraits_42d2b<5, 21, 9>;

pub type BytecodeTraits_3_8_1 = interpreter_BytecodeTraits_42d2b<3, 8, 1>;

pub type BytecodeTraits_3_14_7 = interpreter_BytecodeTraits_42d2b<3, 14, 7>;

pub type BytecodeTraits_3_15_8_9 = interpreter_BytecodeTraits_22d1d<3, 15, 8, 9>;

pub type BytecodeTraits_3_15_7 = interpreter_BytecodeTraits_42d2b<3, 15, 7>;

pub type BytecodeTraits_3_15_9_1 = interpreter_BytecodeTraits_22d1d<3, 15, 9, 1>;

pub type BytecodeTraits_3_15_9 = interpreter_BytecodeTraits_42d2b<3, 15, 9>;

pub type BytecodeTraits_3_15_15_15_9 = interpreter_BytecodeTraits_1ae3f<3, 15, 15, 15, 9>;

pub type BytecodeTraits_3_15_15_15_15 = interpreter_BytecodeTraits_1ae3f<3, 15, 15, 15, 15>;

pub type BytecodeTraits_3_15_15_15 = interpreter_BytecodeTraits_22d1d<3, 15, 15, 15>;

pub type BytecodeTraits_3_15_15 = interpreter_BytecodeTraits_42d2b<3, 15, 15>;

pub type BytecodeTraits_3_15_16_13_9 = interpreter_BytecodeTraits_1ae3f<3, 15, 16, 13, 9>;

pub type BytecodeTraits_3_4_15_15_15 = interpreter_BytecodeTraits_1ae3f<3, 4, 15, 15, 15>;

pub type BytecodeTraits_3_4_15_15 = interpreter_BytecodeTraits_22d1d<3, 4, 15, 15>;

pub type BytecodeTraits_2_8_10_12 = interpreter_BytecodeTraits_22d1d<2, 8, 10, 12>;

pub type BytecodeTraits_2_8_9_2 = interpreter_BytecodeTraits_22d1d<2, 8, 9, 2>;

pub type BytecodeTraits_2_8_9_1 = interpreter_BytecodeTraits_22d1d<2, 8, 9, 1>;

pub type BytecodeTraits_2_8_9_12 = interpreter_BytecodeTraits_22d1d<2, 8, 9, 12>;

pub type BytecodeTraits_2_8_9 = interpreter_BytecodeTraits_42d2b<2, 8, 9>;

pub type BytecodeTraits_2_8_12 = interpreter_BytecodeTraits_42d2b<2, 8, 12>;

pub type BytecodeTraits_2_14_12 = interpreter_BytecodeTraits_42d2b<2, 14, 12>;

pub type BytecodeTraits_2_3_16_13 = interpreter_BytecodeTraits_22d1d<2, 3, 16, 13>;

pub type BytecodeTraits_2_5_16_13 = interpreter_BytecodeTraits_22d1d<2, 5, 16, 13>;

pub type BytecodeTraits_2_15_8_9 = interpreter_BytecodeTraits_22d1d<2, 15, 8, 9>;

pub type BytecodeTraits_2_15_8 = interpreter_BytecodeTraits_42d2b<2, 15, 8>;

pub type BytecodeTraits_2_15_10_12_15_9 = interpreter_BytecodeTraits_5d10b<2, 10, 12>;

pub type BytecodeTraits_2_15_10_12 = interpreter_BytecodeTraits_22d1d<2, 15, 10, 12>;

pub type BytecodeTraits_2_15_9_9 = interpreter_BytecodeTraits_22d1d<2, 15, 9, 9>;

pub type BytecodeTraits_2_15_9 = interpreter_BytecodeTraits_42d2b<2, 15, 9>;

pub type BytecodeTraits_2_15_1_9 = interpreter_BytecodeTraits_22d1d<2, 15, 1, 9>;

pub type BytecodeTraits_2_15_15_9 = interpreter_BytecodeTraits_22d1d<2, 15, 15, 9>;

pub type BytecodeTraits_2_15_15_15_9 = interpreter_BytecodeTraits_1ae3f<2, 15, 15, 15, 9>;

pub type BytecodeTraits_2_15_15_15_15_9 = interpreter_BytecodeTraits_5d10b<2, 15, 15>;

pub type BytecodeTraits_2_15_15_17_9 = interpreter_BytecodeTraits_1ae3f<2, 15, 15, 17, 9>;

pub type BytecodeTraits_2_15_16_13_9 = interpreter_BytecodeTraits_1ae3f<2, 15, 16, 13, 9>;

pub type BytecodeTraits_2_15_19_13 = interpreter_BytecodeTraits_22d1d<2, 15, 19, 13>;

pub type BytecodeTraits_2_4_16_13 = interpreter_BytecodeTraits_22d1d<2, 4, 16, 13>;

pub static BytecodeTraits_4_4_16_13_20_kOperandTypes: rt::Const<[OperandType; 4]> = rt::Const::new([4, 16, 13, 20]);

pub static BytecodeTraits_4_12_14_9_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([12, 14, 9]);

pub static BytecodeTraits_0_6_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([6]);

pub static BytecodeTraits_0_8_15_15_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([8, 15, 15]);

pub static BytecodeTraits_0_8_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([8]);

pub static BytecodeTraits_0_11_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([11]);

pub static BytecodeTraits_0_15_8_12_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 8, 12]);

pub static BytecodeTraits_0_15_15_20_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 15, 20]);

pub static BytecodeTraits_0_15_18_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([15, 18]);

pub static BytecodeTraits_0_15_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([15]);

pub static BytecodeTraits_0_22_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([22]);

pub static BytecodeTraits_0_12_15_15_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([12, 15, 15]);

pub static BytecodeTraits_0_12_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([12]);

pub static BytecodeTraits_1_8_12_14_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([8, 12, 14]);

pub static BytecodeTraits_1_8_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([8]);

pub static BytecodeTraits_1_10_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([10]);

pub static interpreter_BytecodeTraits_kOperandTypes_83a37: rt::Const<[OperandType; 2]> = rt::Const::new([14, 12]);

pub static interpreter_BytecodeTraits_kOperandTypes_15452: rt::Const<[OperandType; 3]> = rt::Const::new([15, 10, 12]);

pub static interpreter_BytecodeTraits_kOperandTypes_0f34a: rt::Const<[OperandType; 4]> = rt::Const::new([15, 15, 1, 9]);

pub static BytecodeTraits_1_15_16_13_12_kOperandTypes: rt::Const<[OperandType; 4]> = rt::Const::new([15, 16, 13, 12]);

pub static BytecodeTraits_1_18_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([18]);

pub static BytecodeTraits_1_12_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([12]);

pub static interpreter_BytecodeTraits_kOperandTypes_08e47: rt::Const<[OperandType; 2]> = rt::Const::new([8, 9]);

pub static interpreter_BytecodeTraits_kOperandTypes_051a3: rt::Const<[OperandType; 3]> = rt::Const::new([15, 8, 9]);

pub static interpreter_BytecodeTraits_kOperandTypes_e9bb0: rt::Const<[OperandType; 5]> =
    rt::Const::new([15, 10, 12, 15, 9]);

pub static interpreter_BytecodeTraits_kOperandTypes_cc0d3: rt::Const<[OperandType; 3]> = rt::Const::new([15, 15, 9]);

pub static BytecodeTraits_5_19_13_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([19, 13]);

pub static BytecodeTraits_5_21_9_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([21, 9]);

pub static BytecodeTraits_3_8_1_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([8, 1]);

pub static BytecodeTraits_3_7_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([7]);

pub static BytecodeTraits_3_9_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([9]);

pub static BytecodeTraits_3_1_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([1]);

pub static BytecodeTraits_3_14_7_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([14, 7]);

pub static BytecodeTraits_3_15_7_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([15, 7]);

pub static BytecodeTraits_3_15_9_1_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 9, 1]);

pub static interpreter_BytecodeTraits_kOperandTypes_89b2b: rt::Const<[OperandType; 2]> = rt::Const::new([15, 9]);

pub static interpreter_BytecodeTraits_kOperandTypes_b23dc: rt::Const<[OperandType; 4]> =
    rt::Const::new([15, 15, 15, 9]);

pub static BytecodeTraits_3_15_15_15_15_kOperandTypes: rt::Const<[OperandType; 4]> = rt::Const::new([15, 15, 15, 15]);

pub static BytecodeTraits_3_15_15_15_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 15, 15]);

pub static BytecodeTraits_3_15_15_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([15, 15]);

pub static interpreter_BytecodeTraits_kOperandTypes_5b416: rt::Const<[OperandType; 4]> =
    rt::Const::new([15, 16, 13, 9]);

pub static BytecodeTraits_3_15_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([15]);

pub static BytecodeTraits_3_4_15_15_15_kOperandTypes: rt::Const<[OperandType; 4]> = rt::Const::new([4, 15, 15, 15]);

pub static BytecodeTraits_3_4_15_15_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([4, 15, 15]);

pub static BytecodeTraits_2_8_10_12_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([8, 10, 12]);

pub static BytecodeTraits_2_8_9_2_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([8, 9, 2]);

pub static BytecodeTraits_2_8_9_1_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([8, 9, 1]);

pub static BytecodeTraits_2_8_9_12_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([8, 9, 12]);

pub static BytecodeTraits_2_8_12_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([8, 12]);

pub static BytecodeTraits_2_8_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([8]);

pub static BytecodeTraits_2_10_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([10]);

pub static BytecodeTraits_2_9_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([9]);

pub static BytecodeTraits_2_14_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([14]);

pub static BytecodeTraits_2_3_16_13_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([3, 16, 13]);

pub static BytecodeTraits_2_5_16_13_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([5, 16, 13]);

pub static BytecodeTraits_2_15_8_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([15, 8]);

pub static BytecodeTraits_2_15_9_9_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 9, 9]);

pub static BytecodeTraits_2_15_1_9_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 1, 9]);

pub static BytecodeTraits_2_15_15_15_15_9_kOperandTypes: rt::Const<[OperandType; 5]> =
    rt::Const::new([15, 15, 15, 15, 9]);

pub static BytecodeTraits_2_15_15_17_9_kOperandTypes: rt::Const<[OperandType; 4]> = rt::Const::new([15, 15, 17, 9]);

pub static BytecodeTraits_2_15_19_13_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 19, 13]);

pub static BytecodeTraits_2_15_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([15]);

pub static BytecodeTraits_2_4_16_13_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([4, 16, 13]);

pub static BytecodeTraits_4_4_16_13_20_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraits_4::kOperandTypeInfo,
    OperandTraits_16::kOperandTypeInfo,
    OperandTraits_13::kOperandTypeInfo,
    OperandTraits_20::kOperandTypeInfo,
]);

pub static BytecodeTraits_4_12_14_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_12::kOperandTypeInfo,
    OperandTraits_14::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_0_6_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_6::kOperandTypeInfo]);

pub static BytecodeTraits_0_8_15_15_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_8::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
]);

pub static BytecodeTraits_0_8_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_8::kOperandTypeInfo]);

pub static BytecodeTraits_0_11_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_11::kOperandTypeInfo]);

pub static BytecodeTraits_0_15_8_12_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_8::kOperandTypeInfo,
    OperandTraits_12::kOperandTypeInfo,
]);

pub static BytecodeTraits_0_15_15_20_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_20::kOperandTypeInfo,
]);

pub static BytecodeTraits_0_15_18_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_15::kOperandTypeInfo, OperandTraits_18::kOperandTypeInfo]);

pub static BytecodeTraits_0_15_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_15::kOperandTypeInfo]);

pub static BytecodeTraits_0_22_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_22::kOperandTypeInfo]);

pub static BytecodeTraits_0_12_15_15_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_12::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
]);

pub static BytecodeTraits_0_12_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_12::kOperandTypeInfo]);

pub static BytecodeTraits_1_8_12_14_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_8::kOperandTypeInfo,
    OperandTraits_12::kOperandTypeInfo,
    OperandTraits_14::kOperandTypeInfo,
]);

pub static BytecodeTraits_1_8_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_8::kOperandTypeInfo]);

pub static BytecodeTraits_1_10_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_10::kOperandTypeInfo]);

pub static interpreter_BytecodeTraits_kOperandTypeInfos_b233c: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_14::kOperandTypeInfo, OperandTraits_12::kOperandTypeInfo]);

pub static interpreter_BytecodeTraits_kOperandTypeInfos_b24cc: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_10::kOperandTypeInfo,
    OperandTraits_12::kOperandTypeInfo,
]);

pub static interpreter_BytecodeTraits_kOperandTypeInfos_74e5f: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_1::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_1_15_16_13_12_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_16::kOperandTypeInfo,
    OperandTraits_13::kOperandTypeInfo,
    OperandTraits_12::kOperandTypeInfo,
]);

pub static BytecodeTraits_1_18_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_18::kOperandTypeInfo]);

pub static BytecodeTraits_1_12_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_12::kOperandTypeInfo]);

pub static interpreter_BytecodeTraits_kOperandTypeInfos_ed226: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_8::kOperandTypeInfo, OperandTraits_9::kOperandTypeInfo]);

pub static interpreter_BytecodeTraits_kOperandTypeInfos_3e6fe: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_8::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static interpreter_BytecodeTraits_kOperandTypeInfos_05cf2: rt::Const<[OperandTypeInfo; 5]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_10::kOperandTypeInfo,
    OperandTraits_12::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static interpreter_BytecodeTraits_kOperandTypeInfos_a5d8f: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_5_19_13_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_19::kOperandTypeInfo, OperandTraits_13::kOperandTypeInfo]);

pub static BytecodeTraits_5_21_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_21::kOperandTypeInfo, OperandTraits_9::kOperandTypeInfo]);

pub static BytecodeTraits_3_8_1_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_8::kOperandTypeInfo, OperandTraits_1::kOperandTypeInfo]);

pub static BytecodeTraits_3_7_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_7::kOperandTypeInfo]);

pub static BytecodeTraits_3_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_9::kOperandTypeInfo]);

pub static BytecodeTraits_3_1_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_1::kOperandTypeInfo]);

pub static BytecodeTraits_3_14_7_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_14::kOperandTypeInfo, OperandTraits_7::kOperandTypeInfo]);

pub static BytecodeTraits_3_15_7_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_15::kOperandTypeInfo, OperandTraits_7::kOperandTypeInfo]);

pub static BytecodeTraits_3_15_9_1_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
    OperandTraits_1::kOperandTypeInfo,
]);

pub static interpreter_BytecodeTraits_kOperandTypeInfos_8c111: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_15::kOperandTypeInfo, OperandTraits_9::kOperandTypeInfo]);

pub static interpreter_BytecodeTraits_kOperandTypeInfos_5735b: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_3_15_15_15_15_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
]);

pub static BytecodeTraits_3_15_15_15_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
]);

pub static BytecodeTraits_3_15_15_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_15::kOperandTypeInfo, OperandTraits_15::kOperandTypeInfo]);

pub static interpreter_BytecodeTraits_kOperandTypeInfos_b380a: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_16::kOperandTypeInfo,
    OperandTraits_13::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_3_15_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_15::kOperandTypeInfo]);

pub static BytecodeTraits_3_4_15_15_15_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraits_4::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
]);

pub static BytecodeTraits_3_4_15_15_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_4::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_8_10_12_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_8::kOperandTypeInfo,
    OperandTraits_10::kOperandTypeInfo,
    OperandTraits_12::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_8_9_2_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_8::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
    OperandTraits_2::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_8_9_1_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_8::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
    OperandTraits_1::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_8_9_12_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_8::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
    OperandTraits_12::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_8_12_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_8::kOperandTypeInfo, OperandTraits_12::kOperandTypeInfo]);

pub static BytecodeTraits_2_8_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_8::kOperandTypeInfo]);

pub static BytecodeTraits_2_10_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_10::kOperandTypeInfo]);

pub static BytecodeTraits_2_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_9::kOperandTypeInfo]);

pub static BytecodeTraits_2_14_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_14::kOperandTypeInfo]);

pub static BytecodeTraits_2_3_16_13_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_3::kOperandTypeInfo,
    OperandTraits_16::kOperandTypeInfo,
    OperandTraits_13::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_5_16_13_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_5::kOperandTypeInfo,
    OperandTraits_16::kOperandTypeInfo,
    OperandTraits_13::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_15_8_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_15::kOperandTypeInfo, OperandTraits_8::kOperandTypeInfo]);

pub static BytecodeTraits_2_15_9_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_15_1_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_1::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_15_15_15_15_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 5]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_15_15_17_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_17::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_15_19_13_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_19::kOperandTypeInfo,
    OperandTraits_13::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_15_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_15::kOperandTypeInfo]);

pub static BytecodeTraits_2_4_16_13_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_4::kOperandTypeInfo,
    OperandTraits_16::kOperandTypeInfo,
    OperandTraits_13::kOperandTypeInfo,
]);

pub static BytecodeTraits_4_4_16_13_20_kSingleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<4, 1>::interpreter_kOperandSize_1b1b4,
    OperandScaler::<16, 1>::interpreter_kOperandSize_7efb8,
    OperandScaler::<13, 1>::interpreter_kOperandSize_705fb,
    OperandScaler::<20, 1>::interpreter_kOperandSize_066c5,
]);

pub static BytecodeTraits_4_12_14_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<12, 1>::interpreter_kOperandSize_67dcc,
    OperandScaler::<14, 1>::interpreter_kOperandSize_4bd63,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
]);

pub static BytecodeTraits_0_6_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<6, 1>::interpreter_kOperandSize_5ac4c]);

pub static BytecodeTraits_0_8_15_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 1>::interpreter_kOperandSize_81e13,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
]);

pub static BytecodeTraits_0_8_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<8, 1>::interpreter_kOperandSize_81e13]);

pub static BytecodeTraits_0_11_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<11, 1>::interpreter_kOperandSize_31815]);

pub static BytecodeTraits_0_15_8_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<8, 1>::interpreter_kOperandSize_81e13,
    OperandScaler::<12, 1>::interpreter_kOperandSize_67dcc,
]);

pub static BytecodeTraits_0_15_15_20_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<20, 1>::interpreter_kOperandSize_066c5,
]);

pub static BytecodeTraits_0_15_18_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<18, 1>::interpreter_kOperandSize_d447d,
]);

pub static BytecodeTraits_0_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a]);

pub static BytecodeTraits_0_22_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<22, 1>::interpreter_kOperandSize_6f161]);

pub static BytecodeTraits_0_12_15_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<12, 1>::interpreter_kOperandSize_67dcc,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
]);

pub static BytecodeTraits_0_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<12, 1>::interpreter_kOperandSize_67dcc]);

pub static BytecodeTraits_1_8_12_14_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 1>::interpreter_kOperandSize_81e13,
    OperandScaler::<12, 1>::interpreter_kOperandSize_67dcc,
    OperandScaler::<14, 1>::interpreter_kOperandSize_4bd63,
]);

pub static BytecodeTraits_1_8_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<8, 1>::interpreter_kOperandSize_81e13]);

pub static BytecodeTraits_1_10_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<10, 1>::interpreter_kOperandSize_37deb]);

pub static interpreter_BytecodeTraits_kSingleScaleOperandSizes_b8a01: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<14, 1>::interpreter_kOperandSize_4bd63,
    OperandScaler::<12, 1>::interpreter_kOperandSize_67dcc,
]);

pub static interpreter_BytecodeTraits_kSingleScaleOperandSizes_dfb4c: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<10, 1>::interpreter_kOperandSize_37deb,
    OperandScaler::<12, 1>::interpreter_kOperandSize_67dcc,
]);

pub static interpreter_BytecodeTraits_kSingleScaleOperandSizes_3cc55: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<1, 1>::interpreter_kOperandSize_a8791,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
]);

pub static BytecodeTraits_1_15_16_13_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<16, 1>::interpreter_kOperandSize_7efb8,
    OperandScaler::<13, 1>::interpreter_kOperandSize_705fb,
    OperandScaler::<12, 1>::interpreter_kOperandSize_67dcc,
]);

pub static BytecodeTraits_1_18_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<18, 1>::interpreter_kOperandSize_d447d]);

pub static BytecodeTraits_1_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<12, 1>::interpreter_kOperandSize_67dcc]);

pub static interpreter_BytecodeTraits_kSingleScaleOperandSizes_d9c58: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<8, 1>::interpreter_kOperandSize_81e13,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
]);

pub static interpreter_BytecodeTraits_kSingleScaleOperandSizes_150e5: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<8, 1>::interpreter_kOperandSize_81e13,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
]);

pub static interpreter_BytecodeTraits_kSingleScaleOperandSizes_0614a: rt::Const<[OperandSize; 5]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<10, 1>::interpreter_kOperandSize_37deb,
    OperandScaler::<12, 1>::interpreter_kOperandSize_67dcc,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
]);

pub static interpreter_BytecodeTraits_kSingleScaleOperandSizes_f42b1: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
]);

pub static BytecodeTraits_5_19_13_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<19, 1>::interpreter_kOperandSize_1edf3,
    OperandScaler::<13, 1>::interpreter_kOperandSize_705fb,
]);

pub static BytecodeTraits_5_21_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<21, 1>::interpreter_kOperandSize_9c81f,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
]);

pub static BytecodeTraits_3_8_1_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<8, 1>::interpreter_kOperandSize_81e13,
    OperandScaler::<1, 1>::interpreter_kOperandSize_a8791,
]);

pub static BytecodeTraits_3_7_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<7, 1>::interpreter_kOperandSize_17967]);

pub static BytecodeTraits_3_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<9, 1>::interpreter_kOperandSize_853b6]);

pub static BytecodeTraits_3_1_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<1, 1>::interpreter_kOperandSize_a8791]);

pub static BytecodeTraits_3_14_7_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<14, 1>::interpreter_kOperandSize_4bd63,
    OperandScaler::<7, 1>::interpreter_kOperandSize_17967,
]);

pub static BytecodeTraits_3_15_7_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<7, 1>::interpreter_kOperandSize_17967,
]);

pub static BytecodeTraits_3_15_9_1_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
    OperandScaler::<1, 1>::interpreter_kOperandSize_a8791,
]);

pub static interpreter_BytecodeTraits_kSingleScaleOperandSizes_59914: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
]);

pub static interpreter_BytecodeTraits_kSingleScaleOperandSizes_f8467: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
]);

pub static BytecodeTraits_3_15_15_15_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
]);

pub static BytecodeTraits_3_15_15_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
]);

pub static BytecodeTraits_3_15_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
]);

pub static interpreter_BytecodeTraits_kSingleScaleOperandSizes_78e27: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<16, 1>::interpreter_kOperandSize_7efb8,
    OperandScaler::<13, 1>::interpreter_kOperandSize_705fb,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
]);

pub static BytecodeTraits_3_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a]);

pub static BytecodeTraits_3_4_15_15_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<4, 1>::interpreter_kOperandSize_1b1b4,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
]);

pub static BytecodeTraits_3_4_15_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<4, 1>::interpreter_kOperandSize_1b1b4,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
]);

pub static BytecodeTraits_2_8_10_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 1>::interpreter_kOperandSize_81e13,
    OperandScaler::<10, 1>::interpreter_kOperandSize_37deb,
    OperandScaler::<12, 1>::interpreter_kOperandSize_67dcc,
]);

pub static BytecodeTraits_2_8_9_2_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 1>::interpreter_kOperandSize_81e13,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
    OperandScaler::<2, 1>::interpreter_kOperandSize_21e3d,
]);

pub static BytecodeTraits_2_8_9_1_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 1>::interpreter_kOperandSize_81e13,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
    OperandScaler::<1, 1>::interpreter_kOperandSize_a8791,
]);

pub static BytecodeTraits_2_8_9_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 1>::interpreter_kOperandSize_81e13,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
    OperandScaler::<12, 1>::interpreter_kOperandSize_67dcc,
]);

pub static BytecodeTraits_2_8_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<8, 1>::interpreter_kOperandSize_81e13,
    OperandScaler::<12, 1>::interpreter_kOperandSize_67dcc,
]);

pub static BytecodeTraits_2_8_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<8, 1>::interpreter_kOperandSize_81e13]);

pub static BytecodeTraits_2_10_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<10, 1>::interpreter_kOperandSize_37deb]);

pub static BytecodeTraits_2_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<9, 1>::interpreter_kOperandSize_853b6]);

pub static BytecodeTraits_2_14_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<14, 1>::interpreter_kOperandSize_4bd63]);

pub static BytecodeTraits_2_3_16_13_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<3, 1>::interpreter_kOperandSize_9a2e1,
    OperandScaler::<16, 1>::interpreter_kOperandSize_7efb8,
    OperandScaler::<13, 1>::interpreter_kOperandSize_705fb,
]);

pub static BytecodeTraits_2_5_16_13_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<5, 1>::interpreter_kOperandSize_d020b,
    OperandScaler::<16, 1>::interpreter_kOperandSize_7efb8,
    OperandScaler::<13, 1>::interpreter_kOperandSize_705fb,
]);

pub static BytecodeTraits_2_15_8_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<8, 1>::interpreter_kOperandSize_81e13,
]);

pub static BytecodeTraits_2_15_9_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
]);

pub static BytecodeTraits_2_15_1_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<1, 1>::interpreter_kOperandSize_a8791,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
]);

pub static BytecodeTraits_2_15_15_15_15_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 5]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
]);

pub static BytecodeTraits_2_15_15_17_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<17, 1>::interpreter_kOperandSize_5bc7e,
    OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
]);

pub static BytecodeTraits_2_15_19_13_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
    OperandScaler::<19, 1>::interpreter_kOperandSize_1edf3,
    OperandScaler::<13, 1>::interpreter_kOperandSize_705fb,
]);

pub static BytecodeTraits_2_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a]);

pub static BytecodeTraits_2_4_16_13_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<4, 1>::interpreter_kOperandSize_1b1b4,
    OperandScaler::<16, 1>::interpreter_kOperandSize_7efb8,
    OperandScaler::<13, 1>::interpreter_kOperandSize_705fb,
]);

pub static BytecodeTraits_4_4_16_13_20_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<4, 2>::interpreter_kOperandSize_4a46d,
    OperandScaler::<16, 2>::interpreter_kOperandSize_e1588,
    OperandScaler::<13, 2>::interpreter_kOperandSize_3c94d,
    OperandScaler::<20, 2>::interpreter_kOperandSize_46de1,
]);

pub static BytecodeTraits_4_12_14_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<12, 2>::interpreter_kOperandSize_02864,
    OperandScaler::<14, 2>::interpreter_kOperandSize_d79bf,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
]);

pub static BytecodeTraits_0_6_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<6, 2>::interpreter_kOperandSize_0c8b1]);

pub static BytecodeTraits_0_8_15_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
]);

pub static BytecodeTraits_0_8_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d]);

pub static BytecodeTraits_0_11_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<11, 2>::interpreter_kOperandSize_dcaad]);

pub static BytecodeTraits_0_15_8_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d,
    OperandScaler::<12, 2>::interpreter_kOperandSize_02864,
]);

pub static BytecodeTraits_0_15_15_20_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<20, 2>::interpreter_kOperandSize_46de1,
]);

pub static BytecodeTraits_0_15_18_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<18, 2>::interpreter_kOperandSize_be689,
]);

pub static BytecodeTraits_0_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<15, 2>::interpreter_kOperandSize_8a452]);

pub static BytecodeTraits_0_22_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<22, 2>::interpreter_kOperandSize_70b2e]);

pub static BytecodeTraits_0_12_15_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<12, 2>::interpreter_kOperandSize_02864,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
]);

pub static BytecodeTraits_0_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<12, 2>::interpreter_kOperandSize_02864]);

pub static BytecodeTraits_1_8_12_14_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d,
    OperandScaler::<12, 2>::interpreter_kOperandSize_02864,
    OperandScaler::<14, 2>::interpreter_kOperandSize_d79bf,
]);

pub static BytecodeTraits_1_8_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d]);

pub static BytecodeTraits_1_10_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<10, 2>::interpreter_kOperandSize_11555]);

pub static interpreter_BytecodeTraits_kDoubleScaleOperandSizes_37b19: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<14, 2>::interpreter_kOperandSize_d79bf,
    OperandScaler::<12, 2>::interpreter_kOperandSize_02864,
]);

pub static interpreter_BytecodeTraits_kDoubleScaleOperandSizes_cdec4: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<10, 2>::interpreter_kOperandSize_11555,
    OperandScaler::<12, 2>::interpreter_kOperandSize_02864,
]);

pub static interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3796b: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<1, 2>::interpreter_kOperandSize_fa3be,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
]);

pub static BytecodeTraits_1_15_16_13_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<16, 2>::interpreter_kOperandSize_e1588,
    OperandScaler::<13, 2>::interpreter_kOperandSize_3c94d,
    OperandScaler::<12, 2>::interpreter_kOperandSize_02864,
]);

pub static BytecodeTraits_1_18_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<18, 2>::interpreter_kOperandSize_be689]);

pub static BytecodeTraits_1_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<12, 2>::interpreter_kOperandSize_02864]);

pub static interpreter_BytecodeTraits_kDoubleScaleOperandSizes_80cef: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
]);

pub static interpreter_BytecodeTraits_kDoubleScaleOperandSizes_f7320: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
]);

pub static interpreter_BytecodeTraits_kDoubleScaleOperandSizes_c806b: rt::Const<[OperandSize; 5]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<10, 2>::interpreter_kOperandSize_11555,
    OperandScaler::<12, 2>::interpreter_kOperandSize_02864,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
]);

pub static interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3e086: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
]);

pub static BytecodeTraits_5_19_13_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<19, 2>::interpreter_kOperandSize_d6383,
    OperandScaler::<13, 2>::interpreter_kOperandSize_3c94d,
]);

pub static BytecodeTraits_5_21_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<21, 2>::interpreter_kOperandSize_224ad,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
]);

pub static BytecodeTraits_3_8_1_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d,
    OperandScaler::<1, 2>::interpreter_kOperandSize_fa3be,
]);

pub static BytecodeTraits_3_7_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<7, 2>::interpreter_kOperandSize_4d304]);

pub static BytecodeTraits_3_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<9, 2>::interpreter_kOperandSize_a797d]);

pub static BytecodeTraits_3_1_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<1, 2>::interpreter_kOperandSize_fa3be]);

pub static BytecodeTraits_3_14_7_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<14, 2>::interpreter_kOperandSize_d79bf,
    OperandScaler::<7, 2>::interpreter_kOperandSize_4d304,
]);

pub static BytecodeTraits_3_15_7_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<7, 2>::interpreter_kOperandSize_4d304,
]);

pub static BytecodeTraits_3_15_9_1_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
    OperandScaler::<1, 2>::interpreter_kOperandSize_fa3be,
]);

pub static interpreter_BytecodeTraits_kDoubleScaleOperandSizes_222d0: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
]);

pub static interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3d3b5: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
]);

pub static BytecodeTraits_3_15_15_15_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
]);

pub static BytecodeTraits_3_15_15_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
]);

pub static BytecodeTraits_3_15_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
]);

pub static interpreter_BytecodeTraits_kDoubleScaleOperandSizes_80ff9: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<16, 2>::interpreter_kOperandSize_e1588,
    OperandScaler::<13, 2>::interpreter_kOperandSize_3c94d,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
]);

pub static BytecodeTraits_3_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<15, 2>::interpreter_kOperandSize_8a452]);

pub static BytecodeTraits_3_4_15_15_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<4, 2>::interpreter_kOperandSize_4a46d,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
]);

pub static BytecodeTraits_3_4_15_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<4, 2>::interpreter_kOperandSize_4a46d,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
]);

pub static BytecodeTraits_2_8_10_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d,
    OperandScaler::<10, 2>::interpreter_kOperandSize_11555,
    OperandScaler::<12, 2>::interpreter_kOperandSize_02864,
]);

pub static BytecodeTraits_2_8_9_2_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
    OperandScaler::<2, 2>::interpreter_kOperandSize_1c456,
]);

pub static BytecodeTraits_2_8_9_1_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
    OperandScaler::<1, 2>::interpreter_kOperandSize_fa3be,
]);

pub static BytecodeTraits_2_8_9_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
    OperandScaler::<12, 2>::interpreter_kOperandSize_02864,
]);

pub static BytecodeTraits_2_8_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d,
    OperandScaler::<12, 2>::interpreter_kOperandSize_02864,
]);

pub static BytecodeTraits_2_8_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d]);

pub static BytecodeTraits_2_10_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<10, 2>::interpreter_kOperandSize_11555]);

pub static BytecodeTraits_2_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<9, 2>::interpreter_kOperandSize_a797d]);

pub static BytecodeTraits_2_14_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<14, 2>::interpreter_kOperandSize_d79bf]);

pub static BytecodeTraits_2_3_16_13_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<3, 2>::interpreter_kOperandSize_35c93,
    OperandScaler::<16, 2>::interpreter_kOperandSize_e1588,
    OperandScaler::<13, 2>::interpreter_kOperandSize_3c94d,
]);

pub static BytecodeTraits_2_5_16_13_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<5, 2>::interpreter_kOperandSize_a2086,
    OperandScaler::<16, 2>::interpreter_kOperandSize_e1588,
    OperandScaler::<13, 2>::interpreter_kOperandSize_3c94d,
]);

pub static BytecodeTraits_2_15_8_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d,
]);

pub static BytecodeTraits_2_15_9_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
]);

pub static BytecodeTraits_2_15_1_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<1, 2>::interpreter_kOperandSize_fa3be,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
]);

pub static BytecodeTraits_2_15_15_15_15_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 5]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
]);

pub static BytecodeTraits_2_15_15_17_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<17, 2>::interpreter_kOperandSize_6cf33,
    OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
]);

pub static BytecodeTraits_2_15_19_13_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
    OperandScaler::<19, 2>::interpreter_kOperandSize_d6383,
    OperandScaler::<13, 2>::interpreter_kOperandSize_3c94d,
]);

pub static BytecodeTraits_2_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<15, 2>::interpreter_kOperandSize_8a452]);

pub static BytecodeTraits_2_4_16_13_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<4, 2>::interpreter_kOperandSize_4a46d,
    OperandScaler::<16, 2>::interpreter_kOperandSize_e1588,
    OperandScaler::<13, 2>::interpreter_kOperandSize_3c94d,
]);

pub static BytecodeTraits_4_4_16_13_20_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<4, 4>::interpreter_kOperandSize_56c7c,
    OperandScaler::<16, 4>::interpreter_kOperandSize_51b82,
    OperandScaler::<13, 4>::interpreter_kOperandSize_5aada,
    OperandScaler::<20, 4>::interpreter_kOperandSize_f97e7,
]);

pub static BytecodeTraits_4_12_14_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<12, 4>::interpreter_kOperandSize_15425,
    OperandScaler::<14, 4>::interpreter_kOperandSize_b70d4,
    OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
]);

pub static BytecodeTraits_0_6_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<6, 4>::interpreter_kOperandSize_a6b5c]);

pub static BytecodeTraits_0_8_15_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
]);

pub static BytecodeTraits_0_8_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d]);

pub static BytecodeTraits_0_11_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<11, 4>::interpreter_kOperandSize_d366c]);

pub static BytecodeTraits_0_15_8_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d,
    OperandScaler::<12, 4>::interpreter_kOperandSize_15425,
]);

pub static BytecodeTraits_0_15_15_20_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<20, 4>::interpreter_kOperandSize_f97e7,
]);

pub static BytecodeTraits_0_15_18_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<18, 4>::interpreter_kOperandSize_f6183,
]);

pub static BytecodeTraits_0_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f]);

pub static BytecodeTraits_0_22_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<22, 4>::interpreter_kOperandSize_aead6]);

pub static BytecodeTraits_0_12_15_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<12, 4>::interpreter_kOperandSize_15425,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
]);

pub static BytecodeTraits_0_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<12, 4>::interpreter_kOperandSize_15425]);

pub static BytecodeTraits_1_8_12_14_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d,
    OperandScaler::<12, 4>::interpreter_kOperandSize_15425,
    OperandScaler::<14, 4>::interpreter_kOperandSize_b70d4,
]);

pub static BytecodeTraits_1_8_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d]);

pub static BytecodeTraits_1_10_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<10, 4>::interpreter_kOperandSize_5d0b6]);

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_213ba: rt::Const<[OperandSize; 2]> =
    rt::Const::new([
        OperandScaler::<14, 4>::interpreter_kOperandSize_b70d4,
        OperandScaler::<12, 4>::interpreter_kOperandSize_15425,
    ]);

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_a3e9d: rt::Const<[OperandSize; 3]> =
    rt::Const::new([
        OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
        OperandScaler::<10, 4>::interpreter_kOperandSize_5d0b6,
        OperandScaler::<12, 4>::interpreter_kOperandSize_15425,
    ]);

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_8ac46: rt::Const<[OperandSize; 4]> =
    rt::Const::new([
        OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
        OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
        OperandScaler::<1, 4>::interpreter_kOperandSize_a24db,
        OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
    ]);

pub static BytecodeTraits_1_15_16_13_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<16, 4>::interpreter_kOperandSize_51b82,
    OperandScaler::<13, 4>::interpreter_kOperandSize_5aada,
    OperandScaler::<12, 4>::interpreter_kOperandSize_15425,
]);

pub static BytecodeTraits_1_18_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<18, 4>::interpreter_kOperandSize_f6183]);

pub static BytecodeTraits_1_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<12, 4>::interpreter_kOperandSize_15425]);

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_36b00: rt::Const<[OperandSize; 2]> =
    rt::Const::new([
        OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d,
        OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
    ]);

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_2974d: rt::Const<[OperandSize; 3]> =
    rt::Const::new([
        OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
        OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d,
        OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
    ]);

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_12eca: rt::Const<[OperandSize; 5]> =
    rt::Const::new([
        OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
        OperandScaler::<10, 4>::interpreter_kOperandSize_5d0b6,
        OperandScaler::<12, 4>::interpreter_kOperandSize_15425,
        OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
        OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
    ]);

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_49020: rt::Const<[OperandSize; 3]> =
    rt::Const::new([
        OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
        OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
        OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
    ]);

pub static BytecodeTraits_5_19_13_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<19, 4>::interpreter_kOperandSize_e7ac5,
    OperandScaler::<13, 4>::interpreter_kOperandSize_5aada,
]);

pub static BytecodeTraits_5_21_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<21, 4>::interpreter_kOperandSize_92b92,
    OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
]);

pub static BytecodeTraits_3_8_1_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d,
    OperandScaler::<1, 4>::interpreter_kOperandSize_a24db,
]);

pub static BytecodeTraits_3_7_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<7, 4>::interpreter_kOperandSize_b5654]);

pub static BytecodeTraits_3_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<9, 4>::interpreter_kOperandSize_9d501]);

pub static BytecodeTraits_3_1_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<1, 4>::interpreter_kOperandSize_a24db]);

pub static BytecodeTraits_3_14_7_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<14, 4>::interpreter_kOperandSize_b70d4,
    OperandScaler::<7, 4>::interpreter_kOperandSize_b5654,
]);

pub static BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<7, 4>::interpreter_kOperandSize_b5654,
]);

pub static BytecodeTraits_3_15_9_1_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
    OperandScaler::<1, 4>::interpreter_kOperandSize_a24db,
]);

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_d9f72: rt::Const<[OperandSize; 2]> =
    rt::Const::new([
        OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
        OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
    ]);

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_41a9f: rt::Const<[OperandSize; 4]> =
    rt::Const::new([
        OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
        OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
        OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
        OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
    ]);

pub static BytecodeTraits_3_15_15_15_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
]);

pub static BytecodeTraits_3_15_15_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
]);

pub static BytecodeTraits_3_15_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
]);

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_cb539: rt::Const<[OperandSize; 4]> =
    rt::Const::new([
        OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
        OperandScaler::<16, 4>::interpreter_kOperandSize_51b82,
        OperandScaler::<13, 4>::interpreter_kOperandSize_5aada,
        OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
    ]);

pub static BytecodeTraits_3_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f]);

pub static BytecodeTraits_3_4_15_15_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<4, 4>::interpreter_kOperandSize_56c7c,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
]);

pub static BytecodeTraits_3_4_15_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<4, 4>::interpreter_kOperandSize_56c7c,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
]);

pub static BytecodeTraits_2_8_10_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d,
    OperandScaler::<10, 4>::interpreter_kOperandSize_5d0b6,
    OperandScaler::<12, 4>::interpreter_kOperandSize_15425,
]);

pub static BytecodeTraits_2_8_9_2_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d,
    OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
    OperandScaler::<2, 4>::interpreter_kOperandSize_f107a,
]);

pub static BytecodeTraits_2_8_9_1_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d,
    OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
    OperandScaler::<1, 4>::interpreter_kOperandSize_a24db,
]);

pub static BytecodeTraits_2_8_9_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d,
    OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
    OperandScaler::<12, 4>::interpreter_kOperandSize_15425,
]);

pub static BytecodeTraits_2_8_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d,
    OperandScaler::<12, 4>::interpreter_kOperandSize_15425,
]);

pub static BytecodeTraits_2_8_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d]);

pub static BytecodeTraits_2_10_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<10, 4>::interpreter_kOperandSize_5d0b6]);

pub static BytecodeTraits_2_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<9, 4>::interpreter_kOperandSize_9d501]);

pub static BytecodeTraits_2_14_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<14, 4>::interpreter_kOperandSize_b70d4]);

pub static BytecodeTraits_2_3_16_13_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<3, 4>::interpreter_kOperandSize_2c3bd,
    OperandScaler::<16, 4>::interpreter_kOperandSize_51b82,
    OperandScaler::<13, 4>::interpreter_kOperandSize_5aada,
]);

pub static BytecodeTraits_2_5_16_13_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<5, 4>::interpreter_kOperandSize_de640,
    OperandScaler::<16, 4>::interpreter_kOperandSize_51b82,
    OperandScaler::<13, 4>::interpreter_kOperandSize_5aada,
]);

pub static BytecodeTraits_2_15_8_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> = rt::Const::new([
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d,
]);

pub static BytecodeTraits_2_15_9_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
    OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
]);

pub static BytecodeTraits_2_15_1_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<1, 4>::interpreter_kOperandSize_a24db,
    OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
]);

pub static BytecodeTraits_2_15_15_15_15_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 5]> = rt::Const::new([
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
]);

pub static BytecodeTraits_2_15_15_17_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<17, 4>::interpreter_kOperandSize_319e9,
    OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
]);

pub static BytecodeTraits_2_15_19_13_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
    OperandScaler::<19, 4>::interpreter_kOperandSize_e7ac5,
    OperandScaler::<13, 4>::interpreter_kOperandSize_5aada,
]);

pub static BytecodeTraits_2_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f]);

pub static BytecodeTraits_2_4_16_13_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler::<4, 4>::interpreter_kOperandSize_56c7c,
    OperandScaler::<16, 4>::interpreter_kOperandSize_51b82,
    OperandScaler::<13, 4>::interpreter_kOperandSize_5aada,
]);

pub static interpreter_BytecodeTraits_kSingleScaleOperandOffsets_a25cf: rt::Const<__Cr_array_b7f31<i32, 5>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 5> { __elems_: [1, 3, 4, 5, 0] });

pub static interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541: rt::Const<__Cr_array_b7f31<i32, 4>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 4> { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_0_6_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_0_8_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_0_11_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d: rt::Const<__Cr_array_b7f31<i32, 3>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 3> { __elems_: [1, 2, 0] });

pub static BytecodeTraits_0_15_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_0_22_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_0_12_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_1_8_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_1_10_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533: rt::Const<__Cr_array_b7f31<i32, 5>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 5> { __elems_: [1, 2, 3, 4, 0] });

pub static BytecodeTraits_1_18_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_1_12_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static interpreter_BytecodeTraits_kSingleScaleOperandOffsets_1b92f: rt::Const<__Cr_array_b7f31<i32, 6>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 6> { __elems_: [1, 2, 3, 4, 5, 0] });

pub static BytecodeTraits_3_7_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_3_9_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_3_1_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_3_15_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static interpreter_BytecodeTraits_kSingleScaleOperandOffsets_a08e0: rt::Const<__Cr_array_b7f31<i32, 4>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 4> { __elems_: [1, 3, 4, 0] });

pub static BytecodeTraits_2_8_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_2_10_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_2_9_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_2_14_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_2_15_kSingleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10: rt::Const<__Cr_array_b7f31<i32, 5>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 5> { __elems_: [1, 3, 5, 7, 0] });

pub static interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4: rt::Const<__Cr_array_b7f31<i32, 4>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 4> { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_0_6_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_0_8_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_0_11_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0: rt::Const<__Cr_array_b7f31<i32, 3>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 3> { __elems_: [1, 3, 0] });

pub static BytecodeTraits_0_15_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_0_22_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_0_12_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_1_8_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_1_10_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_0f4ff: rt::Const<__Cr_array_b7f31<i32, 5>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 5> { __elems_: [1, 3, 5, 6, 0] });

pub static BytecodeTraits_1_18_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_1_12_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_60659: rt::Const<__Cr_array_b7f31<i32, 6>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 6> { __elems_: [1, 3, 5, 7, 9, 0] });

pub static BytecodeTraits_3_7_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_3_9_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_3_1_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_3_15_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_2_8_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_2_10_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_2_9_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_2_14_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_f16ef: rt::Const<__Cr_array_b7f31<i32, 4>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 4> { __elems_: [1, 2, 4, 0] });

pub static BytecodeTraits_2_15_1_9_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 4>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 4> { __elems_: [1, 3, 4, 0] });

pub static BytecodeTraits_2_15_kDoubleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_fdb96: rt::Const<__Cr_array_b7f31<i32, 5>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 5> { __elems_: [1, 3, 7, 11, 0] });

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de: rt::Const<__Cr_array_b7f31<i32, 4>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 4> { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_0_6_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_0_8_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_0_11_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff: rt::Const<__Cr_array_b7f31<i32, 3>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 3> { __elems_: [1, 5, 0] });

pub static BytecodeTraits_0_15_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_0_22_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_0_12_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_1_8_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_1_10_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_024e3: rt::Const<__Cr_array_b7f31<i32, 5>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 5> { __elems_: [1, 5, 9, 10, 0] });

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_947c8: rt::Const<__Cr_array_b7f31<i32, 5>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 5> { __elems_: [1, 5, 9, 13, 0] });

pub static BytecodeTraits_1_18_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_1_12_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_bd353: rt::Const<__Cr_array_b7f31<i32, 6>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 6> { __elems_: [1, 5, 9, 13, 17, 0] });

pub static BytecodeTraits_3_7_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_3_9_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_3_1_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_3_15_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e6ac3: rt::Const<__Cr_array_b7f31<i32, 4>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 4> { __elems_: [1, 3, 7, 0] });

pub static BytecodeTraits_2_8_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_2_10_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_2_9_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static BytecodeTraits_2_14_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

pub static interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_596fb: rt::Const<__Cr_array_b7f31<i32, 4>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 4> { __elems_: [1, 2, 6, 0] });

pub static BytecodeTraits_2_15_1_9_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 4>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 4> { __elems_: [1, 5, 6, 0] });

pub static BytecodeTraits_2_15_kQuadrupleScaleOperandOffsets: rt::Const<__Cr_array_b7f31<i32, 2>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 2> { __elems_: [1, 0] });

impl BytecodeTraits_4_4_16_13_20 {
    pub const interpreter_kSingleScaleSize_5c323: i32 =
        1 + interpreter_kSize_75f28 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0 + interpreter_kSize_acc59;

    pub const interpreter_kDoubleScaleSize_e2e8a: i32 =
        1 + interpreter_kSize_18412 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd + interpreter_kSize_ea5b8;

    pub const interpreter_kQuadrupleScaleSize_e09fd: i32 =
        1 + interpreter_kSize_37564 + interpreter_kSize_eb758 + interpreter_kSize_3464f + interpreter_kSize_eb758;
}

impl BytecodeTraits_4_12_14_9 {
    pub const interpreter_kSingleScaleSize_92dfc: i32 =
        1 + interpreter_kSize_8f4e0 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_b594e: i32 =
        1 + interpreter_kSize_90cdd + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_2e625: i32 =
        1 + interpreter_kSize_3464f + interpreter_kSize_eb758 + interpreter_kSize_3464f;
}

impl interpreter_BytecodeTraits_d28ad<0, 6> {
    pub const interpreter_kSingleScaleSize_97d00: i32 = 1 + interpreter_kSize_eac98;

    pub const interpreter_kDoubleScaleSize_958cc: i32 = 1 + interpreter_kSize_78637;

    pub const interpreter_kQuadrupleScaleSize_47854: i32 = 1 + interpreter_kSize_b6941;
}

impl BytecodeTraits_0_8_15_15 {
    pub const interpreter_kSingleScaleSize_6faa5: i32 =
        1 + interpreter_kSize_8f4e0 + interpreter_kSize_acc59 + interpreter_kSize_acc59;

    pub const interpreter_kDoubleScaleSize_6295a: i32 =
        1 + interpreter_kSize_90cdd + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8;

    pub const interpreter_kQuadrupleScaleSize_e74d4: i32 =
        1 + interpreter_kSize_3464f + interpreter_kSize_eb758 + interpreter_kSize_eb758;
}

pub const interpreter_kSingleScaleSize_9dc55: i32 = 1 + interpreter_kSize_8f4e0;

impl interpreter_BytecodeTraits_d28ad<0, 11> {
    pub const interpreter_kSingleScaleSize_2b9c3: i32 = 1 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_ab033: i32 = 1 + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_17ec8: i32 = 1 + interpreter_kSize_3464f;
}

impl BytecodeTraits_0_15_8_12 {
    pub const interpreter_kSingleScaleSize_aaa32: i32 =
        1 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_e566e: i32 =
        1 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_2b83b: i32 =
        1 + interpreter_kSize_eb758 + interpreter_kSize_3464f + interpreter_kSize_3464f;
}

impl BytecodeTraits_0_15_15_20 {
    pub const interpreter_kSingleScaleSize_e67ef: i32 =
        1 + interpreter_kSize_acc59 + interpreter_kSize_acc59 + interpreter_kSize_acc59;

    pub const interpreter_kDoubleScaleSize_b90d2: i32 =
        1 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8;

    pub const interpreter_kQuadrupleScaleSize_8ea74: i32 =
        1 + interpreter_kSize_eb758 + interpreter_kSize_eb758 + interpreter_kSize_eb758;
}

impl BytecodeTraits_0_15_18 {
    pub const interpreter_kSingleScaleSize_4e70b: i32 = 1 + interpreter_kSize_acc59 + interpreter_kSize_acc59;

    pub const interpreter_kDoubleScaleSize_fd58f: i32 = 1 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8;

    pub const interpreter_kQuadrupleScaleSize_1f35c: i32 = 1 + interpreter_kSize_eb758 + interpreter_kSize_eb758;
}

pub const interpreter_kSingleScaleSize_5c0ad: i32 = 1 + interpreter_kSize_acc59;

impl interpreter_BytecodeTraits_d28ad<0, 22> {
    pub const interpreter_kSingleScaleSize_ad097: i32 = 1 + interpreter_kSize_acc59;

    pub const interpreter_kDoubleScaleSize_f8798: i32 = 1 + interpreter_kSize_ea5b8;

    pub const interpreter_kQuadrupleScaleSize_42553: i32 = 1 + interpreter_kSize_eb758;
}

impl BytecodeTraits_0_12_15_15 {
    pub const interpreter_kSingleScaleSize_e5b40: i32 =
        1 + interpreter_kSize_8f4e0 + interpreter_kSize_acc59 + interpreter_kSize_acc59;

    pub const interpreter_kDoubleScaleSize_85a2f: i32 =
        1 + interpreter_kSize_90cdd + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8;

    pub const interpreter_kQuadrupleScaleSize_8d867: i32 =
        1 + interpreter_kSize_3464f + interpreter_kSize_eb758 + interpreter_kSize_eb758;
}

pub const interpreter_kSingleScaleSize_09d9c: i32 = 1 + interpreter_kSize_8f4e0;

impl BytecodeTraits_1_8_12_14 {
    pub const interpreter_kSingleScaleSize_5914c: i32 =
        1 + interpreter_kSize_8f4e0 + interpreter_kSize_8f4e0 + interpreter_kSize_acc59;

    pub const interpreter_kDoubleScaleSize_4d955: i32 =
        1 + interpreter_kSize_90cdd + interpreter_kSize_90cdd + interpreter_kSize_ea5b8;

    pub const interpreter_kQuadrupleScaleSize_157b6: i32 =
        1 + interpreter_kSize_3464f + interpreter_kSize_3464f + interpreter_kSize_eb758;
}

pub const interpreter_kSingleScaleSize_9b2e4: i32 = 1 + interpreter_kSize_8f4e0;

pub const interpreter_kSingleScaleSize_3f79c: i32 = 1 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0;

pub const interpreter_kSingleScaleSize_bb30b: i32 =
    1 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0 + interpreter_kSize_8f4e0;

pub const interpreter_kSingleScaleSize_e49db: i32 =
    1 + interpreter_kSize_acc59 + interpreter_kSize_acc59 + interpreter_kSize_eac98 + interpreter_kSize_8f4e0;

impl BytecodeTraits_1_15_16_13_12 {
    pub const interpreter_kSingleScaleSize_07e2a: i32 =
        1 + interpreter_kSize_acc59 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_d4bd7: i32 =
        1 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_16ce9: i32 =
        1 + interpreter_kSize_eb758 + interpreter_kSize_eb758 + interpreter_kSize_3464f + interpreter_kSize_3464f;
}

impl interpreter_BytecodeTraits_d28ad<1, 18> {
    pub const interpreter_kSingleScaleSize_28be3: i32 = 1 + interpreter_kSize_acc59;

    pub const interpreter_kDoubleScaleSize_a132f: i32 = 1 + interpreter_kSize_ea5b8;

    pub const interpreter_kQuadrupleScaleSize_81227: i32 = 1 + interpreter_kSize_eb758;
}

pub const interpreter_kSingleScaleSize_310ea: i32 = 1 + interpreter_kSize_8f4e0 + interpreter_kSize_8f4e0;

pub const interpreter_kSingleScaleSize_9cc84: i32 =
    1 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0 + interpreter_kSize_8f4e0;

pub const interpreter_kSingleScaleSize_43ada: i32 = 1
    + interpreter_kSize_acc59
    + interpreter_kSize_8f4e0
    + interpreter_kSize_8f4e0
    + interpreter_kSize_acc59
    + interpreter_kSize_8f4e0;

pub const interpreter_kSingleScaleSize_25611: i32 =
    1 + interpreter_kSize_acc59 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0;

impl BytecodeTraits_5_19_13 {
    pub const interpreter_kSingleScaleSize_0167a: i32 = 1 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_5aee0: i32 = 1 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_6ea57: i32 = 1 + interpreter_kSize_eb758 + interpreter_kSize_3464f;
}

impl BytecodeTraits_5_21_9 {
    pub const interpreter_kSingleScaleSize_40adb: i32 = 1 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_28622: i32 = 1 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_499d6: i32 = 1 + interpreter_kSize_eb758 + interpreter_kSize_3464f;
}

impl BytecodeTraits_3_8_1 {
    pub const interpreter_kSingleScaleSize_13e66: i32 = 1 + interpreter_kSize_8f4e0 + interpreter_kSize_eac98;

    pub const interpreter_kDoubleScaleSize_ce014: i32 = 1 + interpreter_kSize_90cdd + interpreter_kSize_78637;

    pub const interpreter_kQuadrupleScaleSize_0e489: i32 = 1 + interpreter_kSize_3464f + interpreter_kSize_b6941;
}

impl interpreter_BytecodeTraits_d28ad<3, 7> {
    pub const interpreter_kSingleScaleSize_5bb29: i32 = 1 + interpreter_kSize_eac98;

    pub const interpreter_kDoubleScaleSize_17ac6: i32 = 1 + interpreter_kSize_78637;

    pub const interpreter_kQuadrupleScaleSize_11e4c: i32 = 1 + interpreter_kSize_b6941;
}

pub const interpreter_kSingleScaleSize_22369: i32 = 1 + interpreter_kSize_8f4e0;

impl interpreter_BytecodeTraits_d28ad<3, 1> {
    pub const interpreter_kSingleScaleSize_03756: i32 = 1 + interpreter_kSize_eac98;

    pub const interpreter_kDoubleScaleSize_129bb: i32 = 1 + interpreter_kSize_78637;

    pub const interpreter_kQuadrupleScaleSize_5d427: i32 = 1 + interpreter_kSize_b6941;
}

impl BytecodeTraits_3_14_7 {
    pub const interpreter_kSingleScaleSize_95508: i32 = 1 + interpreter_kSize_acc59 + interpreter_kSize_eac98;

    pub const interpreter_kDoubleScaleSize_271fb: i32 = 1 + interpreter_kSize_ea5b8 + interpreter_kSize_78637;

    pub const interpreter_kQuadrupleScaleSize_de6d6: i32 = 1 + interpreter_kSize_eb758 + interpreter_kSize_b6941;
}

impl BytecodeTraits_3_15_7 {
    pub const interpreter_kSingleScaleSize_e3904: i32 = 1 + interpreter_kSize_acc59 + interpreter_kSize_eac98;

    pub const interpreter_kDoubleScaleSize_0c387: i32 = 1 + interpreter_kSize_ea5b8 + interpreter_kSize_78637;

    pub const interpreter_kQuadrupleScaleSize_2b8ff: i32 = 1 + interpreter_kSize_eb758 + interpreter_kSize_b6941;
}

impl BytecodeTraits_3_15_9_1 {
    pub const interpreter_kSingleScaleSize_aae8f: i32 =
        1 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0 + interpreter_kSize_eac98;

    pub const interpreter_kDoubleScaleSize_18ba6: i32 =
        1 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd + interpreter_kSize_78637;

    pub const interpreter_kQuadrupleScaleSize_e27f1: i32 =
        1 + interpreter_kSize_eb758 + interpreter_kSize_3464f + interpreter_kSize_b6941;
}

pub const interpreter_kSingleScaleSize_db0cb: i32 = 1 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0;

pub const interpreter_kSingleScaleSize_20d78: i32 =
    1 + interpreter_kSize_acc59 + interpreter_kSize_acc59 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0;

impl BytecodeTraits_3_15_15_15_15 {
    pub const interpreter_kSingleScaleSize_e112d: i32 =
        1 + interpreter_kSize_acc59 + interpreter_kSize_acc59 + interpreter_kSize_acc59 + interpreter_kSize_acc59;

    pub const interpreter_kDoubleScaleSize_e298a: i32 =
        1 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8;

    pub const interpreter_kQuadrupleScaleSize_7805c: i32 =
        1 + interpreter_kSize_eb758 + interpreter_kSize_eb758 + interpreter_kSize_eb758 + interpreter_kSize_eb758;
}

impl BytecodeTraits_3_15_15_15 {
    pub const interpreter_kSingleScaleSize_a7c6e: i32 =
        1 + interpreter_kSize_acc59 + interpreter_kSize_acc59 + interpreter_kSize_acc59;

    pub const interpreter_kDoubleScaleSize_2503c: i32 =
        1 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8;

    pub const interpreter_kQuadrupleScaleSize_81f02: i32 =
        1 + interpreter_kSize_eb758 + interpreter_kSize_eb758 + interpreter_kSize_eb758;
}

impl BytecodeTraits_3_15_15 {
    pub const interpreter_kSingleScaleSize_98497: i32 = 1 + interpreter_kSize_acc59 + interpreter_kSize_acc59;

    pub const interpreter_kDoubleScaleSize_1106a: i32 = 1 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8;

    pub const interpreter_kQuadrupleScaleSize_7e4c4: i32 = 1 + interpreter_kSize_eb758 + interpreter_kSize_eb758;
}

pub const interpreter_kSingleScaleSize_1dd1a: i32 =
    1 + interpreter_kSize_acc59 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0 + interpreter_kSize_8f4e0;

impl BytecodeTraits_3_4_15_15_15 {
    pub const interpreter_kSingleScaleSize_3ea5d: i32 =
        1 + interpreter_kSize_75f28 + interpreter_kSize_acc59 + interpreter_kSize_acc59 + interpreter_kSize_acc59;

    pub const interpreter_kDoubleScaleSize_74ff6: i32 =
        1 + interpreter_kSize_18412 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8;

    pub const interpreter_kQuadrupleScaleSize_f352d: i32 =
        1 + interpreter_kSize_37564 + interpreter_kSize_eb758 + interpreter_kSize_eb758 + interpreter_kSize_eb758;
}

impl BytecodeTraits_3_4_15_15 {
    pub const interpreter_kSingleScaleSize_50c0b: i32 =
        1 + interpreter_kSize_75f28 + interpreter_kSize_acc59 + interpreter_kSize_acc59;

    pub const interpreter_kDoubleScaleSize_fa597: i32 =
        1 + interpreter_kSize_18412 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8;

    pub const interpreter_kQuadrupleScaleSize_ad73c: i32 =
        1 + interpreter_kSize_37564 + interpreter_kSize_eb758 + interpreter_kSize_eb758;
}

impl BytecodeTraits_2_8_10_12 {
    pub const interpreter_kSingleScaleSize_a09bc: i32 =
        1 + interpreter_kSize_8f4e0 + interpreter_kSize_8f4e0 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_6f353: i32 =
        1 + interpreter_kSize_90cdd + interpreter_kSize_90cdd + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_add5b: i32 =
        1 + interpreter_kSize_3464f + interpreter_kSize_3464f + interpreter_kSize_3464f;
}

impl BytecodeTraits_2_8_9_2 {
    pub const interpreter_kSingleScaleSize_4ea49: i32 =
        1 + interpreter_kSize_8f4e0 + interpreter_kSize_8f4e0 + interpreter_kSize_75f28;

    pub const interpreter_kDoubleScaleSize_125fe: i32 =
        1 + interpreter_kSize_90cdd + interpreter_kSize_90cdd + interpreter_kSize_18412;

    pub const interpreter_kQuadrupleScaleSize_c2f5c: i32 =
        1 + interpreter_kSize_3464f + interpreter_kSize_3464f + interpreter_kSize_37564;
}

impl BytecodeTraits_2_8_9_1 {
    pub const interpreter_kSingleScaleSize_f689b: i32 =
        1 + interpreter_kSize_8f4e0 + interpreter_kSize_8f4e0 + interpreter_kSize_eac98;

    pub const interpreter_kDoubleScaleSize_9db31: i32 =
        1 + interpreter_kSize_90cdd + interpreter_kSize_90cdd + interpreter_kSize_78637;

    pub const interpreter_kQuadrupleScaleSize_9a5e7: i32 =
        1 + interpreter_kSize_3464f + interpreter_kSize_3464f + interpreter_kSize_b6941;
}

impl BytecodeTraits_2_8_9_12 {
    pub const interpreter_kSingleScaleSize_40c39: i32 =
        1 + interpreter_kSize_8f4e0 + interpreter_kSize_8f4e0 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_8916c: i32 =
        1 + interpreter_kSize_90cdd + interpreter_kSize_90cdd + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_b7c3e: i32 =
        1 + interpreter_kSize_3464f + interpreter_kSize_3464f + interpreter_kSize_3464f;
}

impl BytecodeTraits_2_8_12 {
    pub const interpreter_kSingleScaleSize_ba563: i32 = 1 + interpreter_kSize_8f4e0 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_c9a54: i32 = 1 + interpreter_kSize_90cdd + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_72ebf: i32 = 1 + interpreter_kSize_3464f + interpreter_kSize_3464f;
}

impl interpreter_BytecodeTraits_d28ad<2, 14> {
    pub const interpreter_kSingleScaleSize_2ceca: i32 = 1 + interpreter_kSize_acc59;

    pub const interpreter_kDoubleScaleSize_7f9e1: i32 = 1 + interpreter_kSize_ea5b8;

    pub const interpreter_kQuadrupleScaleSize_dc9b4: i32 = 1 + interpreter_kSize_eb758;
}

impl BytecodeTraits_2_3_16_13 {
    pub const interpreter_kSingleScaleSize_e3502: i32 =
        1 + interpreter_kSize_eac98 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_cb95f: i32 =
        1 + interpreter_kSize_78637 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_74aff: i32 =
        1 + interpreter_kSize_b6941 + interpreter_kSize_eb758 + interpreter_kSize_3464f;
}

impl BytecodeTraits_2_5_16_13 {
    pub const interpreter_kSingleScaleSize_3fc4b: i32 =
        1 + interpreter_kSize_eac98 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_95d2b: i32 =
        1 + interpreter_kSize_78637 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_085cc: i32 =
        1 + interpreter_kSize_b6941 + interpreter_kSize_eb758 + interpreter_kSize_3464f;
}

impl BytecodeTraits_2_15_8 {
    pub const interpreter_kSingleScaleSize_57f61: i32 = 1 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_ae258: i32 = 1 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_a1520: i32 = 1 + interpreter_kSize_eb758 + interpreter_kSize_3464f;
}

impl BytecodeTraits_2_15_9_9 {
    pub const interpreter_kSingleScaleSize_c973c: i32 =
        1 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_c751b: i32 =
        1 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_faaab: i32 =
        1 + interpreter_kSize_eb758 + interpreter_kSize_3464f + interpreter_kSize_3464f;
}

impl BytecodeTraits_2_15_1_9 {
    pub const interpreter_kSingleScaleSize_88dfe: i32 =
        1 + interpreter_kSize_acc59 + interpreter_kSize_eac98 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_ee95a: i32 =
        1 + interpreter_kSize_ea5b8 + interpreter_kSize_78637 + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_c92c5: i32 =
        1 + interpreter_kSize_eb758 + interpreter_kSize_b6941 + interpreter_kSize_3464f;
}

impl BytecodeTraits_2_15_15_15_15_9 {
    pub const kSingleScaleSize: i32 = 1
        + interpreter_kSize_acc59
        + interpreter_kSize_acc59
        + interpreter_kSize_acc59
        + interpreter_kSize_acc59
        + interpreter_kSize_8f4e0;

    pub const kDoubleScaleSize: i32 = 1
        + interpreter_kSize_ea5b8
        + interpreter_kSize_ea5b8
        + interpreter_kSize_ea5b8
        + interpreter_kSize_ea5b8
        + interpreter_kSize_90cdd;

    pub const kQuadrupleScaleSize: i32 = 1
        + interpreter_kSize_eb758
        + interpreter_kSize_eb758
        + interpreter_kSize_eb758
        + interpreter_kSize_eb758
        + interpreter_kSize_3464f;
}

impl BytecodeTraits_2_15_15_17_9 {
    pub const interpreter_kSingleScaleSize_723b6: i32 =
        1 + interpreter_kSize_acc59 + interpreter_kSize_acc59 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_5f1f5: i32 =
        1 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_90809: i32 =
        1 + interpreter_kSize_eb758 + interpreter_kSize_eb758 + interpreter_kSize_eb758 + interpreter_kSize_3464f;
}

impl BytecodeTraits_2_15_19_13 {
    pub const interpreter_kSingleScaleSize_5fda4: i32 =
        1 + interpreter_kSize_acc59 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_92e04: i32 =
        1 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_1b7db: i32 =
        1 + interpreter_kSize_eb758 + interpreter_kSize_eb758 + interpreter_kSize_3464f;
}

impl BytecodeTraits_2_4_16_13 {
    pub const interpreter_kSingleScaleSize_28f0b: i32 =
        1 + interpreter_kSize_75f28 + interpreter_kSize_acc59 + interpreter_kSize_8f4e0;

    pub const interpreter_kDoubleScaleSize_4aea8: i32 =
        1 + interpreter_kSize_18412 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd;

    pub const interpreter_kQuadrupleScaleSize_e3bee: i32 =
        1 + interpreter_kSize_37564 + interpreter_kSize_eb758 + interpreter_kSize_3464f;
}

pub const interpreter_kDoubleScaleSize_a3e54: i32 = 1 + interpreter_kSize_90cdd;

pub const interpreter_kDoubleScaleSize_4f14b: i32 = 1 + interpreter_kSize_ea5b8;

pub const interpreter_kDoubleScaleSize_0a3e0: i32 = 1 + interpreter_kSize_90cdd;

pub const interpreter_kDoubleScaleSize_7a7fd: i32 = 1 + interpreter_kSize_90cdd;

pub const interpreter_kDoubleScaleSize_1c2da: i32 = 1 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd;

pub const interpreter_kDoubleScaleSize_5f518: i32 =
    1 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd + interpreter_kSize_90cdd;

pub const interpreter_kDoubleScaleSize_c84a3: i32 =
    1 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8 + interpreter_kSize_78637 + interpreter_kSize_90cdd;

pub const interpreter_kDoubleScaleSize_51230: i32 = 1 + interpreter_kSize_90cdd + interpreter_kSize_90cdd;

pub const interpreter_kDoubleScaleSize_2e73d: i32 =
    1 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd + interpreter_kSize_90cdd;

pub const interpreter_kDoubleScaleSize_3d50d: i32 = 1
    + interpreter_kSize_ea5b8
    + interpreter_kSize_90cdd
    + interpreter_kSize_90cdd
    + interpreter_kSize_ea5b8
    + interpreter_kSize_90cdd;

pub const interpreter_kDoubleScaleSize_fc4b6: i32 =
    1 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd;

pub const interpreter_kDoubleScaleSize_c7fae: i32 = 1 + interpreter_kSize_90cdd;

pub const interpreter_kDoubleScaleSize_1f2a5: i32 = 1 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd;

pub const interpreter_kDoubleScaleSize_f8afd: i32 =
    1 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd;

pub const interpreter_kDoubleScaleSize_4011f: i32 =
    1 + interpreter_kSize_ea5b8 + interpreter_kSize_ea5b8 + interpreter_kSize_90cdd + interpreter_kSize_90cdd;

pub const interpreter_kQuadrupleScaleSize_82469: i32 = 1 + interpreter_kSize_3464f;

pub const interpreter_kQuadrupleScaleSize_850c1: i32 = 1 + interpreter_kSize_eb758;

pub const interpreter_kQuadrupleScaleSize_e5b22: i32 = 1 + interpreter_kSize_3464f;

pub const interpreter_kQuadrupleScaleSize_f2281: i32 = 1 + interpreter_kSize_3464f;

pub const interpreter_kQuadrupleScaleSize_c1330: i32 = 1 + interpreter_kSize_eb758 + interpreter_kSize_3464f;

pub const interpreter_kQuadrupleScaleSize_84441: i32 =
    1 + interpreter_kSize_eb758 + interpreter_kSize_3464f + interpreter_kSize_3464f;

pub const interpreter_kQuadrupleScaleSize_2c503: i32 =
    1 + interpreter_kSize_eb758 + interpreter_kSize_eb758 + interpreter_kSize_b6941 + interpreter_kSize_3464f;

pub const interpreter_kQuadrupleScaleSize_9fbfc: i32 = 1 + interpreter_kSize_3464f + interpreter_kSize_3464f;

pub const interpreter_kQuadrupleScaleSize_32221: i32 =
    1 + interpreter_kSize_eb758 + interpreter_kSize_3464f + interpreter_kSize_3464f;

pub const interpreter_kQuadrupleScaleSize_3d50b: i32 = 1
    + interpreter_kSize_eb758
    + interpreter_kSize_3464f
    + interpreter_kSize_3464f
    + interpreter_kSize_eb758
    + interpreter_kSize_3464f;

pub const interpreter_kQuadrupleScaleSize_ff2a4: i32 =
    1 + interpreter_kSize_eb758 + interpreter_kSize_eb758 + interpreter_kSize_3464f;

pub const interpreter_kQuadrupleScaleSize_991c9: i32 = 1 + interpreter_kSize_3464f;

pub const interpreter_kQuadrupleScaleSize_cdb67: i32 = 1 + interpreter_kSize_eb758 + interpreter_kSize_3464f;

pub const interpreter_kQuadrupleScaleSize_a13ba: i32 =
    1 + interpreter_kSize_eb758 + interpreter_kSize_eb758 + interpreter_kSize_eb758 + interpreter_kSize_3464f;

pub const interpreter_kQuadrupleScaleSize_a767a: i32 =
    1 + interpreter_kSize_eb758 + interpreter_kSize_eb758 + interpreter_kSize_3464f + interpreter_kSize_3464f;

pub const interpreter_kImplicitRegisterUse_dc4df: ImplicitRegisterUse = 4;

pub const interpreter_kImplicitRegisterUse_fcd97: ImplicitRegisterUse = 0;

pub const interpreter_kImplicitRegisterUse_20876: ImplicitRegisterUse = 1;

pub const interpreter_kImplicitRegisterUse_2ae09: ImplicitRegisterUse = 5;

pub const interpreter_kImplicitRegisterUse_aec5d: ImplicitRegisterUse = 3;

pub const interpreter_kImplicitRegisterUse_8a0ed: ImplicitRegisterUse = 2;

pub const interpreter_kOperandCount_fb53e: i32 = 4;

pub const interpreter_kOperandCount_3e8c1: i32 = 3;

pub const interpreter_kOperandCount_171e9: i32 = 1;

pub const interpreter_kOperandCount_77687: i32 = 2;

pub const interpreter_kOperandCount_98da1: i32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct interpreter_BytecodeTraits_c32bd<const implicit_register_use: u8> {
    pub _empty: u8,
}

pub const interpreter_kSingleScaleSize_12f64: i32 = 1;

pub const interpreter_kDoubleScaleSize_861ba: i32 = 1;

pub const interpreter_kQuadrupleScaleSize_691a0: i32 = 1;

impl interpreter_BytecodeTraits_c32bd<4> {
    pub const interpreter_kImplicitRegisterUse_dffc1: ImplicitRegisterUse = 4;
}

impl interpreter_BytecodeTraits_c32bd<0> {
    pub const interpreter_kImplicitRegisterUse_51cc0: ImplicitRegisterUse = 0;
}

impl interpreter_BytecodeTraits_c32bd<1> {
    pub const interpreter_kImplicitRegisterUse_d8f8d: ImplicitRegisterUse = 1;
}

impl interpreter_BytecodeTraits_c32bd<9> {
    pub const interpreter_kImplicitRegisterUse_601d2: ImplicitRegisterUse = 9;
}

impl interpreter_BytecodeTraits_c32bd<3> {
    pub const interpreter_kImplicitRegisterUse_ca328: ImplicitRegisterUse = 3;
}

impl interpreter_BytecodeTraits_c32bd<2> {
    pub const interpreter_kImplicitRegisterUse_b9653: ImplicitRegisterUse = 2;
}

pub const interpreter_kOperandCount_de7d5: i32 = 0;
