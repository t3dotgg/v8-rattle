// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-traits.h

use crate::lib::array::{array_i32_2, array_i32_3, array_i32_4, array_i32_5, array_i32_6};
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
pub struct OperandScaler_6_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_6_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_6_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_8_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_8_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_8_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_10_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_10_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_10_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_11_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_11_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_11_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_7_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_7_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_7_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_9_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_9_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_9_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_2_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_2_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_2_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_1_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_1_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_14_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_14_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_14_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_3_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_3_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_3_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_5_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_5_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_5_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_0_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_0_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_15_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_15_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_15_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_13_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_13_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_13_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_22_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_22_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_22_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_16_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_16_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_16_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_18_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_18_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_18_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_19_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_19_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_19_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_20_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_20_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_20_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_21_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_21_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_21_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_17_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_17_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_17_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_4_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_4_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_4_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_12_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_12_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandScaler_12_1 {
    pub _empty: u8,
}

impl OperandScaler_6_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_6_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_6_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_8_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_8_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_8_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_10_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_10_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_10_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_11_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_11_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_11_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_7_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_7_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_7_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_9_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_9_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_9_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_2_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_4::kUnscaledSize as i32 * if OperandTypeInfoTraits_4::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_2_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_4::kUnscaledSize as i32 * if OperandTypeInfoTraits_4::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_2_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_4::kUnscaledSize as i32 * if OperandTypeInfoTraits_4::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_1_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_1_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_1_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_14_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_14_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_14_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_3_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_3_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_3_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_5_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_5_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_5_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_3::kUnscaledSize as i32 * if OperandTypeInfoTraits_3::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_0_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_0::kUnscaledSize as i32 * if OperandTypeInfoTraits_0::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_0_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_0::kUnscaledSize as i32 * if OperandTypeInfoTraits_0::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_0_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_0::kUnscaledSize as i32 * if OperandTypeInfoTraits_0::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_15_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_15_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_15_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_13_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_13_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_13_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_22_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_22_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_22_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_16_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_16_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_16_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_18_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_18_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_18_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_19_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_19_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_19_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_20_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_20_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_20_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_21_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_21_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_21_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_17_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_17_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_17_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_1::kUnscaledSize as i32 * if OperandTypeInfoTraits_1::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_4_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_4::kUnscaledSize as i32 * if OperandTypeInfoTraits_4::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_4_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_4::kUnscaledSize as i32 * if OperandTypeInfoTraits_4::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_4_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_4::kUnscaledSize as i32 * if OperandTypeInfoTraits_4::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_12_2 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 2 } else { 1 };
}

impl OperandScaler_12_4 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 4 } else { 1 };
}

impl OperandScaler_12_1 {
    pub const kSize: i32 =
        OperandTypeInfoTraits_2::kUnscaledSize as i32 * if OperandTypeInfoTraits_2::kIsScalable { 1 } else { 1 };
}

impl OperandScaler_6_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_6_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_6_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_8_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_8_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_8_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_10_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_10_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_10_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_11_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_11_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_11_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_7_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_7_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_7_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_9_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_9_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_9_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_2_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_2_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_2_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_1_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_1_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_1_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_14_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_14_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_14_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_3_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_3_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_3_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_5_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_5_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_5_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_0_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_0_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_0_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_15_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_15_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_15_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_13_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_13_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_13_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_22_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_22_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_22_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_16_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_16_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_16_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_18_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_18_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_18_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_19_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_19_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_19_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_20_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_20_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_20_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_21_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_21_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_21_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_17_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_17_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_17_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_4_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_4_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_4_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_12_2 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_12_4 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

impl OperandScaler_12_1 {
    pub const kOperandSize: OperandSize = Self::kSize as OperandSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_4_4_16_13_20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_4_12_14_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_0_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_0_8_15_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_0_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_0_11 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_0_15_8_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_0_15_15_20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_0_15_18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_0_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_0_22 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_0_12_15_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_0_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_1_8_12_14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_1_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_1_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_1_14_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_1_15_10_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_1_15_15_1_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_1_15_16_13_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_1_18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_1_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_5_8_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_5_15_8_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_5_15_10_12_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_5_15_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_5_15_15_1_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_5_19_13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_5_21_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_8_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_14_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_15_8_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_15_9_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_15_15_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_15_15_15_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_15_15_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_15_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_15_16_13_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_4_15_15_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3_4_15_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_8_10_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_8_9_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_8_9_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_8_9_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_8_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_8_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_14_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_3_16_13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_5_16_13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_15_8_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_15_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_15_10_12_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_15_10_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_15_9_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_15_1_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_15_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_15_15_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_15_15_15_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_15_15_17_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_15_16_13_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_15_19_13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2_4_16_13 {
    pub _empty: u8,
}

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

pub static BytecodeTraits_1_14_12_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([14, 12]);

pub static BytecodeTraits_1_15_10_12_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 10, 12]);

pub static BytecodeTraits_1_15_15_1_9_kOperandTypes: rt::Const<[OperandType; 4]> = rt::Const::new([15, 15, 1, 9]);

pub static BytecodeTraits_1_15_16_13_12_kOperandTypes: rt::Const<[OperandType; 4]> = rt::Const::new([15, 16, 13, 12]);

pub static BytecodeTraits_1_18_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([18]);

pub static BytecodeTraits_1_12_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([12]);

pub static BytecodeTraits_5_8_9_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([8, 9]);

pub static BytecodeTraits_5_15_8_9_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 8, 9]);

pub static BytecodeTraits_5_15_10_12_15_9_kOperandTypes: rt::Const<[OperandType; 5]> =
    rt::Const::new([15, 10, 12, 15, 9]);

pub static BytecodeTraits_5_15_15_9_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 15, 9]);

pub static BytecodeTraits_5_15_15_1_9_kOperandTypes: rt::Const<[OperandType; 4]> = rt::Const::new([15, 15, 1, 9]);

pub static BytecodeTraits_5_19_13_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([19, 13]);

pub static BytecodeTraits_5_21_9_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([21, 9]);

pub static BytecodeTraits_3_8_1_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([8, 1]);

pub static BytecodeTraits_3_7_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([7]);

pub static BytecodeTraits_3_9_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([9]);

pub static BytecodeTraits_3_1_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([1]);

pub static BytecodeTraits_3_14_7_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([14, 7]);

pub static BytecodeTraits_3_15_8_9_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 8, 9]);

pub static BytecodeTraits_3_15_7_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([15, 7]);

pub static BytecodeTraits_3_15_9_1_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 9, 1]);

pub static BytecodeTraits_3_15_9_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([15, 9]);

pub static BytecodeTraits_3_15_15_15_9_kOperandTypes: rt::Const<[OperandType; 4]> = rt::Const::new([15, 15, 15, 9]);

pub static BytecodeTraits_3_15_15_15_15_kOperandTypes: rt::Const<[OperandType; 4]> = rt::Const::new([15, 15, 15, 15]);

pub static BytecodeTraits_3_15_15_15_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 15, 15]);

pub static BytecodeTraits_3_15_15_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([15, 15]);

pub static BytecodeTraits_3_15_16_13_9_kOperandTypes: rt::Const<[OperandType; 4]> = rt::Const::new([15, 16, 13, 9]);

pub static BytecodeTraits_3_15_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([15]);

pub static BytecodeTraits_3_4_15_15_15_kOperandTypes: rt::Const<[OperandType; 4]> = rt::Const::new([4, 15, 15, 15]);

pub static BytecodeTraits_3_4_15_15_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([4, 15, 15]);

pub static BytecodeTraits_2_8_10_12_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([8, 10, 12]);

pub static BytecodeTraits_2_8_9_2_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([8, 9, 2]);

pub static BytecodeTraits_2_8_9_1_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([8, 9, 1]);

pub static BytecodeTraits_2_8_9_12_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([8, 9, 12]);

pub static BytecodeTraits_2_8_9_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([8, 9]);

pub static BytecodeTraits_2_8_12_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([8, 12]);

pub static BytecodeTraits_2_8_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([8]);

pub static BytecodeTraits_2_10_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([10]);

pub static BytecodeTraits_2_9_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([9]);

pub static BytecodeTraits_2_14_12_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([14, 12]);

pub static BytecodeTraits_2_14_kOperandTypes: rt::Const<[OperandType; 1]> = rt::Const::new([14]);

pub static BytecodeTraits_2_3_16_13_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([3, 16, 13]);

pub static BytecodeTraits_2_5_16_13_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([5, 16, 13]);

pub static BytecodeTraits_2_15_8_9_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 8, 9]);

pub static BytecodeTraits_2_15_8_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([15, 8]);

pub static BytecodeTraits_2_15_10_12_15_9_kOperandTypes: rt::Const<[OperandType; 5]> =
    rt::Const::new([15, 10, 12, 15, 9]);

pub static BytecodeTraits_2_15_10_12_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 10, 12]);

pub static BytecodeTraits_2_15_9_9_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 9, 9]);

pub static BytecodeTraits_2_15_9_kOperandTypes: rt::Const<[OperandType; 2]> = rt::Const::new([15, 9]);

pub static BytecodeTraits_2_15_1_9_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 1, 9]);

pub static BytecodeTraits_2_15_15_9_kOperandTypes: rt::Const<[OperandType; 3]> = rt::Const::new([15, 15, 9]);

pub static BytecodeTraits_2_15_15_15_9_kOperandTypes: rt::Const<[OperandType; 4]> = rt::Const::new([15, 15, 15, 9]);

pub static BytecodeTraits_2_15_15_15_15_9_kOperandTypes: rt::Const<[OperandType; 5]> =
    rt::Const::new([15, 15, 15, 15, 9]);

pub static BytecodeTraits_2_15_15_17_9_kOperandTypes: rt::Const<[OperandType; 4]> = rt::Const::new([15, 15, 17, 9]);

pub static BytecodeTraits_2_15_16_13_9_kOperandTypes: rt::Const<[OperandType; 4]> = rt::Const::new([15, 16, 13, 9]);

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

pub static BytecodeTraits_1_14_12_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_14::kOperandTypeInfo, OperandTraits_12::kOperandTypeInfo]);

pub static BytecodeTraits_1_15_10_12_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_10::kOperandTypeInfo,
    OperandTraits_12::kOperandTypeInfo,
]);

pub static BytecodeTraits_1_15_15_1_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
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

pub static BytecodeTraits_5_8_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_8::kOperandTypeInfo, OperandTraits_9::kOperandTypeInfo]);

pub static BytecodeTraits_5_15_8_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_8::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_5_15_10_12_15_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 5]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_10::kOperandTypeInfo,
    OperandTraits_12::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_5_15_15_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_5_15_15_1_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_1::kOperandTypeInfo,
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

pub static BytecodeTraits_3_15_8_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_8::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_3_15_7_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_15::kOperandTypeInfo, OperandTraits_7::kOperandTypeInfo]);

pub static BytecodeTraits_3_15_9_1_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
    OperandTraits_1::kOperandTypeInfo,
]);

pub static BytecodeTraits_3_15_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_15::kOperandTypeInfo, OperandTraits_9::kOperandTypeInfo]);

pub static BytecodeTraits_3_15_15_15_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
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

pub static BytecodeTraits_3_15_16_13_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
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

pub static BytecodeTraits_2_8_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_8::kOperandTypeInfo, OperandTraits_9::kOperandTypeInfo]);

pub static BytecodeTraits_2_8_12_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_8::kOperandTypeInfo, OperandTraits_12::kOperandTypeInfo]);

pub static BytecodeTraits_2_8_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_8::kOperandTypeInfo]);

pub static BytecodeTraits_2_10_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_10::kOperandTypeInfo]);

pub static BytecodeTraits_2_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 1]> =
    rt::Const::new([OperandTraits_9::kOperandTypeInfo]);

pub static BytecodeTraits_2_14_12_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_14::kOperandTypeInfo, OperandTraits_12::kOperandTypeInfo]);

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

pub static BytecodeTraits_2_15_8_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_8::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_15_8_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_15::kOperandTypeInfo, OperandTraits_8::kOperandTypeInfo]);

pub static BytecodeTraits_2_15_10_12_15_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 5]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_10::kOperandTypeInfo,
    OperandTraits_12::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_15_10_12_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_10::kOperandTypeInfo,
    OperandTraits_12::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_15_9_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_15_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 2]> =
    rt::Const::new([OperandTraits_15::kOperandTypeInfo, OperandTraits_9::kOperandTypeInfo]);

pub static BytecodeTraits_2_15_1_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_1::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_15_15_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 3]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_9::kOperandTypeInfo,
]);

pub static BytecodeTraits_2_15_15_15_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_15::kOperandTypeInfo,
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

pub static BytecodeTraits_2_15_16_13_9_kOperandTypeInfos: rt::Const<[OperandTypeInfo; 4]> = rt::Const::new([
    OperandTraits_15::kOperandTypeInfo,
    OperandTraits_16::kOperandTypeInfo,
    OperandTraits_13::kOperandTypeInfo,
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
    OperandScaler_4_1::kOperandSize,
    OperandScaler_16_1::kOperandSize,
    OperandScaler_13_1::kOperandSize,
    OperandScaler_20_1::kOperandSize,
]);

pub static BytecodeTraits_4_12_14_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_12_1::kOperandSize,
    OperandScaler_14_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_0_6_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_6_1::kOperandSize]);

pub static BytecodeTraits_0_8_15_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_8_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
]);

pub static BytecodeTraits_0_8_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_8_1::kOperandSize]);

pub static BytecodeTraits_0_11_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_11_1::kOperandSize]);

pub static BytecodeTraits_0_15_8_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_8_1::kOperandSize,
    OperandScaler_12_1::kOperandSize,
]);

pub static BytecodeTraits_0_15_15_20_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_20_1::kOperandSize,
]);

pub static BytecodeTraits_0_15_18_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_1::kOperandSize, OperandScaler_18_1::kOperandSize]);

pub static BytecodeTraits_0_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_15_1::kOperandSize]);

pub static BytecodeTraits_0_22_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_22_1::kOperandSize]);

pub static BytecodeTraits_0_12_15_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_12_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
]);

pub static BytecodeTraits_0_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_12_1::kOperandSize]);

pub static BytecodeTraits_1_8_12_14_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_8_1::kOperandSize,
    OperandScaler_12_1::kOperandSize,
    OperandScaler_14_1::kOperandSize,
]);

pub static BytecodeTraits_1_8_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_8_1::kOperandSize]);

pub static BytecodeTraits_1_10_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_10_1::kOperandSize]);

pub static BytecodeTraits_1_14_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_14_1::kOperandSize, OperandScaler_12_1::kOperandSize]);

pub static BytecodeTraits_1_15_10_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_10_1::kOperandSize,
    OperandScaler_12_1::kOperandSize,
]);

pub static BytecodeTraits_1_15_15_1_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_1_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_1_15_16_13_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_16_1::kOperandSize,
    OperandScaler_13_1::kOperandSize,
    OperandScaler_12_1::kOperandSize,
]);

pub static BytecodeTraits_1_18_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_18_1::kOperandSize]);

pub static BytecodeTraits_1_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_12_1::kOperandSize]);

pub static BytecodeTraits_5_8_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_8_1::kOperandSize, OperandScaler_9_1::kOperandSize]);

pub static BytecodeTraits_5_15_8_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_8_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_5_15_10_12_15_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 5]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_10_1::kOperandSize,
    OperandScaler_12_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_5_15_15_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_5_15_15_1_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_1_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_5_19_13_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_19_1::kOperandSize, OperandScaler_13_1::kOperandSize]);

pub static BytecodeTraits_5_21_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_21_1::kOperandSize, OperandScaler_9_1::kOperandSize]);

pub static BytecodeTraits_3_8_1_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_8_1::kOperandSize, OperandScaler_1_1::kOperandSize]);

pub static BytecodeTraits_3_7_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_7_1::kOperandSize]);

pub static BytecodeTraits_3_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_9_1::kOperandSize]);

pub static BytecodeTraits_3_1_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_1_1::kOperandSize]);

pub static BytecodeTraits_3_14_7_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_14_1::kOperandSize, OperandScaler_7_1::kOperandSize]);

pub static BytecodeTraits_3_15_8_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_8_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_3_15_7_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_1::kOperandSize, OperandScaler_7_1::kOperandSize]);

pub static BytecodeTraits_3_15_9_1_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
    OperandScaler_1_1::kOperandSize,
]);

pub static BytecodeTraits_3_15_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_1::kOperandSize, OperandScaler_9_1::kOperandSize]);

pub static BytecodeTraits_3_15_15_15_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_3_15_15_15_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
]);

pub static BytecodeTraits_3_15_15_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
]);

pub static BytecodeTraits_3_15_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_1::kOperandSize, OperandScaler_15_1::kOperandSize]);

pub static BytecodeTraits_3_15_16_13_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_16_1::kOperandSize,
    OperandScaler_13_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_3_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_15_1::kOperandSize]);

pub static BytecodeTraits_3_4_15_15_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_4_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
]);

pub static BytecodeTraits_3_4_15_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_4_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
]);

pub static BytecodeTraits_2_8_10_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_8_1::kOperandSize,
    OperandScaler_10_1::kOperandSize,
    OperandScaler_12_1::kOperandSize,
]);

pub static BytecodeTraits_2_8_9_2_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OperandScaler_8_1::kOperandSize, OperandScaler_9_1::kOperandSize, OperandScaler_2_1::kOperandSize]);

pub static BytecodeTraits_2_8_9_1_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OperandScaler_8_1::kOperandSize, OperandScaler_9_1::kOperandSize, OperandScaler_1_1::kOperandSize]);

pub static BytecodeTraits_2_8_9_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_8_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
    OperandScaler_12_1::kOperandSize,
]);

pub static BytecodeTraits_2_8_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_8_1::kOperandSize, OperandScaler_9_1::kOperandSize]);

pub static BytecodeTraits_2_8_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_8_1::kOperandSize, OperandScaler_12_1::kOperandSize]);

pub static BytecodeTraits_2_8_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_8_1::kOperandSize]);

pub static BytecodeTraits_2_10_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_10_1::kOperandSize]);

pub static BytecodeTraits_2_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_9_1::kOperandSize]);

pub static BytecodeTraits_2_14_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_14_1::kOperandSize, OperandScaler_12_1::kOperandSize]);

pub static BytecodeTraits_2_14_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_14_1::kOperandSize]);

pub static BytecodeTraits_2_3_16_13_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_3_1::kOperandSize,
    OperandScaler_16_1::kOperandSize,
    OperandScaler_13_1::kOperandSize,
]);

pub static BytecodeTraits_2_5_16_13_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_5_1::kOperandSize,
    OperandScaler_16_1::kOperandSize,
    OperandScaler_13_1::kOperandSize,
]);

pub static BytecodeTraits_2_15_8_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_8_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_2_15_8_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_1::kOperandSize, OperandScaler_8_1::kOperandSize]);

pub static BytecodeTraits_2_15_10_12_15_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 5]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_10_1::kOperandSize,
    OperandScaler_12_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_2_15_10_12_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_10_1::kOperandSize,
    OperandScaler_12_1::kOperandSize,
]);

pub static BytecodeTraits_2_15_9_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_2_15_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_1::kOperandSize, OperandScaler_9_1::kOperandSize]);

pub static BytecodeTraits_2_15_1_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_1_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_2_15_15_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_2_15_15_15_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_2_15_15_15_15_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 5]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_2_15_15_17_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_15_1::kOperandSize,
    OperandScaler_17_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_2_15_16_13_9_kSingleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_16_1::kOperandSize,
    OperandScaler_13_1::kOperandSize,
    OperandScaler_9_1::kOperandSize,
]);

pub static BytecodeTraits_2_15_19_13_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_1::kOperandSize,
    OperandScaler_19_1::kOperandSize,
    OperandScaler_13_1::kOperandSize,
]);

pub static BytecodeTraits_2_15_kSingleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_15_1::kOperandSize]);

pub static BytecodeTraits_2_4_16_13_kSingleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_4_1::kOperandSize,
    OperandScaler_16_1::kOperandSize,
    OperandScaler_13_1::kOperandSize,
]);

pub static BytecodeTraits_4_4_16_13_20_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_4_2::kOperandSize,
    OperandScaler_16_2::kOperandSize,
    OperandScaler_13_2::kOperandSize,
    OperandScaler_20_2::kOperandSize,
]);

pub static BytecodeTraits_4_12_14_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_12_2::kOperandSize,
    OperandScaler_14_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_0_6_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_6_2::kOperandSize]);

pub static BytecodeTraits_0_8_15_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_8_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
]);

pub static BytecodeTraits_0_8_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_8_2::kOperandSize]);

pub static BytecodeTraits_0_11_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_11_2::kOperandSize]);

pub static BytecodeTraits_0_15_8_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_8_2::kOperandSize,
    OperandScaler_12_2::kOperandSize,
]);

pub static BytecodeTraits_0_15_15_20_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_20_2::kOperandSize,
]);

pub static BytecodeTraits_0_15_18_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_2::kOperandSize, OperandScaler_18_2::kOperandSize]);

pub static BytecodeTraits_0_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_15_2::kOperandSize]);

pub static BytecodeTraits_0_22_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_22_2::kOperandSize]);

pub static BytecodeTraits_0_12_15_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_12_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
]);

pub static BytecodeTraits_0_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_12_2::kOperandSize]);

pub static BytecodeTraits_1_8_12_14_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_8_2::kOperandSize,
    OperandScaler_12_2::kOperandSize,
    OperandScaler_14_2::kOperandSize,
]);

pub static BytecodeTraits_1_8_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_8_2::kOperandSize]);

pub static BytecodeTraits_1_10_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_10_2::kOperandSize]);

pub static BytecodeTraits_1_14_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_14_2::kOperandSize, OperandScaler_12_2::kOperandSize]);

pub static BytecodeTraits_1_15_10_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_10_2::kOperandSize,
    OperandScaler_12_2::kOperandSize,
]);

pub static BytecodeTraits_1_15_15_1_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_1_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_1_15_16_13_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_16_2::kOperandSize,
    OperandScaler_13_2::kOperandSize,
    OperandScaler_12_2::kOperandSize,
]);

pub static BytecodeTraits_1_18_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_18_2::kOperandSize]);

pub static BytecodeTraits_1_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_12_2::kOperandSize]);

pub static BytecodeTraits_5_8_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_8_2::kOperandSize, OperandScaler_9_2::kOperandSize]);

pub static BytecodeTraits_5_15_8_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_8_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_5_15_10_12_15_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 5]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_10_2::kOperandSize,
    OperandScaler_12_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_5_15_15_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_5_15_15_1_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_1_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_5_19_13_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_19_2::kOperandSize, OperandScaler_13_2::kOperandSize]);

pub static BytecodeTraits_5_21_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_21_2::kOperandSize, OperandScaler_9_2::kOperandSize]);

pub static BytecodeTraits_3_8_1_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_8_2::kOperandSize, OperandScaler_1_2::kOperandSize]);

pub static BytecodeTraits_3_7_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_7_2::kOperandSize]);

pub static BytecodeTraits_3_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_9_2::kOperandSize]);

pub static BytecodeTraits_3_1_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_1_2::kOperandSize]);

pub static BytecodeTraits_3_14_7_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_14_2::kOperandSize, OperandScaler_7_2::kOperandSize]);

pub static BytecodeTraits_3_15_8_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_8_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_3_15_7_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_2::kOperandSize, OperandScaler_7_2::kOperandSize]);

pub static BytecodeTraits_3_15_9_1_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
    OperandScaler_1_2::kOperandSize,
]);

pub static BytecodeTraits_3_15_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_2::kOperandSize, OperandScaler_9_2::kOperandSize]);

pub static BytecodeTraits_3_15_15_15_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_3_15_15_15_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
]);

pub static BytecodeTraits_3_15_15_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
]);

pub static BytecodeTraits_3_15_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_2::kOperandSize, OperandScaler_15_2::kOperandSize]);

pub static BytecodeTraits_3_15_16_13_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_16_2::kOperandSize,
    OperandScaler_13_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_3_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_15_2::kOperandSize]);

pub static BytecodeTraits_3_4_15_15_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_4_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
]);

pub static BytecodeTraits_3_4_15_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_4_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
]);

pub static BytecodeTraits_2_8_10_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_8_2::kOperandSize,
    OperandScaler_10_2::kOperandSize,
    OperandScaler_12_2::kOperandSize,
]);

pub static BytecodeTraits_2_8_9_2_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OperandScaler_8_2::kOperandSize, OperandScaler_9_2::kOperandSize, OperandScaler_2_2::kOperandSize]);

pub static BytecodeTraits_2_8_9_1_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OperandScaler_8_2::kOperandSize, OperandScaler_9_2::kOperandSize, OperandScaler_1_2::kOperandSize]);

pub static BytecodeTraits_2_8_9_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_8_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
    OperandScaler_12_2::kOperandSize,
]);

pub static BytecodeTraits_2_8_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_8_2::kOperandSize, OperandScaler_9_2::kOperandSize]);

pub static BytecodeTraits_2_8_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_8_2::kOperandSize, OperandScaler_12_2::kOperandSize]);

pub static BytecodeTraits_2_8_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_8_2::kOperandSize]);

pub static BytecodeTraits_2_10_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_10_2::kOperandSize]);

pub static BytecodeTraits_2_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_9_2::kOperandSize]);

pub static BytecodeTraits_2_14_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_14_2::kOperandSize, OperandScaler_12_2::kOperandSize]);

pub static BytecodeTraits_2_14_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_14_2::kOperandSize]);

pub static BytecodeTraits_2_3_16_13_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_3_2::kOperandSize,
    OperandScaler_16_2::kOperandSize,
    OperandScaler_13_2::kOperandSize,
]);

pub static BytecodeTraits_2_5_16_13_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_5_2::kOperandSize,
    OperandScaler_16_2::kOperandSize,
    OperandScaler_13_2::kOperandSize,
]);

pub static BytecodeTraits_2_15_8_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_8_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_2_15_8_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_2::kOperandSize, OperandScaler_8_2::kOperandSize]);

pub static BytecodeTraits_2_15_10_12_15_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 5]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_10_2::kOperandSize,
    OperandScaler_12_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_2_15_10_12_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_10_2::kOperandSize,
    OperandScaler_12_2::kOperandSize,
]);

pub static BytecodeTraits_2_15_9_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_2_15_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_2::kOperandSize, OperandScaler_9_2::kOperandSize]);

pub static BytecodeTraits_2_15_1_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_1_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_2_15_15_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_2_15_15_15_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_2_15_15_15_15_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 5]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_2_15_15_17_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_15_2::kOperandSize,
    OperandScaler_17_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_2_15_16_13_9_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_16_2::kOperandSize,
    OperandScaler_13_2::kOperandSize,
    OperandScaler_9_2::kOperandSize,
]);

pub static BytecodeTraits_2_15_19_13_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_2::kOperandSize,
    OperandScaler_19_2::kOperandSize,
    OperandScaler_13_2::kOperandSize,
]);

pub static BytecodeTraits_2_15_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_15_2::kOperandSize]);

pub static BytecodeTraits_2_4_16_13_kDoubleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_4_2::kOperandSize,
    OperandScaler_16_2::kOperandSize,
    OperandScaler_13_2::kOperandSize,
]);

pub static BytecodeTraits_4_4_16_13_20_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_4_4::kOperandSize,
    OperandScaler_16_4::kOperandSize,
    OperandScaler_13_4::kOperandSize,
    OperandScaler_20_4::kOperandSize,
]);

pub static BytecodeTraits_4_12_14_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_12_4::kOperandSize,
    OperandScaler_14_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_0_6_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_6_4::kOperandSize]);

pub static BytecodeTraits_0_8_15_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_8_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
]);

pub static BytecodeTraits_0_8_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_8_4::kOperandSize]);

pub static BytecodeTraits_0_11_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_11_4::kOperandSize]);

pub static BytecodeTraits_0_15_8_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_8_4::kOperandSize,
    OperandScaler_12_4::kOperandSize,
]);

pub static BytecodeTraits_0_15_15_20_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_20_4::kOperandSize,
]);

pub static BytecodeTraits_0_15_18_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_4::kOperandSize, OperandScaler_18_4::kOperandSize]);

pub static BytecodeTraits_0_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_15_4::kOperandSize]);

pub static BytecodeTraits_0_22_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_22_4::kOperandSize]);

pub static BytecodeTraits_0_12_15_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_12_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
]);

pub static BytecodeTraits_0_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_12_4::kOperandSize]);

pub static BytecodeTraits_1_8_12_14_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_8_4::kOperandSize,
    OperandScaler_12_4::kOperandSize,
    OperandScaler_14_4::kOperandSize,
]);

pub static BytecodeTraits_1_8_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_8_4::kOperandSize]);

pub static BytecodeTraits_1_10_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_10_4::kOperandSize]);

pub static BytecodeTraits_1_14_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_14_4::kOperandSize, OperandScaler_12_4::kOperandSize]);

pub static BytecodeTraits_1_15_10_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_10_4::kOperandSize,
    OperandScaler_12_4::kOperandSize,
]);

pub static BytecodeTraits_1_15_15_1_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_1_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_1_15_16_13_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_16_4::kOperandSize,
    OperandScaler_13_4::kOperandSize,
    OperandScaler_12_4::kOperandSize,
]);

pub static BytecodeTraits_1_18_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_18_4::kOperandSize]);

pub static BytecodeTraits_1_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_12_4::kOperandSize]);

pub static BytecodeTraits_5_8_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_8_4::kOperandSize, OperandScaler_9_4::kOperandSize]);

pub static BytecodeTraits_5_15_8_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_8_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_5_15_10_12_15_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 5]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_10_4::kOperandSize,
    OperandScaler_12_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_5_15_15_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_5_15_15_1_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_1_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_5_19_13_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_19_4::kOperandSize, OperandScaler_13_4::kOperandSize]);

pub static BytecodeTraits_5_21_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_21_4::kOperandSize, OperandScaler_9_4::kOperandSize]);

pub static BytecodeTraits_3_8_1_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_8_4::kOperandSize, OperandScaler_1_4::kOperandSize]);

pub static BytecodeTraits_3_7_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_7_4::kOperandSize]);

pub static BytecodeTraits_3_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_9_4::kOperandSize]);

pub static BytecodeTraits_3_1_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_1_4::kOperandSize]);

pub static BytecodeTraits_3_14_7_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_14_4::kOperandSize, OperandScaler_7_4::kOperandSize]);

pub static BytecodeTraits_3_15_8_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_8_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_4::kOperandSize, OperandScaler_7_4::kOperandSize]);

pub static BytecodeTraits_3_15_9_1_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
    OperandScaler_1_4::kOperandSize,
]);

pub static BytecodeTraits_3_15_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_4::kOperandSize, OperandScaler_9_4::kOperandSize]);

pub static BytecodeTraits_3_15_15_15_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_3_15_15_15_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
]);

pub static BytecodeTraits_3_15_15_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
]);

pub static BytecodeTraits_3_15_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_4::kOperandSize, OperandScaler_15_4::kOperandSize]);

pub static BytecodeTraits_3_15_16_13_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_16_4::kOperandSize,
    OperandScaler_13_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_3_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_15_4::kOperandSize]);

pub static BytecodeTraits_3_4_15_15_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_4_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
]);

pub static BytecodeTraits_3_4_15_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_4_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
]);

pub static BytecodeTraits_2_8_10_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_8_4::kOperandSize,
    OperandScaler_10_4::kOperandSize,
    OperandScaler_12_4::kOperandSize,
]);

pub static BytecodeTraits_2_8_9_2_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OperandScaler_8_4::kOperandSize, OperandScaler_9_4::kOperandSize, OperandScaler_2_4::kOperandSize]);

pub static BytecodeTraits_2_8_9_1_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> =
    rt::Const::new([OperandScaler_8_4::kOperandSize, OperandScaler_9_4::kOperandSize, OperandScaler_1_4::kOperandSize]);

pub static BytecodeTraits_2_8_9_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_8_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
    OperandScaler_12_4::kOperandSize,
]);

pub static BytecodeTraits_2_8_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_8_4::kOperandSize, OperandScaler_9_4::kOperandSize]);

pub static BytecodeTraits_2_8_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_8_4::kOperandSize, OperandScaler_12_4::kOperandSize]);

pub static BytecodeTraits_2_8_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_8_4::kOperandSize]);

pub static BytecodeTraits_2_10_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_10_4::kOperandSize]);

pub static BytecodeTraits_2_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_9_4::kOperandSize]);

pub static BytecodeTraits_2_14_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_14_4::kOperandSize, OperandScaler_12_4::kOperandSize]);

pub static BytecodeTraits_2_14_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_14_4::kOperandSize]);

pub static BytecodeTraits_2_3_16_13_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_3_4::kOperandSize,
    OperandScaler_16_4::kOperandSize,
    OperandScaler_13_4::kOperandSize,
]);

pub static BytecodeTraits_2_5_16_13_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_5_4::kOperandSize,
    OperandScaler_16_4::kOperandSize,
    OperandScaler_13_4::kOperandSize,
]);

pub static BytecodeTraits_2_15_8_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_8_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_2_15_8_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_4::kOperandSize, OperandScaler_8_4::kOperandSize]);

pub static BytecodeTraits_2_15_10_12_15_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 5]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_10_4::kOperandSize,
    OperandScaler_12_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_2_15_10_12_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_10_4::kOperandSize,
    OperandScaler_12_4::kOperandSize,
]);

pub static BytecodeTraits_2_15_9_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_2_15_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 2]> =
    rt::Const::new([OperandScaler_15_4::kOperandSize, OperandScaler_9_4::kOperandSize]);

pub static BytecodeTraits_2_15_1_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_1_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_2_15_15_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_2_15_15_15_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_2_15_15_15_15_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 5]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_2_15_15_17_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_15_4::kOperandSize,
    OperandScaler_17_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_2_15_16_13_9_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 4]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_16_4::kOperandSize,
    OperandScaler_13_4::kOperandSize,
    OperandScaler_9_4::kOperandSize,
]);

pub static BytecodeTraits_2_15_19_13_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_15_4::kOperandSize,
    OperandScaler_19_4::kOperandSize,
    OperandScaler_13_4::kOperandSize,
]);

pub static BytecodeTraits_2_15_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 1]> =
    rt::Const::new([OperandScaler_15_4::kOperandSize]);

pub static BytecodeTraits_2_4_16_13_kQuadrupleScaleOperandSizes: rt::Const<[OperandSize; 3]> = rt::Const::new([
    OperandScaler_4_4::kOperandSize,
    OperandScaler_16_4::kOperandSize,
    OperandScaler_13_4::kOperandSize,
]);

pub static BytecodeTraits_4_4_16_13_20_kSingleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 3, 4, 5, 0] });

pub static BytecodeTraits_4_12_14_9_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_0_6_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_0_8_15_15_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_0_8_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_0_11_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_0_15_8_12_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_0_15_15_20_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_0_15_18_kSingleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 0] });

pub static BytecodeTraits_0_15_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_0_22_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_0_12_15_15_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_0_12_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_1_8_12_14_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_1_8_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_1_10_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_1_14_12_kSingleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 0] });

pub static BytecodeTraits_1_15_10_12_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_1_15_15_1_9_kSingleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 2, 3, 4, 0] });

pub static BytecodeTraits_1_15_16_13_12_kSingleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 2, 3, 4, 0] });

pub static BytecodeTraits_1_18_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_1_12_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_5_8_9_kSingleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 0] });

pub static BytecodeTraits_5_15_8_9_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_5_15_10_12_15_9_kSingleScaleOperandOffsets: rt::Const<array_i32_6> =
    rt::Const::new(array_i32_6 { __elems_: [1, 2, 3, 4, 5, 0] });

pub static BytecodeTraits_5_15_15_9_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_5_15_15_1_9_kSingleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 2, 3, 4, 0] });

pub static BytecodeTraits_5_19_13_kSingleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 0] });

pub static BytecodeTraits_5_21_9_kSingleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 0] });

pub static BytecodeTraits_3_8_1_kSingleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 0] });

pub static BytecodeTraits_3_7_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_3_9_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_3_1_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_3_14_7_kSingleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 0] });

pub static BytecodeTraits_3_15_8_9_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_3_15_7_kSingleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 0] });

pub static BytecodeTraits_3_15_9_1_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_3_15_9_kSingleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 0] });

pub static BytecodeTraits_3_15_15_15_9_kSingleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 2, 3, 4, 0] });

pub static BytecodeTraits_3_15_15_15_15_kSingleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 2, 3, 4, 0] });

pub static BytecodeTraits_3_15_15_15_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_3_15_15_kSingleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 0] });

pub static BytecodeTraits_3_15_16_13_9_kSingleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 2, 3, 4, 0] });

pub static BytecodeTraits_3_15_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_3_4_15_15_15_kSingleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 3, 4, 5, 0] });

pub static BytecodeTraits_3_4_15_15_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 4, 0] });

pub static BytecodeTraits_2_8_10_12_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_2_8_9_2_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_2_8_9_1_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_2_8_9_12_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_2_8_9_kSingleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 0] });

pub static BytecodeTraits_2_8_12_kSingleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 0] });

pub static BytecodeTraits_2_8_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_2_10_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_2_9_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_2_14_12_kSingleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 0] });

pub static BytecodeTraits_2_14_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_2_3_16_13_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_2_5_16_13_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_2_15_8_9_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_2_15_8_kSingleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 0] });

pub static BytecodeTraits_2_15_10_12_15_9_kSingleScaleOperandOffsets: rt::Const<array_i32_6> =
    rt::Const::new(array_i32_6 { __elems_: [1, 2, 3, 4, 5, 0] });

pub static BytecodeTraits_2_15_10_12_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_2_15_9_9_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_2_15_9_kSingleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 0] });

pub static BytecodeTraits_2_15_1_9_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_2_15_15_9_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_2_15_15_15_9_kSingleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 2, 3, 4, 0] });

pub static BytecodeTraits_2_15_15_15_15_9_kSingleScaleOperandOffsets: rt::Const<array_i32_6> =
    rt::Const::new(array_i32_6 { __elems_: [1, 2, 3, 4, 5, 0] });

pub static BytecodeTraits_2_15_15_17_9_kSingleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 2, 3, 4, 0] });

pub static BytecodeTraits_2_15_16_13_9_kSingleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 2, 3, 4, 0] });

pub static BytecodeTraits_2_15_19_13_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 3, 0] });

pub static BytecodeTraits_2_15_kSingleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_2_4_16_13_kSingleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 4, 0] });

pub static BytecodeTraits_4_4_16_13_20_kDoubleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 3, 5, 7, 0] });

pub static BytecodeTraits_4_12_14_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_0_6_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_0_8_15_15_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_0_8_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_0_11_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_0_15_8_12_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_0_15_15_20_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_0_15_18_kDoubleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 3, 0] });

pub static BytecodeTraits_0_15_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_0_22_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_0_12_15_15_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_0_12_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_1_8_12_14_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_1_8_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_1_10_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_1_14_12_kDoubleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 3, 0] });

pub static BytecodeTraits_1_15_10_12_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_1_15_15_1_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 3, 5, 6, 0] });

pub static BytecodeTraits_1_15_16_13_12_kDoubleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 3, 5, 7, 0] });

pub static BytecodeTraits_1_18_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_1_12_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_5_8_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 3, 0] });

pub static BytecodeTraits_5_15_8_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_5_15_10_12_15_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_6> =
    rt::Const::new(array_i32_6 { __elems_: [1, 3, 5, 7, 9, 0] });

pub static BytecodeTraits_5_15_15_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_5_15_15_1_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 3, 5, 6, 0] });

pub static BytecodeTraits_5_19_13_kDoubleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 3, 0] });

pub static BytecodeTraits_5_21_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 3, 0] });

pub static BytecodeTraits_3_8_1_kDoubleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 3, 0] });

pub static BytecodeTraits_3_7_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_3_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_3_1_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_3_14_7_kDoubleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 3, 0] });

pub static BytecodeTraits_3_15_8_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_3_15_7_kDoubleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 3, 0] });

pub static BytecodeTraits_3_15_9_1_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_3_15_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 3, 0] });

pub static BytecodeTraits_3_15_15_15_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 3, 5, 7, 0] });

pub static BytecodeTraits_3_15_15_15_15_kDoubleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 3, 5, 7, 0] });

pub static BytecodeTraits_3_15_15_15_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_3_15_15_kDoubleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 3, 0] });

pub static BytecodeTraits_3_15_16_13_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 3, 5, 7, 0] });

pub static BytecodeTraits_3_15_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_3_4_15_15_15_kDoubleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 3, 5, 7, 0] });

pub static BytecodeTraits_3_4_15_15_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_2_8_10_12_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_2_8_9_2_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_2_8_9_1_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_2_8_9_12_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_2_8_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 3, 0] });

pub static BytecodeTraits_2_8_12_kDoubleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 3, 0] });

pub static BytecodeTraits_2_8_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_2_10_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_2_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_2_14_12_kDoubleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 3, 0] });

pub static BytecodeTraits_2_14_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_2_3_16_13_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 4, 0] });

pub static BytecodeTraits_2_5_16_13_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 4, 0] });

pub static BytecodeTraits_2_15_8_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_2_15_8_kDoubleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 3, 0] });

pub static BytecodeTraits_2_15_10_12_15_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_6> =
    rt::Const::new(array_i32_6 { __elems_: [1, 3, 5, 7, 9, 0] });

pub static BytecodeTraits_2_15_10_12_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_2_15_9_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_2_15_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 3, 0] });

pub static BytecodeTraits_2_15_1_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 4, 0] });

pub static BytecodeTraits_2_15_15_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_2_15_15_15_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 3, 5, 7, 0] });

pub static BytecodeTraits_2_15_15_15_15_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_6> =
    rt::Const::new(array_i32_6 { __elems_: [1, 3, 5, 7, 9, 0] });

pub static BytecodeTraits_2_15_15_17_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 3, 5, 7, 0] });

pub static BytecodeTraits_2_15_16_13_9_kDoubleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 3, 5, 7, 0] });

pub static BytecodeTraits_2_15_19_13_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_2_15_kDoubleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_2_4_16_13_kDoubleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 5, 0] });

pub static BytecodeTraits_4_4_16_13_20_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 3, 7, 11, 0] });

pub static BytecodeTraits_4_12_14_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_0_6_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_0_8_15_15_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_0_8_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_0_11_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_0_15_8_12_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_0_15_15_20_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_0_15_18_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 5, 0] });

pub static BytecodeTraits_0_15_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_0_22_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_0_12_15_15_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_0_12_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_1_8_12_14_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_1_8_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_1_10_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_1_14_12_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 5, 0] });

pub static BytecodeTraits_1_15_10_12_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_1_15_15_1_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 5, 9, 10, 0] });

pub static BytecodeTraits_1_15_16_13_12_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 5, 9, 13, 0] });

pub static BytecodeTraits_1_18_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_1_12_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_5_8_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 5, 0] });

pub static BytecodeTraits_5_15_8_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_5_15_10_12_15_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_6> =
    rt::Const::new(array_i32_6 { __elems_: [1, 5, 9, 13, 17, 0] });

pub static BytecodeTraits_5_15_15_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_5_15_15_1_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 5, 9, 10, 0] });

pub static BytecodeTraits_5_19_13_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 5, 0] });

pub static BytecodeTraits_5_21_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 5, 0] });

pub static BytecodeTraits_3_8_1_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 5, 0] });

pub static BytecodeTraits_3_7_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_3_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_3_1_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_3_14_7_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 5, 0] });

pub static BytecodeTraits_3_15_8_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_3_15_7_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 5, 0] });

pub static BytecodeTraits_3_15_9_1_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_3_15_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 5, 0] });

pub static BytecodeTraits_3_15_15_15_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 5, 9, 13, 0] });

pub static BytecodeTraits_3_15_15_15_15_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 5, 9, 13, 0] });

pub static BytecodeTraits_3_15_15_15_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_3_15_15_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 5, 0] });

pub static BytecodeTraits_3_15_16_13_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 5, 9, 13, 0] });

pub static BytecodeTraits_3_15_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_3_4_15_15_15_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 3, 7, 11, 0] });

pub static BytecodeTraits_3_4_15_15_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 7, 0] });

pub static BytecodeTraits_2_8_10_12_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_2_8_9_2_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_2_8_9_1_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_2_8_9_12_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_2_8_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 5, 0] });

pub static BytecodeTraits_2_8_12_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 5, 0] });

pub static BytecodeTraits_2_8_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_2_10_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_2_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_2_14_12_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 5, 0] });

pub static BytecodeTraits_2_14_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_2_3_16_13_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 6, 0] });

pub static BytecodeTraits_2_5_16_13_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 2, 6, 0] });

pub static BytecodeTraits_2_15_8_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_2_15_8_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 5, 0] });

pub static BytecodeTraits_2_15_10_12_15_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_6> =
    rt::Const::new(array_i32_6 { __elems_: [1, 5, 9, 13, 17, 0] });

pub static BytecodeTraits_2_15_10_12_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_2_15_9_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_2_15_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 5, 0] });

pub static BytecodeTraits_2_15_1_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 6, 0] });

pub static BytecodeTraits_2_15_15_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_2_15_15_15_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 5, 9, 13, 0] });

pub static BytecodeTraits_2_15_15_15_15_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_6> =
    rt::Const::new(array_i32_6 { __elems_: [1, 5, 9, 13, 17, 0] });

pub static BytecodeTraits_2_15_15_17_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 5, 9, 13, 0] });

pub static BytecodeTraits_2_15_16_13_9_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_5> =
    rt::Const::new(array_i32_5 { __elems_: [1, 5, 9, 13, 0] });

pub static BytecodeTraits_2_15_19_13_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 5, 9, 0] });

pub static BytecodeTraits_2_15_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_2> =
    rt::Const::new(array_i32_2 { __elems_: [1, 0] });

pub static BytecodeTraits_2_4_16_13_kQuadrupleScaleOperandOffsets: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [1, 3, 7, 0] });

impl BytecodeTraits_4_4_16_13_20 {
    pub const kSingleScaleSize: i32 = 1
        + OperandScaler_4_1::kSize
        + OperandScaler_16_1::kSize
        + OperandScaler_13_1::kSize
        + OperandScaler_20_1::kSize;
}

impl BytecodeTraits_4_12_14_9 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_12_1::kSize + OperandScaler_14_1::kSize + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_0_6 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_6_1::kSize;
}

impl BytecodeTraits_0_8_15_15 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_8_1::kSize + OperandScaler_15_1::kSize + OperandScaler_15_1::kSize;
}

impl BytecodeTraits_0_8 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_8_1::kSize;
}

impl BytecodeTraits_0_11 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_11_1::kSize;
}

impl BytecodeTraits_0_15_8_12 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_8_1::kSize + OperandScaler_12_1::kSize;
}

impl BytecodeTraits_0_15_15_20 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_15_1::kSize + OperandScaler_20_1::kSize;
}

impl BytecodeTraits_0_15_18 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_15_1::kSize + OperandScaler_18_1::kSize;
}

impl BytecodeTraits_0_15 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_15_1::kSize;
}

impl BytecodeTraits_0_22 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_22_1::kSize;
}

impl BytecodeTraits_0_12_15_15 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_12_1::kSize + OperandScaler_15_1::kSize + OperandScaler_15_1::kSize;
}

impl BytecodeTraits_0_12 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_12_1::kSize;
}

impl BytecodeTraits_1_8_12_14 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_8_1::kSize + OperandScaler_12_1::kSize + OperandScaler_14_1::kSize;
}

impl BytecodeTraits_1_8 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_8_1::kSize;
}

impl BytecodeTraits_1_10 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_10_1::kSize;
}

impl BytecodeTraits_1_14_12 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_14_1::kSize + OperandScaler_12_1::kSize;
}

impl BytecodeTraits_1_15_10_12 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_10_1::kSize + OperandScaler_12_1::kSize;
}

impl BytecodeTraits_1_15_15_1_9 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_15_1::kSize + OperandScaler_1_1::kSize + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_1_15_16_13_12 {
    pub const kSingleScaleSize: i32 = 1
        + OperandScaler_15_1::kSize
        + OperandScaler_16_1::kSize
        + OperandScaler_13_1::kSize
        + OperandScaler_12_1::kSize;
}

impl BytecodeTraits_1_18 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_18_1::kSize;
}

impl BytecodeTraits_1_12 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_12_1::kSize;
}

impl BytecodeTraits_5_8_9 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_8_1::kSize + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_5_15_8_9 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_8_1::kSize + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_5_15_10_12_15_9 {
    pub const kSingleScaleSize: i32 = 1
        + OperandScaler_15_1::kSize
        + OperandScaler_10_1::kSize
        + OperandScaler_12_1::kSize
        + OperandScaler_15_1::kSize
        + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_5_15_15_9 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_15_1::kSize + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_5_15_15_1_9 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_15_1::kSize + OperandScaler_1_1::kSize + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_5_19_13 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_19_1::kSize + OperandScaler_13_1::kSize;
}

impl BytecodeTraits_5_21_9 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_21_1::kSize + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_3_8_1 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_8_1::kSize + OperandScaler_1_1::kSize;
}

impl BytecodeTraits_3_7 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_7_1::kSize;
}

impl BytecodeTraits_3_9 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_3_1 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_1_1::kSize;
}

impl BytecodeTraits_3_14_7 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_14_1::kSize + OperandScaler_7_1::kSize;
}

impl BytecodeTraits_3_15_8_9 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_8_1::kSize + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_3_15_7 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_15_1::kSize + OperandScaler_7_1::kSize;
}

impl BytecodeTraits_3_15_9_1 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_9_1::kSize + OperandScaler_1_1::kSize;
}

impl BytecodeTraits_3_15_9 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_15_1::kSize + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_3_15_15_15_9 {
    pub const kSingleScaleSize: i32 = 1
        + OperandScaler_15_1::kSize
        + OperandScaler_15_1::kSize
        + OperandScaler_15_1::kSize
        + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_3_15_15_15_15 {
    pub const kSingleScaleSize: i32 = 1
        + OperandScaler_15_1::kSize
        + OperandScaler_15_1::kSize
        + OperandScaler_15_1::kSize
        + OperandScaler_15_1::kSize;
}

impl BytecodeTraits_3_15_15_15 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_15_1::kSize + OperandScaler_15_1::kSize;
}

impl BytecodeTraits_3_15_15 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_15_1::kSize + OperandScaler_15_1::kSize;
}

impl BytecodeTraits_3_15_16_13_9 {
    pub const kSingleScaleSize: i32 = 1
        + OperandScaler_15_1::kSize
        + OperandScaler_16_1::kSize
        + OperandScaler_13_1::kSize
        + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_3_15 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_15_1::kSize;
}

impl BytecodeTraits_3_4_15_15_15 {
    pub const kSingleScaleSize: i32 = 1
        + OperandScaler_4_1::kSize
        + OperandScaler_15_1::kSize
        + OperandScaler_15_1::kSize
        + OperandScaler_15_1::kSize;
}

impl BytecodeTraits_3_4_15_15 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_4_1::kSize + OperandScaler_15_1::kSize + OperandScaler_15_1::kSize;
}

impl BytecodeTraits_2_8_10_12 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_8_1::kSize + OperandScaler_10_1::kSize + OperandScaler_12_1::kSize;
}

impl BytecodeTraits_2_8_9_2 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_8_1::kSize + OperandScaler_9_1::kSize + OperandScaler_2_1::kSize;
}

impl BytecodeTraits_2_8_9_1 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_8_1::kSize + OperandScaler_9_1::kSize + OperandScaler_1_1::kSize;
}

impl BytecodeTraits_2_8_9_12 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_8_1::kSize + OperandScaler_9_1::kSize + OperandScaler_12_1::kSize;
}

impl BytecodeTraits_2_8_9 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_8_1::kSize + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_2_8_12 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_8_1::kSize + OperandScaler_12_1::kSize;
}

impl BytecodeTraits_2_8 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_8_1::kSize;
}

impl BytecodeTraits_2_10 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_10_1::kSize;
}

impl BytecodeTraits_2_9 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_2_14_12 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_14_1::kSize + OperandScaler_12_1::kSize;
}

impl BytecodeTraits_2_14 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_14_1::kSize;
}

impl BytecodeTraits_2_3_16_13 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_3_1::kSize + OperandScaler_16_1::kSize + OperandScaler_13_1::kSize;
}

impl BytecodeTraits_2_5_16_13 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_5_1::kSize + OperandScaler_16_1::kSize + OperandScaler_13_1::kSize;
}

impl BytecodeTraits_2_15_8_9 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_8_1::kSize + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_2_15_8 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_15_1::kSize + OperandScaler_8_1::kSize;
}

impl BytecodeTraits_2_15_10_12_15_9 {
    pub const kSingleScaleSize: i32 = 1
        + OperandScaler_15_1::kSize
        + OperandScaler_10_1::kSize
        + OperandScaler_12_1::kSize
        + OperandScaler_15_1::kSize
        + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_2_15_10_12 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_10_1::kSize + OperandScaler_12_1::kSize;
}

impl BytecodeTraits_2_15_9_9 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_9_1::kSize + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_2_15_9 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_15_1::kSize + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_2_15_1_9 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_1_1::kSize + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_2_15_15_9 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_15_1::kSize + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_2_15_15_15_9 {
    pub const kSingleScaleSize: i32 = 1
        + OperandScaler_15_1::kSize
        + OperandScaler_15_1::kSize
        + OperandScaler_15_1::kSize
        + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_2_15_15_15_15_9 {
    pub const kSingleScaleSize: i32 = 1
        + OperandScaler_15_1::kSize
        + OperandScaler_15_1::kSize
        + OperandScaler_15_1::kSize
        + OperandScaler_15_1::kSize
        + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_2_15_15_17_9 {
    pub const kSingleScaleSize: i32 = 1
        + OperandScaler_15_1::kSize
        + OperandScaler_15_1::kSize
        + OperandScaler_17_1::kSize
        + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_2_15_16_13_9 {
    pub const kSingleScaleSize: i32 = 1
        + OperandScaler_15_1::kSize
        + OperandScaler_16_1::kSize
        + OperandScaler_13_1::kSize
        + OperandScaler_9_1::kSize;
}

impl BytecodeTraits_2_15_19_13 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_15_1::kSize + OperandScaler_19_1::kSize + OperandScaler_13_1::kSize;
}

impl BytecodeTraits_2_15 {
    pub const kSingleScaleSize: i32 = 1 + OperandScaler_15_1::kSize;
}

impl BytecodeTraits_2_4_16_13 {
    pub const kSingleScaleSize: i32 =
        1 + OperandScaler_4_1::kSize + OperandScaler_16_1::kSize + OperandScaler_13_1::kSize;
}

impl BytecodeTraits_4_4_16_13_20 {
    pub const kDoubleScaleSize: i32 = 1
        + OperandScaler_4_2::kSize
        + OperandScaler_16_2::kSize
        + OperandScaler_13_2::kSize
        + OperandScaler_20_2::kSize;
}

impl BytecodeTraits_4_12_14_9 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_12_2::kSize + OperandScaler_14_2::kSize + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_0_6 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_6_2::kSize;
}

impl BytecodeTraits_0_8_15_15 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_8_2::kSize + OperandScaler_15_2::kSize + OperandScaler_15_2::kSize;
}

impl BytecodeTraits_0_8 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_8_2::kSize;
}

impl BytecodeTraits_0_11 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_11_2::kSize;
}

impl BytecodeTraits_0_15_8_12 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_8_2::kSize + OperandScaler_12_2::kSize;
}

impl BytecodeTraits_0_15_15_20 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_15_2::kSize + OperandScaler_20_2::kSize;
}

impl BytecodeTraits_0_15_18 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_15_2::kSize + OperandScaler_18_2::kSize;
}

impl BytecodeTraits_0_15 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_15_2::kSize;
}

impl BytecodeTraits_0_22 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_22_2::kSize;
}

impl BytecodeTraits_0_12_15_15 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_12_2::kSize + OperandScaler_15_2::kSize + OperandScaler_15_2::kSize;
}

impl BytecodeTraits_0_12 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_12_2::kSize;
}

impl BytecodeTraits_1_8_12_14 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_8_2::kSize + OperandScaler_12_2::kSize + OperandScaler_14_2::kSize;
}

impl BytecodeTraits_1_8 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_8_2::kSize;
}

impl BytecodeTraits_1_10 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_10_2::kSize;
}

impl BytecodeTraits_1_14_12 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_14_2::kSize + OperandScaler_12_2::kSize;
}

impl BytecodeTraits_1_15_10_12 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_10_2::kSize + OperandScaler_12_2::kSize;
}

impl BytecodeTraits_1_15_15_1_9 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_15_2::kSize + OperandScaler_1_2::kSize + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_1_15_16_13_12 {
    pub const kDoubleScaleSize: i32 = 1
        + OperandScaler_15_2::kSize
        + OperandScaler_16_2::kSize
        + OperandScaler_13_2::kSize
        + OperandScaler_12_2::kSize;
}

impl BytecodeTraits_1_18 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_18_2::kSize;
}

impl BytecodeTraits_1_12 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_12_2::kSize;
}

impl BytecodeTraits_5_8_9 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_8_2::kSize + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_5_15_8_9 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_8_2::kSize + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_5_15_10_12_15_9 {
    pub const kDoubleScaleSize: i32 = 1
        + OperandScaler_15_2::kSize
        + OperandScaler_10_2::kSize
        + OperandScaler_12_2::kSize
        + OperandScaler_15_2::kSize
        + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_5_15_15_9 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_15_2::kSize + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_5_15_15_1_9 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_15_2::kSize + OperandScaler_1_2::kSize + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_5_19_13 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_19_2::kSize + OperandScaler_13_2::kSize;
}

impl BytecodeTraits_5_21_9 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_21_2::kSize + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_3_8_1 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_8_2::kSize + OperandScaler_1_2::kSize;
}

impl BytecodeTraits_3_7 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_7_2::kSize;
}

impl BytecodeTraits_3_9 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_3_1 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_1_2::kSize;
}

impl BytecodeTraits_3_14_7 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_14_2::kSize + OperandScaler_7_2::kSize;
}

impl BytecodeTraits_3_15_8_9 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_8_2::kSize + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_3_15_7 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_15_2::kSize + OperandScaler_7_2::kSize;
}

impl BytecodeTraits_3_15_9_1 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_9_2::kSize + OperandScaler_1_2::kSize;
}

impl BytecodeTraits_3_15_9 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_15_2::kSize + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_3_15_15_15_9 {
    pub const kDoubleScaleSize: i32 = 1
        + OperandScaler_15_2::kSize
        + OperandScaler_15_2::kSize
        + OperandScaler_15_2::kSize
        + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_3_15_15_15_15 {
    pub const kDoubleScaleSize: i32 = 1
        + OperandScaler_15_2::kSize
        + OperandScaler_15_2::kSize
        + OperandScaler_15_2::kSize
        + OperandScaler_15_2::kSize;
}

impl BytecodeTraits_3_15_15_15 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_15_2::kSize + OperandScaler_15_2::kSize;
}

impl BytecodeTraits_3_15_15 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_15_2::kSize + OperandScaler_15_2::kSize;
}

impl BytecodeTraits_3_15_16_13_9 {
    pub const kDoubleScaleSize: i32 = 1
        + OperandScaler_15_2::kSize
        + OperandScaler_16_2::kSize
        + OperandScaler_13_2::kSize
        + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_3_15 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_15_2::kSize;
}

impl BytecodeTraits_3_4_15_15_15 {
    pub const kDoubleScaleSize: i32 = 1
        + OperandScaler_4_2::kSize
        + OperandScaler_15_2::kSize
        + OperandScaler_15_2::kSize
        + OperandScaler_15_2::kSize;
}

impl BytecodeTraits_3_4_15_15 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_4_2::kSize + OperandScaler_15_2::kSize + OperandScaler_15_2::kSize;
}

impl BytecodeTraits_2_8_10_12 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_8_2::kSize + OperandScaler_10_2::kSize + OperandScaler_12_2::kSize;
}

impl BytecodeTraits_2_8_9_2 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_8_2::kSize + OperandScaler_9_2::kSize + OperandScaler_2_2::kSize;
}

impl BytecodeTraits_2_8_9_1 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_8_2::kSize + OperandScaler_9_2::kSize + OperandScaler_1_2::kSize;
}

impl BytecodeTraits_2_8_9_12 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_8_2::kSize + OperandScaler_9_2::kSize + OperandScaler_12_2::kSize;
}

impl BytecodeTraits_2_8_9 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_8_2::kSize + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_2_8_12 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_8_2::kSize + OperandScaler_12_2::kSize;
}

impl BytecodeTraits_2_8 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_8_2::kSize;
}

impl BytecodeTraits_2_10 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_10_2::kSize;
}

impl BytecodeTraits_2_9 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_2_14_12 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_14_2::kSize + OperandScaler_12_2::kSize;
}

impl BytecodeTraits_2_14 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_14_2::kSize;
}

impl BytecodeTraits_2_3_16_13 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_3_2::kSize + OperandScaler_16_2::kSize + OperandScaler_13_2::kSize;
}

impl BytecodeTraits_2_5_16_13 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_5_2::kSize + OperandScaler_16_2::kSize + OperandScaler_13_2::kSize;
}

impl BytecodeTraits_2_15_8_9 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_8_2::kSize + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_2_15_8 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_15_2::kSize + OperandScaler_8_2::kSize;
}

impl BytecodeTraits_2_15_10_12_15_9 {
    pub const kDoubleScaleSize: i32 = 1
        + OperandScaler_15_2::kSize
        + OperandScaler_10_2::kSize
        + OperandScaler_12_2::kSize
        + OperandScaler_15_2::kSize
        + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_2_15_10_12 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_10_2::kSize + OperandScaler_12_2::kSize;
}

impl BytecodeTraits_2_15_9_9 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_9_2::kSize + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_2_15_9 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_15_2::kSize + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_2_15_1_9 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_1_2::kSize + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_2_15_15_9 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_15_2::kSize + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_2_15_15_15_9 {
    pub const kDoubleScaleSize: i32 = 1
        + OperandScaler_15_2::kSize
        + OperandScaler_15_2::kSize
        + OperandScaler_15_2::kSize
        + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_2_15_15_15_15_9 {
    pub const kDoubleScaleSize: i32 = 1
        + OperandScaler_15_2::kSize
        + OperandScaler_15_2::kSize
        + OperandScaler_15_2::kSize
        + OperandScaler_15_2::kSize
        + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_2_15_15_17_9 {
    pub const kDoubleScaleSize: i32 = 1
        + OperandScaler_15_2::kSize
        + OperandScaler_15_2::kSize
        + OperandScaler_17_2::kSize
        + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_2_15_16_13_9 {
    pub const kDoubleScaleSize: i32 = 1
        + OperandScaler_15_2::kSize
        + OperandScaler_16_2::kSize
        + OperandScaler_13_2::kSize
        + OperandScaler_9_2::kSize;
}

impl BytecodeTraits_2_15_19_13 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_15_2::kSize + OperandScaler_19_2::kSize + OperandScaler_13_2::kSize;
}

impl BytecodeTraits_2_15 {
    pub const kDoubleScaleSize: i32 = 1 + OperandScaler_15_2::kSize;
}

impl BytecodeTraits_2_4_16_13 {
    pub const kDoubleScaleSize: i32 =
        1 + OperandScaler_4_2::kSize + OperandScaler_16_2::kSize + OperandScaler_13_2::kSize;
}

impl BytecodeTraits_4_4_16_13_20 {
    pub const kQuadrupleScaleSize: i32 = 1
        + OperandScaler_4_4::kSize
        + OperandScaler_16_4::kSize
        + OperandScaler_13_4::kSize
        + OperandScaler_20_4::kSize;
}

impl BytecodeTraits_4_12_14_9 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_12_4::kSize + OperandScaler_14_4::kSize + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_0_6 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_6_4::kSize;
}

impl BytecodeTraits_0_8_15_15 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_8_4::kSize + OperandScaler_15_4::kSize + OperandScaler_15_4::kSize;
}

impl BytecodeTraits_0_8 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_8_4::kSize;
}

impl BytecodeTraits_0_11 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_11_4::kSize;
}

impl BytecodeTraits_0_15_8_12 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_8_4::kSize + OperandScaler_12_4::kSize;
}

impl BytecodeTraits_0_15_15_20 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_15_4::kSize + OperandScaler_20_4::kSize;
}

impl BytecodeTraits_0_15_18 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_15_4::kSize + OperandScaler_18_4::kSize;
}

impl BytecodeTraits_0_15 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_15_4::kSize;
}

impl BytecodeTraits_0_22 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_22_4::kSize;
}

impl BytecodeTraits_0_12_15_15 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_12_4::kSize + OperandScaler_15_4::kSize + OperandScaler_15_4::kSize;
}

impl BytecodeTraits_0_12 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_12_4::kSize;
}

impl BytecodeTraits_1_8_12_14 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_8_4::kSize + OperandScaler_12_4::kSize + OperandScaler_14_4::kSize;
}

impl BytecodeTraits_1_8 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_8_4::kSize;
}

impl BytecodeTraits_1_10 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_10_4::kSize;
}

impl BytecodeTraits_1_14_12 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_14_4::kSize + OperandScaler_12_4::kSize;
}

impl BytecodeTraits_1_15_10_12 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_10_4::kSize + OperandScaler_12_4::kSize;
}

impl BytecodeTraits_1_15_15_1_9 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_15_4::kSize + OperandScaler_1_4::kSize + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_1_15_16_13_12 {
    pub const kQuadrupleScaleSize: i32 = 1
        + OperandScaler_15_4::kSize
        + OperandScaler_16_4::kSize
        + OperandScaler_13_4::kSize
        + OperandScaler_12_4::kSize;
}

impl BytecodeTraits_1_18 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_18_4::kSize;
}

impl BytecodeTraits_1_12 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_12_4::kSize;
}

impl BytecodeTraits_5_8_9 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_8_4::kSize + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_5_15_8_9 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_8_4::kSize + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_5_15_10_12_15_9 {
    pub const kQuadrupleScaleSize: i32 = 1
        + OperandScaler_15_4::kSize
        + OperandScaler_10_4::kSize
        + OperandScaler_12_4::kSize
        + OperandScaler_15_4::kSize
        + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_5_15_15_9 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_15_4::kSize + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_5_15_15_1_9 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_15_4::kSize + OperandScaler_1_4::kSize + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_5_19_13 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_19_4::kSize + OperandScaler_13_4::kSize;
}

impl BytecodeTraits_5_21_9 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_21_4::kSize + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_3_8_1 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_8_4::kSize + OperandScaler_1_4::kSize;
}

impl BytecodeTraits_3_7 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_7_4::kSize;
}

impl BytecodeTraits_3_9 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_3_1 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_1_4::kSize;
}

impl BytecodeTraits_3_14_7 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_14_4::kSize + OperandScaler_7_4::kSize;
}

impl BytecodeTraits_3_15_8_9 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_8_4::kSize + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_3_15_7 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_15_4::kSize + OperandScaler_7_4::kSize;
}

impl BytecodeTraits_3_15_9_1 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_9_4::kSize + OperandScaler_1_4::kSize;
}

impl BytecodeTraits_3_15_9 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_15_4::kSize + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_3_15_15_15_9 {
    pub const kQuadrupleScaleSize: i32 = 1
        + OperandScaler_15_4::kSize
        + OperandScaler_15_4::kSize
        + OperandScaler_15_4::kSize
        + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_3_15_15_15_15 {
    pub const kQuadrupleScaleSize: i32 = 1
        + OperandScaler_15_4::kSize
        + OperandScaler_15_4::kSize
        + OperandScaler_15_4::kSize
        + OperandScaler_15_4::kSize;
}

impl BytecodeTraits_3_15_15_15 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_15_4::kSize + OperandScaler_15_4::kSize;
}

impl BytecodeTraits_3_15_15 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_15_4::kSize + OperandScaler_15_4::kSize;
}

impl BytecodeTraits_3_15_16_13_9 {
    pub const kQuadrupleScaleSize: i32 = 1
        + OperandScaler_15_4::kSize
        + OperandScaler_16_4::kSize
        + OperandScaler_13_4::kSize
        + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_3_15 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_15_4::kSize;
}

impl BytecodeTraits_3_4_15_15_15 {
    pub const kQuadrupleScaleSize: i32 = 1
        + OperandScaler_4_4::kSize
        + OperandScaler_15_4::kSize
        + OperandScaler_15_4::kSize
        + OperandScaler_15_4::kSize;
}

impl BytecodeTraits_3_4_15_15 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_4_4::kSize + OperandScaler_15_4::kSize + OperandScaler_15_4::kSize;
}

impl BytecodeTraits_2_8_10_12 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_8_4::kSize + OperandScaler_10_4::kSize + OperandScaler_12_4::kSize;
}

impl BytecodeTraits_2_8_9_2 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_8_4::kSize + OperandScaler_9_4::kSize + OperandScaler_2_4::kSize;
}

impl BytecodeTraits_2_8_9_1 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_8_4::kSize + OperandScaler_9_4::kSize + OperandScaler_1_4::kSize;
}

impl BytecodeTraits_2_8_9_12 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_8_4::kSize + OperandScaler_9_4::kSize + OperandScaler_12_4::kSize;
}

impl BytecodeTraits_2_8_9 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_8_4::kSize + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_2_8_12 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_8_4::kSize + OperandScaler_12_4::kSize;
}

impl BytecodeTraits_2_8 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_8_4::kSize;
}

impl BytecodeTraits_2_10 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_10_4::kSize;
}

impl BytecodeTraits_2_9 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_2_14_12 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_14_4::kSize + OperandScaler_12_4::kSize;
}

impl BytecodeTraits_2_14 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_14_4::kSize;
}

impl BytecodeTraits_2_3_16_13 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_3_4::kSize + OperandScaler_16_4::kSize + OperandScaler_13_4::kSize;
}

impl BytecodeTraits_2_5_16_13 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_5_4::kSize + OperandScaler_16_4::kSize + OperandScaler_13_4::kSize;
}

impl BytecodeTraits_2_15_8_9 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_8_4::kSize + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_2_15_8 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_15_4::kSize + OperandScaler_8_4::kSize;
}

impl BytecodeTraits_2_15_10_12_15_9 {
    pub const kQuadrupleScaleSize: i32 = 1
        + OperandScaler_15_4::kSize
        + OperandScaler_10_4::kSize
        + OperandScaler_12_4::kSize
        + OperandScaler_15_4::kSize
        + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_2_15_10_12 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_10_4::kSize + OperandScaler_12_4::kSize;
}

impl BytecodeTraits_2_15_9_9 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_9_4::kSize + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_2_15_9 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_15_4::kSize + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_2_15_1_9 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_1_4::kSize + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_2_15_15_9 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_15_4::kSize + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_2_15_15_15_9 {
    pub const kQuadrupleScaleSize: i32 = 1
        + OperandScaler_15_4::kSize
        + OperandScaler_15_4::kSize
        + OperandScaler_15_4::kSize
        + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_2_15_15_15_15_9 {
    pub const kQuadrupleScaleSize: i32 = 1
        + OperandScaler_15_4::kSize
        + OperandScaler_15_4::kSize
        + OperandScaler_15_4::kSize
        + OperandScaler_15_4::kSize
        + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_2_15_15_17_9 {
    pub const kQuadrupleScaleSize: i32 = 1
        + OperandScaler_15_4::kSize
        + OperandScaler_15_4::kSize
        + OperandScaler_17_4::kSize
        + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_2_15_16_13_9 {
    pub const kQuadrupleScaleSize: i32 = 1
        + OperandScaler_15_4::kSize
        + OperandScaler_16_4::kSize
        + OperandScaler_13_4::kSize
        + OperandScaler_9_4::kSize;
}

impl BytecodeTraits_2_15_19_13 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_15_4::kSize + OperandScaler_19_4::kSize + OperandScaler_13_4::kSize;
}

impl BytecodeTraits_2_15 {
    pub const kQuadrupleScaleSize: i32 = 1 + OperandScaler_15_4::kSize;
}

impl BytecodeTraits_2_4_16_13 {
    pub const kQuadrupleScaleSize: i32 =
        1 + OperandScaler_4_4::kSize + OperandScaler_16_4::kSize + OperandScaler_13_4::kSize;
}

impl BytecodeTraits_4_4_16_13_20 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 4;
}

impl BytecodeTraits_4_12_14_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 4;
}

impl BytecodeTraits_0_6 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 0;
}

impl BytecodeTraits_0_8_15_15 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 0;
}

impl BytecodeTraits_0_8 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 0;
}

impl BytecodeTraits_0_11 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 0;
}

impl BytecodeTraits_0_15_8_12 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 0;
}

impl BytecodeTraits_0_15_15_20 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 0;
}

impl BytecodeTraits_0_15_18 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 0;
}

impl BytecodeTraits_0_15 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 0;
}

impl BytecodeTraits_0_22 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 0;
}

impl BytecodeTraits_0_12_15_15 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 0;
}

impl BytecodeTraits_0_12 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 0;
}

impl BytecodeTraits_1_8_12_14 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 1;
}

impl BytecodeTraits_1_8 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 1;
}

impl BytecodeTraits_1_10 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 1;
}

impl BytecodeTraits_1_14_12 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 1;
}

impl BytecodeTraits_1_15_10_12 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 1;
}

impl BytecodeTraits_1_15_15_1_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 1;
}

impl BytecodeTraits_1_15_16_13_12 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 1;
}

impl BytecodeTraits_1_18 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 1;
}

impl BytecodeTraits_1_12 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 1;
}

impl BytecodeTraits_5_8_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 5;
}

impl BytecodeTraits_5_15_8_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 5;
}

impl BytecodeTraits_5_15_10_12_15_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 5;
}

impl BytecodeTraits_5_15_15_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 5;
}

impl BytecodeTraits_5_15_15_1_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 5;
}

impl BytecodeTraits_5_19_13 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 5;
}

impl BytecodeTraits_5_21_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 5;
}

impl BytecodeTraits_3_8_1 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_7 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_1 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_14_7 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_15_8_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_15_7 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_15_9_1 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_15_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_15_15_15_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_15_15_15_15 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_15_15_15 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_15_15 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_15_16_13_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_15 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_4_15_15_15 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_3_4_15_15 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_2_8_10_12 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_8_9_2 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_8_9_1 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_8_9_12 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_8_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_8_12 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_8 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_10 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_14_12 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_14 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_3_16_13 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_5_16_13 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_15_8_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_15_8 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_15_10_12_15_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_15_10_12 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_15_9_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_15_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_15_1_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_15_15_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_15_15_15_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_15_15_15_15_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_15_15_17_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_15_16_13_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_15_19_13 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_15 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_2_4_16_13 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_4_4_16_13_20 {
    pub const kOperandCount: i32 = 4;
}

impl BytecodeTraits_4_12_14_9 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_0_6 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_0_8_15_15 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_0_8 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_0_11 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_0_15_8_12 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_0_15_15_20 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_0_15_18 {
    pub const kOperandCount: i32 = 2;
}

impl BytecodeTraits_0_15 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_0_22 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_0_12_15_15 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_0_12 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_1_8_12_14 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_1_8 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_1_10 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_1_14_12 {
    pub const kOperandCount: i32 = 2;
}

impl BytecodeTraits_1_15_10_12 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_1_15_15_1_9 {
    pub const kOperandCount: i32 = 4;
}

impl BytecodeTraits_1_15_16_13_12 {
    pub const kOperandCount: i32 = 4;
}

impl BytecodeTraits_1_18 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_1_12 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_5_8_9 {
    pub const kOperandCount: i32 = 2;
}

impl BytecodeTraits_5_15_8_9 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_5_15_10_12_15_9 {
    pub const kOperandCount: i32 = 5;
}

impl BytecodeTraits_5_15_15_9 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_5_15_15_1_9 {
    pub const kOperandCount: i32 = 4;
}

impl BytecodeTraits_5_19_13 {
    pub const kOperandCount: i32 = 2;
}

impl BytecodeTraits_5_21_9 {
    pub const kOperandCount: i32 = 2;
}

impl BytecodeTraits_3_8_1 {
    pub const kOperandCount: i32 = 2;
}

impl BytecodeTraits_3_7 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_3_9 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_3_1 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_3_14_7 {
    pub const kOperandCount: i32 = 2;
}

impl BytecodeTraits_3_15_8_9 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_3_15_7 {
    pub const kOperandCount: i32 = 2;
}

impl BytecodeTraits_3_15_9_1 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_3_15_9 {
    pub const kOperandCount: i32 = 2;
}

impl BytecodeTraits_3_15_15_15_9 {
    pub const kOperandCount: i32 = 4;
}

impl BytecodeTraits_3_15_15_15_15 {
    pub const kOperandCount: i32 = 4;
}

impl BytecodeTraits_3_15_15_15 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_3_15_15 {
    pub const kOperandCount: i32 = 2;
}

impl BytecodeTraits_3_15_16_13_9 {
    pub const kOperandCount: i32 = 4;
}

impl BytecodeTraits_3_15 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_3_4_15_15_15 {
    pub const kOperandCount: i32 = 4;
}

impl BytecodeTraits_3_4_15_15 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_2_8_10_12 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_2_8_9_2 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_2_8_9_1 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_2_8_9_12 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_2_8_9 {
    pub const kOperandCount: i32 = 2;
}

impl BytecodeTraits_2_8_12 {
    pub const kOperandCount: i32 = 2;
}

impl BytecodeTraits_2_8 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_2_10 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_2_9 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_2_14_12 {
    pub const kOperandCount: i32 = 2;
}

impl BytecodeTraits_2_14 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_2_3_16_13 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_2_5_16_13 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_2_15_8_9 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_2_15_8 {
    pub const kOperandCount: i32 = 2;
}

impl BytecodeTraits_2_15_10_12_15_9 {
    pub const kOperandCount: i32 = 5;
}

impl BytecodeTraits_2_15_10_12 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_2_15_9_9 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_2_15_9 {
    pub const kOperandCount: i32 = 2;
}

impl BytecodeTraits_2_15_1_9 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_2_15_15_9 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_2_15_15_15_9 {
    pub const kOperandCount: i32 = 4;
}

impl BytecodeTraits_2_15_15_15_15_9 {
    pub const kOperandCount: i32 = 5;
}

impl BytecodeTraits_2_15_15_17_9 {
    pub const kOperandCount: i32 = 4;
}

impl BytecodeTraits_2_15_16_13_9 {
    pub const kOperandCount: i32 = 4;
}

impl BytecodeTraits_2_15_19_13 {
    pub const kOperandCount: i32 = 3;
}

impl BytecodeTraits_2_15 {
    pub const kOperandCount: i32 = 1;
}

impl BytecodeTraits_2_4_16_13 {
    pub const kOperandCount: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeTraits_2 {
    pub _empty: u8,
}

impl BytecodeTraits_4 {
    pub const kSingleScaleSize: i32 = 1;
}

impl BytecodeTraits_0 {
    pub const kSingleScaleSize: i32 = 1;
}

impl BytecodeTraits_1 {
    pub const kSingleScaleSize: i32 = 1;
}

impl BytecodeTraits_9 {
    pub const kSingleScaleSize: i32 = 1;
}

impl BytecodeTraits_3 {
    pub const kSingleScaleSize: i32 = 1;
}

impl BytecodeTraits_2 {
    pub const kSingleScaleSize: i32 = 1;
}

impl BytecodeTraits_4 {
    pub const kDoubleScaleSize: i32 = 1;
}

impl BytecodeTraits_0 {
    pub const kDoubleScaleSize: i32 = 1;
}

impl BytecodeTraits_1 {
    pub const kDoubleScaleSize: i32 = 1;
}

impl BytecodeTraits_9 {
    pub const kDoubleScaleSize: i32 = 1;
}

impl BytecodeTraits_3 {
    pub const kDoubleScaleSize: i32 = 1;
}

impl BytecodeTraits_2 {
    pub const kDoubleScaleSize: i32 = 1;
}

impl BytecodeTraits_4 {
    pub const kQuadrupleScaleSize: i32 = 1;
}

impl BytecodeTraits_0 {
    pub const kQuadrupleScaleSize: i32 = 1;
}

impl BytecodeTraits_1 {
    pub const kQuadrupleScaleSize: i32 = 1;
}

impl BytecodeTraits_9 {
    pub const kQuadrupleScaleSize: i32 = 1;
}

impl BytecodeTraits_3 {
    pub const kQuadrupleScaleSize: i32 = 1;
}

impl BytecodeTraits_2 {
    pub const kQuadrupleScaleSize: i32 = 1;
}

impl BytecodeTraits_4 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 4;
}

impl BytecodeTraits_0 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 0;
}

impl BytecodeTraits_1 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 1;
}

impl BytecodeTraits_9 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 9;
}

impl BytecodeTraits_3 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 3;
}

impl BytecodeTraits_2 {
    pub const kImplicitRegisterUse: ImplicitRegisterUse = 2;
}

impl BytecodeTraits_4 {
    pub const kOperandCount: i32 = 0;
}

impl BytecodeTraits_0 {
    pub const kOperandCount: i32 = 0;
}

impl BytecodeTraits_1 {
    pub const kOperandCount: i32 = 0;
}

impl BytecodeTraits_9 {
    pub const kOperandCount: i32 = 0;
}

impl BytecodeTraits_3 {
    pub const kOperandCount: i32 = 0;
}

impl BytecodeTraits_2 {
    pub const kOperandCount: i32 = 0;
}
