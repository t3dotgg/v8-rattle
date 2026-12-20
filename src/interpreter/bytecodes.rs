// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecodes.cc, src/interpreter/bytecodes.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__memory::allocator::allocator;
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::common::globals::{kMaxInt16, kMaxInt8, kMaxUInt16, kMaxUInt8, kMinInt16, kMinInt8};
use crate::src::interpreter::bytecode_operands::{
    BytecodeOperands, ImplicitRegisterUse, OperandScale, OperandSize, OperandType, OperandTypeInfo, operand_scale,
    operand_size, operand_type, operand_type_info,
};
use crate::src::interpreter::bytecode_traits::{
    BytecodeTraits_0_11_kDoubleScaleOperandOffsets, BytecodeTraits_0_11_kDoubleScaleOperandSizes,
    BytecodeTraits_0_11_kOperandTypeInfos, BytecodeTraits_0_11_kOperandTypes,
    BytecodeTraits_0_11_kQuadrupleScaleOperandOffsets, BytecodeTraits_0_11_kQuadrupleScaleOperandSizes,
    BytecodeTraits_0_11_kSingleScaleOperandOffsets, BytecodeTraits_0_11_kSingleScaleOperandSizes,
    BytecodeTraits_0_12_15_15, BytecodeTraits_0_12_15_15_kDoubleScaleOperandSizes,
    BytecodeTraits_0_12_15_15_kOperandTypeInfos, BytecodeTraits_0_12_15_15_kOperandTypes,
    BytecodeTraits_0_12_15_15_kQuadrupleScaleOperandSizes, BytecodeTraits_0_12_15_15_kSingleScaleOperandSizes,
    BytecodeTraits_0_12_kDoubleScaleOperandOffsets, BytecodeTraits_0_12_kDoubleScaleOperandSizes,
    BytecodeTraits_0_12_kOperandTypeInfos, BytecodeTraits_0_12_kOperandTypes,
    BytecodeTraits_0_12_kQuadrupleScaleOperandOffsets, BytecodeTraits_0_12_kQuadrupleScaleOperandSizes,
    BytecodeTraits_0_12_kSingleScaleOperandOffsets, BytecodeTraits_0_12_kSingleScaleOperandSizes,
    BytecodeTraits_0_15_15_20, BytecodeTraits_0_15_15_20_kDoubleScaleOperandSizes,
    BytecodeTraits_0_15_15_20_kOperandTypeInfos, BytecodeTraits_0_15_15_20_kOperandTypes,
    BytecodeTraits_0_15_15_20_kQuadrupleScaleOperandSizes, BytecodeTraits_0_15_15_20_kSingleScaleOperandSizes,
    BytecodeTraits_0_15_18, BytecodeTraits_0_15_18_kDoubleScaleOperandSizes, BytecodeTraits_0_15_18_kOperandTypeInfos,
    BytecodeTraits_0_15_18_kOperandTypes, BytecodeTraits_0_15_18_kQuadrupleScaleOperandSizes,
    BytecodeTraits_0_15_18_kSingleScaleOperandSizes, BytecodeTraits_0_15_8_12,
    BytecodeTraits_0_15_8_12_kDoubleScaleOperandSizes, BytecodeTraits_0_15_8_12_kOperandTypeInfos,
    BytecodeTraits_0_15_8_12_kOperandTypes, BytecodeTraits_0_15_8_12_kQuadrupleScaleOperandSizes,
    BytecodeTraits_0_15_8_12_kSingleScaleOperandSizes, BytecodeTraits_0_15_kDoubleScaleOperandOffsets,
    BytecodeTraits_0_15_kDoubleScaleOperandSizes, BytecodeTraits_0_15_kOperandTypeInfos,
    BytecodeTraits_0_15_kOperandTypes, BytecodeTraits_0_15_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_0_15_kQuadrupleScaleOperandSizes, BytecodeTraits_0_15_kSingleScaleOperandOffsets,
    BytecodeTraits_0_15_kSingleScaleOperandSizes, BytecodeTraits_0_22_kDoubleScaleOperandOffsets,
    BytecodeTraits_0_22_kDoubleScaleOperandSizes, BytecodeTraits_0_22_kOperandTypeInfos,
    BytecodeTraits_0_22_kOperandTypes, BytecodeTraits_0_22_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_0_22_kQuadrupleScaleOperandSizes, BytecodeTraits_0_22_kSingleScaleOperandOffsets,
    BytecodeTraits_0_22_kSingleScaleOperandSizes, BytecodeTraits_0_6_kDoubleScaleOperandOffsets,
    BytecodeTraits_0_6_kDoubleScaleOperandSizes, BytecodeTraits_0_6_kOperandTypeInfos,
    BytecodeTraits_0_6_kOperandTypes, BytecodeTraits_0_6_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_0_6_kQuadrupleScaleOperandSizes, BytecodeTraits_0_6_kSingleScaleOperandOffsets,
    BytecodeTraits_0_6_kSingleScaleOperandSizes, BytecodeTraits_0_8_15_15,
    BytecodeTraits_0_8_15_15_kDoubleScaleOperandSizes, BytecodeTraits_0_8_15_15_kOperandTypeInfos,
    BytecodeTraits_0_8_15_15_kOperandTypes, BytecodeTraits_0_8_15_15_kQuadrupleScaleOperandSizes,
    BytecodeTraits_0_8_15_15_kSingleScaleOperandSizes, BytecodeTraits_0_8_kDoubleScaleOperandOffsets,
    BytecodeTraits_0_8_kDoubleScaleOperandSizes, BytecodeTraits_0_8_kOperandTypeInfos,
    BytecodeTraits_0_8_kOperandTypes, BytecodeTraits_0_8_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_0_8_kQuadrupleScaleOperandSizes, BytecodeTraits_0_8_kSingleScaleOperandOffsets,
    BytecodeTraits_0_8_kSingleScaleOperandSizes, BytecodeTraits_1_10_kDoubleScaleOperandOffsets,
    BytecodeTraits_1_10_kDoubleScaleOperandSizes, BytecodeTraits_1_10_kOperandTypeInfos,
    BytecodeTraits_1_10_kOperandTypes, BytecodeTraits_1_10_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_1_10_kQuadrupleScaleOperandSizes, BytecodeTraits_1_10_kSingleScaleOperandOffsets,
    BytecodeTraits_1_10_kSingleScaleOperandSizes, BytecodeTraits_1_12_kDoubleScaleOperandOffsets,
    BytecodeTraits_1_12_kDoubleScaleOperandSizes, BytecodeTraits_1_12_kOperandTypeInfos,
    BytecodeTraits_1_12_kOperandTypes, BytecodeTraits_1_12_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_1_12_kQuadrupleScaleOperandSizes, BytecodeTraits_1_12_kSingleScaleOperandOffsets,
    BytecodeTraits_1_12_kSingleScaleOperandSizes, BytecodeTraits_1_15_16_13_12,
    BytecodeTraits_1_15_16_13_12_kDoubleScaleOperandSizes, BytecodeTraits_1_15_16_13_12_kOperandTypeInfos,
    BytecodeTraits_1_15_16_13_12_kOperandTypes, BytecodeTraits_1_15_16_13_12_kQuadrupleScaleOperandSizes,
    BytecodeTraits_1_15_16_13_12_kSingleScaleOperandSizes, BytecodeTraits_1_18_kDoubleScaleOperandOffsets,
    BytecodeTraits_1_18_kDoubleScaleOperandSizes, BytecodeTraits_1_18_kOperandTypeInfos,
    BytecodeTraits_1_18_kOperandTypes, BytecodeTraits_1_18_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_1_18_kQuadrupleScaleOperandSizes, BytecodeTraits_1_18_kSingleScaleOperandOffsets,
    BytecodeTraits_1_18_kSingleScaleOperandSizes, BytecodeTraits_1_8_12_14,
    BytecodeTraits_1_8_12_14_kDoubleScaleOperandSizes, BytecodeTraits_1_8_12_14_kOperandTypeInfos,
    BytecodeTraits_1_8_12_14_kOperandTypes, BytecodeTraits_1_8_12_14_kQuadrupleScaleOperandSizes,
    BytecodeTraits_1_8_12_14_kSingleScaleOperandSizes, BytecodeTraits_1_8_kDoubleScaleOperandOffsets,
    BytecodeTraits_1_8_kDoubleScaleOperandSizes, BytecodeTraits_1_8_kOperandTypeInfos,
    BytecodeTraits_1_8_kOperandTypes, BytecodeTraits_1_8_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_1_8_kQuadrupleScaleOperandSizes, BytecodeTraits_1_8_kSingleScaleOperandOffsets,
    BytecodeTraits_1_8_kSingleScaleOperandSizes, BytecodeTraits_2_10_kDoubleScaleOperandOffsets,
    BytecodeTraits_2_10_kDoubleScaleOperandSizes, BytecodeTraits_2_10_kOperandTypeInfos,
    BytecodeTraits_2_10_kOperandTypes, BytecodeTraits_2_10_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_2_10_kQuadrupleScaleOperandSizes, BytecodeTraits_2_10_kSingleScaleOperandOffsets,
    BytecodeTraits_2_10_kSingleScaleOperandSizes, BytecodeTraits_2_14_kDoubleScaleOperandOffsets,
    BytecodeTraits_2_14_kDoubleScaleOperandSizes, BytecodeTraits_2_14_kOperandTypeInfos,
    BytecodeTraits_2_14_kOperandTypes, BytecodeTraits_2_14_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_2_14_kQuadrupleScaleOperandSizes, BytecodeTraits_2_14_kSingleScaleOperandOffsets,
    BytecodeTraits_2_14_kSingleScaleOperandSizes, BytecodeTraits_2_15_15_15_15_9,
    BytecodeTraits_2_15_15_15_15_9_kDoubleScaleOperandSizes, BytecodeTraits_2_15_15_15_15_9_kOperandTypeInfos,
    BytecodeTraits_2_15_15_15_15_9_kOperandTypes, BytecodeTraits_2_15_15_15_15_9_kQuadrupleScaleOperandSizes,
    BytecodeTraits_2_15_15_15_15_9_kSingleScaleOperandSizes, BytecodeTraits_2_15_15_17_9,
    BytecodeTraits_2_15_15_17_9_kDoubleScaleOperandSizes, BytecodeTraits_2_15_15_17_9_kOperandTypeInfos,
    BytecodeTraits_2_15_15_17_9_kOperandTypes, BytecodeTraits_2_15_15_17_9_kQuadrupleScaleOperandSizes,
    BytecodeTraits_2_15_15_17_9_kSingleScaleOperandSizes, BytecodeTraits_2_15_19_13,
    BytecodeTraits_2_15_19_13_kDoubleScaleOperandSizes, BytecodeTraits_2_15_19_13_kOperandTypeInfos,
    BytecodeTraits_2_15_19_13_kOperandTypes, BytecodeTraits_2_15_19_13_kQuadrupleScaleOperandSizes,
    BytecodeTraits_2_15_19_13_kSingleScaleOperandSizes, BytecodeTraits_2_15_1_9,
    BytecodeTraits_2_15_1_9_kDoubleScaleOperandOffsets, BytecodeTraits_2_15_1_9_kDoubleScaleOperandSizes,
    BytecodeTraits_2_15_1_9_kOperandTypeInfos, BytecodeTraits_2_15_1_9_kOperandTypes,
    BytecodeTraits_2_15_1_9_kQuadrupleScaleOperandOffsets, BytecodeTraits_2_15_1_9_kQuadrupleScaleOperandSizes,
    BytecodeTraits_2_15_1_9_kSingleScaleOperandSizes, BytecodeTraits_2_15_8,
    BytecodeTraits_2_15_8_kDoubleScaleOperandSizes, BytecodeTraits_2_15_8_kOperandTypeInfos,
    BytecodeTraits_2_15_8_kOperandTypes, BytecodeTraits_2_15_8_kQuadrupleScaleOperandSizes,
    BytecodeTraits_2_15_8_kSingleScaleOperandSizes, BytecodeTraits_2_15_9_9,
    BytecodeTraits_2_15_9_9_kDoubleScaleOperandSizes, BytecodeTraits_2_15_9_9_kOperandTypeInfos,
    BytecodeTraits_2_15_9_9_kOperandTypes, BytecodeTraits_2_15_9_9_kQuadrupleScaleOperandSizes,
    BytecodeTraits_2_15_9_9_kSingleScaleOperandSizes, BytecodeTraits_2_15_kDoubleScaleOperandOffsets,
    BytecodeTraits_2_15_kDoubleScaleOperandSizes, BytecodeTraits_2_15_kOperandTypeInfos,
    BytecodeTraits_2_15_kOperandTypes, BytecodeTraits_2_15_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_2_15_kQuadrupleScaleOperandSizes, BytecodeTraits_2_15_kSingleScaleOperandOffsets,
    BytecodeTraits_2_15_kSingleScaleOperandSizes, BytecodeTraits_2_3_16_13,
    BytecodeTraits_2_3_16_13_kDoubleScaleOperandSizes, BytecodeTraits_2_3_16_13_kOperandTypeInfos,
    BytecodeTraits_2_3_16_13_kOperandTypes, BytecodeTraits_2_3_16_13_kQuadrupleScaleOperandSizes,
    BytecodeTraits_2_3_16_13_kSingleScaleOperandSizes, BytecodeTraits_2_4_16_13,
    BytecodeTraits_2_4_16_13_kDoubleScaleOperandSizes, BytecodeTraits_2_4_16_13_kOperandTypeInfos,
    BytecodeTraits_2_4_16_13_kOperandTypes, BytecodeTraits_2_4_16_13_kQuadrupleScaleOperandSizes,
    BytecodeTraits_2_4_16_13_kSingleScaleOperandSizes, BytecodeTraits_2_5_16_13,
    BytecodeTraits_2_5_16_13_kDoubleScaleOperandSizes, BytecodeTraits_2_5_16_13_kOperandTypeInfos,
    BytecodeTraits_2_5_16_13_kOperandTypes, BytecodeTraits_2_5_16_13_kQuadrupleScaleOperandSizes,
    BytecodeTraits_2_5_16_13_kSingleScaleOperandSizes, BytecodeTraits_2_8_10_12,
    BytecodeTraits_2_8_10_12_kDoubleScaleOperandSizes, BytecodeTraits_2_8_10_12_kOperandTypeInfos,
    BytecodeTraits_2_8_10_12_kOperandTypes, BytecodeTraits_2_8_10_12_kQuadrupleScaleOperandSizes,
    BytecodeTraits_2_8_10_12_kSingleScaleOperandSizes, BytecodeTraits_2_8_12,
    BytecodeTraits_2_8_12_kDoubleScaleOperandSizes, BytecodeTraits_2_8_12_kOperandTypeInfos,
    BytecodeTraits_2_8_12_kOperandTypes, BytecodeTraits_2_8_12_kQuadrupleScaleOperandSizes,
    BytecodeTraits_2_8_12_kSingleScaleOperandSizes, BytecodeTraits_2_8_9_1, BytecodeTraits_2_8_9_12,
    BytecodeTraits_2_8_9_12_kDoubleScaleOperandSizes, BytecodeTraits_2_8_9_12_kOperandTypeInfos,
    BytecodeTraits_2_8_9_12_kOperandTypes, BytecodeTraits_2_8_9_12_kQuadrupleScaleOperandSizes,
    BytecodeTraits_2_8_9_12_kSingleScaleOperandSizes, BytecodeTraits_2_8_9_1_kDoubleScaleOperandSizes,
    BytecodeTraits_2_8_9_1_kOperandTypeInfos, BytecodeTraits_2_8_9_1_kOperandTypes,
    BytecodeTraits_2_8_9_1_kQuadrupleScaleOperandSizes, BytecodeTraits_2_8_9_1_kSingleScaleOperandSizes,
    BytecodeTraits_2_8_9_2, BytecodeTraits_2_8_9_2_kDoubleScaleOperandSizes, BytecodeTraits_2_8_9_2_kOperandTypeInfos,
    BytecodeTraits_2_8_9_2_kOperandTypes, BytecodeTraits_2_8_9_2_kQuadrupleScaleOperandSizes,
    BytecodeTraits_2_8_9_2_kSingleScaleOperandSizes, BytecodeTraits_2_8_kDoubleScaleOperandOffsets,
    BytecodeTraits_2_8_kDoubleScaleOperandSizes, BytecodeTraits_2_8_kOperandTypeInfos,
    BytecodeTraits_2_8_kOperandTypes, BytecodeTraits_2_8_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_2_8_kQuadrupleScaleOperandSizes, BytecodeTraits_2_8_kSingleScaleOperandOffsets,
    BytecodeTraits_2_8_kSingleScaleOperandSizes, BytecodeTraits_2_9_kDoubleScaleOperandOffsets,
    BytecodeTraits_2_9_kDoubleScaleOperandSizes, BytecodeTraits_2_9_kOperandTypeInfos,
    BytecodeTraits_2_9_kOperandTypes, BytecodeTraits_2_9_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_2_9_kQuadrupleScaleOperandSizes, BytecodeTraits_2_9_kSingleScaleOperandOffsets,
    BytecodeTraits_2_9_kSingleScaleOperandSizes, BytecodeTraits_3_14_7, BytecodeTraits_3_14_7_kDoubleScaleOperandSizes,
    BytecodeTraits_3_14_7_kOperandTypeInfos, BytecodeTraits_3_14_7_kOperandTypes,
    BytecodeTraits_3_14_7_kQuadrupleScaleOperandSizes, BytecodeTraits_3_14_7_kSingleScaleOperandSizes,
    BytecodeTraits_3_15_15, BytecodeTraits_3_15_15_15, BytecodeTraits_3_15_15_15_15,
    BytecodeTraits_3_15_15_15_15_kDoubleScaleOperandSizes, BytecodeTraits_3_15_15_15_15_kOperandTypeInfos,
    BytecodeTraits_3_15_15_15_15_kOperandTypes, BytecodeTraits_3_15_15_15_15_kQuadrupleScaleOperandSizes,
    BytecodeTraits_3_15_15_15_15_kSingleScaleOperandSizes, BytecodeTraits_3_15_15_15_kDoubleScaleOperandSizes,
    BytecodeTraits_3_15_15_15_kOperandTypeInfos, BytecodeTraits_3_15_15_15_kOperandTypes,
    BytecodeTraits_3_15_15_15_kQuadrupleScaleOperandSizes, BytecodeTraits_3_15_15_15_kSingleScaleOperandSizes,
    BytecodeTraits_3_15_15_kDoubleScaleOperandSizes, BytecodeTraits_3_15_15_kOperandTypeInfos,
    BytecodeTraits_3_15_15_kOperandTypes, BytecodeTraits_3_15_15_kQuadrupleScaleOperandSizes,
    BytecodeTraits_3_15_15_kSingleScaleOperandSizes, BytecodeTraits_3_15_7,
    BytecodeTraits_3_15_7_kDoubleScaleOperandSizes, BytecodeTraits_3_15_7_kOperandTypeInfos,
    BytecodeTraits_3_15_7_kOperandTypes, BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes,
    BytecodeTraits_3_15_7_kSingleScaleOperandSizes, BytecodeTraits_3_15_9_1,
    BytecodeTraits_3_15_9_1_kDoubleScaleOperandSizes, BytecodeTraits_3_15_9_1_kOperandTypeInfos,
    BytecodeTraits_3_15_9_1_kOperandTypes, BytecodeTraits_3_15_9_1_kQuadrupleScaleOperandSizes,
    BytecodeTraits_3_15_9_1_kSingleScaleOperandSizes, BytecodeTraits_3_15_kDoubleScaleOperandOffsets,
    BytecodeTraits_3_15_kDoubleScaleOperandSizes, BytecodeTraits_3_15_kOperandTypeInfos,
    BytecodeTraits_3_15_kOperandTypes, BytecodeTraits_3_15_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_3_15_kQuadrupleScaleOperandSizes, BytecodeTraits_3_15_kSingleScaleOperandOffsets,
    BytecodeTraits_3_15_kSingleScaleOperandSizes, BytecodeTraits_3_1_kDoubleScaleOperandOffsets,
    BytecodeTraits_3_1_kDoubleScaleOperandSizes, BytecodeTraits_3_1_kOperandTypeInfos,
    BytecodeTraits_3_1_kOperandTypes, BytecodeTraits_3_1_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_3_1_kQuadrupleScaleOperandSizes, BytecodeTraits_3_1_kSingleScaleOperandOffsets,
    BytecodeTraits_3_1_kSingleScaleOperandSizes, BytecodeTraits_3_4_15_15, BytecodeTraits_3_4_15_15_15,
    BytecodeTraits_3_4_15_15_15_kDoubleScaleOperandSizes, BytecodeTraits_3_4_15_15_15_kOperandTypeInfos,
    BytecodeTraits_3_4_15_15_15_kOperandTypes, BytecodeTraits_3_4_15_15_15_kQuadrupleScaleOperandSizes,
    BytecodeTraits_3_4_15_15_15_kSingleScaleOperandSizes, BytecodeTraits_3_4_15_15_kDoubleScaleOperandSizes,
    BytecodeTraits_3_4_15_15_kOperandTypeInfos, BytecodeTraits_3_4_15_15_kOperandTypes,
    BytecodeTraits_3_4_15_15_kQuadrupleScaleOperandSizes, BytecodeTraits_3_4_15_15_kSingleScaleOperandSizes,
    BytecodeTraits_3_7_kDoubleScaleOperandOffsets, BytecodeTraits_3_7_kDoubleScaleOperandSizes,
    BytecodeTraits_3_7_kOperandTypeInfos, BytecodeTraits_3_7_kOperandTypes,
    BytecodeTraits_3_7_kQuadrupleScaleOperandOffsets, BytecodeTraits_3_7_kQuadrupleScaleOperandSizes,
    BytecodeTraits_3_7_kSingleScaleOperandOffsets, BytecodeTraits_3_7_kSingleScaleOperandSizes, BytecodeTraits_3_8_1,
    BytecodeTraits_3_8_1_kDoubleScaleOperandSizes, BytecodeTraits_3_8_1_kOperandTypeInfos,
    BytecodeTraits_3_8_1_kOperandTypes, BytecodeTraits_3_8_1_kQuadrupleScaleOperandSizes,
    BytecodeTraits_3_8_1_kSingleScaleOperandSizes, BytecodeTraits_3_9_kDoubleScaleOperandOffsets,
    BytecodeTraits_3_9_kDoubleScaleOperandSizes, BytecodeTraits_3_9_kOperandTypeInfos,
    BytecodeTraits_3_9_kOperandTypes, BytecodeTraits_3_9_kQuadrupleScaleOperandOffsets,
    BytecodeTraits_3_9_kQuadrupleScaleOperandSizes, BytecodeTraits_3_9_kSingleScaleOperandOffsets,
    BytecodeTraits_3_9_kSingleScaleOperandSizes, BytecodeTraits_4_12_14_9,
    BytecodeTraits_4_12_14_9_kDoubleScaleOperandSizes, BytecodeTraits_4_12_14_9_kOperandTypeInfos,
    BytecodeTraits_4_12_14_9_kOperandTypes, BytecodeTraits_4_12_14_9_kQuadrupleScaleOperandSizes,
    BytecodeTraits_4_12_14_9_kSingleScaleOperandSizes, BytecodeTraits_4_4_16_13_20,
    BytecodeTraits_4_4_16_13_20_kDoubleScaleOperandSizes, BytecodeTraits_4_4_16_13_20_kOperandTypeInfos,
    BytecodeTraits_4_4_16_13_20_kOperandTypes, BytecodeTraits_4_4_16_13_20_kQuadrupleScaleOperandSizes,
    BytecodeTraits_4_4_16_13_20_kSingleScaleOperandSizes, BytecodeTraits_5_19_13,
    BytecodeTraits_5_19_13_kDoubleScaleOperandSizes, BytecodeTraits_5_19_13_kOperandTypeInfos,
    BytecodeTraits_5_19_13_kOperandTypes, BytecodeTraits_5_19_13_kQuadrupleScaleOperandSizes,
    BytecodeTraits_5_19_13_kSingleScaleOperandSizes, BytecodeTraits_5_21_9,
    BytecodeTraits_5_21_9_kDoubleScaleOperandSizes, BytecodeTraits_5_21_9_kOperandTypeInfos,
    BytecodeTraits_5_21_9_kOperandTypes, BytecodeTraits_5_21_9_kQuadrupleScaleOperandSizes,
    BytecodeTraits_5_21_9_kSingleScaleOperandSizes, OperandScaler, OperandTypeInfoTraits_0, OperandTypeInfoTraits_1,
    OperandTypeInfoTraits_2, OperandTypeInfoTraits_3, OperandTypeInfoTraits_4, interpreter_BytecodeTraits_c32bd,
    interpreter_BytecodeTraits_d28ad, interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_0f4ff,
    interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4,
    interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10,
    interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0,
    interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_60659,
    interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_f16ef,
    interpreter_BytecodeTraits_kDoubleScaleOperandSizes_222d0,
    interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3796b,
    interpreter_BytecodeTraits_kDoubleScaleOperandSizes_37b19,
    interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3d3b5,
    interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3e086,
    interpreter_BytecodeTraits_kDoubleScaleOperandSizes_80cef,
    interpreter_BytecodeTraits_kDoubleScaleOperandSizes_80ff9,
    interpreter_BytecodeTraits_kDoubleScaleOperandSizes_c806b,
    interpreter_BytecodeTraits_kDoubleScaleOperandSizes_cdec4,
    interpreter_BytecodeTraits_kDoubleScaleOperandSizes_f7320, interpreter_BytecodeTraits_kOperandTypeInfos_05cf2,
    interpreter_BytecodeTraits_kOperandTypeInfos_3e6fe, interpreter_BytecodeTraits_kOperandTypeInfos_5735b,
    interpreter_BytecodeTraits_kOperandTypeInfos_74e5f, interpreter_BytecodeTraits_kOperandTypeInfos_8c111,
    interpreter_BytecodeTraits_kOperandTypeInfos_a5d8f, interpreter_BytecodeTraits_kOperandTypeInfos_b233c,
    interpreter_BytecodeTraits_kOperandTypeInfos_b24cc, interpreter_BytecodeTraits_kOperandTypeInfos_b380a,
    interpreter_BytecodeTraits_kOperandTypeInfos_ed226, interpreter_BytecodeTraits_kOperandTypes_051a3,
    interpreter_BytecodeTraits_kOperandTypes_08e47, interpreter_BytecodeTraits_kOperandTypes_0f34a,
    interpreter_BytecodeTraits_kOperandTypes_15452, interpreter_BytecodeTraits_kOperandTypes_5b416,
    interpreter_BytecodeTraits_kOperandTypes_83a37, interpreter_BytecodeTraits_kOperandTypes_89b2b,
    interpreter_BytecodeTraits_kOperandTypes_b23dc, interpreter_BytecodeTraits_kOperandTypes_cc0d3,
    interpreter_BytecodeTraits_kOperandTypes_e9bb0, interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_024e3,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_596fb,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_947c8,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_bd353,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e6ac3,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_fdb96,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_12eca,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_213ba,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_2974d,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_36b00,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_41a9f,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_49020,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_8ac46,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_a3e9d,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_cb539,
    interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_d9f72,
    interpreter_BytecodeTraits_kSingleScaleOperandOffsets_1b92f,
    interpreter_BytecodeTraits_kSingleScaleOperandOffsets_a08e0,
    interpreter_BytecodeTraits_kSingleScaleOperandOffsets_a25cf,
    interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d,
    interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541,
    interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533,
    interpreter_BytecodeTraits_kSingleScaleOperandSizes_0614a,
    interpreter_BytecodeTraits_kSingleScaleOperandSizes_150e5,
    interpreter_BytecodeTraits_kSingleScaleOperandSizes_3cc55,
    interpreter_BytecodeTraits_kSingleScaleOperandSizes_59914,
    interpreter_BytecodeTraits_kSingleScaleOperandSizes_78e27,
    interpreter_BytecodeTraits_kSingleScaleOperandSizes_b8a01,
    interpreter_BytecodeTraits_kSingleScaleOperandSizes_d9c58,
    interpreter_BytecodeTraits_kSingleScaleOperandSizes_dfb4c,
    interpreter_BytecodeTraits_kSingleScaleOperandSizes_f42b1,
    interpreter_BytecodeTraits_kSingleScaleOperandSizes_f8467, interpreter_kDoubleScaleSize_0a3e0,
    interpreter_kDoubleScaleSize_1c2da, interpreter_kDoubleScaleSize_1f2a5, interpreter_kDoubleScaleSize_2e73d,
    interpreter_kDoubleScaleSize_3d50d, interpreter_kDoubleScaleSize_4011f, interpreter_kDoubleScaleSize_4f14b,
    interpreter_kDoubleScaleSize_51230, interpreter_kDoubleScaleSize_5f518, interpreter_kDoubleScaleSize_7a7fd,
    interpreter_kDoubleScaleSize_861ba, interpreter_kDoubleScaleSize_a3e54, interpreter_kDoubleScaleSize_c7fae,
    interpreter_kDoubleScaleSize_c84a3, interpreter_kDoubleScaleSize_f8afd, interpreter_kDoubleScaleSize_fc4b6,
    interpreter_kImplicitRegisterUse_20876, interpreter_kImplicitRegisterUse_2ae09,
    interpreter_kImplicitRegisterUse_8a0ed, interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_dc4df, interpreter_kImplicitRegisterUse_fcd97, interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_3e8c1, interpreter_kOperandCount_77687, interpreter_kOperandCount_98da1,
    interpreter_kOperandCount_de7d5, interpreter_kOperandCount_fb53e, interpreter_kQuadrupleScaleSize_2c503,
    interpreter_kQuadrupleScaleSize_32221, interpreter_kQuadrupleScaleSize_3d50b,
    interpreter_kQuadrupleScaleSize_691a0, interpreter_kQuadrupleScaleSize_82469,
    interpreter_kQuadrupleScaleSize_84441, interpreter_kQuadrupleScaleSize_850c1,
    interpreter_kQuadrupleScaleSize_991c9, interpreter_kQuadrupleScaleSize_9fbfc,
    interpreter_kQuadrupleScaleSize_a13ba, interpreter_kQuadrupleScaleSize_a767a,
    interpreter_kQuadrupleScaleSize_c1330, interpreter_kQuadrupleScaleSize_cdb67,
    interpreter_kQuadrupleScaleSize_e5b22, interpreter_kQuadrupleScaleSize_f2281,
    interpreter_kQuadrupleScaleSize_ff2a4, interpreter_kSingleScaleSize_09d9c, interpreter_kSingleScaleSize_12f64,
    interpreter_kSingleScaleSize_1dd1a, interpreter_kSingleScaleSize_20d78, interpreter_kSingleScaleSize_22369,
    interpreter_kSingleScaleSize_25611, interpreter_kSingleScaleSize_310ea, interpreter_kSingleScaleSize_3f79c,
    interpreter_kSingleScaleSize_43ada, interpreter_kSingleScaleSize_5c0ad, interpreter_kSingleScaleSize_9b2e4,
    interpreter_kSingleScaleSize_9cc84, interpreter_kSingleScaleSize_9dc55, interpreter_kSingleScaleSize_bb30b,
    interpreter_kSingleScaleSize_db0cb, interpreter_kSingleScaleSize_e49db,
};

/// clang-format off
pub static Bytecodes_kOperandTypes: rt::Const<[*const OperandType; 217]> = rt::Const::new([
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    BytecodeTraits_3_15_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_15_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_15_15_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_15_15_15_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_4_15_15_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_4_15_15_15_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_15_kOperandTypes.p() as *const OperandType,
    std::ptr::null::<OperandType>(),
    BytecodeTraits_2_14_kOperandTypes.p() as *const OperandType,
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    BytecodeTraits_2_8_kOperandTypes.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_15452.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_15452.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_15452.p() as *const OperandType,
    BytecodeTraits_2_10_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_10_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_10_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_18_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_0_15_18_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_18_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_0_15_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_kOperandTypes.p() as *const OperandType,
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    BytecodeTraits_3_1_kOperandTypes.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_08e47.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_08e47.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_08e47.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_15452.p() as *const OperandType,
    BytecodeTraits_1_10_kOperandTypes.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_15452.p() as *const OperandType,
    BytecodeTraits_1_10_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_8_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_8_10_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_8_10_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_8_9_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_8_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_8_10_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_8_10_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_8_9_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_8_1_kOperandTypes.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_051a3.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_051a3.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_89b2b.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_b23dc.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_e9bb0.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_83a37.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_83a37.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_051a3.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_051a3.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_051a3.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_cc0d3.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_0f34a.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_cc0d3.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_0f34a.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_08e47.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_e9bb0.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_9_1_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_14_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_14_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_14_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_14_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_14_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_14_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_14_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_14_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_14_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_14_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_14_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_14_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_7_kOperandTypes.p() as *const OperandType,
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    BytecodeTraits_3_9_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_18_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_0_15_15_20_kOperandTypes.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_5b416.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_5b416.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_cc0d3.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_b23dc.p() as *const OperandType,
    BytecodeTraits_2_15_15_15_15_9_kOperandTypes.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_5b416.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_89b2b.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_cc0d3.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_b23dc.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_5b416.p() as *const OperandType,
    BytecodeTraits_2_4_16_13_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_4_4_16_13_20_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_5_16_13_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_3_16_13_kOperandTypes.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_5b416.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_5b416.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_89b2b.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_15_7_kOperandTypes.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_89b2b.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_89b2b.p() as *const OperandType,
    std::ptr::null::<OperandType>(),
    BytecodeTraits_3_9_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_3_9_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_18_kOperandTypes.p() as *const OperandType,
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    BytecodeTraits_2_8_9_2_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_8_9_1_kOperandTypes.p() as *const OperandType,
    std::ptr::null::<OperandType>(),
    BytecodeTraits_2_9_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_8_9_1_kOperandTypes.p() as *const OperandType,
    std::ptr::null::<OperandType>(),
    BytecodeTraits_2_15_1_9_kOperandTypes.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_08e47.p() as *const OperandType,
    BytecodeTraits_2_8_9_1_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_8_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_15_8_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_8_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_8_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_8_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_15_8_kOperandTypes.p() as *const OperandType,
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    BytecodeTraits_4_12_14_9_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_0_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_0_8_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_8_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_8_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_8_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_8_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_8_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_8_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_8_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_8_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_0_8_15_15_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_8_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_8_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_0_12_15_15_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_8_12_14_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_15_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_5_21_9_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_15_15_17_9_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_0_22_kOperandTypes.p() as *const OperandType,
    interpreter_BytecodeTraits_kOperandTypes_cc0d3.p() as *const OperandType,
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    BytecodeTraits_1_8_kOperandTypes.p() as *const OperandType,
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    BytecodeTraits_0_15_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_0_15_8_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_1_15_16_13_12_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_15_19_13_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_2_15_9_9_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_5_19_13_kOperandTypes.p() as *const OperandType,
    std::ptr::null::<OperandType>(),
    BytecodeTraits_0_11_kOperandTypes.p() as *const OperandType,
    BytecodeTraits_0_6_kOperandTypes.p() as *const OperandType,
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
    std::ptr::null::<OperandType>(),
]);

pub static Bytecodes_kOperandTypeInfos: rt::Const<[*const OperandTypeInfo; 217]> = rt::Const::new([
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    BytecodeTraits_3_15_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_15_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_15_15_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_15_15_15_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_4_15_15_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_4_15_15_15_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_15_kOperandTypeInfos.p() as *const OperandTypeInfo,
    std::ptr::null::<OperandTypeInfo>(),
    BytecodeTraits_2_14_kOperandTypeInfos.p() as *const OperandTypeInfo,
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    BytecodeTraits_2_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_b24cc.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_b24cc.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_b24cc.p() as *const OperandTypeInfo,
    BytecodeTraits_2_10_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_10_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_10_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_18_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_0_15_18_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_18_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_0_15_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_kOperandTypeInfos.p() as *const OperandTypeInfo,
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    BytecodeTraits_3_1_kOperandTypeInfos.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_ed226.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_ed226.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_ed226.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_b24cc.p() as *const OperandTypeInfo,
    BytecodeTraits_1_10_kOperandTypeInfos.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_b24cc.p() as *const OperandTypeInfo,
    BytecodeTraits_1_10_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_8_10_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_8_10_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_8_9_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_8_10_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_8_10_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_8_9_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_8_1_kOperandTypeInfos.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_3e6fe.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_3e6fe.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_8c111.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_5735b.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_05cf2.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_b233c.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_b233c.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_3e6fe.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_3e6fe.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_3e6fe.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_a5d8f.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_74e5f.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_a5d8f.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_74e5f.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_ed226.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_05cf2.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_9_1_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_14_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_14_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_14_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_14_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_14_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_14_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_14_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_14_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_14_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_14_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_14_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_14_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    BytecodeTraits_3_9_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_18_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_0_15_15_20_kOperandTypeInfos.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_b380a.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_b380a.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_a5d8f.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_5735b.p() as *const OperandTypeInfo,
    BytecodeTraits_2_15_15_15_15_9_kOperandTypeInfos.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_b380a.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_8c111.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_a5d8f.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_5735b.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_b380a.p() as *const OperandTypeInfo,
    BytecodeTraits_2_4_16_13_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_4_4_16_13_20_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_5_16_13_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_3_16_13_kOperandTypeInfos.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_b380a.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_b380a.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_8c111.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_15_7_kOperandTypeInfos.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_8c111.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_8c111.p() as *const OperandTypeInfo,
    std::ptr::null::<OperandTypeInfo>(),
    BytecodeTraits_3_9_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_3_9_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_18_kOperandTypeInfos.p() as *const OperandTypeInfo,
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    BytecodeTraits_2_8_9_2_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_8_9_1_kOperandTypeInfos.p() as *const OperandTypeInfo,
    std::ptr::null::<OperandTypeInfo>(),
    BytecodeTraits_2_9_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_8_9_1_kOperandTypeInfos.p() as *const OperandTypeInfo,
    std::ptr::null::<OperandTypeInfo>(),
    BytecodeTraits_2_15_1_9_kOperandTypeInfos.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_ed226.p() as *const OperandTypeInfo,
    BytecodeTraits_2_8_9_1_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_15_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_8_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_8_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_8_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_15_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    BytecodeTraits_4_12_14_9_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_0_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_0_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_0_8_15_15_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_0_12_15_15_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_8_12_14_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_15_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_5_21_9_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_15_15_17_9_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_0_22_kOperandTypeInfos.p() as *const OperandTypeInfo,
    interpreter_BytecodeTraits_kOperandTypeInfos_a5d8f.p() as *const OperandTypeInfo,
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    BytecodeTraits_1_8_kOperandTypeInfos.p() as *const OperandTypeInfo,
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    BytecodeTraits_0_15_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_0_15_8_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_1_15_16_13_12_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_15_19_13_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_2_15_9_9_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_5_19_13_kOperandTypeInfos.p() as *const OperandTypeInfo,
    std::ptr::null::<OperandTypeInfo>(),
    BytecodeTraits_0_11_kOperandTypeInfos.p() as *const OperandTypeInfo,
    BytecodeTraits_0_6_kOperandTypeInfos.p() as *const OperandTypeInfo,
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
    std::ptr::null::<OperandTypeInfo>(),
]);

pub static Bytecodes_kOperandCount: rt::Const<[i32; 217]> = rt::Const::new([
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_98da1,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_98da1,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_98da1,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_fb53e,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_3e8c1,
    interpreter_kOperandCount_77687,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_171e9,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
    interpreter_kOperandCount_de7d5,
]);

pub static Bytecodes_kImplicitRegisterUse: rt::Const<[ImplicitRegisterUse; 217]> = rt::Const::new([
    interpreter_BytecodeTraits_c32bd::<0>::interpreter_kImplicitRegisterUse_51cc0,
    interpreter_BytecodeTraits_c32bd::<0>::interpreter_kImplicitRegisterUse_51cc0,
    interpreter_BytecodeTraits_c32bd::<3>::interpreter_kImplicitRegisterUse_ca328,
    interpreter_BytecodeTraits_c32bd::<3>::interpreter_kImplicitRegisterUse_ca328,
    interpreter_BytecodeTraits_c32bd::<3>::interpreter_kImplicitRegisterUse_ca328,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_BytecodeTraits_c32bd::<2>::interpreter_kImplicitRegisterUse_b9653,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_BytecodeTraits_c32bd::<2>::interpreter_kImplicitRegisterUse_b9653,
    interpreter_BytecodeTraits_c32bd::<2>::interpreter_kImplicitRegisterUse_b9653,
    interpreter_BytecodeTraits_c32bd::<2>::interpreter_kImplicitRegisterUse_b9653,
    interpreter_BytecodeTraits_c32bd::<2>::interpreter_kImplicitRegisterUse_b9653,
    interpreter_BytecodeTraits_c32bd::<2>::interpreter_kImplicitRegisterUse_b9653,
    interpreter_BytecodeTraits_c32bd::<2>::interpreter_kImplicitRegisterUse_b9653,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_fcd97,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_fcd97,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_BytecodeTraits_c32bd::<3>::interpreter_kImplicitRegisterUse_ca328,
    interpreter_BytecodeTraits_c32bd::<3>::interpreter_kImplicitRegisterUse_ca328,
    interpreter_BytecodeTraits_c32bd::<3>::interpreter_kImplicitRegisterUse_ca328,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_2ae09,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_2ae09,
    interpreter_kImplicitRegisterUse_2ae09,
    interpreter_kImplicitRegisterUse_2ae09,
    interpreter_kImplicitRegisterUse_2ae09,
    interpreter_kImplicitRegisterUse_2ae09,
    interpreter_kImplicitRegisterUse_2ae09,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_2ae09,
    interpreter_kImplicitRegisterUse_2ae09,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_BytecodeTraits_c32bd::<3>::interpreter_kImplicitRegisterUse_ca328,
    interpreter_BytecodeTraits_c32bd::<3>::interpreter_kImplicitRegisterUse_ca328,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_fcd97,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_dc4df,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_BytecodeTraits_c32bd::<3>::interpreter_kImplicitRegisterUse_ca328,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_aec5d,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_BytecodeTraits_c32bd::<3>::interpreter_kImplicitRegisterUse_ca328,
    interpreter_BytecodeTraits_c32bd::<3>::interpreter_kImplicitRegisterUse_ca328,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_BytecodeTraits_c32bd::<3>::interpreter_kImplicitRegisterUse_ca328,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_BytecodeTraits_c32bd::<2>::interpreter_kImplicitRegisterUse_b9653,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_BytecodeTraits_c32bd::<2>::interpreter_kImplicitRegisterUse_b9653,
    interpreter_BytecodeTraits_c32bd::<2>::interpreter_kImplicitRegisterUse_b9653,
    interpreter_BytecodeTraits_c32bd::<2>::interpreter_kImplicitRegisterUse_b9653,
    interpreter_kImplicitRegisterUse_dc4df,
    interpreter_kImplicitRegisterUse_fcd97,
    interpreter_kImplicitRegisterUse_fcd97,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_fcd97,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_fcd97,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_2ae09,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_fcd97,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_BytecodeTraits_c32bd::<3>::interpreter_kImplicitRegisterUse_ca328,
    interpreter_BytecodeTraits_c32bd::<1>::interpreter_kImplicitRegisterUse_d8f8d,
    interpreter_BytecodeTraits_c32bd::<1>::interpreter_kImplicitRegisterUse_d8f8d,
    interpreter_BytecodeTraits_c32bd::<1>::interpreter_kImplicitRegisterUse_d8f8d,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_BytecodeTraits_c32bd::<1>::interpreter_kImplicitRegisterUse_d8f8d,
    interpreter_BytecodeTraits_c32bd::<1>::interpreter_kImplicitRegisterUse_d8f8d,
    interpreter_kImplicitRegisterUse_fcd97,
    interpreter_kImplicitRegisterUse_fcd97,
    interpreter_kImplicitRegisterUse_20876,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_8a0ed,
    interpreter_kImplicitRegisterUse_2ae09,
    interpreter_BytecodeTraits_c32bd::<4>::interpreter_kImplicitRegisterUse_dffc1,
    interpreter_kImplicitRegisterUse_fcd97,
    interpreter_kImplicitRegisterUse_fcd97,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<9>::interpreter_kImplicitRegisterUse_601d2,
    interpreter_BytecodeTraits_c32bd::<0>::interpreter_kImplicitRegisterUse_51cc0,
]);

pub static Bytecodes_kBytecodeSizes: rt::Const<[[u8; Bytecodes::kBytecodeCount as usize]; 3]> = rt::Const::new([
    [
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_5c0ad as u8,
        BytecodeTraits_3_15_15::interpreter_kSingleScaleSize_98497 as u8,
        BytecodeTraits_3_15_15_15::interpreter_kSingleScaleSize_a7c6e as u8,
        BytecodeTraits_3_15_15_15_15::interpreter_kSingleScaleSize_e112d as u8,
        BytecodeTraits_3_4_15_15::interpreter_kSingleScaleSize_50c0b as u8,
        BytecodeTraits_3_4_15_15_15::interpreter_kSingleScaleSize_3ea5d as u8,
        interpreter_kSingleScaleSize_5c0ad as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_BytecodeTraits_d28ad::<2, 14>::interpreter_kSingleScaleSize_2ceca as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        interpreter_kSingleScaleSize_bb30b as u8,
        interpreter_kSingleScaleSize_bb30b as u8,
        interpreter_kSingleScaleSize_bb30b as u8,
        interpreter_kSingleScaleSize_9b2e4 as u8,
        interpreter_kSingleScaleSize_9b2e4 as u8,
        interpreter_kSingleScaleSize_9b2e4 as u8,
        interpreter_BytecodeTraits_d28ad::<1, 18>::interpreter_kSingleScaleSize_28be3 as u8,
        BytecodeTraits_0_15_18::interpreter_kSingleScaleSize_4e70b as u8,
        interpreter_BytecodeTraits_d28ad::<1, 18>::interpreter_kSingleScaleSize_28be3 as u8,
        interpreter_kSingleScaleSize_5c0ad as u8,
        interpreter_kSingleScaleSize_5c0ad as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_BytecodeTraits_d28ad::<3, 1>::interpreter_kSingleScaleSize_03756 as u8,
        interpreter_kSingleScaleSize_310ea as u8,
        interpreter_kSingleScaleSize_310ea as u8,
        interpreter_kSingleScaleSize_310ea as u8,
        interpreter_kSingleScaleSize_bb30b as u8,
        interpreter_kSingleScaleSize_9b2e4 as u8,
        interpreter_kSingleScaleSize_bb30b as u8,
        interpreter_kSingleScaleSize_9b2e4 as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        BytecodeTraits_2_8_10_12::interpreter_kSingleScaleSize_a09bc as u8,
        BytecodeTraits_2_8_10_12::interpreter_kSingleScaleSize_a09bc as u8,
        BytecodeTraits_2_8_9_12::interpreter_kSingleScaleSize_40c39 as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        BytecodeTraits_2_8_10_12::interpreter_kSingleScaleSize_a09bc as u8,
        BytecodeTraits_2_8_10_12::interpreter_kSingleScaleSize_a09bc as u8,
        BytecodeTraits_2_8_9_12::interpreter_kSingleScaleSize_40c39 as u8,
        BytecodeTraits_3_8_1::interpreter_kSingleScaleSize_13e66 as u8,
        interpreter_kSingleScaleSize_9cc84 as u8,
        interpreter_kSingleScaleSize_9cc84 as u8,
        interpreter_kSingleScaleSize_db0cb as u8,
        interpreter_kSingleScaleSize_20d78 as u8,
        interpreter_kSingleScaleSize_43ada as u8,
        interpreter_kSingleScaleSize_3f79c as u8,
        interpreter_kSingleScaleSize_3f79c as u8,
        interpreter_kSingleScaleSize_9cc84 as u8,
        interpreter_kSingleScaleSize_9cc84 as u8,
        interpreter_kSingleScaleSize_9cc84 as u8,
        interpreter_kSingleScaleSize_25611 as u8,
        interpreter_kSingleScaleSize_e49db as u8,
        interpreter_kSingleScaleSize_25611 as u8,
        interpreter_kSingleScaleSize_e49db as u8,
        interpreter_kSingleScaleSize_310ea as u8,
        interpreter_kSingleScaleSize_43ada as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_9_1::interpreter_kSingleScaleSize_aae8f as u8,
        BytecodeTraits_3_14_7::interpreter_kSingleScaleSize_95508 as u8,
        BytecodeTraits_3_14_7::interpreter_kSingleScaleSize_95508 as u8,
        BytecodeTraits_3_14_7::interpreter_kSingleScaleSize_95508 as u8,
        BytecodeTraits_3_14_7::interpreter_kSingleScaleSize_95508 as u8,
        BytecodeTraits_3_14_7::interpreter_kSingleScaleSize_95508 as u8,
        BytecodeTraits_3_14_7::interpreter_kSingleScaleSize_95508 as u8,
        BytecodeTraits_3_14_7::interpreter_kSingleScaleSize_95508 as u8,
        BytecodeTraits_3_14_7::interpreter_kSingleScaleSize_95508 as u8,
        BytecodeTraits_3_14_7::interpreter_kSingleScaleSize_95508 as u8,
        BytecodeTraits_3_14_7::interpreter_kSingleScaleSize_95508 as u8,
        BytecodeTraits_3_14_7::interpreter_kSingleScaleSize_95508 as u8,
        BytecodeTraits_3_14_7::interpreter_kSingleScaleSize_95508 as u8,
        interpreter_BytecodeTraits_d28ad::<3, 7>::interpreter_kSingleScaleSize_5bb29 as u8,
        interpreter_BytecodeTraits_d28ad::<3, 7>::interpreter_kSingleScaleSize_5bb29 as u8,
        interpreter_BytecodeTraits_d28ad::<3, 7>::interpreter_kSingleScaleSize_5bb29 as u8,
        interpreter_BytecodeTraits_d28ad::<3, 7>::interpreter_kSingleScaleSize_5bb29 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_22369 as u8,
        interpreter_kSingleScaleSize_5c0ad as u8,
        interpreter_kSingleScaleSize_5c0ad as u8,
        interpreter_BytecodeTraits_d28ad::<1, 18>::interpreter_kSingleScaleSize_28be3 as u8,
        BytecodeTraits_0_15_15_20::interpreter_kSingleScaleSize_e67ef as u8,
        interpreter_kSingleScaleSize_1dd1a as u8,
        interpreter_kSingleScaleSize_1dd1a as u8,
        interpreter_kSingleScaleSize_25611 as u8,
        interpreter_kSingleScaleSize_20d78 as u8,
        BytecodeTraits_2_15_15_15_15_9::kSingleScaleSize as u8,
        interpreter_kSingleScaleSize_1dd1a as u8,
        interpreter_kSingleScaleSize_db0cb as u8,
        interpreter_kSingleScaleSize_25611 as u8,
        interpreter_kSingleScaleSize_20d78 as u8,
        interpreter_kSingleScaleSize_1dd1a as u8,
        BytecodeTraits_2_4_16_13::interpreter_kSingleScaleSize_28f0b as u8,
        BytecodeTraits_4_4_16_13_20::interpreter_kSingleScaleSize_5c323 as u8,
        BytecodeTraits_2_5_16_13::interpreter_kSingleScaleSize_3fc4b as u8,
        BytecodeTraits_2_3_16_13::interpreter_kSingleScaleSize_e3502 as u8,
        interpreter_kSingleScaleSize_1dd1a as u8,
        interpreter_kSingleScaleSize_1dd1a as u8,
        interpreter_kSingleScaleSize_db0cb as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        BytecodeTraits_3_15_7::interpreter_kSingleScaleSize_e3904 as u8,
        interpreter_kSingleScaleSize_db0cb as u8,
        interpreter_kSingleScaleSize_db0cb as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_22369 as u8,
        interpreter_kSingleScaleSize_22369 as u8,
        interpreter_BytecodeTraits_d28ad::<1, 18>::interpreter_kSingleScaleSize_28be3 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        BytecodeTraits_2_8_9_2::interpreter_kSingleScaleSize_4ea49 as u8,
        BytecodeTraits_2_8_9_1::interpreter_kSingleScaleSize_f689b as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_22369 as u8,
        BytecodeTraits_2_8_9_1::interpreter_kSingleScaleSize_f689b as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        BytecodeTraits_2_15_1_9::interpreter_kSingleScaleSize_88dfe as u8,
        interpreter_kSingleScaleSize_310ea as u8,
        BytecodeTraits_2_8_9_1::interpreter_kSingleScaleSize_f689b as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        BytecodeTraits_2_15_8::interpreter_kSingleScaleSize_57f61 as u8,
        BytecodeTraits_2_8_12::interpreter_kSingleScaleSize_ba563 as u8,
        BytecodeTraits_2_8_12::interpreter_kSingleScaleSize_ba563 as u8,
        BytecodeTraits_2_8_12::interpreter_kSingleScaleSize_ba563 as u8,
        BytecodeTraits_2_15_8::interpreter_kSingleScaleSize_57f61 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        BytecodeTraits_4_12_14_9::interpreter_kSingleScaleSize_92dfc as u8,
        interpreter_kSingleScaleSize_09d9c as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        BytecodeTraits_0_8_15_15::interpreter_kSingleScaleSize_6faa5 as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        interpreter_kSingleScaleSize_09d9c as u8,
        interpreter_kSingleScaleSize_09d9c as u8,
        interpreter_kSingleScaleSize_09d9c as u8,
        interpreter_kSingleScaleSize_09d9c as u8,
        interpreter_kSingleScaleSize_09d9c as u8,
        interpreter_kSingleScaleSize_09d9c as u8,
        interpreter_kSingleScaleSize_09d9c as u8,
        interpreter_kSingleScaleSize_09d9c as u8,
        interpreter_kSingleScaleSize_09d9c as u8,
        interpreter_kSingleScaleSize_09d9c as u8,
        BytecodeTraits_0_12_15_15::interpreter_kSingleScaleSize_e5b40 as u8,
        BytecodeTraits_1_8_12_14::interpreter_kSingleScaleSize_5914c as u8,
        interpreter_kSingleScaleSize_5c0ad as u8,
        BytecodeTraits_5_21_9::interpreter_kSingleScaleSize_40adb as u8,
        BytecodeTraits_2_15_15_17_9::interpreter_kSingleScaleSize_723b6 as u8,
        interpreter_BytecodeTraits_d28ad::<0, 22>::interpreter_kSingleScaleSize_ad097 as u8,
        interpreter_kSingleScaleSize_25611 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_9dc55 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_5c0ad as u8,
        BytecodeTraits_0_15_8_12::interpreter_kSingleScaleSize_aaa32 as u8,
        BytecodeTraits_1_15_16_13_12::interpreter_kSingleScaleSize_07e2a as u8,
        BytecodeTraits_2_15_19_13::interpreter_kSingleScaleSize_5fda4 as u8,
        BytecodeTraits_2_15_9_9::interpreter_kSingleScaleSize_c973c as u8,
        BytecodeTraits_5_19_13::interpreter_kSingleScaleSize_0167a as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_BytecodeTraits_d28ad::<0, 11>::interpreter_kSingleScaleSize_2b9c3 as u8,
        interpreter_BytecodeTraits_d28ad::<0, 6>::interpreter_kSingleScaleSize_97d00 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
        interpreter_kSingleScaleSize_12f64 as u8,
    ],
    [
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_4f14b as u8,
        BytecodeTraits_3_15_15::interpreter_kDoubleScaleSize_1106a as u8,
        BytecodeTraits_3_15_15_15::interpreter_kDoubleScaleSize_2503c as u8,
        BytecodeTraits_3_15_15_15_15::interpreter_kDoubleScaleSize_e298a as u8,
        BytecodeTraits_3_4_15_15::interpreter_kDoubleScaleSize_fa597 as u8,
        BytecodeTraits_3_4_15_15_15::interpreter_kDoubleScaleSize_74ff6 as u8,
        interpreter_kDoubleScaleSize_4f14b as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_BytecodeTraits_d28ad::<2, 14>::interpreter_kDoubleScaleSize_7f9e1 as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        interpreter_kDoubleScaleSize_5f518 as u8,
        interpreter_kDoubleScaleSize_5f518 as u8,
        interpreter_kDoubleScaleSize_5f518 as u8,
        interpreter_kDoubleScaleSize_7a7fd as u8,
        interpreter_kDoubleScaleSize_7a7fd as u8,
        interpreter_kDoubleScaleSize_7a7fd as u8,
        interpreter_BytecodeTraits_d28ad::<1, 18>::interpreter_kDoubleScaleSize_a132f as u8,
        BytecodeTraits_0_15_18::interpreter_kDoubleScaleSize_fd58f as u8,
        interpreter_BytecodeTraits_d28ad::<1, 18>::interpreter_kDoubleScaleSize_a132f as u8,
        interpreter_kDoubleScaleSize_4f14b as u8,
        interpreter_kDoubleScaleSize_4f14b as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_BytecodeTraits_d28ad::<3, 1>::interpreter_kDoubleScaleSize_129bb as u8,
        interpreter_kDoubleScaleSize_51230 as u8,
        interpreter_kDoubleScaleSize_51230 as u8,
        interpreter_kDoubleScaleSize_51230 as u8,
        interpreter_kDoubleScaleSize_5f518 as u8,
        interpreter_kDoubleScaleSize_7a7fd as u8,
        interpreter_kDoubleScaleSize_5f518 as u8,
        interpreter_kDoubleScaleSize_7a7fd as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        BytecodeTraits_2_8_10_12::interpreter_kDoubleScaleSize_6f353 as u8,
        BytecodeTraits_2_8_10_12::interpreter_kDoubleScaleSize_6f353 as u8,
        BytecodeTraits_2_8_9_12::interpreter_kDoubleScaleSize_8916c as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        BytecodeTraits_2_8_10_12::interpreter_kDoubleScaleSize_6f353 as u8,
        BytecodeTraits_2_8_10_12::interpreter_kDoubleScaleSize_6f353 as u8,
        BytecodeTraits_2_8_9_12::interpreter_kDoubleScaleSize_8916c as u8,
        BytecodeTraits_3_8_1::interpreter_kDoubleScaleSize_ce014 as u8,
        interpreter_kDoubleScaleSize_2e73d as u8,
        interpreter_kDoubleScaleSize_2e73d as u8,
        interpreter_kDoubleScaleSize_1f2a5 as u8,
        interpreter_kDoubleScaleSize_f8afd as u8,
        interpreter_kDoubleScaleSize_3d50d as u8,
        interpreter_kDoubleScaleSize_1c2da as u8,
        interpreter_kDoubleScaleSize_1c2da as u8,
        interpreter_kDoubleScaleSize_2e73d as u8,
        interpreter_kDoubleScaleSize_2e73d as u8,
        interpreter_kDoubleScaleSize_2e73d as u8,
        interpreter_kDoubleScaleSize_fc4b6 as u8,
        interpreter_kDoubleScaleSize_c84a3 as u8,
        interpreter_kDoubleScaleSize_fc4b6 as u8,
        interpreter_kDoubleScaleSize_c84a3 as u8,
        interpreter_kDoubleScaleSize_51230 as u8,
        interpreter_kDoubleScaleSize_3d50d as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_9_1::interpreter_kDoubleScaleSize_18ba6 as u8,
        BytecodeTraits_3_14_7::interpreter_kDoubleScaleSize_271fb as u8,
        BytecodeTraits_3_14_7::interpreter_kDoubleScaleSize_271fb as u8,
        BytecodeTraits_3_14_7::interpreter_kDoubleScaleSize_271fb as u8,
        BytecodeTraits_3_14_7::interpreter_kDoubleScaleSize_271fb as u8,
        BytecodeTraits_3_14_7::interpreter_kDoubleScaleSize_271fb as u8,
        BytecodeTraits_3_14_7::interpreter_kDoubleScaleSize_271fb as u8,
        BytecodeTraits_3_14_7::interpreter_kDoubleScaleSize_271fb as u8,
        BytecodeTraits_3_14_7::interpreter_kDoubleScaleSize_271fb as u8,
        BytecodeTraits_3_14_7::interpreter_kDoubleScaleSize_271fb as u8,
        BytecodeTraits_3_14_7::interpreter_kDoubleScaleSize_271fb as u8,
        BytecodeTraits_3_14_7::interpreter_kDoubleScaleSize_271fb as u8,
        BytecodeTraits_3_14_7::interpreter_kDoubleScaleSize_271fb as u8,
        interpreter_BytecodeTraits_d28ad::<3, 7>::interpreter_kDoubleScaleSize_17ac6 as u8,
        interpreter_BytecodeTraits_d28ad::<3, 7>::interpreter_kDoubleScaleSize_17ac6 as u8,
        interpreter_BytecodeTraits_d28ad::<3, 7>::interpreter_kDoubleScaleSize_17ac6 as u8,
        interpreter_BytecodeTraits_d28ad::<3, 7>::interpreter_kDoubleScaleSize_17ac6 as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_c7fae as u8,
        interpreter_kDoubleScaleSize_4f14b as u8,
        interpreter_kDoubleScaleSize_4f14b as u8,
        interpreter_BytecodeTraits_d28ad::<1, 18>::interpreter_kDoubleScaleSize_a132f as u8,
        BytecodeTraits_0_15_15_20::interpreter_kDoubleScaleSize_b90d2 as u8,
        interpreter_kDoubleScaleSize_4011f as u8,
        interpreter_kDoubleScaleSize_4011f as u8,
        interpreter_kDoubleScaleSize_fc4b6 as u8,
        interpreter_kDoubleScaleSize_f8afd as u8,
        BytecodeTraits_2_15_15_15_15_9::kDoubleScaleSize as u8,
        interpreter_kDoubleScaleSize_4011f as u8,
        interpreter_kDoubleScaleSize_1f2a5 as u8,
        interpreter_kDoubleScaleSize_fc4b6 as u8,
        interpreter_kDoubleScaleSize_f8afd as u8,
        interpreter_kDoubleScaleSize_4011f as u8,
        BytecodeTraits_2_4_16_13::interpreter_kDoubleScaleSize_4aea8 as u8,
        BytecodeTraits_4_4_16_13_20::interpreter_kDoubleScaleSize_e2e8a as u8,
        BytecodeTraits_2_5_16_13::interpreter_kDoubleScaleSize_95d2b as u8,
        BytecodeTraits_2_3_16_13::interpreter_kDoubleScaleSize_cb95f as u8,
        interpreter_kDoubleScaleSize_4011f as u8,
        interpreter_kDoubleScaleSize_4011f as u8,
        interpreter_kDoubleScaleSize_1f2a5 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        BytecodeTraits_3_15_7::interpreter_kDoubleScaleSize_0c387 as u8,
        interpreter_kDoubleScaleSize_1f2a5 as u8,
        interpreter_kDoubleScaleSize_1f2a5 as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_c7fae as u8,
        interpreter_kDoubleScaleSize_c7fae as u8,
        interpreter_BytecodeTraits_d28ad::<1, 18>::interpreter_kDoubleScaleSize_a132f as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        BytecodeTraits_2_8_9_2::interpreter_kDoubleScaleSize_125fe as u8,
        BytecodeTraits_2_8_9_1::interpreter_kDoubleScaleSize_9db31 as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_c7fae as u8,
        BytecodeTraits_2_8_9_1::interpreter_kDoubleScaleSize_9db31 as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        BytecodeTraits_2_15_1_9::interpreter_kDoubleScaleSize_ee95a as u8,
        interpreter_kDoubleScaleSize_51230 as u8,
        BytecodeTraits_2_8_9_1::interpreter_kDoubleScaleSize_9db31 as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        BytecodeTraits_2_15_8::interpreter_kDoubleScaleSize_ae258 as u8,
        BytecodeTraits_2_8_12::interpreter_kDoubleScaleSize_c9a54 as u8,
        BytecodeTraits_2_8_12::interpreter_kDoubleScaleSize_c9a54 as u8,
        BytecodeTraits_2_8_12::interpreter_kDoubleScaleSize_c9a54 as u8,
        BytecodeTraits_2_15_8::interpreter_kDoubleScaleSize_ae258 as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        BytecodeTraits_4_12_14_9::interpreter_kDoubleScaleSize_b594e as u8,
        interpreter_kDoubleScaleSize_0a3e0 as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        BytecodeTraits_0_8_15_15::interpreter_kDoubleScaleSize_6295a as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        interpreter_kDoubleScaleSize_0a3e0 as u8,
        interpreter_kDoubleScaleSize_0a3e0 as u8,
        interpreter_kDoubleScaleSize_0a3e0 as u8,
        interpreter_kDoubleScaleSize_0a3e0 as u8,
        interpreter_kDoubleScaleSize_0a3e0 as u8,
        interpreter_kDoubleScaleSize_0a3e0 as u8,
        interpreter_kDoubleScaleSize_0a3e0 as u8,
        interpreter_kDoubleScaleSize_0a3e0 as u8,
        interpreter_kDoubleScaleSize_0a3e0 as u8,
        interpreter_kDoubleScaleSize_0a3e0 as u8,
        BytecodeTraits_0_12_15_15::interpreter_kDoubleScaleSize_85a2f as u8,
        BytecodeTraits_1_8_12_14::interpreter_kDoubleScaleSize_4d955 as u8,
        interpreter_kDoubleScaleSize_4f14b as u8,
        BytecodeTraits_5_21_9::interpreter_kDoubleScaleSize_28622 as u8,
        BytecodeTraits_2_15_15_17_9::interpreter_kDoubleScaleSize_5f1f5 as u8,
        interpreter_BytecodeTraits_d28ad::<0, 22>::interpreter_kDoubleScaleSize_f8798 as u8,
        interpreter_kDoubleScaleSize_fc4b6 as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_a3e54 as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_4f14b as u8,
        BytecodeTraits_0_15_8_12::interpreter_kDoubleScaleSize_e566e as u8,
        BytecodeTraits_1_15_16_13_12::interpreter_kDoubleScaleSize_d4bd7 as u8,
        BytecodeTraits_2_15_19_13::interpreter_kDoubleScaleSize_92e04 as u8,
        BytecodeTraits_2_15_9_9::interpreter_kDoubleScaleSize_c751b as u8,
        BytecodeTraits_5_19_13::interpreter_kDoubleScaleSize_5aee0 as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_BytecodeTraits_d28ad::<0, 11>::interpreter_kDoubleScaleSize_ab033 as u8,
        interpreter_BytecodeTraits_d28ad::<0, 6>::interpreter_kDoubleScaleSize_958cc as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
        interpreter_kDoubleScaleSize_861ba as u8,
    ],
    [
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_850c1 as u8,
        BytecodeTraits_3_15_15::interpreter_kQuadrupleScaleSize_7e4c4 as u8,
        BytecodeTraits_3_15_15_15::interpreter_kQuadrupleScaleSize_81f02 as u8,
        BytecodeTraits_3_15_15_15_15::interpreter_kQuadrupleScaleSize_7805c as u8,
        BytecodeTraits_3_4_15_15::interpreter_kQuadrupleScaleSize_ad73c as u8,
        BytecodeTraits_3_4_15_15_15::interpreter_kQuadrupleScaleSize_f352d as u8,
        interpreter_kQuadrupleScaleSize_850c1 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_BytecodeTraits_d28ad::<2, 14>::interpreter_kQuadrupleScaleSize_dc9b4 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        interpreter_kQuadrupleScaleSize_84441 as u8,
        interpreter_kQuadrupleScaleSize_84441 as u8,
        interpreter_kQuadrupleScaleSize_84441 as u8,
        interpreter_kQuadrupleScaleSize_f2281 as u8,
        interpreter_kQuadrupleScaleSize_f2281 as u8,
        interpreter_kQuadrupleScaleSize_f2281 as u8,
        interpreter_BytecodeTraits_d28ad::<1, 18>::interpreter_kQuadrupleScaleSize_81227 as u8,
        BytecodeTraits_0_15_18::interpreter_kQuadrupleScaleSize_1f35c as u8,
        interpreter_BytecodeTraits_d28ad::<1, 18>::interpreter_kQuadrupleScaleSize_81227 as u8,
        interpreter_kQuadrupleScaleSize_850c1 as u8,
        interpreter_kQuadrupleScaleSize_850c1 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_BytecodeTraits_d28ad::<3, 1>::interpreter_kQuadrupleScaleSize_5d427 as u8,
        interpreter_kQuadrupleScaleSize_9fbfc as u8,
        interpreter_kQuadrupleScaleSize_9fbfc as u8,
        interpreter_kQuadrupleScaleSize_9fbfc as u8,
        interpreter_kQuadrupleScaleSize_84441 as u8,
        interpreter_kQuadrupleScaleSize_f2281 as u8,
        interpreter_kQuadrupleScaleSize_84441 as u8,
        interpreter_kQuadrupleScaleSize_f2281 as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        BytecodeTraits_2_8_10_12::interpreter_kQuadrupleScaleSize_add5b as u8,
        BytecodeTraits_2_8_10_12::interpreter_kQuadrupleScaleSize_add5b as u8,
        BytecodeTraits_2_8_9_12::interpreter_kQuadrupleScaleSize_b7c3e as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        BytecodeTraits_2_8_10_12::interpreter_kQuadrupleScaleSize_add5b as u8,
        BytecodeTraits_2_8_10_12::interpreter_kQuadrupleScaleSize_add5b as u8,
        BytecodeTraits_2_8_9_12::interpreter_kQuadrupleScaleSize_b7c3e as u8,
        BytecodeTraits_3_8_1::interpreter_kQuadrupleScaleSize_0e489 as u8,
        interpreter_kQuadrupleScaleSize_32221 as u8,
        interpreter_kQuadrupleScaleSize_32221 as u8,
        interpreter_kQuadrupleScaleSize_cdb67 as u8,
        interpreter_kQuadrupleScaleSize_a13ba as u8,
        interpreter_kQuadrupleScaleSize_3d50b as u8,
        interpreter_kQuadrupleScaleSize_c1330 as u8,
        interpreter_kQuadrupleScaleSize_c1330 as u8,
        interpreter_kQuadrupleScaleSize_32221 as u8,
        interpreter_kQuadrupleScaleSize_32221 as u8,
        interpreter_kQuadrupleScaleSize_32221 as u8,
        interpreter_kQuadrupleScaleSize_ff2a4 as u8,
        interpreter_kQuadrupleScaleSize_2c503 as u8,
        interpreter_kQuadrupleScaleSize_ff2a4 as u8,
        interpreter_kQuadrupleScaleSize_2c503 as u8,
        interpreter_kQuadrupleScaleSize_9fbfc as u8,
        interpreter_kQuadrupleScaleSize_3d50b as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_9_1::interpreter_kQuadrupleScaleSize_e27f1 as u8,
        BytecodeTraits_3_14_7::interpreter_kQuadrupleScaleSize_de6d6 as u8,
        BytecodeTraits_3_14_7::interpreter_kQuadrupleScaleSize_de6d6 as u8,
        BytecodeTraits_3_14_7::interpreter_kQuadrupleScaleSize_de6d6 as u8,
        BytecodeTraits_3_14_7::interpreter_kQuadrupleScaleSize_de6d6 as u8,
        BytecodeTraits_3_14_7::interpreter_kQuadrupleScaleSize_de6d6 as u8,
        BytecodeTraits_3_14_7::interpreter_kQuadrupleScaleSize_de6d6 as u8,
        BytecodeTraits_3_14_7::interpreter_kQuadrupleScaleSize_de6d6 as u8,
        BytecodeTraits_3_14_7::interpreter_kQuadrupleScaleSize_de6d6 as u8,
        BytecodeTraits_3_14_7::interpreter_kQuadrupleScaleSize_de6d6 as u8,
        BytecodeTraits_3_14_7::interpreter_kQuadrupleScaleSize_de6d6 as u8,
        BytecodeTraits_3_14_7::interpreter_kQuadrupleScaleSize_de6d6 as u8,
        BytecodeTraits_3_14_7::interpreter_kQuadrupleScaleSize_de6d6 as u8,
        interpreter_BytecodeTraits_d28ad::<3, 7>::interpreter_kQuadrupleScaleSize_11e4c as u8,
        interpreter_BytecodeTraits_d28ad::<3, 7>::interpreter_kQuadrupleScaleSize_11e4c as u8,
        interpreter_BytecodeTraits_d28ad::<3, 7>::interpreter_kQuadrupleScaleSize_11e4c as u8,
        interpreter_BytecodeTraits_d28ad::<3, 7>::interpreter_kQuadrupleScaleSize_11e4c as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_991c9 as u8,
        interpreter_kQuadrupleScaleSize_850c1 as u8,
        interpreter_kQuadrupleScaleSize_850c1 as u8,
        interpreter_BytecodeTraits_d28ad::<1, 18>::interpreter_kQuadrupleScaleSize_81227 as u8,
        BytecodeTraits_0_15_15_20::interpreter_kQuadrupleScaleSize_8ea74 as u8,
        interpreter_kQuadrupleScaleSize_a767a as u8,
        interpreter_kQuadrupleScaleSize_a767a as u8,
        interpreter_kQuadrupleScaleSize_ff2a4 as u8,
        interpreter_kQuadrupleScaleSize_a13ba as u8,
        BytecodeTraits_2_15_15_15_15_9::kQuadrupleScaleSize as u8,
        interpreter_kQuadrupleScaleSize_a767a as u8,
        interpreter_kQuadrupleScaleSize_cdb67 as u8,
        interpreter_kQuadrupleScaleSize_ff2a4 as u8,
        interpreter_kQuadrupleScaleSize_a13ba as u8,
        interpreter_kQuadrupleScaleSize_a767a as u8,
        BytecodeTraits_2_4_16_13::interpreter_kQuadrupleScaleSize_e3bee as u8,
        BytecodeTraits_4_4_16_13_20::interpreter_kQuadrupleScaleSize_e09fd as u8,
        BytecodeTraits_2_5_16_13::interpreter_kQuadrupleScaleSize_085cc as u8,
        BytecodeTraits_2_3_16_13::interpreter_kQuadrupleScaleSize_74aff as u8,
        interpreter_kQuadrupleScaleSize_a767a as u8,
        interpreter_kQuadrupleScaleSize_a767a as u8,
        interpreter_kQuadrupleScaleSize_cdb67 as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        BytecodeTraits_3_15_7::interpreter_kQuadrupleScaleSize_2b8ff as u8,
        interpreter_kQuadrupleScaleSize_cdb67 as u8,
        interpreter_kQuadrupleScaleSize_cdb67 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_991c9 as u8,
        interpreter_kQuadrupleScaleSize_991c9 as u8,
        interpreter_BytecodeTraits_d28ad::<1, 18>::interpreter_kQuadrupleScaleSize_81227 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        BytecodeTraits_2_8_9_2::interpreter_kQuadrupleScaleSize_c2f5c as u8,
        BytecodeTraits_2_8_9_1::interpreter_kQuadrupleScaleSize_9a5e7 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_991c9 as u8,
        BytecodeTraits_2_8_9_1::interpreter_kQuadrupleScaleSize_9a5e7 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        BytecodeTraits_2_15_1_9::interpreter_kQuadrupleScaleSize_c92c5 as u8,
        interpreter_kQuadrupleScaleSize_9fbfc as u8,
        BytecodeTraits_2_8_9_1::interpreter_kQuadrupleScaleSize_9a5e7 as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        BytecodeTraits_2_15_8::interpreter_kQuadrupleScaleSize_a1520 as u8,
        BytecodeTraits_2_8_12::interpreter_kQuadrupleScaleSize_72ebf as u8,
        BytecodeTraits_2_8_12::interpreter_kQuadrupleScaleSize_72ebf as u8,
        BytecodeTraits_2_8_12::interpreter_kQuadrupleScaleSize_72ebf as u8,
        BytecodeTraits_2_15_8::interpreter_kQuadrupleScaleSize_a1520 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        BytecodeTraits_4_12_14_9::interpreter_kQuadrupleScaleSize_2e625 as u8,
        interpreter_kQuadrupleScaleSize_e5b22 as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        BytecodeTraits_0_8_15_15::interpreter_kQuadrupleScaleSize_e74d4 as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        interpreter_kQuadrupleScaleSize_e5b22 as u8,
        interpreter_kQuadrupleScaleSize_e5b22 as u8,
        interpreter_kQuadrupleScaleSize_e5b22 as u8,
        interpreter_kQuadrupleScaleSize_e5b22 as u8,
        interpreter_kQuadrupleScaleSize_e5b22 as u8,
        interpreter_kQuadrupleScaleSize_e5b22 as u8,
        interpreter_kQuadrupleScaleSize_e5b22 as u8,
        interpreter_kQuadrupleScaleSize_e5b22 as u8,
        interpreter_kQuadrupleScaleSize_e5b22 as u8,
        interpreter_kQuadrupleScaleSize_e5b22 as u8,
        BytecodeTraits_0_12_15_15::interpreter_kQuadrupleScaleSize_8d867 as u8,
        BytecodeTraits_1_8_12_14::interpreter_kQuadrupleScaleSize_157b6 as u8,
        interpreter_kQuadrupleScaleSize_850c1 as u8,
        BytecodeTraits_5_21_9::interpreter_kQuadrupleScaleSize_499d6 as u8,
        BytecodeTraits_2_15_15_17_9::interpreter_kQuadrupleScaleSize_90809 as u8,
        interpreter_BytecodeTraits_d28ad::<0, 22>::interpreter_kQuadrupleScaleSize_42553 as u8,
        interpreter_kQuadrupleScaleSize_ff2a4 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_82469 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_850c1 as u8,
        BytecodeTraits_0_15_8_12::interpreter_kQuadrupleScaleSize_2b83b as u8,
        BytecodeTraits_1_15_16_13_12::interpreter_kQuadrupleScaleSize_16ce9 as u8,
        BytecodeTraits_2_15_19_13::interpreter_kQuadrupleScaleSize_1b7db as u8,
        BytecodeTraits_2_15_9_9::interpreter_kQuadrupleScaleSize_faaab as u8,
        BytecodeTraits_5_19_13::interpreter_kQuadrupleScaleSize_6ea57 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_BytecodeTraits_d28ad::<0, 11>::interpreter_kQuadrupleScaleSize_17ec8 as u8,
        interpreter_BytecodeTraits_d28ad::<0, 6>::interpreter_kQuadrupleScaleSize_47854 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
        interpreter_kQuadrupleScaleSize_691a0 as u8,
    ],
]);

pub static Bytecodes_kOperandSizes: rt::Const<[[*const OperandSize; Bytecodes::kBytecodeCount as usize]; 3]> =
    rt::Const::new([
        [
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_3_15_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_15_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_15_15_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_15_15_15_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_4_15_15_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_4_15_15_15_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_kSingleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_2_14_kSingleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_2_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_dfb4c.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_dfb4c.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_dfb4c.p() as *const OperandSize,
            BytecodeTraits_2_10_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_10_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_10_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_18_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_15_18_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_18_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_15_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_kSingleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_3_1_kSingleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_d9c58.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_d9c58.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_d9c58.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_dfb4c.p() as *const OperandSize,
            BytecodeTraits_1_10_kSingleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_dfb4c.p() as *const OperandSize,
            BytecodeTraits_1_10_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_10_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_10_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_9_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_10_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_10_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_9_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_8_1_kSingleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_150e5.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_150e5.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_59914.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_f8467.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_0614a.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_b8a01.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_b8a01.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_150e5.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_150e5.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_150e5.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_f42b1.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_3cc55.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_f42b1.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_3cc55.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_d9c58.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_0614a.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_9_1_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_3_9_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_18_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_15_15_20_kSingleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_78e27.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_78e27.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_f42b1.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_f8467.p() as *const OperandSize,
            BytecodeTraits_2_15_15_15_15_9_kSingleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_78e27.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_59914.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_f42b1.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_f8467.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_78e27.p() as *const OperandSize,
            BytecodeTraits_2_4_16_13_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_4_4_16_13_20_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_5_16_13_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_3_16_13_kSingleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_78e27.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_78e27.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_59914.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kSingleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_59914.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_59914.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_3_9_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_9_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_18_kSingleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_2_8_9_2_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_9_1_kSingleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_2_9_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_9_1_kSingleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_2_15_1_9_kSingleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_d9c58.p() as *const OperandSize,
            BytecodeTraits_2_8_9_1_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_4_12_14_9_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_8_15_15_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_12_15_15_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_12_14_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_5_21_9_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_15_17_9_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_22_kSingleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kSingleScaleOperandSizes_f42b1.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_1_8_kSingleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_0_15_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_15_8_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_15_16_13_12_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_19_13_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_9_9_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_5_19_13_kSingleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_0_11_kSingleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_6_kSingleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
        ],
        [
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_3_15_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_15_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_15_15_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_15_15_15_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_4_15_15_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_4_15_15_15_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_kDoubleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_2_14_kDoubleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_2_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_cdec4.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_cdec4.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_cdec4.p() as *const OperandSize,
            BytecodeTraits_2_10_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_10_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_10_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_18_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_15_18_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_18_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_15_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_kDoubleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_3_1_kDoubleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_80cef.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_80cef.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_80cef.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_cdec4.p() as *const OperandSize,
            BytecodeTraits_1_10_kDoubleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_cdec4.p() as *const OperandSize,
            BytecodeTraits_1_10_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_10_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_10_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_9_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_10_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_10_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_9_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_8_1_kDoubleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_f7320.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_f7320.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_222d0.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3d3b5.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_c806b.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_37b19.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_37b19.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_f7320.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_f7320.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_f7320.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3e086.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3796b.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3e086.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3796b.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_80cef.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_c806b.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_9_1_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_3_9_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_18_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_15_15_20_kDoubleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_80ff9.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_80ff9.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3e086.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3d3b5.p() as *const OperandSize,
            BytecodeTraits_2_15_15_15_15_9_kDoubleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_80ff9.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_222d0.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3e086.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3d3b5.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_80ff9.p() as *const OperandSize,
            BytecodeTraits_2_4_16_13_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_4_4_16_13_20_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_5_16_13_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_3_16_13_kDoubleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_80ff9.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_80ff9.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_222d0.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kDoubleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_222d0.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_222d0.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_3_9_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_9_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_18_kDoubleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_2_8_9_2_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_9_1_kDoubleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_2_9_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_9_1_kDoubleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_2_15_1_9_kDoubleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_80cef.p() as *const OperandSize,
            BytecodeTraits_2_8_9_1_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_4_12_14_9_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_8_15_15_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_12_15_15_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_12_14_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_5_21_9_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_15_17_9_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_22_kDoubleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kDoubleScaleOperandSizes_3e086.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_1_8_kDoubleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_0_15_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_15_8_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_15_16_13_12_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_19_13_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_9_9_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_5_19_13_kDoubleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_0_11_kDoubleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_6_kDoubleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
        ],
        [
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_3_15_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_15_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_15_15_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_15_15_15_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_4_15_15_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_4_15_15_15_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_2_14_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_2_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_a3e9d.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_a3e9d.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_a3e9d.p() as *const OperandSize,
            BytecodeTraits_2_10_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_10_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_10_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_18_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_15_18_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_18_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_15_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_3_1_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_36b00.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_36b00.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_36b00.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_a3e9d.p() as *const OperandSize,
            BytecodeTraits_1_10_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_a3e9d.p() as *const OperandSize,
            BytecodeTraits_1_10_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_10_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_10_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_9_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_10_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_10_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_9_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_8_1_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_2974d.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_2974d.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_d9f72.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_41a9f.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_12eca.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_213ba.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_213ba.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_2974d.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_2974d.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_2974d.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_49020.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_8ac46.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_49020.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_8ac46.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_36b00.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_12eca.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_9_1_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_14_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_3_9_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_18_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_15_15_20_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_cb539.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_cb539.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_49020.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_41a9f.p() as *const OperandSize,
            BytecodeTraits_2_15_15_15_15_9_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_cb539.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_d9f72.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_49020.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_41a9f.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_cb539.p() as *const OperandSize,
            BytecodeTraits_2_4_16_13_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_4_4_16_13_20_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_5_16_13_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_3_16_13_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_cb539.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_cb539.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_d9f72.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_15_7_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_d9f72.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_d9f72.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_3_9_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_3_9_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_18_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_2_8_9_2_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_9_1_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_2_9_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_9_1_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_2_15_1_9_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_36b00.p() as *const OperandSize,
            BytecodeTraits_2_8_9_1_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_8_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_4_12_14_9_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_8_15_15_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_12_15_15_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_8_12_14_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_5_21_9_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_15_17_9_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_22_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandSizes_49020.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_1_8_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_0_15_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_15_8_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_1_15_16_13_12_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_19_13_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_2_15_9_9_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_5_19_13_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            BytecodeTraits_0_11_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            BytecodeTraits_0_6_kQuadrupleScaleOperandSizes.p() as *const OperandSize,
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
            std::ptr::null::<OperandSize>(),
        ],
    ]);

pub static Bytecodes_kOperandOffsets: rt::Const<[[*const i32; Bytecodes::kBytecodeCount as usize]; 3]> =
    rt::Const::new([
        [
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_3_15_kSingleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_a08e0.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_a25cf.p() as *const i32,
            BytecodeTraits_2_15_kSingleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            BytecodeTraits_2_14_kSingleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_2_8_kSingleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            BytecodeTraits_2_10_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_2_10_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_2_10_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_18_kSingleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            BytecodeTraits_1_18_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_0_15_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_15_kSingleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_3_1_kSingleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            BytecodeTraits_1_10_kSingleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            BytecodeTraits_1_10_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_2_8_kSingleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            BytecodeTraits_2_8_kSingleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_1b92f.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_1b92f.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            BytecodeTraits_3_7_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_7_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_7_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_7_kSingleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_3_9_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_15_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_15_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_18_kSingleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_1b92f.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_a08e0.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_a25cf.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            std::ptr::null::<i32>(),
            BytecodeTraits_3_9_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_9_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_18_kSingleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            std::ptr::null::<i32>(),
            BytecodeTraits_2_9_kSingleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            std::ptr::null::<i32>(),
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            BytecodeTraits_2_8_kSingleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            BytecodeTraits_0_12_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_0_8_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kSingleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            BytecodeTraits_1_8_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kSingleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            BytecodeTraits_2_15_kSingleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533.p() as *const i32,
            BytecodeTraits_0_22_kSingleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_1_8_kSingleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_0_15_kSingleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e7533.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_e4541.p() as *const i32,
            interpreter_BytecodeTraits_kSingleScaleOperandOffsets_cdf1d.p() as *const i32,
            std::ptr::null::<i32>(),
            BytecodeTraits_0_11_kSingleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_0_6_kSingleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
        ],
        [
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_3_15_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10.p() as *const i32,
            BytecodeTraits_2_15_kDoubleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            BytecodeTraits_2_14_kDoubleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_2_8_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            BytecodeTraits_2_10_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_2_10_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_2_10_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_18_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            BytecodeTraits_1_18_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_0_15_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_15_kDoubleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_3_1_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            BytecodeTraits_1_10_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            BytecodeTraits_1_10_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_2_8_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            BytecodeTraits_2_8_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_60659.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_0f4ff.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_0f4ff.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_60659.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            BytecodeTraits_3_7_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_7_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_7_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_7_kDoubleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_3_9_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_15_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_15_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_18_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_60659.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_f16ef.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_f16ef.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            std::ptr::null::<i32>(),
            BytecodeTraits_3_9_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_9_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_18_kDoubleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            std::ptr::null::<i32>(),
            BytecodeTraits_2_9_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            std::ptr::null::<i32>(),
            BytecodeTraits_2_15_1_9_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            BytecodeTraits_2_8_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            BytecodeTraits_0_12_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_0_8_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            BytecodeTraits_1_8_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            BytecodeTraits_2_15_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10.p() as *const i32,
            BytecodeTraits_0_22_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_1_8_kDoubleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_0_15_kDoubleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_41d10.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_36ba4.p() as *const i32,
            interpreter_BytecodeTraits_kDoubleScaleOperandOffsets_480e0.p() as *const i32,
            std::ptr::null::<i32>(),
            BytecodeTraits_0_11_kDoubleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_0_6_kDoubleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
        ],
        [
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_3_15_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_947c8.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e6ac3.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_fdb96.p() as *const i32,
            BytecodeTraits_2_15_kQuadrupleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            BytecodeTraits_2_14_kQuadrupleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_2_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            BytecodeTraits_2_10_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_2_10_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_2_10_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_18_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            BytecodeTraits_1_18_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_0_15_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_15_kQuadrupleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_3_1_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            BytecodeTraits_1_10_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            BytecodeTraits_1_10_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_2_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            BytecodeTraits_2_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_947c8.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_bd353.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_024e3.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_024e3.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_bd353.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            BytecodeTraits_3_7_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_7_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_7_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_7_kQuadrupleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_3_9_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_15_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_15_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_18_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_947c8.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_947c8.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_947c8.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_bd353.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_947c8.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_947c8.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_947c8.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e6ac3.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_fdb96.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_596fb.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_596fb.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_947c8.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_947c8.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            std::ptr::null::<i32>(),
            BytecodeTraits_3_9_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_3_9_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_18_kQuadrupleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            std::ptr::null::<i32>(),
            BytecodeTraits_2_9_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            std::ptr::null::<i32>(),
            BytecodeTraits_2_15_1_9_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            BytecodeTraits_2_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            BytecodeTraits_0_12_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_0_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            BytecodeTraits_1_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_1_12_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            BytecodeTraits_2_15_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_947c8.p() as *const i32,
            BytecodeTraits_0_22_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_1_8_kQuadrupleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            BytecodeTraits_0_15_kQuadrupleScaleOperandOffsets.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_947c8.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_b49de.p() as *const i32,
            interpreter_BytecodeTraits_kQuadrupleScaleOperandOffsets_e9bff.p() as *const i32,
            std::ptr::null::<i32>(),
            BytecodeTraits_0_11_kQuadrupleScaleOperandOffsets.p() as *const i32,
            BytecodeTraits_0_6_kQuadrupleScaleOperandOffsets.p() as *const i32,
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
            std::ptr::null::<i32>(),
        ],
    ]);

pub static Bytecodes_kOperandKindSizes: rt::Const<[[OperandSize; BytecodeOperands::kOperandTypeCount as usize]; 3]> =
    rt::Const::new([
        [
            OperandScaler::<0, 1>::interpreter_kOperandSize_a5300,
            OperandScaler::<1, 1>::interpreter_kOperandSize_a8791,
            OperandScaler::<2, 1>::interpreter_kOperandSize_21e3d,
            OperandScaler::<3, 1>::interpreter_kOperandSize_9a2e1,
            OperandScaler::<4, 1>::interpreter_kOperandSize_1b1b4,
            OperandScaler::<5, 1>::interpreter_kOperandSize_d020b,
            OperandScaler::<6, 1>::interpreter_kOperandSize_5ac4c,
            OperandScaler::<7, 1>::interpreter_kOperandSize_17967,
            OperandScaler::<8, 1>::interpreter_kOperandSize_81e13,
            OperandScaler::<9, 1>::interpreter_kOperandSize_853b6,
            OperandScaler::<10, 1>::interpreter_kOperandSize_37deb,
            OperandScaler::<11, 1>::interpreter_kOperandSize_31815,
            OperandScaler::<12, 1>::interpreter_kOperandSize_67dcc,
            OperandScaler::<13, 1>::interpreter_kOperandSize_705fb,
            OperandScaler::<14, 1>::interpreter_kOperandSize_4bd63,
            OperandScaler::<15, 1>::interpreter_kOperandSize_b3a6a,
            OperandScaler::<16, 1>::interpreter_kOperandSize_7efb8,
            OperandScaler::<17, 1>::interpreter_kOperandSize_5bc7e,
            OperandScaler::<18, 1>::interpreter_kOperandSize_d447d,
            OperandScaler::<19, 1>::interpreter_kOperandSize_1edf3,
            OperandScaler::<20, 1>::interpreter_kOperandSize_066c5,
            OperandScaler::<21, 1>::interpreter_kOperandSize_9c81f,
            OperandScaler::<22, 1>::interpreter_kOperandSize_6f161,
        ],
        [
            OperandScaler::<0, 2>::interpreter_kOperandSize_2c709,
            OperandScaler::<1, 2>::interpreter_kOperandSize_fa3be,
            OperandScaler::<2, 2>::interpreter_kOperandSize_1c456,
            OperandScaler::<3, 2>::interpreter_kOperandSize_35c93,
            OperandScaler::<4, 2>::interpreter_kOperandSize_4a46d,
            OperandScaler::<5, 2>::interpreter_kOperandSize_a2086,
            OperandScaler::<6, 2>::interpreter_kOperandSize_0c8b1,
            OperandScaler::<7, 2>::interpreter_kOperandSize_4d304,
            OperandScaler::<8, 2>::interpreter_kOperandSize_8ad0d,
            OperandScaler::<9, 2>::interpreter_kOperandSize_a797d,
            OperandScaler::<10, 2>::interpreter_kOperandSize_11555,
            OperandScaler::<11, 2>::interpreter_kOperandSize_dcaad,
            OperandScaler::<12, 2>::interpreter_kOperandSize_02864,
            OperandScaler::<13, 2>::interpreter_kOperandSize_3c94d,
            OperandScaler::<14, 2>::interpreter_kOperandSize_d79bf,
            OperandScaler::<15, 2>::interpreter_kOperandSize_8a452,
            OperandScaler::<16, 2>::interpreter_kOperandSize_e1588,
            OperandScaler::<17, 2>::interpreter_kOperandSize_6cf33,
            OperandScaler::<18, 2>::interpreter_kOperandSize_be689,
            OperandScaler::<19, 2>::interpreter_kOperandSize_d6383,
            OperandScaler::<20, 2>::interpreter_kOperandSize_46de1,
            OperandScaler::<21, 2>::interpreter_kOperandSize_224ad,
            OperandScaler::<22, 2>::interpreter_kOperandSize_70b2e,
        ],
        [
            OperandScaler::<0, 4>::interpreter_kOperandSize_bb2f5,
            OperandScaler::<1, 4>::interpreter_kOperandSize_a24db,
            OperandScaler::<2, 4>::interpreter_kOperandSize_f107a,
            OperandScaler::<3, 4>::interpreter_kOperandSize_2c3bd,
            OperandScaler::<4, 4>::interpreter_kOperandSize_56c7c,
            OperandScaler::<5, 4>::interpreter_kOperandSize_de640,
            OperandScaler::<6, 4>::interpreter_kOperandSize_a6b5c,
            OperandScaler::<7, 4>::interpreter_kOperandSize_b5654,
            OperandScaler::<8, 4>::interpreter_kOperandSize_1fe2d,
            OperandScaler::<9, 4>::interpreter_kOperandSize_9d501,
            OperandScaler::<10, 4>::interpreter_kOperandSize_5d0b6,
            OperandScaler::<11, 4>::interpreter_kOperandSize_d366c,
            OperandScaler::<12, 4>::interpreter_kOperandSize_15425,
            OperandScaler::<13, 4>::interpreter_kOperandSize_5aada,
            OperandScaler::<14, 4>::interpreter_kOperandSize_b70d4,
            OperandScaler::<15, 4>::interpreter_kOperandSize_f3e1f,
            OperandScaler::<16, 4>::interpreter_kOperandSize_51b82,
            OperandScaler::<17, 4>::interpreter_kOperandSize_319e9,
            OperandScaler::<18, 4>::interpreter_kOperandSize_f6183,
            OperandScaler::<19, 4>::interpreter_kOperandSize_e7ac5,
            OperandScaler::<20, 4>::interpreter_kOperandSize_f97e7,
            OperandScaler::<21, 4>::interpreter_kOperandSize_92b92,
            OperandScaler::<22, 4>::interpreter_kOperandSize_aead6,
        ],
    ]);

const _: () = assert!(bytecode::kStar0 >= bytecode::kFirstShortStar && bytecode::kStar0 <= bytecode::kLastShortStar);

const _: () = assert!(bytecode::kStar1 >= bytecode::kFirstShortStar && bytecode::kStar1 <= bytecode::kLastShortStar);

const _: () = assert!(bytecode::kStar10 >= bytecode::kFirstShortStar && bytecode::kStar10 <= bytecode::kLastShortStar);

const _: () = assert!(bytecode::kStar11 >= bytecode::kFirstShortStar && bytecode::kStar11 <= bytecode::kLastShortStar);

const _: () = assert!(bytecode::kStar12 >= bytecode::kFirstShortStar && bytecode::kStar12 <= bytecode::kLastShortStar);

const _: () = assert!(bytecode::kStar13 >= bytecode::kFirstShortStar && bytecode::kStar13 <= bytecode::kLastShortStar);

const _: () = assert!(bytecode::kStar14 >= bytecode::kFirstShortStar && bytecode::kStar14 <= bytecode::kLastShortStar);

const _: () = assert!(bytecode::kStar15 >= bytecode::kFirstShortStar && bytecode::kStar15 <= bytecode::kLastShortStar);

const _: () = assert!(bytecode::kStar2 >= bytecode::kFirstShortStar && bytecode::kStar2 <= bytecode::kLastShortStar);

const _: () = assert!(bytecode::kStar3 >= bytecode::kFirstShortStar && bytecode::kStar3 <= bytecode::kLastShortStar);

const _: () = assert!(bytecode::kStar4 >= bytecode::kFirstShortStar && bytecode::kStar4 <= bytecode::kLastShortStar);

const _: () = assert!(bytecode::kStar5 >= bytecode::kFirstShortStar && bytecode::kStar5 <= bytecode::kLastShortStar);

const _: () = assert!(bytecode::kStar6 >= bytecode::kFirstShortStar && bytecode::kStar6 <= bytecode::kLastShortStar);

const _: () = assert!(bytecode::kStar7 >= bytecode::kFirstShortStar && bytecode::kStar7 <= bytecode::kLastShortStar);

const _: () = assert!(bytecode::kStar8 >= bytecode::kFirstShortStar && bytecode::kStar8 <= bytecode::kLastShortStar);

const _: () = assert!(bytecode::kStar9 >= bytecode::kFirstShortStar && bytecode::kStar9 <= bytecode::kLastShortStar);

impl Bytecodes {
    /// Returns string representation of |bytecode|.
    pub unsafe fn ToString(bytecode: Bytecode) -> *const i8 {
        match bytecode {
            bytecode::kWide => return c"Wide".as_ptr(),
            bytecode::kExtraWide => return c"ExtraWide".as_ptr(),
            bytecode::kDebugBreakWide => return c"DebugBreakWide".as_ptr(),
            bytecode::kDebugBreakExtraWide => return c"DebugBreakExtraWide".as_ptr(),
            bytecode::kDebugBreak0 => return c"DebugBreak0".as_ptr(),
            bytecode::kDebugBreak1 => return c"DebugBreak1".as_ptr(),
            bytecode::kDebugBreak2 => return c"DebugBreak2".as_ptr(),
            bytecode::kDebugBreak3 => return c"DebugBreak3".as_ptr(),
            bytecode::kDebugBreak4 => return c"DebugBreak4".as_ptr(),
            bytecode::kDebugBreak5 => return c"DebugBreak5".as_ptr(),
            bytecode::kDebugBreak6 => return c"DebugBreak6".as_ptr(),
            bytecode::kLdar => return c"Ldar".as_ptr(),
            bytecode::kLdaZero => return c"LdaZero".as_ptr(),
            bytecode::kLdaSmi => return c"LdaSmi".as_ptr(),
            bytecode::kLdaUndefined => return c"LdaUndefined".as_ptr(),
            bytecode::kLdaNull => return c"LdaNull".as_ptr(),
            bytecode::kLdaTheHole => return c"LdaTheHole".as_ptr(),
            bytecode::kLdaTdzHole => return c"LdaTdzHole".as_ptr(),
            bytecode::kLdaTrue => return c"LdaTrue".as_ptr(),
            bytecode::kLdaFalse => return c"LdaFalse".as_ptr(),
            bytecode::kLdaConstant => return c"LdaConstant".as_ptr(),
            bytecode::kLdaContextSlotNoCell => return c"LdaContextSlotNoCell".as_ptr(),
            bytecode::kLdaContextSlot => return c"LdaContextSlot".as_ptr(),
            bytecode::kLdaImmutableContextSlot => return c"LdaImmutableContextSlot".as_ptr(),
            bytecode::kLdaCurrentContextSlotNoCell => return c"LdaCurrentContextSlotNoCell".as_ptr(),
            bytecode::kLdaCurrentContextSlot => return c"LdaCurrentContextSlot".as_ptr(),
            bytecode::kLdaImmutableCurrentContextSlot => return c"LdaImmutableCurrentContextSlot".as_ptr(),
            bytecode::kStar => return c"Star".as_ptr(),
            bytecode::kMov => return c"Mov".as_ptr(),
            bytecode::kPushContext => return c"PushContext".as_ptr(),
            bytecode::kPopContext => return c"PopContext".as_ptr(),
            bytecode::kTestReferenceEqual => return c"TestReferenceEqual".as_ptr(),
            bytecode::kTestUndetectable => return c"TestUndetectable".as_ptr(),
            bytecode::kTestNull => return c"TestNull".as_ptr(),
            bytecode::kTestUndefined => return c"TestUndefined".as_ptr(),
            bytecode::kTestTypeOf => return c"TestTypeOf".as_ptr(),
            bytecode::kLdaGlobal => return c"LdaGlobal".as_ptr(),
            bytecode::kLdaGlobalInsideTypeof => return c"LdaGlobalInsideTypeof".as_ptr(),
            bytecode::kStaGlobal => return c"StaGlobal".as_ptr(),
            bytecode::kStaContextSlotNoCell => return c"StaContextSlotNoCell".as_ptr(),
            bytecode::kStaCurrentContextSlotNoCell => return c"StaCurrentContextSlotNoCell".as_ptr(),
            bytecode::kStaContextSlot => return c"StaContextSlot".as_ptr(),
            bytecode::kStaCurrentContextSlot => return c"StaCurrentContextSlot".as_ptr(),
            bytecode::kLdaLookupSlot => return c"LdaLookupSlot".as_ptr(),
            bytecode::kLdaLookupContextSlotNoCell => return c"LdaLookupContextSlotNoCell".as_ptr(),
            bytecode::kLdaLookupContextSlot => return c"LdaLookupContextSlot".as_ptr(),
            bytecode::kLdaLookupGlobalSlot => return c"LdaLookupGlobalSlot".as_ptr(),
            bytecode::kLdaLookupSlotInsideTypeof => return c"LdaLookupSlotInsideTypeof".as_ptr(),
            bytecode::kLdaLookupContextSlotNoCellInsideTypeof => {
                return c"LdaLookupContextSlotNoCellInsideTypeof".as_ptr();
            }
            bytecode::kLdaLookupContextSlotInsideTypeof => return c"LdaLookupContextSlotInsideTypeof".as_ptr(),
            bytecode::kLdaLookupGlobalSlotInsideTypeof => return c"LdaLookupGlobalSlotInsideTypeof".as_ptr(),
            bytecode::kStaLookupSlot => return c"StaLookupSlot".as_ptr(),
            bytecode::kGetNamedProperty => return c"GetNamedProperty".as_ptr(),
            bytecode::kGetNamedPropertyFromSuper => return c"GetNamedPropertyFromSuper".as_ptr(),
            bytecode::kGetKeyedProperty => return c"GetKeyedProperty".as_ptr(),
            bytecode::kGetEnumeratedKeyedProperty => return c"GetEnumeratedKeyedProperty".as_ptr(),
            bytecode::kGetPrivateField => return c"GetPrivateField".as_ptr(),
            bytecode::kLdaModuleVariable => return c"LdaModuleVariable".as_ptr(),
            bytecode::kStaModuleVariable => return c"StaModuleVariable".as_ptr(),
            bytecode::kSetNamedProperty => return c"SetNamedProperty".as_ptr(),
            bytecode::kDefineNamedOwnProperty => return c"DefineNamedOwnProperty".as_ptr(),
            bytecode::kDefineNamedOwnPropertyInLiteral => return c"DefineNamedOwnPropertyInLiteral".as_ptr(),
            bytecode::kSetKeyedProperty => return c"SetKeyedProperty".as_ptr(),
            bytecode::kDefineKeyedOwnProperty => return c"DefineKeyedOwnProperty".as_ptr(),
            bytecode::kStaInArrayLiteral => return c"StaInArrayLiteral".as_ptr(),
            bytecode::kDefineKeyedOwnPropertyInLiteral => return c"DefineKeyedOwnPropertyInLiteral".as_ptr(),
            bytecode::kSetPrototypeProperties => return c"SetPrototypeProperties".as_ptr(),
            bytecode::kSetPrivateField => return c"SetPrivateField".as_ptr(),
            bytecode::kAdd => return c"Add".as_ptr(),
            bytecode::kSub => return c"Sub".as_ptr(),
            bytecode::kMul => return c"Mul".as_ptr(),
            bytecode::kDiv => return c"Div".as_ptr(),
            bytecode::kMod => return c"Mod".as_ptr(),
            bytecode::kExp => return c"Exp".as_ptr(),
            bytecode::kBitwiseOr => return c"BitwiseOr".as_ptr(),
            bytecode::kBitwiseXor => return c"BitwiseXor".as_ptr(),
            bytecode::kBitwiseAnd => return c"BitwiseAnd".as_ptr(),
            bytecode::kShiftLeft => return c"ShiftLeft".as_ptr(),
            bytecode::kShiftRight => return c"ShiftRight".as_ptr(),
            bytecode::kShiftRightLogical => return c"ShiftRightLogical".as_ptr(),
            bytecode::kAdd_StringConstant_Internalize => return c"Add_StringConstant_Internalize".as_ptr(),
            bytecode::kAddSmi => return c"AddSmi".as_ptr(),
            bytecode::kSubSmi => return c"SubSmi".as_ptr(),
            bytecode::kMulSmi => return c"MulSmi".as_ptr(),
            bytecode::kDivSmi => return c"DivSmi".as_ptr(),
            bytecode::kModSmi => return c"ModSmi".as_ptr(),
            bytecode::kExpSmi => return c"ExpSmi".as_ptr(),
            bytecode::kBitwiseOrSmi => return c"BitwiseOrSmi".as_ptr(),
            bytecode::kBitwiseXorSmi => return c"BitwiseXorSmi".as_ptr(),
            bytecode::kBitwiseAndSmi => return c"BitwiseAndSmi".as_ptr(),
            bytecode::kShiftLeftSmi => return c"ShiftLeftSmi".as_ptr(),
            bytecode::kShiftRightSmi => return c"ShiftRightSmi".as_ptr(),
            bytecode::kShiftRightLogicalSmi => return c"ShiftRightLogicalSmi".as_ptr(),
            bytecode::kInc => return c"Inc".as_ptr(),
            bytecode::kDec => return c"Dec".as_ptr(),
            bytecode::kNegate => return c"Negate".as_ptr(),
            bytecode::kBitwiseNot => return c"BitwiseNot".as_ptr(),
            bytecode::kToBooleanLogicalNot => return c"ToBooleanLogicalNot".as_ptr(),
            bytecode::kLogicalNot => return c"LogicalNot".as_ptr(),
            bytecode::kTypeOf => return c"TypeOf".as_ptr(),
            bytecode::kDeletePropertyStrict => return c"DeletePropertyStrict".as_ptr(),
            bytecode::kDeletePropertySloppy => return c"DeletePropertySloppy".as_ptr(),
            bytecode::kGetSuperConstructor => return c"GetSuperConstructor".as_ptr(),
            bytecode::kFindNonDefaultConstructorOrConstruct => return c"FindNonDefaultConstructorOrConstruct".as_ptr(),
            bytecode::kCallAnyReceiver => return c"CallAnyReceiver".as_ptr(),
            bytecode::kCallProperty => return c"CallProperty".as_ptr(),
            bytecode::kCallProperty0 => return c"CallProperty0".as_ptr(),
            bytecode::kCallProperty1 => return c"CallProperty1".as_ptr(),
            bytecode::kCallProperty2 => return c"CallProperty2".as_ptr(),
            bytecode::kCallUndefinedReceiver => return c"CallUndefinedReceiver".as_ptr(),
            bytecode::kCallUndefinedReceiver0 => return c"CallUndefinedReceiver0".as_ptr(),
            bytecode::kCallUndefinedReceiver1 => return c"CallUndefinedReceiver1".as_ptr(),
            bytecode::kCallUndefinedReceiver2 => return c"CallUndefinedReceiver2".as_ptr(),
            bytecode::kCallWithSpread => return c"CallWithSpread".as_ptr(),
            bytecode::kCallRuntime => return c"CallRuntime".as_ptr(),
            bytecode::kCallRuntimeForPair => return c"CallRuntimeForPair".as_ptr(),
            bytecode::kCallJSRuntime => return c"CallJSRuntime".as_ptr(),
            bytecode::kInvokeIntrinsic => return c"InvokeIntrinsic".as_ptr(),
            bytecode::kConstruct => return c"Construct".as_ptr(),
            bytecode::kConstructWithSpread => return c"ConstructWithSpread".as_ptr(),
            bytecode::kConstructForwardAllArgs => return c"ConstructForwardAllArgs".as_ptr(),
            bytecode::kTestEqual => return c"TestEqual".as_ptr(),
            bytecode::kTestEqualStrict => return c"TestEqualStrict".as_ptr(),
            bytecode::kTestLessThan => return c"TestLessThan".as_ptr(),
            bytecode::kTestGreaterThan => return c"TestGreaterThan".as_ptr(),
            bytecode::kTestLessThanOrEqual => return c"TestLessThanOrEqual".as_ptr(),
            bytecode::kTestGreaterThanOrEqual => return c"TestGreaterThanOrEqual".as_ptr(),
            bytecode::kTestInstanceOf => return c"TestInstanceOf".as_ptr(),
            bytecode::kTestIn => return c"TestIn".as_ptr(),
            bytecode::kToName => return c"ToName".as_ptr(),
            bytecode::kToNumber => return c"ToNumber".as_ptr(),
            bytecode::kToNumeric => return c"ToNumeric".as_ptr(),
            bytecode::kToObject => return c"ToObject".as_ptr(),
            bytecode::kToString => return c"ToString".as_ptr(),
            bytecode::kToBoolean => return c"ToBoolean".as_ptr(),
            bytecode::kCreateRegExpLiteral => return c"CreateRegExpLiteral".as_ptr(),
            bytecode::kCreateArrayLiteral => return c"CreateArrayLiteral".as_ptr(),
            bytecode::kCreateArrayFromIterable => return c"CreateArrayFromIterable".as_ptr(),
            bytecode::kCreateEmptyArrayLiteral => return c"CreateEmptyArrayLiteral".as_ptr(),
            bytecode::kCreateObjectLiteral => return c"CreateObjectLiteral".as_ptr(),
            bytecode::kCreateEmptyObjectLiteral => return c"CreateEmptyObjectLiteral".as_ptr(),
            bytecode::kCloneObject => return c"CloneObject".as_ptr(),
            bytecode::kGetTemplateObject => return c"GetTemplateObject".as_ptr(),
            bytecode::kCreateClosure => return c"CreateClosure".as_ptr(),
            bytecode::kCreateBlockContext => return c"CreateBlockContext".as_ptr(),
            bytecode::kCreateCatchContext => return c"CreateCatchContext".as_ptr(),
            bytecode::kCreateFunctionContext => return c"CreateFunctionContext".as_ptr(),
            bytecode::kCreateFunctionContextWithCells => return c"CreateFunctionContextWithCells".as_ptr(),
            bytecode::kCreateEvalContext => return c"CreateEvalContext".as_ptr(),
            bytecode::kCreateWithContext => return c"CreateWithContext".as_ptr(),
            bytecode::kCreateMappedArguments => return c"CreateMappedArguments".as_ptr(),
            bytecode::kCreateUnmappedArguments => return c"CreateUnmappedArguments".as_ptr(),
            bytecode::kCreateRestParameter => return c"CreateRestParameter".as_ptr(),
            bytecode::kJumpLoop => return c"JumpLoop".as_ptr(),
            bytecode::kJump => return c"Jump".as_ptr(),
            bytecode::kJumpConstant => return c"JumpConstant".as_ptr(),
            bytecode::kJumpIfNullConstant => return c"JumpIfNullConstant".as_ptr(),
            bytecode::kJumpIfNotNullConstant => return c"JumpIfNotNullConstant".as_ptr(),
            bytecode::kJumpIfUndefinedConstant => return c"JumpIfUndefinedConstant".as_ptr(),
            bytecode::kJumpIfNotUndefinedConstant => return c"JumpIfNotUndefinedConstant".as_ptr(),
            bytecode::kJumpIfUndefinedOrNullConstant => return c"JumpIfUndefinedOrNullConstant".as_ptr(),
            bytecode::kJumpIfTrueConstant => return c"JumpIfTrueConstant".as_ptr(),
            bytecode::kJumpIfFalseConstant => return c"JumpIfFalseConstant".as_ptr(),
            bytecode::kJumpIfJSReceiverConstant => return c"JumpIfJSReceiverConstant".as_ptr(),
            bytecode::kJumpIfForInDoneConstant => return c"JumpIfForInDoneConstant".as_ptr(),
            bytecode::kJumpIfToBooleanTrueConstant => return c"JumpIfToBooleanTrueConstant".as_ptr(),
            bytecode::kJumpIfToBooleanFalseConstant => return c"JumpIfToBooleanFalseConstant".as_ptr(),
            bytecode::kJumpIfToBooleanTrue => return c"JumpIfToBooleanTrue".as_ptr(),
            bytecode::kJumpIfToBooleanFalse => return c"JumpIfToBooleanFalse".as_ptr(),
            bytecode::kJumpIfTrue => return c"JumpIfTrue".as_ptr(),
            bytecode::kJumpIfFalse => return c"JumpIfFalse".as_ptr(),
            bytecode::kJumpIfNull => return c"JumpIfNull".as_ptr(),
            bytecode::kJumpIfNotNull => return c"JumpIfNotNull".as_ptr(),
            bytecode::kJumpIfUndefined => return c"JumpIfUndefined".as_ptr(),
            bytecode::kJumpIfNotUndefined => return c"JumpIfNotUndefined".as_ptr(),
            bytecode::kJumpIfUndefinedOrNull => return c"JumpIfUndefinedOrNull".as_ptr(),
            bytecode::kJumpIfJSReceiver => return c"JumpIfJSReceiver".as_ptr(),
            bytecode::kJumpIfForInDone => return c"JumpIfForInDone".as_ptr(),
            bytecode::kSwitchOnSmiNoFeedback => return c"SwitchOnSmiNoFeedback".as_ptr(),
            bytecode::kForInEnumerate => return c"ForInEnumerate".as_ptr(),
            bytecode::kForInPrepare => return c"ForInPrepare".as_ptr(),
            bytecode::kForInNext => return c"ForInNext".as_ptr(),
            bytecode::kForInStep => return c"ForInStep".as_ptr(),
            bytecode::kForOfNext => return c"ForOfNext".as_ptr(),
            bytecode::kSetPendingMessage => return c"SetPendingMessage".as_ptr(),
            bytecode::kThrow => return c"Throw".as_ptr(),
            bytecode::kReThrow => return c"ReThrow".as_ptr(),
            bytecode::kReturn => return c"Return".as_ptr(),
            bytecode::kThrowReferenceErrorIfTdzHole => return c"ThrowReferenceErrorIfTdzHole".as_ptr(),
            bytecode::kThrowSuperNotCalledIfTdzHole => return c"ThrowSuperNotCalledIfTdzHole".as_ptr(),
            bytecode::kThrowSuperAlreadyCalledIfNotTdzHole => return c"ThrowSuperAlreadyCalledIfNotTdzHole".as_ptr(),
            bytecode::kThrowIfNotSuperConstructor => return c"ThrowIfNotSuperConstructor".as_ptr(),
            bytecode::kSwitchOnGeneratorState => return c"SwitchOnGeneratorState".as_ptr(),
            bytecode::kSuspendGenerator => return c"SuspendGenerator".as_ptr(),
            bytecode::kResumeGenerator => return c"ResumeGenerator".as_ptr(),
            bytecode::kGetIterator => return c"GetIterator".as_ptr(),
            bytecode::kArrayDestructure => return c"ArrayDestructure".as_ptr(),
            bytecode::kDebugger => return c"Debugger".as_ptr(),
            bytecode::kIncBlockCounter => return c"IncBlockCounter".as_ptr(),
            bytecode::kAbort => return c"Abort".as_ptr(),
            bytecode::kStar15 => return c"Star15".as_ptr(),
            bytecode::kStar14 => return c"Star14".as_ptr(),
            bytecode::kStar13 => return c"Star13".as_ptr(),
            bytecode::kStar12 => return c"Star12".as_ptr(),
            bytecode::kStar11 => return c"Star11".as_ptr(),
            bytecode::kStar10 => return c"Star10".as_ptr(),
            bytecode::kStar9 => return c"Star9".as_ptr(),
            bytecode::kStar8 => return c"Star8".as_ptr(),
            bytecode::kStar7 => return c"Star7".as_ptr(),
            bytecode::kStar6 => return c"Star6".as_ptr(),
            bytecode::kStar5 => return c"Star5".as_ptr(),
            bytecode::kStar4 => return c"Star4".as_ptr(),
            bytecode::kStar3 => return c"Star3".as_ptr(),
            bytecode::kStar2 => return c"Star2".as_ptr(),
            bytecode::kStar1 => return c"Star1".as_ptr(),
            bytecode::kStar0 => return c"Star0".as_ptr(),
            bytecode::kIllegal => return c"Illegal".as_ptr(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Returns string representation of |bytecode| combined with |operand_scale|
    /// using the optionally provided |separator|.
    pub unsafe fn ToString_OperandScale(
        ret: *mut basic_string<i8>,
        bytecode: Bytecode,
        operand_scale: OperandScale,
        separator: *const i8,
    ) {
        rt::local!(value, basic_string<i8>);
        <basic_string<i8>>::ctor_0(value, Self::ToString(bytecode), rt::zeroed!(allocator<i8>));
        let _value = rt::guard(value);
        if operand_scale > operand_scale::kSingle {
            let prefix_bytecode = Self::OperandScaleToPrefixBytecode(operand_scale);
            rt::local!(suffix, basic_string<i8>);
            <basic_string<i8>>::ctor_0(suffix, Self::ToString(prefix_bytecode), rt::zeroed!(allocator<i8>));
            let _suffix = rt::guard(suffix);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                ret,
                <basic_string<i8>>::append_string_ref(<basic_string<i8>>::append(value, separator), suffix),
            );
        } else {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, value);
        }
    }

    /// Returns a debug break bytecode to replace |bytecode|.
    pub unsafe fn GetDebugBreak(bytecode: Bytecode) -> Bytecode {
        if bytecode == bytecode::kWide {
            return bytecode::kDebugBreakWide;
        }
        if bytecode == bytecode::kExtraWide {
            return bytecode::kDebugBreakExtraWide;
        }
        let bytecode_size = Self::Size(bytecode, operand_scale::kSingle);
        if bytecode_size == Self::Size(bytecode::kDebugBreak0, operand_scale::kSingle) {
            return bytecode::kDebugBreak0;
        }
        if bytecode_size == Self::Size(bytecode::kDebugBreak1, operand_scale::kSingle) {
            return bytecode::kDebugBreak1;
        }
        if bytecode_size == Self::Size(bytecode::kDebugBreak2, operand_scale::kSingle) {
            return bytecode::kDebugBreak2;
        }
        if bytecode_size == Self::Size(bytecode::kDebugBreak3, operand_scale::kSingle) {
            return bytecode::kDebugBreak3;
        }
        if bytecode_size == Self::Size(bytecode::kDebugBreak4, operand_scale::kSingle) {
            return bytecode::kDebugBreak4;
        }
        if bytecode_size == Self::Size(bytecode::kDebugBreak5, operand_scale::kSingle) {
            return bytecode::kDebugBreak5;
        }
        if bytecode_size == Self::Size(bytecode::kDebugBreak6, operand_scale::kSingle) {
            return bytecode::kDebugBreak6;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Returns true if the bytecode is a debug break.
    pub unsafe fn IsDebugBreak(bytecode: Bytecode) -> bool {
        match bytecode {
            bytecode::kDebugBreak0
            | bytecode::kDebugBreak1
            | bytecode::kDebugBreak2
            | bytecode::kDebugBreak3
            | bytecode::kDebugBreak4
            | bytecode::kDebugBreak5
            | bytecode::kDebugBreak6
            | bytecode::kDebugBreakWide
            | bytecode::kDebugBreakExtraWide => return true,
            _ => {}
        }
        false
    }

    /// Returns true if |operand_type| is any type of register operand.
    pub unsafe fn IsRegisterOperandType(operand_type: OperandType) -> bool {
        match operand_type {
            operand_type::kReg => return true,
            operand_type::kRegList => return true,
            operand_type::kRegPair => return true,
            operand_type::kRegOut => return true,
            operand_type::kRegOutList => return true,
            operand_type::kRegOutPair => return true,
            operand_type::kRegOutTriple => return true,
            operand_type::kRegInOut => return true,
            operand_type::kNone => {}
            operand_type::kFlag8 => {}
            operand_type::kFlag16 => {}
            operand_type::kIntrinsicId => {}
            operand_type::kRuntimeId => {}
            operand_type::kNativeContextIndex => {}
            operand_type::kAbortReason => {}
            operand_type::kEmbeddedFeedback => {}
            operand_type::kConstantPoolIndex => {}
            operand_type::kFeedbackSlot => {}
            operand_type::kContextSlot => {}
            operand_type::kCoverageSlot => {}
            operand_type::kUImm => {}
            operand_type::kRegCount => {}
            operand_type::kImm => {}
            _ => {}
        }
        false
    }

    /// Returns true if |operand_type| represents a register list operand.
    pub unsafe fn IsRegisterListOperandType(operand_type: OperandType) -> bool {
        match operand_type {
            operand_type::kRegList | operand_type::kRegOutList => true,
            _ => false,
        }
    }

    /// Returns true if there is a call in the most-frequently executed path
    /// through the bytecode's handler.
    pub unsafe fn MakesCallAlongCriticalPath(bytecode: Bytecode) -> bool {
        if Self::IsCallOrConstruct(bytecode) || Self::IsCallRuntime(bytecode) {
            return true;
        }
        match bytecode {
            bytecode::kCreateWithContext
            | bytecode::kCreateBlockContext
            | bytecode::kCreateCatchContext
            | bytecode::kCreateRegExpLiteral
            | bytecode::kGetIterator
            | bytecode::kArrayDestructure => true,
            _ => false,
        }
    }

    /// Returns true if |operand_type| represents a register used as an input.
    pub unsafe fn IsRegisterInputOperandType(operand_type: OperandType) -> bool {
        match operand_type {
            operand_type::kReg => return true,
            operand_type::kRegList => return true,
            operand_type::kRegPair => return true,
            operand_type::kRegInOut => return true,
            operand_type::kNone => {}
            operand_type::kFlag8 => {}
            operand_type::kFlag16 => {}
            operand_type::kIntrinsicId => {}
            operand_type::kRuntimeId => {}
            operand_type::kNativeContextIndex => {}
            operand_type::kAbortReason => {}
            operand_type::kEmbeddedFeedback => {}
            operand_type::kConstantPoolIndex => {}
            operand_type::kFeedbackSlot => {}
            operand_type::kContextSlot => {}
            operand_type::kCoverageSlot => {}
            operand_type::kUImm => {}
            operand_type::kRegCount => {}
            operand_type::kImm => {}
            operand_type::kRegOut => {}
            operand_type::kRegOutList => {}
            operand_type::kRegOutPair => {}
            operand_type::kRegOutTriple => {}
            _ => {}
        }
        false
    }

    /// Returns true if |operand_type| represents a register used as an output.
    pub unsafe fn IsRegisterOutputOperandType(operand_type: OperandType) -> bool {
        match operand_type {
            operand_type::kRegOut => return true,
            operand_type::kRegOutList => return true,
            operand_type::kRegOutPair => return true,
            operand_type::kRegOutTriple => return true,
            operand_type::kRegInOut => return true,
            operand_type::kNone => {}
            operand_type::kFlag8 => {}
            operand_type::kFlag16 => {}
            operand_type::kIntrinsicId => {}
            operand_type::kRuntimeId => {}
            operand_type::kNativeContextIndex => {}
            operand_type::kAbortReason => {}
            operand_type::kEmbeddedFeedback => {}
            operand_type::kConstantPoolIndex => {}
            operand_type::kFeedbackSlot => {}
            operand_type::kContextSlot => {}
            operand_type::kCoverageSlot => {}
            operand_type::kUImm => {}
            operand_type::kRegCount => {}
            operand_type::kImm => {}
            operand_type::kReg => {}
            operand_type::kRegList => {}
            operand_type::kRegPair => {}
            _ => {}
        }
        false
    }

    /// Returns true if the handler for |bytecode| should look ahead and inline a
    /// dispatch to a Star bytecode.
    pub unsafe fn IsStarLookahead(bytecode: Bytecode, operand_scale: OperandScale) -> bool {
        if operand_scale == operand_scale::kSingle {
            match bytecode {
                // Short-star lookahead is required for correctness on kDebugBreak0. The
                // handler for all short-star codes re-reads the opcode from the bytecode
                // array and would not work correctly if it instead read kDebugBreak0.
                bytecode::kDebugBreak0
                | bytecode::kLdaZero
                | bytecode::kLdaSmi
                | bytecode::kLdaNull
                | bytecode::kLdaTheHole
                | bytecode::kLdaTdzHole
                | bytecode::kLdaConstant
                | bytecode::kLdaUndefined
                | bytecode::kLdaGlobal
                | bytecode::kGetNamedProperty
                | bytecode::kGetKeyedProperty
                | bytecode::kLdaContextSlotNoCell
                | bytecode::kLdaImmutableContextSlot
                | bytecode::kLdaCurrentContextSlotNoCell
                | bytecode::kLdaImmutableCurrentContextSlot
                | bytecode::kAdd
                | bytecode::kSub
                | bytecode::kMul
                | bytecode::kAddSmi
                | bytecode::kSubSmi
                | bytecode::kInc
                | bytecode::kDec
                | bytecode::kTypeOf
                | bytecode::kCallAnyReceiver
                | bytecode::kCallProperty
                | bytecode::kCallProperty0
                | bytecode::kCallProperty1
                | bytecode::kCallProperty2
                | bytecode::kCallUndefinedReceiver
                | bytecode::kCallUndefinedReceiver0
                | bytecode::kCallUndefinedReceiver1
                | bytecode::kCallUndefinedReceiver2
                | bytecode::kConstruct
                | bytecode::kConstructWithSpread
                | bytecode::kCreateObjectLiteral
                | bytecode::kCreateArrayLiteral
                | bytecode::kThrowReferenceErrorIfTdzHole
                | bytecode::kGetTemplateObject => return true,
                _ => return false,
            }
        }
        false
    }

    /// Returns true if the bytecode has wider operand forms.
    pub unsafe fn IsBytecodeWithScalableOperands(bytecode: Bytecode) -> bool {
        for i in 0..Self::NumberOfOperands(bytecode) {
            if Self::OperandIsScalable(bytecode, i) {
                return true;
            }
        }
        false
    }

    /// Returns true if |operand_type| is unsigned, false if signed.
    pub unsafe fn IsUnsignedOperandType(operand_type: OperandType) -> bool {
        match operand_type {
            operand_type::kNone => return OperandTypeInfoTraits_0::kIsUnsigned,
            operand_type::kFlag8 => return OperandTypeInfoTraits_3::kIsUnsigned,
            operand_type::kFlag16 => return OperandTypeInfoTraits_4::kIsUnsigned,
            operand_type::kIntrinsicId => return OperandTypeInfoTraits_3::kIsUnsigned,
            operand_type::kRuntimeId => return OperandTypeInfoTraits_4::kIsUnsigned,
            operand_type::kNativeContextIndex => return OperandTypeInfoTraits_3::kIsUnsigned,
            operand_type::kAbortReason => return OperandTypeInfoTraits_3::kIsUnsigned,
            operand_type::kEmbeddedFeedback => return OperandTypeInfoTraits_3::kIsUnsigned,
            operand_type::kConstantPoolIndex => return OperandTypeInfoTraits_2::kIsUnsigned,
            operand_type::kFeedbackSlot => return OperandTypeInfoTraits_2::kIsUnsigned,
            operand_type::kContextSlot => return OperandTypeInfoTraits_2::kIsUnsigned,
            operand_type::kCoverageSlot => return OperandTypeInfoTraits_2::kIsUnsigned,
            operand_type::kUImm => return OperandTypeInfoTraits_2::kIsUnsigned,
            operand_type::kRegCount => return OperandTypeInfoTraits_2::kIsUnsigned,
            operand_type::kImm => return OperandTypeInfoTraits_1::kIsUnsigned,
            operand_type::kReg => return OperandTypeInfoTraits_1::kIsUnsigned,
            operand_type::kRegList => return OperandTypeInfoTraits_1::kIsUnsigned,
            operand_type::kRegPair => return OperandTypeInfoTraits_1::kIsUnsigned,
            operand_type::kRegOut => return OperandTypeInfoTraits_1::kIsUnsigned,
            operand_type::kRegOutList => return OperandTypeInfoTraits_1::kIsUnsigned,
            operand_type::kRegOutPair => return OperandTypeInfoTraits_1::kIsUnsigned,
            operand_type::kRegOutTriple => return OperandTypeInfoTraits_1::kIsUnsigned,
            operand_type::kRegInOut => return OperandTypeInfoTraits_1::kIsUnsigned,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Returns true if a handler is generated for a bytecode at a given
    /// operand scale. All bytecodes have handlers at OperandScale::kSingle,
    /// but only bytecodes with scalable operands have handlers with larger
    /// OperandScale values.
    pub unsafe fn BytecodeHasHandler(bytecode: Bytecode, operand_scale: OperandScale) -> bool {
        (operand_scale == operand_scale::kSingle && (!Self::IsShortStar(bytecode) || bytecode == bytecode::kStar0))
            || Self::IsBytecodeWithScalableOperands(bytecode)
    }
}

pub unsafe fn op_shl(os: *mut ostream, bytecode: *const Bytecode) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, Bytecodes::ToString(*bytecode))
}

/// Enumeration of interpreter bytecodes.
pub type Bytecode = u8;
pub mod bytecode {
    pub const kWide: u8 = 0;
    pub const kExtraWide: u8 = 1;
    pub const kDebugBreakWide: u8 = 2;
    pub const kDebugBreakExtraWide: u8 = 3;
    pub const kDebugBreak0: u8 = 4;
    pub const kDebugBreak1: u8 = 5;
    pub const kDebugBreak2: u8 = 6;
    pub const kDebugBreak3: u8 = 7;
    pub const kDebugBreak4: u8 = 8;
    pub const kDebugBreak5: u8 = 9;
    pub const kDebugBreak6: u8 = 10;
    pub const kLdar: u8 = 11;
    pub const kLdaZero: u8 = 12;
    pub const kLdaSmi: u8 = 13;
    pub const kLdaUndefined: u8 = 14;
    pub const kLdaNull: u8 = 15;
    pub const kLdaTheHole: u8 = 16;
    pub const kLdaTdzHole: u8 = 17;
    pub const kLdaTrue: u8 = 18;
    pub const kLdaFalse: u8 = 19;
    pub const kLdaConstant: u8 = 20;
    pub const kLdaContextSlotNoCell: u8 = 21;
    pub const kLdaContextSlot: u8 = 22;
    pub const kLdaImmutableContextSlot: u8 = 23;
    pub const kLdaCurrentContextSlotNoCell: u8 = 24;
    pub const kLdaCurrentContextSlot: u8 = 25;
    pub const kLdaImmutableCurrentContextSlot: u8 = 26;
    pub const kStar: u8 = 27;
    pub const kMov: u8 = 28;
    pub const kPushContext: u8 = 29;
    pub const kPopContext: u8 = 30;
    pub const kTestReferenceEqual: u8 = 31;
    pub const kTestUndetectable: u8 = 32;
    pub const kTestNull: u8 = 33;
    pub const kTestUndefined: u8 = 34;
    pub const kTestTypeOf: u8 = 35;
    pub const kLdaGlobal: u8 = 36;
    pub const kLdaGlobalInsideTypeof: u8 = 37;
    pub const kStaGlobal: u8 = 38;
    pub const kStaContextSlotNoCell: u8 = 39;
    pub const kStaCurrentContextSlotNoCell: u8 = 40;
    pub const kStaContextSlot: u8 = 41;
    pub const kStaCurrentContextSlot: u8 = 42;
    pub const kLdaLookupSlot: u8 = 43;
    pub const kLdaLookupContextSlotNoCell: u8 = 44;
    pub const kLdaLookupContextSlot: u8 = 45;
    pub const kLdaLookupGlobalSlot: u8 = 46;
    pub const kLdaLookupSlotInsideTypeof: u8 = 47;
    pub const kLdaLookupContextSlotNoCellInsideTypeof: u8 = 48;
    pub const kLdaLookupContextSlotInsideTypeof: u8 = 49;
    pub const kLdaLookupGlobalSlotInsideTypeof: u8 = 50;
    pub const kStaLookupSlot: u8 = 51;
    pub const kGetNamedProperty: u8 = 52;
    pub const kGetNamedPropertyFromSuper: u8 = 53;
    pub const kGetKeyedProperty: u8 = 54;
    pub const kGetEnumeratedKeyedProperty: u8 = 55;
    pub const kGetPrivateField: u8 = 56;
    pub const kLdaModuleVariable: u8 = 57;
    pub const kStaModuleVariable: u8 = 58;
    pub const kSetNamedProperty: u8 = 59;
    pub const kDefineNamedOwnProperty: u8 = 60;
    pub const kDefineNamedOwnPropertyInLiteral: u8 = 61;
    pub const kSetKeyedProperty: u8 = 62;
    pub const kDefineKeyedOwnProperty: u8 = 63;
    pub const kStaInArrayLiteral: u8 = 64;
    pub const kDefineKeyedOwnPropertyInLiteral: u8 = 65;
    pub const kSetPrototypeProperties: u8 = 66;
    pub const kSetPrivateField: u8 = 67;
    pub const kAdd: u8 = 68;
    pub const kSub: u8 = 69;
    pub const kMul: u8 = 70;
    pub const kDiv: u8 = 71;
    pub const kMod: u8 = 72;
    pub const kExp: u8 = 73;
    pub const kBitwiseOr: u8 = 74;
    pub const kBitwiseXor: u8 = 75;
    pub const kBitwiseAnd: u8 = 76;
    pub const kShiftLeft: u8 = 77;
    pub const kShiftRight: u8 = 78;
    pub const kShiftRightLogical: u8 = 79;
    pub const kAdd_StringConstant_Internalize: u8 = 80;
    pub const kAddSmi: u8 = 81;
    pub const kSubSmi: u8 = 82;
    pub const kMulSmi: u8 = 83;
    pub const kDivSmi: u8 = 84;
    pub const kModSmi: u8 = 85;
    pub const kExpSmi: u8 = 86;
    pub const kBitwiseOrSmi: u8 = 87;
    pub const kBitwiseXorSmi: u8 = 88;
    pub const kBitwiseAndSmi: u8 = 89;
    pub const kShiftLeftSmi: u8 = 90;
    pub const kShiftRightSmi: u8 = 91;
    pub const kShiftRightLogicalSmi: u8 = 92;
    pub const kInc: u8 = 93;
    pub const kDec: u8 = 94;
    pub const kNegate: u8 = 95;
    pub const kBitwiseNot: u8 = 96;
    pub const kToBooleanLogicalNot: u8 = 97;
    pub const kLogicalNot: u8 = 98;
    pub const kTypeOf: u8 = 99;
    pub const kDeletePropertyStrict: u8 = 100;
    pub const kDeletePropertySloppy: u8 = 101;
    pub const kGetSuperConstructor: u8 = 102;
    pub const kFindNonDefaultConstructorOrConstruct: u8 = 103;
    pub const kCallAnyReceiver: u8 = 104;
    pub const kCallProperty: u8 = 105;
    pub const kCallProperty0: u8 = 106;
    pub const kCallProperty1: u8 = 107;
    pub const kCallProperty2: u8 = 108;
    pub const kCallUndefinedReceiver: u8 = 109;
    pub const kCallUndefinedReceiver0: u8 = 110;
    pub const kCallUndefinedReceiver1: u8 = 111;
    pub const kCallUndefinedReceiver2: u8 = 112;
    pub const kCallWithSpread: u8 = 113;
    pub const kCallRuntime: u8 = 114;
    pub const kCallRuntimeForPair: u8 = 115;
    pub const kCallJSRuntime: u8 = 116;
    pub const kInvokeIntrinsic: u8 = 117;
    pub const kConstruct: u8 = 118;
    pub const kConstructWithSpread: u8 = 119;
    pub const kConstructForwardAllArgs: u8 = 120;
    pub const kTestEqual: u8 = 121;
    pub const kTestEqualStrict: u8 = 122;
    pub const kTestLessThan: u8 = 123;
    pub const kTestGreaterThan: u8 = 124;
    pub const kTestLessThanOrEqual: u8 = 125;
    pub const kTestGreaterThanOrEqual: u8 = 126;
    pub const kTestInstanceOf: u8 = 127;
    pub const kTestIn: u8 = 128;
    pub const kToName: u8 = 129;
    pub const kToNumber: u8 = 130;
    pub const kToNumeric: u8 = 131;
    pub const kToObject: u8 = 132;
    pub const kToString: u8 = 133;
    pub const kToBoolean: u8 = 134;
    pub const kCreateRegExpLiteral: u8 = 135;
    pub const kCreateArrayLiteral: u8 = 136;
    pub const kCreateArrayFromIterable: u8 = 137;
    pub const kCreateEmptyArrayLiteral: u8 = 138;
    pub const kCreateObjectLiteral: u8 = 139;
    pub const kCreateEmptyObjectLiteral: u8 = 140;
    pub const kCloneObject: u8 = 141;
    pub const kGetTemplateObject: u8 = 142;
    pub const kCreateClosure: u8 = 143;
    pub const kCreateBlockContext: u8 = 144;
    pub const kCreateCatchContext: u8 = 145;
    pub const kCreateFunctionContext: u8 = 146;
    pub const kCreateFunctionContextWithCells: u8 = 147;
    pub const kCreateEvalContext: u8 = 148;
    pub const kCreateWithContext: u8 = 149;
    pub const kCreateMappedArguments: u8 = 150;
    pub const kCreateUnmappedArguments: u8 = 151;
    pub const kCreateRestParameter: u8 = 152;
    pub const kJumpLoop: u8 = 153;
    pub const kJump: u8 = 154;
    pub const kJumpConstant: u8 = 155;
    pub const kJumpIfNullConstant: u8 = 156;
    pub const kJumpIfNotNullConstant: u8 = 157;
    pub const kJumpIfUndefinedConstant: u8 = 158;
    pub const kJumpIfNotUndefinedConstant: u8 = 159;
    pub const kJumpIfUndefinedOrNullConstant: u8 = 160;
    pub const kJumpIfTrueConstant: u8 = 161;
    pub const kJumpIfFalseConstant: u8 = 162;
    pub const kJumpIfJSReceiverConstant: u8 = 163;
    pub const kJumpIfForInDoneConstant: u8 = 164;
    pub const kJumpIfToBooleanTrueConstant: u8 = 165;
    pub const kJumpIfToBooleanFalseConstant: u8 = 166;
    pub const kJumpIfToBooleanTrue: u8 = 167;
    pub const kJumpIfToBooleanFalse: u8 = 168;
    pub const kJumpIfTrue: u8 = 169;
    pub const kJumpIfFalse: u8 = 170;
    pub const kJumpIfNull: u8 = 171;
    pub const kJumpIfNotNull: u8 = 172;
    pub const kJumpIfUndefined: u8 = 173;
    pub const kJumpIfNotUndefined: u8 = 174;
    pub const kJumpIfUndefinedOrNull: u8 = 175;
    pub const kJumpIfJSReceiver: u8 = 176;
    pub const kJumpIfForInDone: u8 = 177;
    pub const kSwitchOnSmiNoFeedback: u8 = 178;
    pub const kForInEnumerate: u8 = 179;
    pub const kForInPrepare: u8 = 180;
    pub const kForInNext: u8 = 181;
    pub const kForInStep: u8 = 182;
    pub const kForOfNext: u8 = 183;
    pub const kSetPendingMessage: u8 = 184;
    pub const kThrow: u8 = 185;
    pub const kReThrow: u8 = 186;
    pub const kReturn: u8 = 187;
    pub const kThrowReferenceErrorIfTdzHole: u8 = 188;
    pub const kThrowSuperNotCalledIfTdzHole: u8 = 189;
    pub const kThrowSuperAlreadyCalledIfNotTdzHole: u8 = 190;
    pub const kThrowIfNotSuperConstructor: u8 = 191;
    pub const kSwitchOnGeneratorState: u8 = 192;
    pub const kSuspendGenerator: u8 = 193;
    pub const kResumeGenerator: u8 = 194;
    pub const kGetIterator: u8 = 195;
    pub const kArrayDestructure: u8 = 196;
    pub const kDebugger: u8 = 197;
    pub const kIncBlockCounter: u8 = 198;
    pub const kAbort: u8 = 199;
    pub const kStar15: u8 = 200;
    pub const kStar14: u8 = 201;
    pub const kStar13: u8 = 202;
    pub const kStar12: u8 = 203;
    pub const kStar11: u8 = 204;
    pub const kStar10: u8 = 205;
    pub const kStar9: u8 = 206;
    pub const kStar8: u8 = 207;
    pub const kStar7: u8 = 208;
    pub const kStar6: u8 = 209;
    pub const kStar5: u8 = 210;
    pub const kStar4: u8 = 211;
    pub const kStar3: u8 = 212;
    pub const kStar2: u8 = 213;
    pub const kStar1: u8 = 214;
    pub const kStar0: u8 = 215;
    pub const kIllegal: u8 = 216;
    /// The COUNT_BYTECODE macro will turn this into kLast = -1 +1 +1... which will
    /// evaluate to the same value as the last real bytecode.
    pub const kLast: u8 = 216;
    pub const kFirstShortStar: u8 = kStar15;
    pub const kLastShortStar: u8 = kStar0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bytecodes {
    pub _empty: u8,
}

impl Bytecodes {
    /// The maximum number of operands a bytecode may have.
    pub const kMaxOperands: i32 = 5;

    /// The total number of bytecodes used.
    pub const kBytecodeCount: i32 = bytecode::kLast as i32 + 1;

    pub const kShortStarCount: i32 = bytecode::kLastShortStar as i32 - bytecode::kFirstShortStar as i32 + 1;

    /// Returns byte value of bytecode.
    #[inline]
    pub unsafe fn ToByte(bytecode: Bytecode) -> u8 { bytecode }

    /// Returns bytecode for |value|.
    #[inline]
    pub unsafe fn FromByte(value: u8) -> Bytecode {
        let bytecode = value;
        bytecode
    }

    /// Returns the prefix bytecode representing an operand scale to be
    /// applied to a a bytecode.
    #[inline]
    pub unsafe fn OperandScaleToPrefixBytecode(operand_scale: OperandScale) -> Bytecode {
        match operand_scale {
            operand_scale::kQuadruple => bytecode::kExtraWide,
            operand_scale::kDouble => bytecode::kWide,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    /// Returns true if the operand scale requires a prefix bytecode.
    #[inline]
    pub unsafe fn OperandScaleRequiresPrefixBytecode(operand_scale: OperandScale) -> bool {
        operand_scale != operand_scale::kSingle
    }

    /// Returns the scaling applied to scalable operands if bytecode is
    /// is a scaling prefix.
    #[inline]
    pub unsafe fn PrefixBytecodeToOperandScale(bytecode: Bytecode) -> OperandScale {
        match bytecode {
            bytecode::kExtraWide | bytecode::kDebugBreakExtraWide => operand_scale::kQuadruple,
            bytecode::kWide | bytecode::kDebugBreakWide => operand_scale::kDouble,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    /// Returns how accumulator is used by |bytecode|.
    #[inline]
    pub unsafe fn GetImplicitRegisterUse(bytecode: Bytecode) -> ImplicitRegisterUse {
        *(Bytecodes_kImplicitRegisterUse.p() as *const ImplicitRegisterUse).add(bytecode as usize)
    }

    /// Returns true if |bytecode| reads the accumulator.
    #[inline]
    pub unsafe fn ReadsAccumulator(bytecode: Bytecode) -> bool {
        BytecodeOperands::ReadsAccumulator(Self::GetImplicitRegisterUse(bytecode))
    }

    /// Returns true if |bytecode| writes the accumulator.
    #[inline]
    pub unsafe fn WritesAccumulator(bytecode: Bytecode) -> bool {
        BytecodeOperands::WritesAccumulator(Self::GetImplicitRegisterUse(bytecode))
    }

    /// Returns true if |bytecode| writes the accumulator.
    #[inline]
    pub unsafe fn ClobbersAccumulator(bytecode: Bytecode) -> bool {
        BytecodeOperands::ClobbersAccumulator(Self::GetImplicitRegisterUse(bytecode))
    }

    /// Returns true if |bytecode| writes to a register not specified by an
    /// operand.
    #[inline]
    pub unsafe fn WritesImplicitRegister(bytecode: Bytecode) -> bool {
        BytecodeOperands::WritesImplicitRegister(Self::GetImplicitRegisterUse(bytecode))
    }

    /// Return true if |bytecode| is an accumulator load without effects,
    /// e.g. LdaConstant, LdaTrue, Ldar.
    #[inline]
    pub unsafe fn IsAccumulatorLoadWithoutEffects(bytecode: Bytecode) -> bool {
        const { assert!(bytecode::kLdar < bytecode::kLdaImmutableCurrentContextSlot) };
        bytecode >= bytecode::kLdar && bytecode <= bytecode::kLdaImmutableCurrentContextSlot
    }

    /// Returns true if |bytecode| is a compare operation without external effects
    /// (e.g., Type cooersion).
    #[inline]
    pub unsafe fn IsCompareWithoutEffects(bytecode: Bytecode) -> bool {
        const { assert!(bytecode::kTestReferenceEqual < bytecode::kTestTypeOf) };
        bytecode >= bytecode::kTestReferenceEqual && bytecode <= bytecode::kTestTypeOf
    }

    #[inline]
    pub unsafe fn IsShortStar(bytecode: Bytecode) -> bool {
        bytecode >= bytecode::kFirstShortStar && bytecode <= bytecode::kLastShortStar
    }

    #[inline]
    pub unsafe fn IsAnyStar(bytecode: Bytecode) -> bool { bytecode == bytecode::kStar || Self::IsShortStar(bytecode) }

    /// Return true if |bytecode| is a register load without effects,
    /// e.g. Mov, Star.
    #[inline]
    pub unsafe fn IsRegisterLoadWithoutEffects(bytecode: Bytecode) -> bool {
        Self::IsShortStar(bytecode) || (bytecode >= bytecode::kStar && bytecode <= bytecode::kPopContext)
    }

    /// Returns true if the bytecode is a conditional jump taking
    /// an immediate byte operand (OperandType::kImm).
    #[inline]
    pub unsafe fn IsConditionalJumpImmediate(bytecode: Bytecode) -> bool {
        bytecode >= bytecode::kJumpIfToBooleanTrue && bytecode <= bytecode::kJumpIfForInDone
    }

    /// Returns true if the bytecode is a conditional jump taking
    /// a constant pool entry (OperandType::kConstantPoolIndex).
    #[inline]
    pub unsafe fn IsConditionalJumpConstant(bytecode: Bytecode) -> bool {
        bytecode >= bytecode::kJumpIfNullConstant && bytecode <= bytecode::kJumpIfToBooleanFalseConstant
    }

    /// Returns true if the bytecode is a conditional jump taking
    /// any kind of operand.
    #[inline]
    pub unsafe fn IsConditionalJump(bytecode: Bytecode) -> bool {
        bytecode >= bytecode::kJumpIfNullConstant && bytecode <= bytecode::kJumpIfForInDone
    }

    /// Returns true if the bytecode is an unconditional jump.
    #[inline]
    pub unsafe fn IsUnconditionalJump(bytecode: Bytecode) -> bool {
        bytecode >= bytecode::kJumpLoop && bytecode <= bytecode::kJumpConstant
    }

    /// Returns true if the bytecode is a jump or a conditional jump taking
    /// an immediate byte operand (OperandType::kImm).
    #[inline]
    pub unsafe fn IsJumpImmediate(bytecode: Bytecode) -> bool {
        bytecode == bytecode::kJump || bytecode == bytecode::kJumpLoop || Self::IsConditionalJumpImmediate(bytecode)
    }

    /// Returns true if the bytecode is a jump or conditional jump taking a
    /// constant pool entry (OperandType::kConstantPoolIndex).
    #[inline]
    pub unsafe fn IsJumpConstant(bytecode: Bytecode) -> bool {
        bytecode >= bytecode::kJumpConstant && bytecode <= bytecode::kJumpIfToBooleanFalseConstant
    }

    /// Returns true if the bytecode is a jump that internally coerces the
    /// accumulator to a boolean.
    #[inline]
    pub unsafe fn IsJumpIfToBoolean(bytecode: Bytecode) -> bool {
        bytecode >= bytecode::kJumpIfToBooleanTrueConstant && bytecode <= bytecode::kJumpIfToBooleanFalse
    }

    /// Returns true if the bytecode is a jump or conditional jump taking
    /// any kind of operand.
    #[inline]
    pub unsafe fn IsJump(bytecode: Bytecode) -> bool {
        bytecode >= bytecode::kJumpLoop && bytecode <= bytecode::kJumpIfForInDone
    }

    /// Returns true if the bytecode is a forward jump or conditional jump taking
    /// any kind of operand.
    #[inline]
    pub unsafe fn IsForwardJump(bytecode: Bytecode) -> bool {
        bytecode >= bytecode::kJump && bytecode <= bytecode::kJumpIfForInDone
    }

    /// Return true if |bytecode| is a jump without effects,
    /// e.g. any jump excluding JumpLoop due to having an implicit
    /// StackCheck.
    #[inline]
    pub unsafe fn IsJumpWithoutEffects(bytecode: Bytecode) -> bool {
        Self::IsJump(bytecode) && bytecode != bytecode::kJumpLoop
    }

    /// Returns true if the bytecode is a switch.
    #[inline]
    pub unsafe fn IsSwitch(bytecode: Bytecode) -> bool {
        bytecode == bytecode::kSwitchOnSmiNoFeedback || bytecode == bytecode::kSwitchOnGeneratorState
    }

    /// Returns true if |bytecode| has no effects. These bytecodes only manipulate
    /// interpreter frame state and will never throw.
    #[inline]
    pub unsafe fn IsWithoutExternalSideEffects(bytecode: Bytecode) -> bool {
        Self::IsAccumulatorLoadWithoutEffects(bytecode)
            || Self::IsRegisterLoadWithoutEffects(bytecode)
            || Self::IsCompareWithoutEffects(bytecode)
            || Self::IsJumpWithoutEffects(bytecode)
            || Self::IsSwitch(bytecode)
            || bytecode == bytecode::kReturn
    }

    /// Returns true if the bytecode is a call or a constructor call.
    #[inline]
    pub unsafe fn IsCallOrConstruct(bytecode: Bytecode) -> bool {
        bytecode == bytecode::kCallAnyReceiver
            || bytecode == bytecode::kCallProperty
            || bytecode == bytecode::kCallProperty0
            || bytecode == bytecode::kCallProperty1
            || bytecode == bytecode::kCallProperty2
            || bytecode == bytecode::kCallUndefinedReceiver
            || bytecode == bytecode::kCallUndefinedReceiver0
            || bytecode == bytecode::kCallUndefinedReceiver1
            || bytecode == bytecode::kCallUndefinedReceiver2
            || bytecode == bytecode::kConstruct
            || bytecode == bytecode::kCallWithSpread
            || bytecode == bytecode::kConstructWithSpread
            || bytecode == bytecode::kConstructForwardAllArgs
            || bytecode == bytecode::kCallJSRuntime
    }

    /// Returns true if the bytecode is a call to the runtime.
    #[inline]
    pub unsafe fn IsCallRuntime(bytecode: Bytecode) -> bool {
        bytecode == bytecode::kCallRuntime
            || bytecode == bytecode::kCallRuntimeForPair
            || bytecode == bytecode::kInvokeIntrinsic
    }

    /// Returns true if the bytecode is a scaling prefix bytecode.
    #[inline]
    pub unsafe fn IsPrefixScalingBytecode(bytecode: Bytecode) -> bool {
        bytecode == bytecode::kExtraWide
            || bytecode == bytecode::kWide
            || bytecode == bytecode::kDebugBreakExtraWide
            || bytecode == bytecode::kDebugBreakWide
    }

    #[inline]
    pub unsafe fn IsCompareWithEmbeddedFeedback(bytecode: Bytecode) -> bool {
        bytecode == bytecode::kTestEqualStrict
            || bytecode == bytecode::kTestEqual
            || bytecode == bytecode::kTestLessThan
            || bytecode == bytecode::kTestGreaterThan
            || bytecode == bytecode::kTestLessThanOrEqual
            || bytecode == bytecode::kTestGreaterThanOrEqual
    }

    #[inline]
    pub unsafe fn IsBinaryOpWithEmbeddedFeedback(bytecode: Bytecode) -> bool {
        match bytecode {
            bytecode::kAdd
            | bytecode::kSub
            | bytecode::kMul
            | bytecode::kDiv
            | bytecode::kMod
            | bytecode::kExp
            | bytecode::kBitwiseOr
            | bytecode::kBitwiseXor
            | bytecode::kBitwiseAnd
            | bytecode::kShiftLeft
            | bytecode::kShiftRight
            | bytecode::kShiftRightLogical
            | bytecode::kAddSmi
            | bytecode::kSubSmi
            | bytecode::kMulSmi
            | bytecode::kDivSmi
            | bytecode::kModSmi
            | bytecode::kExpSmi
            | bytecode::kBitwiseOrSmi
            | bytecode::kBitwiseXorSmi
            | bytecode::kBitwiseAndSmi
            | bytecode::kShiftLeftSmi
            | bytecode::kShiftRightSmi
            | bytecode::kShiftRightLogicalSmi => true,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn IsUnaryOpWithEmbeddedFeedback(bytecode: Bytecode) -> bool {
        match bytecode {
            bytecode::kInc | bytecode::kDec | bytecode::kNegate | bytecode::kBitwiseNot => true,
            _ => false,
        }
    }

    /// Returns true if the bytecode has a embedded feedback slot
    #[inline]
    pub unsafe fn IsEmbeddedFeedbackBytecode(bytecode: Bytecode) -> bool {
        Self::IsCompareWithEmbeddedFeedback(bytecode)
            || Self::IsBinaryOpWithEmbeddedFeedback(bytecode)
            || Self::IsUnaryOpWithEmbeddedFeedback(bytecode)
    }

    /// Returns true if the bytecode returns.
    #[inline]
    pub unsafe fn Returns(bytecode: Bytecode) -> bool {
        bytecode == bytecode::kReturn || bytecode == bytecode::kSuspendGenerator
    }

    /// Returns true if the bytecode unconditionally throws.
    #[inline]
    pub unsafe fn UnconditionallyThrows(bytecode: Bytecode) -> bool {
        bytecode == bytecode::kThrow || bytecode == bytecode::kReThrow
    }

    /// Returns the number of operands expected by |bytecode|.
    #[inline]
    pub unsafe fn NumberOfOperands(bytecode: Bytecode) -> i32 {
        // Using V8_ASSUME instead of DCHECK here works around a spurious GCC
        // warning -- somehow GCC thinks that bytecode == kLast+1 can happen here.
        *(Bytecodes_kOperandCount.p() as *const i32).offset(bytecode as isize)
    }

    /// Returns the i-th operand of |bytecode|.
    #[inline]
    pub unsafe fn GetOperandType(bytecode: Bytecode, i: i32) -> OperandType {
        *Self::GetOperandTypes(bytecode).offset(i as isize)
    }

    /// Returns a pointer to an array of operand types terminated in
    /// OperandType::kNone.
    #[inline]
    pub unsafe fn GetOperandTypes(bytecode: Bytecode) -> *const OperandType {
        *(Bytecodes_kOperandTypes.p() as *const *const OperandType).add(bytecode as usize)
    }

    #[inline]
    pub unsafe fn OperandIsScalableSignedByte(bytecode: Bytecode, operand_index: i32) -> bool {
        *(*(Bytecodes_kOperandTypeInfos.p() as *const *const OperandTypeInfo).add(bytecode as usize))
            .offset(operand_index as isize)
            == operand_type_info::kScalableSignedByte
    }

    #[inline]
    pub unsafe fn OperandIsScalableUnsignedByte(bytecode: Bytecode, operand_index: i32) -> bool {
        *(*(Bytecodes_kOperandTypeInfos.p() as *const *const OperandTypeInfo).add(bytecode as usize))
            .offset(operand_index as isize)
            == operand_type_info::kScalableUnsignedByte
    }

    #[inline]
    pub unsafe fn OperandIsScalable(bytecode: Bytecode, operand_index: i32) -> bool {
        Self::OperandIsScalableSignedByte(bytecode, operand_index)
            || Self::OperandIsScalableUnsignedByte(bytecode, operand_index)
    }

    /// Returns the size of the i-th operand of |bytecode|.
    #[inline]
    pub unsafe fn GetOperandSize(bytecode: Bytecode, i: i32, operand_scale: OperandScale) -> OperandSize {
        let _cmp = CmpLTImpl_i32_i32(i, Self::NumberOfOperands(bytecode));
        rt::check!(_cmp, V8_Fatal, c"i < NumberOfOperands(bytecode)");
        *Self::GetOperandSizes(bytecode, operand_scale).offset(i as isize)
    }

    /// Returns the operand sizes of |bytecode| with scale |operand_scale|.
    #[inline]
    pub unsafe fn GetOperandSizes(bytecode: Bytecode, operand_scale: OperandScale) -> *const OperandSize {
        const { assert!(operand_scale::kQuadruple as i32 == 4 && operand_scale::kLast == operand_scale::kQuadruple) };
        let scale_index = operand_scale as i32 >> 1;
        *((Bytecodes_kOperandSizes.p() as *const [*const OperandSize; 217]).offset(scale_index as isize)
            as *const *const OperandSize)
            .add(bytecode as usize)
    }

    /// Returns the offset of the i-th operand of |bytecode| relative to the start
    /// of the bytecode.
    #[inline]
    pub unsafe fn GetOperandOffset(bytecode: Bytecode, i: i32, operand_scale: OperandScale) -> i32 {
        const { assert!(operand_scale::kQuadruple as i32 == 4 && operand_scale::kLast == operand_scale::kQuadruple) };
        let scale_index = operand_scale as i32 >> 1;
        *(*((Bytecodes_kOperandOffsets.p() as *const [*const i32; 217]).offset(scale_index as isize)
            as *const *const i32)
            .add(bytecode as usize))
        .offset(i as isize)
    }

    /// Returns the size of the bytecode including its operands for the
    /// given |operand_scale|.
    #[inline]
    pub unsafe fn Size(bytecode: Bytecode, operand_scale: OperandScale) -> i32 {
        const { assert!(operand_scale::kQuadruple as i32 == 4 && operand_scale::kLast == operand_scale::kQuadruple) };
        let scale_index = operand_scale as i32 >> 1;
        *((Bytecodes_kBytecodeSizes.p() as *const [u8; 217]).offset(scale_index as isize) as *const u8)
            .add(bytecode as usize) as i32
    }

    /// Returns the number of registers represented by a register operand. For
    /// instance, a RegPair represents two registers. Should not be called for
    /// kRegList which has a variable number of registers based on the following
    /// kRegCount operand.
    #[inline]
    pub unsafe fn GetNumberOfRegistersRepresentedBy(operand_type: OperandType) -> u32 {
        match operand_type {
            operand_type::kReg | operand_type::kRegOut | operand_type::kRegInOut => 1,
            operand_type::kRegPair | operand_type::kRegOutPair => 2,
            operand_type::kRegOutTriple => 3,
            operand_type::kRegList | operand_type::kRegOutList => rt::fatal!(V8_Fatal, c"unreachable code"),
            _ => 0,
        }
    }

    /// Returns the size of |operand_type| for |operand_scale|.
    #[inline]
    pub unsafe fn SizeOfOperand(operand_type: OperandType, operand_scale: OperandScale) -> OperandSize {
        const { assert!(operand_scale::kQuadruple as i32 == 4 && operand_scale::kLast == operand_scale::kQuadruple) };
        let scale_index = operand_scale as i32 >> 1;
        *((Bytecodes_kOperandKindSizes.p() as *const [OperandSize; 23]).offset(scale_index as isize)
            as *const OperandSize)
            .add(operand_type as usize)
    }

    /// Return the operand scale required to hold a signed operand with |value|.
    #[inline]
    pub unsafe fn ScaleForSignedOperand(value: i32) -> OperandScale {
        if value >= kMinInt8 && value <= kMaxInt8 {
            operand_scale::kSingle
        } else if value >= kMinInt16 && value <= kMaxInt16 {
            operand_scale::kDouble
        } else {
            operand_scale::kQuadruple
        }
    }

    /// Return the operand scale required to hold an unsigned operand with |value|.
    #[inline]
    pub unsafe fn ScaleForUnsignedOperand(value: u32) -> OperandScale {
        if value <= kMaxUInt8 as u32 {
            operand_scale::kSingle
        } else if value <= kMaxUInt16 as u32 {
            operand_scale::kDouble
        } else {
            operand_scale::kQuadruple
        }
    }

    /// Return the operand size required to hold an unsigned operand with |value|.
    #[inline]
    pub unsafe fn SizeForUnsignedOperand(value: u32) -> OperandSize {
        if value <= kMaxUInt8 as u32 {
            operand_size::kByte
        } else if value <= kMaxUInt16 as u32 {
            operand_size::kShort
        } else {
            operand_size::kQuad
        }
    }

    #[inline]
    pub unsafe fn bytecode_size_table_address() -> usize {
        &raw const (*Bytecodes_kBytecodeSizes.p())[0][0] as *mut u8 as usize
    }
}
