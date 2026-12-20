// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-bytecodes-inl.h, src/regexp/regexp-bytecodes.cc, src/regexp/regexp-bytecodes.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8, ostream};
use crate::lib::__utility::integer_sequence::integer_sequence_usize_0;
use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::copies::lib::__type_traits::integral_constant::{
    __Cr_integral_constant_Operand_0_01704, __Cr_integral_constant_Operand_0_073ae,
    __Cr_integral_constant_Operand_0_0fd61, __Cr_integral_constant_Operand_0_1a8fb,
    __Cr_integral_constant_Operand_0_23b62, __Cr_integral_constant_Operand_0_25fe5,
    __Cr_integral_constant_Operand_0_2b53e, __Cr_integral_constant_Operand_0_2cdf1,
    __Cr_integral_constant_Operand_0_30e22, __Cr_integral_constant_Operand_0_3236e,
    __Cr_integral_constant_Operand_0_3a810, __Cr_integral_constant_Operand_0_3b4b2,
    __Cr_integral_constant_Operand_0_3e3bb, __Cr_integral_constant_Operand_0_3edd5,
    __Cr_integral_constant_Operand_0_3f4e1, __Cr_integral_constant_Operand_0_3fc58,
    __Cr_integral_constant_Operand_0_419ab, __Cr_integral_constant_Operand_0_47f22,
    __Cr_integral_constant_Operand_0_48856, __Cr_integral_constant_Operand_0_4a1bf,
    __Cr_integral_constant_Operand_0_4b42c, __Cr_integral_constant_Operand_0_4c48d,
    __Cr_integral_constant_Operand_0_5054b, __Cr_integral_constant_Operand_0_56ad1,
    __Cr_integral_constant_Operand_0_57e32, __Cr_integral_constant_Operand_0_5fb1a,
    __Cr_integral_constant_Operand_0_62aba, __Cr_integral_constant_Operand_0_6adcc,
    __Cr_integral_constant_Operand_0_6ba44, __Cr_integral_constant_Operand_0_6da46,
    __Cr_integral_constant_Operand_0_6db59, __Cr_integral_constant_Operand_0_6dd5a,
    __Cr_integral_constant_Operand_0_7ad3d, __Cr_integral_constant_Operand_0_7dfd6,
    __Cr_integral_constant_Operand_0_82928, __Cr_integral_constant_Operand_0_82ada,
    __Cr_integral_constant_Operand_0_87995, __Cr_integral_constant_Operand_0_8dd96,
    __Cr_integral_constant_Operand_0_93b07, __Cr_integral_constant_Operand_0_9ed80,
    __Cr_integral_constant_Operand_0_a71af, __Cr_integral_constant_Operand_0_b7636,
    __Cr_integral_constant_Operand_0_bfeeb, __Cr_integral_constant_Operand_0_c009e,
    __Cr_integral_constant_Operand_0_cb9df, __Cr_integral_constant_Operand_0_d2d18,
    __Cr_integral_constant_Operand_0_d4803, __Cr_integral_constant_Operand_0_e04f6,
    __Cr_integral_constant_Operand_0_e142f, __Cr_integral_constant_Operand_0_e2c40,
    __Cr_integral_constant_Operand_0_e618b, __Cr_integral_constant_Operand_0_e8e77,
    __Cr_integral_constant_Operand_0_ea09a, __Cr_integral_constant_Operand_0_f111e,
    __Cr_integral_constant_Operand_0_f49ce, __Cr_integral_constant_Operand_0_fa2a4,
    __Cr_integral_constant_Operand_10_1614e, __Cr_integral_constant_Operand_10_bb25b,
    __Cr_integral_constant_Operand_11_1a069, __Cr_integral_constant_Operand_11_4a447,
    __Cr_integral_constant_Operand_1_034f9, __Cr_integral_constant_Operand_1_1d35c,
    __Cr_integral_constant_Operand_1_2595e, __Cr_integral_constant_Operand_1_2831b,
    __Cr_integral_constant_Operand_1_2cf43, __Cr_integral_constant_Operand_1_35e36,
    __Cr_integral_constant_Operand_1_3d933, __Cr_integral_constant_Operand_1_4050f,
    __Cr_integral_constant_Operand_1_418fa, __Cr_integral_constant_Operand_1_479cc,
    __Cr_integral_constant_Operand_1_48df3, __Cr_integral_constant_Operand_1_4af44,
    __Cr_integral_constant_Operand_1_4f3ee, __Cr_integral_constant_Operand_1_5ee1c,
    __Cr_integral_constant_Operand_1_60e12, __Cr_integral_constant_Operand_1_67e68,
    __Cr_integral_constant_Operand_1_69609, __Cr_integral_constant_Operand_1_6c66f,
    __Cr_integral_constant_Operand_1_75611, __Cr_integral_constant_Operand_1_758e2,
    __Cr_integral_constant_Operand_1_77354, __Cr_integral_constant_Operand_1_78841,
    __Cr_integral_constant_Operand_1_84dd7, __Cr_integral_constant_Operand_1_86524,
    __Cr_integral_constant_Operand_1_94f19, __Cr_integral_constant_Operand_1_96421,
    __Cr_integral_constant_Operand_1_9a2f8, __Cr_integral_constant_Operand_1_a291a,
    __Cr_integral_constant_Operand_1_a8ae3, __Cr_integral_constant_Operand_1_ad654,
    __Cr_integral_constant_Operand_1_b82ee, __Cr_integral_constant_Operand_1_b94e0,
    __Cr_integral_constant_Operand_1_bc771, __Cr_integral_constant_Operand_1_c6201,
    __Cr_integral_constant_Operand_1_c9cef, __Cr_integral_constant_Operand_1_cbb11,
    __Cr_integral_constant_Operand_1_d52c1, __Cr_integral_constant_Operand_1_d7452,
    __Cr_integral_constant_Operand_1_e2104, __Cr_integral_constant_Operand_1_ec36b,
    __Cr_integral_constant_Operand_1_ed09c, __Cr_integral_constant_Operand_1_f44d1,
    __Cr_integral_constant_Operand_1_f4ee0, __Cr_integral_constant_Operand_2_003ec,
    __Cr_integral_constant_Operand_2_05c73, __Cr_integral_constant_Operand_2_0dd4e,
    __Cr_integral_constant_Operand_2_3408f, __Cr_integral_constant_Operand_2_34f1c,
    __Cr_integral_constant_Operand_2_3c1fb, __Cr_integral_constant_Operand_2_414b4,
    __Cr_integral_constant_Operand_2_4557d, __Cr_integral_constant_Operand_2_4daa1,
    __Cr_integral_constant_Operand_2_626f3, __Cr_integral_constant_Operand_2_77ae8,
    __Cr_integral_constant_Operand_2_7f1db, __Cr_integral_constant_Operand_2_84f80,
    __Cr_integral_constant_Operand_2_a857b, __Cr_integral_constant_Operand_2_a88ca,
    __Cr_integral_constant_Operand_2_b90f2, __Cr_integral_constant_Operand_2_ba331,
    __Cr_integral_constant_Operand_2_f5827, __Cr_integral_constant_Operand_2_faca5,
    __Cr_integral_constant_Operand_3_1877b, __Cr_integral_constant_Operand_3_5046a,
    __Cr_integral_constant_Operand_3_77bb1, __Cr_integral_constant_Operand_3_91644,
    __Cr_integral_constant_Operand_3_975d4, __Cr_integral_constant_Operand_3_b9fde,
    __Cr_integral_constant_Operand_3_c2ec6, __Cr_integral_constant_Operand_3_f2816,
    __Cr_integral_constant_Operand_4_27986, __Cr_integral_constant_Operand_4_4e736,
    __Cr_integral_constant_Operand_4_87536, __Cr_integral_constant_Operand_4_a7044,
    __Cr_integral_constant_Operand_4_d2893, __Cr_integral_constant_Operand_4_f0553,
    __Cr_integral_constant_Operand_4_f6283, __Cr_integral_constant_Operand_5_35f80,
    __Cr_integral_constant_Operand_5_45252, __Cr_integral_constant_Operand_5_7f29e,
    __Cr_integral_constant_Operand_5_95683, __Cr_integral_constant_Operand_5_aad88,
    __Cr_integral_constant_Operand_5_c4008, __Cr_integral_constant_Operand_5_cb703,
    __Cr_integral_constant_Operand_6_3e766, __Cr_integral_constant_Operand_6_90c0a,
    __Cr_integral_constant_Operand_6_c5074, __Cr_integral_constant_Operand_6_c6997,
    __Cr_integral_constant_Operand_6_e2148, __Cr_integral_constant_Operand_7_87eb5,
    __Cr_integral_constant_Operand_7_89e57, __Cr_integral_constant_Operand_8_17634,
    __Cr_integral_constant_Operand_8_77a1d, __Cr_integral_constant_Operand_9_0b1e2,
    __Cr_integral_constant_Operand_9_39746, integral_constant_Operand_12, integral_constant_Operand_13,
    integral_constant_Operand_14, integral_constant_Operand_15, integral_constant_Operand_16,
    integral_constant_Operand_17, integral_constant_Operand_18, integral_constant_Operand_19,
};
use crate::src::copies::lib::__utility::integer_sequence::{
    integer_sequence_usize, integer_sequence_usize_0_1, integer_sequence_usize_0_1_2, integer_sequence_usize_0_1_2_3,
    integer_sequence_usize_0_1_2_3_4_5, integer_sequence_usize_0_1_2_3_4_5_6,
    integer_sequence_usize_0_1_2_3_4_5_6_7_8_9_10_11, integer_sequence_usize_0_1_2_3_4_8db0,
};
use crate::src::copies::lib::array::{
    array_string_view_1, array_string_view_12, array_string_view_2, array_string_view_20, array_string_view_3,
    array_string_view_4, array_string_view_6, array_string_view_7,
};
use crate::src::copies::lib::tuple::{
    __Cr_tuple_integral_constant_Operand_0_00b4e, __Cr_tuple_integral_constant_Operand_0_1d309,
    __Cr_tuple_integral_constant_Operand_0_3f62c, __Cr_tuple_integral_constant_Operand_0_5aad7,
    __Cr_tuple_integral_constant_Operand_0_5f720, __Cr_tuple_integral_constant_Operand_0_628f8,
    __Cr_tuple_integral_constant_Operand_0_6f992, __Cr_tuple_integral_constant_Operand_0_939ff,
    __Cr_tuple_integral_constant_Operand_0_af647, __Cr_tuple_integral_constant_Operand_0_c3228,
    __Cr_tuple_integral_constant_Operand_0_ca893, __Cr_tuple_integral_constant_Operand_0_d4f72,
    __Cr_tuple_integral_constant_Operand_0_ea02f, __tuple_impl_066d, __tuple_impl_08fc, __tuple_impl_09bf,
    __tuple_impl_10f4, __tuple_impl_151b, __tuple_impl_1c2c, __tuple_impl_1cb3, __tuple_impl_2189, __tuple_impl_27b2,
    __tuple_impl_2aba, __tuple_impl_2ba4, __tuple_impl_2e8e, __tuple_impl_309a, __tuple_impl_3248, __tuple_impl_3f3b,
    __tuple_impl_3ff6, __tuple_impl_40a5, __tuple_impl_438a, __tuple_impl_4f11, __tuple_impl_52f5, __tuple_impl_53d7,
    __tuple_impl_54c5, __tuple_impl_5802, __tuple_impl_606a, __tuple_impl_6ac1, __tuple_impl_7230, __tuple_impl_73a5,
    __tuple_impl_75c3, __tuple_impl_7955, __tuple_impl_795b, __tuple_impl_7ccd, __tuple_impl_7d59, __tuple_impl_8222,
    __tuple_impl_8396, __tuple_impl_8a71, __tuple_impl_90c6, __tuple_impl_91e1, __tuple_impl_9a02, __tuple_impl_9f81,
    __tuple_impl_bc2e, __tuple_impl_bdc1, __tuple_impl_bede, __tuple_impl_c715, __tuple_impl_c75c, __tuple_impl_cf94,
    __tuple_impl_d967, __tuple_impl_daff, __tuple_impl_dfce, __tuple_impl_e162, __tuple_impl_e939, __tuple_impl_e9a0,
    __tuple_impl_ee85, __tuple_impl_f03d, __tuple_impl_f1d4, __tuple_impl_f527, __tuple_impl_fab5, apply_Lambda_0329,
    apply_Lambda_05c5, apply_Lambda_0763, apply_Lambda_0b99, apply_Lambda_0ba0, apply_Lambda_0e28, apply_Lambda_1317,
    apply_Lambda_1377, apply_Lambda_1510, apply_Lambda_17bb, apply_Lambda_18b6, apply_Lambda_1a15, apply_Lambda_1a9e,
    apply_Lambda_218a, apply_Lambda_274b, apply_Lambda_2ef8, apply_Lambda_3a19, apply_Lambda_3ce6, apply_Lambda_3e08,
    apply_Lambda_3fb1, apply_Lambda_403e, apply_Lambda_40ea, apply_Lambda_4313, apply_Lambda_4887, apply_Lambda_497e,
    apply_Lambda_5104, apply_Lambda_5116, apply_Lambda_53ef, apply_Lambda_5579, apply_Lambda_589c, apply_Lambda_5997,
    apply_Lambda_59e6, apply_Lambda_5bac, apply_Lambda_5c78, apply_Lambda_5f4f, apply_Lambda_6032, apply_Lambda_6306,
    apply_Lambda_688f, apply_Lambda_697e, apply_Lambda_6e2b, apply_Lambda_6f27, apply_Lambda_6fc3, apply_Lambda_720e,
    apply_Lambda_75a3, apply_Lambda_77da, apply_Lambda_7d2d, apply_Lambda_7e8a, apply_Lambda_829d, apply_Lambda_83d0,
    apply_Lambda_88ba, apply_Lambda_8cd0, apply_Lambda_8d27, apply_Lambda_8d54, apply_Lambda_90ee, apply_Lambda_92bc,
    apply_Lambda_9307, apply_Lambda_9464, apply_Lambda_9614, apply_Lambda_98c9, apply_Lambda_9927, apply_Lambda_9b8e,
    apply_Lambda_a142, apply_Lambda_a5b0, apply_Lambda_a725, apply_Lambda_afb4, apply_Lambda_b2a4, apply_Lambda_b2e9,
    apply_Lambda_b3ed, apply_Lambda_b44f, apply_Lambda_b81b, apply_Lambda_b9a3, apply_Lambda_bb81, apply_Lambda_bc99,
    apply_Lambda_bfb5, apply_Lambda_c074, apply_Lambda_c322, apply_Lambda_c335, apply_Lambda_c5da, apply_Lambda_c79f,
    apply_Lambda_c805, apply_Lambda_c998, apply_Lambda_cace, apply_Lambda_cc98, apply_Lambda_d2f4, apply_Lambda_d342,
    apply_Lambda_d8e3, apply_Lambda_db11, apply_Lambda_dd6d, apply_Lambda_df6a, apply_Lambda_e032, apply_Lambda_e54a,
    apply_Lambda_e7cd, apply_Lambda_e981, apply_Lambda_f7d3, apply_Lambda_fbf3, apply_Lambda_fd0b, apply_Lambda_fe77,
    tuple_06aa, tuple_0b2f, tuple_1b0e, tuple_1cf7, tuple_24c6, tuple_27af, tuple_30e5, tuple_396f, tuple_49dd,
    tuple_5491, tuple_63be, tuple_65e8, tuple_6df8, tuple_6eba, tuple_8173, tuple_8474, tuple_8562, tuple_8601,
    tuple_a53f, tuple_a6ac, tuple_a801, tuple_ab11, tuple_ad12, tuple_b53e, tuple_be60, tuple_bf85, tuple_c3a7,
    tuple_d13f, tuple_d4ed, tuple_d7c3, tuple_dcce, tuple_def0, tuple_df3f, tuple_e09b, tuple_eb78, tuple_ee69,
    tuple_ee9b, tuple_eecd, tuple_efd7, tuple_f16a, tuple_f406, tuple_fb5d, tuple_fdaf,
};
use crate::src::handles::handles::DirectHandle_TrustedByteArray;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_TrustedByteArray_4388;
use crate::src::regexp::regexp_ast::{StandardCharacterSet, standard_character_set};
use crate::src::regexp::regexp_bytecode_generator::{
    BytecodeWriter_Emit_10_Lambda, BytecodeWriter_Emit_11_i32_StackCheckFlag_Lambda, BytecodeWriter_Emit_12_i32_Lambda,
    BytecodeWriter_Emit_13_Lambda, BytecodeWriter_Emit_14_Lambda, BytecodeWriter_Emit_15_i32_Lambda,
    BytecodeWriter_Emit_16_Label_ptr_Lambda, BytecodeWriter_Emit_17_i32_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_18_i32_Label_ptr_Lambda, BytecodeWriter_Emit_19_c001_Lambda, BytecodeWriter_Emit_1_Lambda,
    BytecodeWriter_Emit_20_u32_Label_ptr_Lambda, BytecodeWriter_Emit_21_u32_Label_ptr_Lambda,
    BytecodeWriter_Emit_22_u32_u32_Label_ptr_Lambda, BytecodeWriter_Emit_23_u32_u32_Label_ptr_Lambda,
    BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda, BytecodeWriter_Emit_25_u16_u16_Label_ptr_Lambda,
    BytecodeWriter_Emit_26_u16_u16_Label_ptr_Lambda, BytecodeWriter_Emit_27_u16_Label_ptr_Lambda,
    BytecodeWriter_Emit_28_u16_Label_ptr_Lambda, BytecodeWriter_Emit_29_i32_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_2_Label_ptr_Lambda, BytecodeWriter_Emit_30_i32_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_31_i32_Label_ptr_Lambda, BytecodeWriter_Emit_32_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_33_i32_Label_ptr_Lambda, BytecodeWriter_Emit_34_Label_ptr_Lambda,
    BytecodeWriter_Emit_35_i32_Lambda, BytecodeWriter_Emit_36_i32_Lambda, BytecodeWriter_Emit_37_i32_Lambda,
    BytecodeWriter_Emit_38_Label_ptr_Handle_ByteArray_Lambda, BytecodeWriter_Emit_39_i32_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_3_i32_i32_Lambda, BytecodeWriter_Emit_40_i32_Lambda,
    BytecodeWriter_Emit_41_i32_i32_Label_ptr_Lambda, BytecodeWriter_Emit_42_i32_Lambda,
    BytecodeWriter_Emit_43_u32_Label_ptr_Lambda, BytecodeWriter_Emit_44_u32_Label_ptr_Lambda,
    BytecodeWriter_Emit_45_u32_u32_Label_ptr_Lambda, BytecodeWriter_Emit_46_u32_u32_Label_ptr_Lambda,
    BytecodeWriter_Emit_47_i32_Label_ptr_Lambda, BytecodeWriter_Emit_48_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_49_i32_Label_ptr_Lambda, BytecodeWriter_Emit_4_i32_Lambda,
    BytecodeWriter_Emit_50_i32_Label_ptr_Lambda, BytecodeWriter_Emit_51_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_52_i32_Label_ptr_Lambda, BytecodeWriter_Emit_53_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda, BytecodeWriter_Emit_55_i32_i32_u32_c59e_Lambda,
    BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda, BytecodeWriter_Emit_57_i32_i32_u32_2cfd_Lambda,
    BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda, BytecodeWriter_Emit_5_i32_Lambda,
    BytecodeWriter_Emit_60_i32_i32_68af_Lambda, BytecodeWriter_Emit_6_i32_Lambda, BytecodeWriter_Emit_7_i32_i32_Lambda,
    BytecodeWriter_Emit_8_i32_i32_Lambda, BytecodeWriter_Emit_9_i32_i32_Lambda,
};
use crate::src::regexp::regexp_code_generator::{
    CodeGenerator_PreVisitBytecodes_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_16_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_17_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_18_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_19_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_20_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_21_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_22_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_23_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_24_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_25_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_26_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_27_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_28_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_29_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_2_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_30_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_31_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_32_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_33_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_34_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_38_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_39_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_41_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_43_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_44_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_45_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_46_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_47_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_48_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_49_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_50_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_51_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_52_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_53_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_54_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_55_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_56_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_57_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_58_Lambda,
    CodeGenerator_PreVisitBytecodes_Lambda_call_59_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_60_Lambda,
    CodeGenerator_VisitBytecodes_Lambda,
};
use crate::src::regexp::regexp_macro_assembler::{
    RegExpMacroAssembler_StackCheckFlag, reg_exp_macro_assembler_stack_check_flag,
};
use crate::src::utils::ostreams::{AsHex, AsUC32, StdoutStream, op_shl_AsUC32_ref};
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector_u8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_3 {
    pub _empty: u8,
}

impl OperandTypeTraits_3 {
    pub const kMaxValue: u16 = u16::MAX;

    pub const kSize: u8 = size_of::<u16>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_0 {
    pub _empty: u8,
}

impl OperandTypeTraits_0 {
    pub const kSize: u8 = size_of::<i16>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_1 {
    pub _empty: u8,
}

impl OperandTypeTraits_1 {
    pub const kSize: u8 = size_of::<i32>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_4 {
    pub _empty: u8,
}

impl OperandTypeTraits_4 {
    pub const kSize: u8 = size_of::<u32>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_2 {
    pub _empty: u8,
}

impl OperandTypeTraits_2 {
    pub const kSize: u8 = size_of::<u32>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_6 {
    pub _empty: u8,
}

impl OperandTypeTraits_6 {
    pub const kSize: u8 = size_of::<i32>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_5 {
    pub _empty: u8,
}

impl OperandTypeTraits_5 {
    pub const kSize: u8 = size_of::<i16>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_7 {
    pub _empty: u8,
}

impl OperandTypeTraits_7 {
    pub const kSize: u8 = size_of::<u16>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_8 {
    pub _empty: u8,
}

impl OperandTypeTraits_8 {
    pub const kSize: u8 = size_of::<RegExpMacroAssembler_StackCheckFlag>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_9 {
    pub _empty: u8,
}

impl OperandTypeTraits_9 {
    pub const kSize: u8 = size_of::<StandardCharacterSet>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_10 {
    pub _empty: u8,
}

impl OperandTypeTraits_10 {
    pub const kSize: u8 = 16;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_3_3_3_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_3_3_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_3_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_3_2_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_4_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_5_6_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_5_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_5_5_10_6_4_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_5_5_10_6_4_5_2_2_47d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_5_5_3_10_6_4_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_5_5_3_6_4_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_5_5_3_3_6_4_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_5_5_3_2_6_4_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_5_5_2_2_6_2_2_2_2_4_4_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_7_1_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_7_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_7_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_7_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_7_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_7_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_9_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_2_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_2_2_4 {
    pub _empty: u8,
}

impl BytecodeOperandsTraits {
    pub const kSize: i32 = 4;
}

impl BytecodeOperandsTraits_3_3_3_4 {
    pub const kSize: i32 = 12;
}

impl BytecodeOperandsTraits_3_3_4 {
    pub const kSize: i32 = 12;
}

impl BytecodeOperandsTraits_3_4 {
    pub const kSize: i32 = 8;
}

impl BytecodeOperandsTraits_3_2_4 {
    pub const kSize: i32 = 12;
}

impl BytecodeOperandsTraits_0 {
    pub const kSize: i32 = 4;
}

impl BytecodeOperandsTraits_4_10 {
    pub const kSize: i32 = 24;
}

impl BytecodeOperandsTraits_4 {
    pub const kSize: i32 = 8;
}

impl BytecodeOperandsTraits_5_6_4 {
    pub const kSize: i32 = 12;
}

impl BytecodeOperandsTraits_5_4 {
    pub const kSize: i32 = 8;
}

impl BytecodeOperandsTraits_5_5_10_6_4_4 {
    pub const kSize: i32 = 36;
}

impl BytecodeOperandsTraits_5_5_10_6_4_5_2_2_47d6 {
    pub const kSize: i32 = 92;
}

impl BytecodeOperandsTraits_5_5_3_10_6_4_4 {
    pub const kSize: i32 = 36;
}

impl BytecodeOperandsTraits_5_5_3_6_4_4 {
    pub const kSize: i32 = 20;
}

impl BytecodeOperandsTraits_5_5_3_3_6_4_4 {
    pub const kSize: i32 = 24;
}

impl BytecodeOperandsTraits_5_5_3_2_6_4_4 {
    pub const kSize: i32 = 24;
}

impl BytecodeOperandsTraits_5_5_2_2_6_2_2_2_2_4_4_4 {
    pub const kSize: i32 = 48;
}

impl BytecodeOperandsTraits_5 {
    pub const kSize: i32 = 4;
}

impl BytecodeOperandsTraits_7_1_4 {
    pub const kSize: i32 = 12;
}

impl BytecodeOperandsTraits_7_1 {
    pub const kSize: i32 = 8;
}

impl BytecodeOperandsTraits_7_4 {
    pub const kSize: i32 = 8;
}

impl BytecodeOperandsTraits_7_5 {
    pub const kSize: i32 = 8;
}

impl BytecodeOperandsTraits_7_7 {
    pub const kSize: i32 = 8;
}

impl BytecodeOperandsTraits_7_8 {
    pub const kSize: i32 = 8;
}

impl BytecodeOperandsTraits_7 {
    pub const kSize: i32 = 4;
}

impl BytecodeOperandsTraits_9_4 {
    pub const kSize: i32 = 8;
}

impl BytecodeOperandsTraits_2_4 {
    pub const kSize: i32 = 12;
}

impl BytecodeOperandsTraits_2_2_4 {
    pub const kSize: i32 = 16;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_47 {
    pub _empty: u8,
}

impl BytecodeOperandNames_47 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_47_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_47_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_47_Operand = i32;
pub mod bytecode_operand_names_47_operand {
    pub const by: i32 = 0;
    pub const on_goto: i32 = 1;
}

pub static BytecodeOperandNames_47_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(by, on_goto)".as_ptr().add(1), __size_: 2 },
            string_view { __data_: c"(by, on_goto)".as_ptr().add(5), __size_: 7 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_15 {
    pub _empty: u8,
}

impl BytecodeOperandNames_15 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_15_Operand) -> string_view {
        *array_string_view_1::op_index(BytecodeOperandNames_15_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_15_Operand = i32;
pub mod bytecode_operand_names_15_operand {
    pub const by: i32 = 0;
}

pub static BytecodeOperandNames_15_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 { __elems_: [string_view { __data_: c"(by)".as_ptr().add(1), __size_: 2 }] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_9 {
    pub _empty: u8,
}

impl BytecodeOperandNames_9 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_9_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_9_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_9_Operand = i32;
pub mod bytecode_operand_names_9_operand {
    pub const register_index: i32 = 0;
    pub const by: i32 = 1;
}

pub static BytecodeOperandNames_9_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(register_index, by)".as_ptr().add(1), __size_: 14 },
            string_view { __data_: c"(register_index, by)".as_ptr().add(17), __size_: 2 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_45 {
    pub _empty: u8,
}

impl BytecodeOperandNames_45 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_45_Operand) -> string_view {
        *array_string_view_3::op_index(BytecodeOperandNames_45_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_45_Operand = i32;
pub mod bytecode_operand_names_45_operand {
    pub const characters: i32 = 0;
    pub const mask: i32 = 1;
    pub const on_equal: i32 = 2;
}

pub static BytecodeOperandNames_45_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            string_view { __data_: c"(characters, mask, on_equal)".as_ptr().add(1), __size_: 10 },
            string_view { __data_: c"(characters, mask, on_equal)".as_ptr().add(13), __size_: 4 },
            string_view { __data_: c"(characters, mask, on_equal)".as_ptr().add(19), __size_: 8 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_46 {
    pub _empty: u8,
}

impl BytecodeOperandNames_46 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_46_Operand) -> string_view {
        *array_string_view_3::op_index(BytecodeOperandNames_46_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_46_Operand = i32;
pub mod bytecode_operand_names_46_operand {
    pub const characters: i32 = 0;
    pub const mask: i32 = 1;
    pub const on_not_equal: i32 = 2;
}

pub static BytecodeOperandNames_46_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            string_view { __data_: c"(characters, mask, on_not_equal)".as_ptr().add(1), __size_: 10 },
            string_view { __data_: c"(characters, mask, on_not_equal)".as_ptr().add(13), __size_: 4 },
            string_view { __data_: c"(characters, mask, on_not_equal)".as_ptr().add(19), __size_: 12 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_36 {
    pub _empty: u8,
}

impl BytecodeOperandNames_36 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_36_Operand) -> string_view {
        *array_string_view_1::op_index(BytecodeOperandNames_36_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_36_Operand = i32;
pub mod bytecode_operand_names_36_operand {
    pub const return_code: i32 = 0;
}

pub static BytecodeOperandNames_36_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 { __elems_: [string_view { __data_: c"(return_code)".as_ptr().add(1), __size_: 11 }] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_43 {
    pub _empty: u8,
}

impl BytecodeOperandNames_43 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_43_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_43_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_43_Operand = i32;
pub mod bytecode_operand_names_43_operand {
    pub const characters: i32 = 0;
    pub const on_equal: i32 = 1;
}

pub static BytecodeOperandNames_43_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(characters, on_equal)".as_ptr().add(1), __size_: 10 },
            string_view { __data_: c"(characters, on_equal)".as_ptr().add(13), __size_: 8 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_32 {
    pub _empty: u8,
}

impl BytecodeOperandNames_32 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_32_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_32_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_32_Operand = i32;
pub mod bytecode_operand_names_32_operand {
    pub const cp_offset: i32 = 0;
    pub const on_at_start: i32 = 1;
}

pub static BytecodeOperandNames_32_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(cp_offset, on_at_start)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(cp_offset, on_at_start)".as_ptr().add(12), __size_: 11 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_38 {
    pub _empty: u8,
}

impl BytecodeOperandNames_38 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_38_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_38_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_38_Operand = i32;
pub mod bytecode_operand_names_38_operand {
    pub const on_bit_set: i32 = 0;
    pub const table: i32 = 1;
}

pub static BytecodeOperandNames_38_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(on_bit_set, table)".as_ptr().add(1), __size_: 10 },
            string_view { __data_: c"(on_bit_set, table)".as_ptr().add(13), __size_: 5 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_20 {
    pub _empty: u8,
}

impl BytecodeOperandNames_20 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_20_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_20_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_20_Operand = i32;
pub mod bytecode_operand_names_20_operand {
    pub const character: i32 = 0;
    pub const on_equal: i32 = 1;
}

pub static BytecodeOperandNames_20_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(character, on_equal)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(character, on_equal)".as_ptr().add(12), __size_: 8 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_22 {
    pub _empty: u8,
}

impl BytecodeOperandNames_22 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_22_Operand) -> string_view {
        *array_string_view_3::op_index(BytecodeOperandNames_22_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_22_Operand = i32;
pub mod bytecode_operand_names_22_operand {
    pub const character: i32 = 0;
    pub const mask: i32 = 1;
    pub const on_equal: i32 = 2;
}

pub static BytecodeOperandNames_22_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            string_view { __data_: c"(character, mask, on_equal)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(character, mask, on_equal)".as_ptr().add(12), __size_: 4 },
            string_view { __data_: c"(character, mask, on_equal)".as_ptr().add(18), __size_: 8 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_28 {
    pub _empty: u8,
}

impl BytecodeOperandNames_28 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_28_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_28_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_28_Operand = i32;
pub mod bytecode_operand_names_28_operand {
    pub const limit: i32 = 0;
    pub const on_greater: i32 = 1;
}

pub static BytecodeOperandNames_28_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(limit, on_greater)".as_ptr().add(1), __size_: 5 },
            string_view { __data_: c"(limit, on_greater)".as_ptr().add(8), __size_: 10 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_25 {
    pub _empty: u8,
}

impl BytecodeOperandNames_25 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_25_Operand) -> string_view {
        *array_string_view_3::op_index(BytecodeOperandNames_25_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_25_Operand = i32;
pub mod bytecode_operand_names_25_operand {
    pub const from: i32 = 0;
    pub const to: i32 = 1;
    pub const on_in_range: i32 = 2;
}

pub static BytecodeOperandNames_25_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            string_view { __data_: c"(from, to, on_in_range)".as_ptr().add(1), __size_: 4 },
            string_view { __data_: c"(from, to, on_in_range)".as_ptr().add(7), __size_: 2 },
            string_view { __data_: c"(from, to, on_in_range)".as_ptr().add(11), __size_: 11 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_27 {
    pub _empty: u8,
}

impl BytecodeOperandNames_27 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_27_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_27_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_27_Operand = i32;
pub mod bytecode_operand_names_27_operand {
    pub const limit: i32 = 0;
    pub const on_less: i32 = 1;
}

pub static BytecodeOperandNames_27_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(limit, on_less)".as_ptr().add(1), __size_: 5 },
            string_view { __data_: c"(limit, on_less)".as_ptr().add(8), __size_: 7 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_26 {
    pub _empty: u8,
}

impl BytecodeOperandNames_26 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_26_Operand) -> string_view {
        *array_string_view_3::op_index(BytecodeOperandNames_26_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_26_Operand = i32;
pub mod bytecode_operand_names_26_operand {
    pub const from: i32 = 0;
    pub const to: i32 = 1;
    pub const on_not_in_range: i32 = 2;
}

pub static BytecodeOperandNames_26_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            string_view { __data_: c"(from, to, on_not_in_range)".as_ptr().add(1), __size_: 4 },
            string_view { __data_: c"(from, to, on_not_in_range)".as_ptr().add(7), __size_: 2 },
            string_view { __data_: c"(from, to, on_not_in_range)".as_ptr().add(11), __size_: 15 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_34 {
    pub _empty: u8,
}

impl BytecodeOperandNames_34 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_34_Operand) -> string_view {
        *array_string_view_1::op_index(BytecodeOperandNames_34_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_34_Operand = i32;
pub mod bytecode_operand_names_34_operand {
    pub const on_tos_equals_current_position: i32 = 0;
}

pub static BytecodeOperandNames_34_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 {
        __elems_: [string_view { __data_: c"(on_tos_equals_current_position)".as_ptr().add(1), __size_: 30 }],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_44 {
    pub _empty: u8,
}

impl BytecodeOperandNames_44 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_44_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_44_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_44_Operand = i32;
pub mod bytecode_operand_names_44_operand {
    pub const characters: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_44_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(characters, on_not_equal)".as_ptr().add(1), __size_: 10 },
            string_view { __data_: c"(characters, on_not_equal)".as_ptr().add(13), __size_: 12 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_33 {
    pub _empty: u8,
}

impl BytecodeOperandNames_33 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_33_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_33_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_33_Operand = i32;
pub mod bytecode_operand_names_33_operand {
    pub const cp_offset: i32 = 0;
    pub const on_not_at_start: i32 = 1;
}

pub static BytecodeOperandNames_33_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(cp_offset, on_not_at_start)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(cp_offset, on_not_at_start)".as_ptr().add(12), __size_: 15 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_48 {
    pub _empty: u8,
}

impl BytecodeOperandNames_48 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_48_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_48_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_48_Operand = i32;
pub mod bytecode_operand_names_48_operand {
    pub const start_reg: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_48_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(start_reg, on_not_equal)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(start_reg, on_not_equal)".as_ptr().add(12), __size_: 12 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_51 {
    pub _empty: u8,
}

impl BytecodeOperandNames_51 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_51_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_51_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_51_Operand = i32;
pub mod bytecode_operand_names_51_operand {
    pub const start_reg: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_51_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(start_reg, on_not_equal)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(start_reg, on_not_equal)".as_ptr().add(12), __size_: 12 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_49 {
    pub _empty: u8,
}

impl BytecodeOperandNames_49 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_49_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_49_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_49_Operand = i32;
pub mod bytecode_operand_names_49_operand {
    pub const start_reg: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_49_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(start_reg, on_not_equal)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(start_reg, on_not_equal)".as_ptr().add(12), __size_: 12 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_52 {
    pub _empty: u8,
}

impl BytecodeOperandNames_52 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_52_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_52_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_52_Operand = i32;
pub mod bytecode_operand_names_52_operand {
    pub const start_reg: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_52_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(start_reg, on_not_equal)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(start_reg, on_not_equal)".as_ptr().add(12), __size_: 12 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_50 {
    pub _empty: u8,
}

impl BytecodeOperandNames_50 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_50_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_50_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_50_Operand = i32;
pub mod bytecode_operand_names_50_operand {
    pub const start_reg: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_50_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(start_reg, on_not_equal)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(start_reg, on_not_equal)".as_ptr().add(12), __size_: 12 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_53 {
    pub _empty: u8,
}

impl BytecodeOperandNames_53 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_53_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_53_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_53_Operand = i32;
pub mod bytecode_operand_names_53_operand {
    pub const start_reg: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_53_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(start_reg, on_not_equal)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(start_reg, on_not_equal)".as_ptr().add(12), __size_: 12 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_21 {
    pub _empty: u8,
}

impl BytecodeOperandNames_21 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_21_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_21_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_21_Operand = i32;
pub mod bytecode_operand_names_21_operand {
    pub const character: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_21_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(character, on_not_equal)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(character, on_not_equal)".as_ptr().add(12), __size_: 12 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_23 {
    pub _empty: u8,
}

impl BytecodeOperandNames_23 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_23_Operand) -> string_view {
        *array_string_view_3::op_index(BytecodeOperandNames_23_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_23_Operand = i32;
pub mod bytecode_operand_names_23_operand {
    pub const character: i32 = 0;
    pub const mask: i32 = 1;
    pub const on_not_equal: i32 = 2;
}

pub static BytecodeOperandNames_23_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            string_view { __data_: c"(character, mask, on_not_equal)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(character, mask, on_not_equal)".as_ptr().add(12), __size_: 4 },
            string_view { __data_: c"(character, mask, on_not_equal)".as_ptr().add(18), __size_: 12 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_24 {
    pub _empty: u8,
}

impl BytecodeOperandNames_24 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_24_Operand) -> string_view {
        *array_string_view_4::op_index(BytecodeOperandNames_24_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_24_Operand = i32;
pub mod bytecode_operand_names_24_operand {
    pub const character: i32 = 0;
    pub const minus: i32 = 1;
    pub const mask: i32 = 2;
    pub const on_not_equal: i32 = 3;
}

pub static BytecodeOperandNames_24_kNames: rt::Const<array_string_view_4> = rt::Const::new(unsafe {
    array_string_view_4 {
        __elems_: [
            string_view { __data_: c"(character, minus, mask, on_not_equal)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(character, minus, mask, on_not_equal)".as_ptr().add(12), __size_: 5 },
            string_view { __data_: c"(character, minus, mask, on_not_equal)".as_ptr().add(19), __size_: 4 },
            string_view { __data_: c"(character, minus, mask, on_not_equal)".as_ptr().add(25), __size_: 12 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_18 {
    pub _empty: u8,
}

impl BytecodeOperandNames_18 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_18_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_18_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_18_Operand = i32;
pub mod bytecode_operand_names_18_operand {
    pub const cp_offset: i32 = 0;
    pub const on_failure: i32 = 1;
}

pub static BytecodeOperandNames_18_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(cp_offset, on_failure)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(cp_offset, on_failure)".as_ptr().add(12), __size_: 10 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_19 {
    pub _empty: u8,
}

impl BytecodeOperandNames_19 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_19_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_19_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_19_Operand = i32;
pub mod bytecode_operand_names_19_operand {
    pub const character_set: i32 = 0;
    pub const on_no_match: i32 = 1;
}

pub static BytecodeOperandNames_19_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(character_set, on_no_match)".as_ptr().add(1), __size_: 13 },
            string_view { __data_: c"(character_set, on_no_match)".as_ptr().add(16), __size_: 11 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_8 {
    pub _empty: u8,
}

impl BytecodeOperandNames_8 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_8_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_8_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_8_Operand = i32;
pub mod bytecode_operand_names_8_operand {
    pub const from_register: i32 = 0;
    pub const to_register: i32 = 1;
}

pub static BytecodeOperandNames_8_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(from_register, to_register)".as_ptr().add(1), __size_: 13 },
            string_view { __data_: c"(from_register, to_register)".as_ptr().add(16), __size_: 11 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_16 {
    pub _empty: u8,
}

impl BytecodeOperandNames_16 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_16_Operand) -> string_view {
        *array_string_view_1::op_index(BytecodeOperandNames_16_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_16_Operand = i32;
pub mod bytecode_operand_names_16_operand {
    pub const label: i32 = 0;
}

pub static BytecodeOperandNames_16_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 { __elems_: [string_view { __data_: c"(label)".as_ptr().add(1), __size_: 5 }] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_31 {
    pub _empty: u8,
}

impl BytecodeOperandNames_31 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_31_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_31_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_31_Operand = i32;
pub mod bytecode_operand_names_31_operand {
    pub const register_index: i32 = 0;
    pub const on_eq: i32 = 1;
}

pub static BytecodeOperandNames_31_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(register_index, on_eq)".as_ptr().add(1), __size_: 14 },
            string_view { __data_: c"(register_index, on_eq)".as_ptr().add(17), __size_: 5 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_30 {
    pub _empty: u8,
}

impl BytecodeOperandNames_30 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_30_Operand) -> string_view {
        *array_string_view_3::op_index(BytecodeOperandNames_30_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_30_Operand = i32;
pub mod bytecode_operand_names_30_operand {
    pub const register_index: i32 = 0;
    pub const comparand: i32 = 1;
    pub const on_greater_or_equal: i32 = 2;
}

pub static BytecodeOperandNames_30_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            string_view { __data_: c"(register_index, comparand, on_greater_or_equal)".as_ptr().add(1), __size_: 14 },
            string_view { __data_: c"(register_index, comparand, on_greater_or_equal)".as_ptr().add(17), __size_: 9 },
            string_view { __data_: c"(register_index, comparand, on_greater_or_equal)".as_ptr().add(28), __size_: 19 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_29 {
    pub _empty: u8,
}

impl BytecodeOperandNames_29 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_29_Operand) -> string_view {
        *array_string_view_3::op_index(BytecodeOperandNames_29_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_29_Operand = i32;
pub mod bytecode_operand_names_29_operand {
    pub const register_index: i32 = 0;
    pub const comparand: i32 = 1;
    pub const on_less_than: i32 = 2;
}

pub static BytecodeOperandNames_29_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            string_view { __data_: c"(register_index, comparand, on_less_than)".as_ptr().add(1), __size_: 14 },
            string_view { __data_: c"(register_index, comparand, on_less_than)".as_ptr().add(17), __size_: 9 },
            string_view { __data_: c"(register_index, comparand, on_less_than)".as_ptr().add(28), __size_: 12 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_39 {
    pub _empty: u8,
}

impl BytecodeOperandNames_39 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_39_Operand) -> string_view {
        *array_string_view_3::op_index(BytecodeOperandNames_39_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_39_Operand = i32;
pub mod bytecode_operand_names_39_operand {
    pub const cp_offset: i32 = 0;
    pub const bounds_check_offset: i32 = 1;
    pub const on_failure: i32 = 2;
}

pub static BytecodeOperandNames_39_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            string_view { __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(12), __size_: 19 },
            string_view { __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(33), __size_: 10 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_40 {
    pub _empty: u8,
}

impl BytecodeOperandNames_40 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_40_Operand) -> string_view {
        *array_string_view_1::op_index(BytecodeOperandNames_40_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_40_Operand = i32;
pub mod bytecode_operand_names_40_operand {
    pub const cp_offset: i32 = 0;
}

pub static BytecodeOperandNames_40_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 { __elems_: [string_view { __data_: c"(cp_offset)".as_ptr().add(1), __size_: 9 }] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_41 {
    pub _empty: u8,
}

impl BytecodeOperandNames_41 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_41_Operand) -> string_view {
        *array_string_view_3::op_index(BytecodeOperandNames_41_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_41_Operand = i32;
pub mod bytecode_operand_names_41_operand {
    pub const cp_offset: i32 = 0;
    pub const bounds_check_offset: i32 = 1;
    pub const on_failure: i32 = 2;
}

pub static BytecodeOperandNames_41_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            string_view { __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(12), __size_: 19 },
            string_view { __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(33), __size_: 10 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_42 {
    pub _empty: u8,
}

impl BytecodeOperandNames_42 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_42_Operand) -> string_view {
        *array_string_view_1::op_index(BytecodeOperandNames_42_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_42_Operand = i32;
pub mod bytecode_operand_names_42_operand {
    pub const cp_offset: i32 = 0;
}

pub static BytecodeOperandNames_42_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 { __elems_: [string_view { __data_: c"(cp_offset)".as_ptr().add(1), __size_: 9 }] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_17 {
    pub _empty: u8,
}

impl BytecodeOperandNames_17 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_17_Operand) -> string_view {
        *array_string_view_3::op_index(BytecodeOperandNames_17_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_17_Operand = i32;
pub mod bytecode_operand_names_17_operand {
    pub const cp_offset: i32 = 0;
    pub const bounds_check_offset: i32 = 1;
    pub const on_failure: i32 = 2;
}

pub static BytecodeOperandNames_17_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            string_view { __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(1), __size_: 9 },
            string_view { __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(12), __size_: 19 },
            string_view { __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(33), __size_: 10 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_37 {
    pub _empty: u8,
}

impl BytecodeOperandNames_37 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_37_Operand) -> string_view {
        *array_string_view_1::op_index(BytecodeOperandNames_37_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_37_Operand = i32;
pub mod bytecode_operand_names_37_operand {
    pub const cp_offset: i32 = 0;
}

pub static BytecodeOperandNames_37_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 { __elems_: [string_view { __data_: c"(cp_offset)".as_ptr().add(1), __size_: 9 }] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_12 {
    pub _empty: u8,
}

impl BytecodeOperandNames_12 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_12_Operand) -> string_view {
        *array_string_view_1::op_index(BytecodeOperandNames_12_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_12_Operand = i32;
pub mod bytecode_operand_names_12_operand {
    pub const register_index: i32 = 0;
}

pub static BytecodeOperandNames_12_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 { __elems_: [string_view { __data_: c"(register_index)".as_ptr().add(1), __size_: 14 }] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_2 {
    pub _empty: u8,
}

impl BytecodeOperandNames_2 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_2_Operand) -> string_view {
        *array_string_view_1::op_index(BytecodeOperandNames_2_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_2_Operand = i32;
pub mod bytecode_operand_names_2_operand {
    pub const label: i32 = 0;
}

pub static BytecodeOperandNames_2_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 { __elems_: [string_view { __data_: c"(label)".as_ptr().add(1), __size_: 5 }] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_11 {
    pub _empty: u8,
}

impl BytecodeOperandNames_11 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_11_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_11_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_11_Operand = i32;
pub mod bytecode_operand_names_11_operand {
    pub const register_index: i32 = 0;
    pub const stack_check: i32 = 1;
}

pub static BytecodeOperandNames_11_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(register_index, stack_check)".as_ptr().add(1), __size_: 14 },
            string_view { __data_: c"(register_index, stack_check)".as_ptr().add(17), __size_: 11 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_4 {
    pub _empty: u8,
}

impl BytecodeOperandNames_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_4_Operand) -> string_view {
        *array_string_view_1::op_index(BytecodeOperandNames_4_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_4_Operand = i32;
pub mod bytecode_operand_names_4_operand {
    pub const register_index: i32 = 0;
}

pub static BytecodeOperandNames_4_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 { __elems_: [string_view { __data_: c"(register_index)".as_ptr().add(1), __size_: 14 }] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_6 {
    pub _empty: u8,
}

impl BytecodeOperandNames_6 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_6_Operand) -> string_view {
        *array_string_view_1::op_index(BytecodeOperandNames_6_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_6_Operand = i32;
pub mod bytecode_operand_names_6_operand {
    pub const register_index: i32 = 0;
}

pub static BytecodeOperandNames_6_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 { __elems_: [string_view { __data_: c"(register_index)".as_ptr().add(1), __size_: 14 }] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_35 {
    pub _empty: u8,
}

impl BytecodeOperandNames_35 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_35_Operand) -> string_view {
        *array_string_view_1::op_index(BytecodeOperandNames_35_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_35_Operand = i32;
pub mod bytecode_operand_names_35_operand {
    pub const by: i32 = 0;
}

pub static BytecodeOperandNames_35_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 { __elems_: [string_view { __data_: c"(by)".as_ptr().add(1), __size_: 2 }] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_7 {
    pub _empty: u8,
}

impl BytecodeOperandNames_7 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_7_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_7_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_7_Operand = i32;
pub mod bytecode_operand_names_7_operand {
    pub const register_index: i32 = 0;
    pub const value: i32 = 1;
}

pub static BytecodeOperandNames_7_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(register_index, value)".as_ptr().add(1), __size_: 14 },
            string_view { __data_: c"(register_index, value)".as_ptr().add(17), __size_: 5 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_54 {
    pub _empty: u8,
}

impl BytecodeOperandNames_54 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_54_Operand) -> string_view {
        *array_string_view_6::op_index(BytecodeOperandNames_54_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_54_Operand = i32;
pub mod bytecode_operand_names_54_operand {
    pub const cp_offset: i32 = 0;
    pub const advance_by: i32 = 1;
    pub const table: i32 = 2;
    pub const bounds_check_offset: i32 = 3;
    pub const on_match: i32 = 4;
    pub const on_no_match: i32 = 5;
}

pub static BytecodeOperandNames_54_kNames: rt::Const<array_string_view_6> = rt::Const::new(unsafe {
    array_string_view_6 {
        __elems_: [
            string_view {
                __data_: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(1),
                __size_: 9,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(12),
                __size_: 10,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(24),
                __size_: 5,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(31),
                __size_: 19,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(52),
                __size_: 8,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(62),
                __size_: 11,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_56 {
    pub _empty: u8,
}

impl BytecodeOperandNames_56 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_56_Operand) -> string_view {
        *array_string_view_6::op_index(BytecodeOperandNames_56_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_56_Operand = i32;
pub mod bytecode_operand_names_56_operand {
    pub const cp_offset: i32 = 0;
    pub const advance_by: i32 = 1;
    pub const character: i32 = 2;
    pub const bounds_check_offset: i32 = 3;
    pub const on_match: i32 = 4;
    pub const on_no_match: i32 = 5;
}

pub static BytecodeOperandNames_56_kNames: rt::Const<array_string_view_6> = rt::Const::new(unsafe {
    array_string_view_6 {
        __elems_: [
            string_view {
                __data_: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(1),
                __size_: 9,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(12),
                __size_: 10,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(24),
                __size_: 9,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(35),
                __size_: 19,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(56),
                __size_: 8,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(66),
                __size_: 11,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_55 {
    pub _empty: u8,
}

impl BytecodeOperandNames_55 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_55_Operand) -> string_view {
        *array_string_view_7::op_index(BytecodeOperandNames_55_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_55_Operand = i32;
pub mod bytecode_operand_names_55_operand {
    pub const cp_offset: i32 = 0;
    pub const advance_by: i32 = 1;
    pub const character: i32 = 2;
    pub const mask: i32 = 3;
    pub const bounds_check_offset: i32 = 4;
    pub const on_match: i32 = 5;
    pub const on_no_match: i32 = 6;
}

pub static BytecodeOperandNames_55_kNames: rt::Const<array_string_view_7> = rt::Const::new(unsafe {
    array_string_view_7 {
        __elems_: [
            string_view {
                __data_: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(1),
                __size_: 9,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(12),
                __size_: 10,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(24),
                __size_: 9,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(35),
                __size_: 4,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(41),
                __size_: 19,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(62),
                __size_: 8,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(72),
                __size_: 11,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_57 {
    pub _empty: u8,
}

impl BytecodeOperandNames_57 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_57_Operand) -> string_view {
        *array_string_view_7::op_index(BytecodeOperandNames_57_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_57_Operand = i32;
pub mod bytecode_operand_names_57_operand {
    pub const cp_offset: i32 = 0;
    pub const advance_by: i32 = 1;
    pub const char1: i32 = 2;
    pub const char2: i32 = 3;
    pub const bounds_check_offset: i32 = 4;
    pub const on_match: i32 = 5;
    pub const on_no_match: i32 = 6;
}

pub static BytecodeOperandNames_57_kNames: rt::Const<array_string_view_7> = rt::Const::new(unsafe {
    array_string_view_7 {
        __elems_: [
            string_view {
                __data_: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(1),
                __size_: 9,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(12),
                __size_: 10,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(24),
                __size_: 5,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(31),
                __size_: 5,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(38),
                __size_: 19,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(59),
                __size_: 8,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(69),
                __size_: 11,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_58 {
    pub _empty: u8,
}

impl BytecodeOperandNames_58 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_58_Operand) -> string_view {
        *array_string_view_7::op_index(BytecodeOperandNames_58_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_58_Operand = i32;
pub mod bytecode_operand_names_58_operand {
    pub const cp_offset: i32 = 0;
    pub const advance_by: i32 = 1;
    pub const character: i32 = 2;
    pub const table: i32 = 3;
    pub const bounds_check_offset: i32 = 4;
    pub const on_match: i32 = 5;
    pub const on_no_match: i32 = 6;
}

pub static BytecodeOperandNames_58_kNames: rt::Const<array_string_view_7> = rt::Const::new(unsafe {
    array_string_view_7 {
        __elems_: [
            string_view {
                __data_: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(1),
                __size_: 9,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(12),
                __size_: 10,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(24),
                __size_: 9,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(35),
                __size_: 5,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(42),
                __size_: 19,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(63),
                __size_: 8,
            },
            string_view {
                __data_: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(73),
                __size_: 11,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_60 {
    pub _empty: u8,
}

impl BytecodeOperandNames_60 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_60_Operand) -> string_view {
        *array_string_view_20::op_index(BytecodeOperandNames_60_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_60_Operand = i32;
pub mod bytecode_operand_names_60_operand {
    pub const bc0_cp_offset: i32 = 0;
    pub const bc0_advance_by: i32 = 1;
    pub const bc0_table: i32 = 2;
    pub const bc1_bounds_check_offset: i32 = 3;
    pub const bc1_on_failure: i32 = 4;
    pub const bc1_cp_offset: i32 = 5;
    pub const bc2_characters: i32 = 6;
    pub const bc2_mask: i32 = 7;
    pub const bc3_by: i32 = 8;
    pub const bc4_bounds_check_offset: i32 = 9;
    pub const bc4_cp_offset: i32 = 10;
    pub const bc5_characters: i32 = 11;
    pub const bc5_mask: i32 = 12;
    pub const bc5_on_equal: i32 = 13;
    pub const bc6_characters: i32 = 14;
    pub const bc6_mask: i32 = 15;
    pub const bc6_on_equal: i32 = 16;
    pub const bc7_characters: i32 = 17;
    pub const bc7_mask: i32 = 18;
    pub const fallthrough_jump_target: i32 = 19;
}

pub static BytecodeOperandNames_60_kNames: rt::Const<array_string_view_20> = rt::Const::new(unsafe {
    array_string_view_20 { __elems_: [
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(1), __size_: 13 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(16), __size_: 14 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(32), __size_: 9 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(43), __size_: 23 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(68), __size_: 14 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(84), __size_: 13 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(99), __size_: 14 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(115), __size_: 8 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(125), __size_: 6 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(133), __size_: 23 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(158), __size_: 13 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(173), __size_: 14 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(189), __size_: 8 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(199), __size_: 12 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(213), __size_: 14 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(229), __size_: 8 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(239), __size_: 12 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(253), __size_: 14 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(269), __size_: 8 },
    string_view { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(279), __size_: 23 },
] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_59 {
    pub _empty: u8,
}

impl BytecodeOperandNames_59 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_59_Operand) -> string_view {
        *array_string_view_12::op_index(BytecodeOperandNames_59_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_59_Operand = i32;
pub mod bytecode_operand_names_59_operand {
    pub const cp_offset: i32 = 0;
    pub const advance_by: i32 = 1;
    pub const both_chars: i32 = 2;
    pub const both_mask: i32 = 3;
    pub const max_offset: i32 = 4;
    pub const chars1: i32 = 5;
    pub const mask1: i32 = 6;
    pub const chars2: i32 = 7;
    pub const mask2: i32 = 8;
    pub const on_match1: i32 = 9;
    pub const on_match2: i32 = 10;
    pub const on_failure: i32 = 11;
}

pub static BytecodeOperandNames_59_kNames: rt::Const<array_string_view_12> = rt::Const::new(unsafe {
    array_string_view_12 { __elems_: [string_view { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(1), __size_: 9 }, string_view { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(12), __size_: 10 }, string_view { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(24), __size_: 10 }, string_view { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(36), __size_: 9 }, string_view { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(47), __size_: 10 }, string_view { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(59), __size_: 6 }, string_view { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(67), __size_: 5 }, string_view { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(74), __size_: 6 }, string_view { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(82), __size_: 5 }, string_view { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(89), __size_: 9 }, string_view { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(100), __size_: 9 }, string_view { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(111), __size_: 10 }] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_3 {
    pub _empty: u8,
}

impl BytecodeOperandNames_3 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_3_Operand) -> string_view {
        *array_string_view_2::op_index(BytecodeOperandNames_3_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_3_Operand = i32;
pub mod bytecode_operand_names_3_operand {
    pub const register_index: i32 = 0;
    pub const cp_offset: i32 = 1;
}

pub static BytecodeOperandNames_3_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            string_view { __data_: c"(register_index, cp_offset)".as_ptr().add(1), __size_: 14 },
            string_view { __data_: c"(register_index, cp_offset)".as_ptr().add(17), __size_: 9 },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_5 {
    pub _empty: u8,
}

impl BytecodeOperandNames_5 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_5_Operand) -> string_view {
        *array_string_view_1::op_index(BytecodeOperandNames_5_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_5_Operand = i32;
pub mod bytecode_operand_names_5_operand {
    pub const register_index: i32 = 0;
}

pub static BytecodeOperandNames_5_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 { __elems_: [string_view { __data_: c"(register_index)".as_ptr().add(1), __size_: 14 }] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_47_5_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_15_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_9_7_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_45_2_2_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_46_2_2_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_36_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_43_2_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_32_5_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_38_4_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_20_3_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_22_3_2_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_28_3_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_25_3_3_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_27_3_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_26_3_3_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_34_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_44_2_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_33_5_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_48_7_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_51_7_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_49_7_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_52_7_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_50_7_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_53_7_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_21_3_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_23_3_2_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_24_3_3_3_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_18_5_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_19_9_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_8_7_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_16_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_31_7_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_30_7_1_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_29_7_1_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_39_5_6_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_40_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_41_5_6_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_42_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_17_5_6_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_37_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_12_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_2_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_11_7_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_4_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_6_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_35_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_7_7_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_54_5_5_10_6_4_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_56_5_5_3_6_4_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_55_5_5_3_2_6_4_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_57_5_5_3_3_6_4_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_58_5_5_3_10_6_4_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_3_7_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_5_7 {
    pub _empty: u8,
}

impl BytecodeOperandsBase_47_5_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_4::kSize;
}

impl BytecodeOperandsBase_15_5 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5::kSize;
}

impl BytecodeOperandsBase_9_7_5 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7_5::kSize;
}

impl BytecodeOperandsBase_45_2_2_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_2_2_4::kSize;
}

impl BytecodeOperandsBase_46_2_2_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_2_2_4::kSize;
}

impl BytecodeOperandsBase_36_0 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_0::kSize;
}

impl BytecodeOperandsBase_0 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits::kSize;
}

impl BytecodeOperandsBase_43_2_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_2_4::kSize;
}

impl BytecodeOperandsBase_32_5_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_4::kSize;
}

impl BytecodeOperandsBase_38_4_10 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_4_10::kSize;
}

impl BytecodeOperandsBase_20_3_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_3_4::kSize;
}

impl BytecodeOperandsBase_22_3_2_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_3_2_4::kSize;
}

impl BytecodeOperandsBase_28_3_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_3_4::kSize;
}

impl BytecodeOperandsBase_25_3_3_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_3_3_4::kSize;
}

impl BytecodeOperandsBase_27_3_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_3_4::kSize;
}

impl BytecodeOperandsBase_26_3_3_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_3_3_4::kSize;
}

impl BytecodeOperandsBase_34_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_4::kSize;
}

impl BytecodeOperandsBase_44_2_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_2_4::kSize;
}

impl BytecodeOperandsBase_33_5_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_4::kSize;
}

impl BytecodeOperandsBase_48_7_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7_4::kSize;
}

impl BytecodeOperandsBase_51_7_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7_4::kSize;
}

impl BytecodeOperandsBase_49_7_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7_4::kSize;
}

impl BytecodeOperandsBase_52_7_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7_4::kSize;
}

impl BytecodeOperandsBase_50_7_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7_4::kSize;
}

impl BytecodeOperandsBase_53_7_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7_4::kSize;
}

impl BytecodeOperandsBase_21_3_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_3_4::kSize;
}

impl BytecodeOperandsBase_23_3_2_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_3_2_4::kSize;
}

impl BytecodeOperandsBase_24_3_3_3_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_3_3_3_4::kSize;
}

impl BytecodeOperandsBase_18_5_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_4::kSize;
}

impl BytecodeOperandsBase_19_9_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_9_4::kSize;
}

impl BytecodeOperandsBase_8_7_7 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7_7::kSize;
}

impl BytecodeOperandsBase_13 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits::kSize;
}

impl BytecodeOperandsBase_16_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_4::kSize;
}

impl BytecodeOperandsBase_31_7_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7_4::kSize;
}

impl BytecodeOperandsBase_30_7_1_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7_1_4::kSize;
}

impl BytecodeOperandsBase_29_7_1_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7_1_4::kSize;
}

impl BytecodeOperandsBase_39_5_6_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_6_4::kSize;
}

impl BytecodeOperandsBase_40_5 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5::kSize;
}

impl BytecodeOperandsBase_41_5_6_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_6_4::kSize;
}

impl BytecodeOperandsBase_42_5 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5::kSize;
}

impl BytecodeOperandsBase_17_5_6_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_6_4::kSize;
}

impl BytecodeOperandsBase_37_5 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5::kSize;
}

impl BytecodeOperandsBase_10 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits::kSize;
}

impl BytecodeOperandsBase_12_7 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7::kSize;
}

impl BytecodeOperandsBase_2_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_4::kSize;
}

impl BytecodeOperandsBase_1 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits::kSize;
}

impl BytecodeOperandsBase_11_7_8 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7_8::kSize;
}

impl BytecodeOperandsBase_4_7 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7::kSize;
}

impl BytecodeOperandsBase_6_7 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7::kSize;
}

impl BytecodeOperandsBase_35_5 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5::kSize;
}

impl BytecodeOperandsBase_7_7_1 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7_1::kSize;
}

impl BytecodeOperandsBase_54_5_5_10_6_4_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_5_10_6_4_4::kSize;
}

impl BytecodeOperandsBase_56_5_5_3_6_4_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_5_3_6_4_4::kSize;
}

impl BytecodeOperandsBase_55_5_5_3_2_6_4_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_5_3_2_6_4_4::kSize;
}

impl BytecodeOperandsBase_57_5_5_3_3_6_4_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_5_3_3_6_4_4::kSize;
}

impl BytecodeOperandsBase_58_5_5_3_10_6_4_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_5_3_10_6_4_4::kSize;
}

impl BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_5_2_2_6_2_2_2_2_4_4_4::kSize;
}

impl BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_5_10_6_4_5_2_2_47d6::kSize;
}

impl BytecodeOperandsBase_14 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits::kSize;
}

impl BytecodeOperandsBase_3_7_5 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7_5::kSize;
}

impl BytecodeOperandsBase_5_7 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_7::kSize;
}

impl BytecodeOperandsBase_47_5_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_47_Operand) -> string_view { BytecodeOperandNames_47::Name(op) }
}

impl BytecodeOperandsBase_15_5 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_15_Operand) -> string_view { BytecodeOperandNames_15::Name(op) }
}

impl BytecodeOperandsBase_9_7_5 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_9_Operand) -> string_view { BytecodeOperandNames_9::Name(op) }
}

impl BytecodeOperandsBase_45_2_2_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_45_Operand) -> string_view { BytecodeOperandNames_45::Name(op) }
}

impl BytecodeOperandsBase_46_2_2_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_46_Operand) -> string_view { BytecodeOperandNames_46::Name(op) }
}

impl BytecodeOperandsBase_36_0 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_36_Operand) -> string_view { BytecodeOperandNames_36::Name(op) }
}

impl BytecodeOperandsBase_43_2_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_43_Operand) -> string_view { BytecodeOperandNames_43::Name(op) }
}

impl BytecodeOperandsBase_32_5_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_32_Operand) -> string_view { BytecodeOperandNames_32::Name(op) }
}

impl BytecodeOperandsBase_38_4_10 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_38_Operand) -> string_view { BytecodeOperandNames_38::Name(op) }
}

impl BytecodeOperandsBase_20_3_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_20_Operand) -> string_view { BytecodeOperandNames_20::Name(op) }
}

impl BytecodeOperandsBase_22_3_2_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_22_Operand) -> string_view { BytecodeOperandNames_22::Name(op) }
}

impl BytecodeOperandsBase_28_3_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_28_Operand) -> string_view { BytecodeOperandNames_28::Name(op) }
}

impl BytecodeOperandsBase_25_3_3_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_25_Operand) -> string_view { BytecodeOperandNames_25::Name(op) }
}

impl BytecodeOperandsBase_27_3_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_27_Operand) -> string_view { BytecodeOperandNames_27::Name(op) }
}

impl BytecodeOperandsBase_26_3_3_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_26_Operand) -> string_view { BytecodeOperandNames_26::Name(op) }
}

impl BytecodeOperandsBase_34_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_34_Operand) -> string_view { BytecodeOperandNames_34::Name(op) }
}

impl BytecodeOperandsBase_44_2_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_44_Operand) -> string_view { BytecodeOperandNames_44::Name(op) }
}

impl BytecodeOperandsBase_33_5_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_33_Operand) -> string_view { BytecodeOperandNames_33::Name(op) }
}

impl BytecodeOperandsBase_48_7_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_48_Operand) -> string_view { BytecodeOperandNames_48::Name(op) }
}

impl BytecodeOperandsBase_51_7_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_51_Operand) -> string_view { BytecodeOperandNames_51::Name(op) }
}

impl BytecodeOperandsBase_49_7_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_49_Operand) -> string_view { BytecodeOperandNames_49::Name(op) }
}

impl BytecodeOperandsBase_52_7_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_52_Operand) -> string_view { BytecodeOperandNames_52::Name(op) }
}

impl BytecodeOperandsBase_50_7_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_50_Operand) -> string_view { BytecodeOperandNames_50::Name(op) }
}

impl BytecodeOperandsBase_53_7_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_53_Operand) -> string_view { BytecodeOperandNames_53::Name(op) }
}

impl BytecodeOperandsBase_21_3_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_21_Operand) -> string_view { BytecodeOperandNames_21::Name(op) }
}

impl BytecodeOperandsBase_23_3_2_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_23_Operand) -> string_view { BytecodeOperandNames_23::Name(op) }
}

impl BytecodeOperandsBase_24_3_3_3_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_24_Operand) -> string_view { BytecodeOperandNames_24::Name(op) }
}

impl BytecodeOperandsBase_18_5_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_18_Operand) -> string_view { BytecodeOperandNames_18::Name(op) }
}

impl BytecodeOperandsBase_19_9_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_19_Operand) -> string_view { BytecodeOperandNames_19::Name(op) }
}

impl BytecodeOperandsBase_8_7_7 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_8_Operand) -> string_view { BytecodeOperandNames_8::Name(op) }
}

impl BytecodeOperandsBase_16_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_16_Operand) -> string_view { BytecodeOperandNames_16::Name(op) }
}

impl BytecodeOperandsBase_31_7_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_31_Operand) -> string_view { BytecodeOperandNames_31::Name(op) }
}

impl BytecodeOperandsBase_30_7_1_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_30_Operand) -> string_view { BytecodeOperandNames_30::Name(op) }
}

impl BytecodeOperandsBase_29_7_1_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_29_Operand) -> string_view { BytecodeOperandNames_29::Name(op) }
}

impl BytecodeOperandsBase_39_5_6_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_39_Operand) -> string_view { BytecodeOperandNames_39::Name(op) }
}

impl BytecodeOperandsBase_40_5 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_40_Operand) -> string_view { BytecodeOperandNames_40::Name(op) }
}

impl BytecodeOperandsBase_41_5_6_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_41_Operand) -> string_view { BytecodeOperandNames_41::Name(op) }
}

impl BytecodeOperandsBase_42_5 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_42_Operand) -> string_view { BytecodeOperandNames_42::Name(op) }
}

impl BytecodeOperandsBase_17_5_6_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_17_Operand) -> string_view { BytecodeOperandNames_17::Name(op) }
}

impl BytecodeOperandsBase_37_5 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_37_Operand) -> string_view { BytecodeOperandNames_37::Name(op) }
}

impl BytecodeOperandsBase_12_7 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_12_Operand) -> string_view { BytecodeOperandNames_12::Name(op) }
}

impl BytecodeOperandsBase_2_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_2_Operand) -> string_view { BytecodeOperandNames_2::Name(op) }
}

impl BytecodeOperandsBase_11_7_8 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_11_Operand) -> string_view { BytecodeOperandNames_11::Name(op) }
}

impl BytecodeOperandsBase_4_7 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_4_Operand) -> string_view { BytecodeOperandNames_4::Name(op) }
}

impl BytecodeOperandsBase_6_7 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_6_Operand) -> string_view { BytecodeOperandNames_6::Name(op) }
}

impl BytecodeOperandsBase_35_5 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_35_Operand) -> string_view { BytecodeOperandNames_35::Name(op) }
}

impl BytecodeOperandsBase_7_7_1 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_7_Operand) -> string_view { BytecodeOperandNames_7::Name(op) }
}

impl BytecodeOperandsBase_54_5_5_10_6_4_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_54_Operand) -> string_view { BytecodeOperandNames_54::Name(op) }
}

impl BytecodeOperandsBase_56_5_5_3_6_4_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_56_Operand) -> string_view { BytecodeOperandNames_56::Name(op) }
}

impl BytecodeOperandsBase_55_5_5_3_2_6_4_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_55_Operand) -> string_view { BytecodeOperandNames_55::Name(op) }
}

impl BytecodeOperandsBase_57_5_5_3_3_6_4_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_57_Operand) -> string_view { BytecodeOperandNames_57::Name(op) }
}

impl BytecodeOperandsBase_58_5_5_3_10_6_4_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_58_Operand) -> string_view { BytecodeOperandNames_58::Name(op) }
}

impl BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_59_Operand) -> string_view { BytecodeOperandNames_59::Name(op) }
}

impl BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_60_Operand) -> string_view { BytecodeOperandNames_60::Name(op) }
}

impl BytecodeOperandsBase_3_7_5 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_3_Operand) -> string_view { BytecodeOperandNames_3::Name(op) }
}

impl BytecodeOperandsBase_5_7 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_5_Operand) -> string_view { BytecodeOperandNames_5::Name(op) }
}

impl BytecodeOperandsBase_47_5_4 {
    // Calls |f| templatized by Operand for each Operand in the Operands list.
    // Example:
    // using Operands = BytecodeOperands<Bytecode::...>;
    // size_t op_sizes = 0;
    // Operands::ForEachOperand([]<auto op>() {
    //   op_sizes += Operands::Size(op);
    // });
    // Note that this gets evaluated at compile time, so op_sizes in the example
    // above is essentially a constant.
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_8a7c4(
        f: *mut BytecodeOperandsBase_47_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_e09b { __base_: __tuple_impl_6ac1 { _empty: 0 } };
        apply_Lambda_b2e9(
            &mut detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_1c73a { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_3c2fa(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_47_Lambda,
    ) {
        let filtered_ops = tuple_e09b { __base_: __tuple_impl_6ac1 { _empty: 0 } };
        apply_Lambda_1510(
            &mut detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_a0529 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_15_5 {
    #[inline]
    pub unsafe fn ForEachOperand_Lambda(f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_15_Lambda) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_939ff { __base_: __tuple_impl_9a02 { _empty: 0 } };
        apply_Lambda_75a3(&mut BytecodeOperandsBase_15_5_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_9_7_5 {
    #[inline]
    pub unsafe fn ForEachOperand_Lambda(f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_9_Lambda) {
        let filtered_ops = tuple_8562 { __base_: __tuple_impl_f1d4 { _empty: 0 } };
        apply_Lambda_e7cd(&mut BytecodeOperandsBase_9_7_5_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_45_2_2_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_485c9(
        f: *mut BytecodeOperandsBase_45_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_ab11 { __base_: __tuple_impl_f527 { _empty: 0 } };
        apply_Lambda_1377(
            &mut detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_8b7bc { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_c501a(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_45_Lambda,
    ) {
        let filtered_ops = tuple_ab11 { __base_: __tuple_impl_f527 { _empty: 0 } };
        apply_Lambda_9614(
            &mut detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_7935a { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_46_2_2_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_8f829(
        f: *mut BytecodeOperandsBase_46_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_30e5 { __base_: __tuple_impl_7d59 { _empty: 0 } };
        apply_Lambda_92bc(
            &mut detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_49620 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_80d80(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_46_Lambda,
    ) {
        let filtered_ops = tuple_30e5 { __base_: __tuple_impl_7d59 { _empty: 0 } };
        apply_Lambda_3a19(
            &mut detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_04163 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_36_0 {
    #[inline]
    pub unsafe fn ForEachOperand_Lambda(f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_36_Lambda) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_c3228 { __base_: __tuple_impl_3248 { _empty: 0 } };
        apply_Lambda_d342(&mut BytecodeOperandsBase_36_0_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_43_2_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_231cc(
        f: *mut BytecodeOperandsBase_43_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_eb78 { __base_: __tuple_impl_3ff6 { _empty: 0 } };
        apply_Lambda_697e(
            &mut detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_61e28 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_6eaf9(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_43_Lambda,
    ) {
        let filtered_ops = tuple_eb78 { __base_: __tuple_impl_3ff6 { _empty: 0 } };
        apply_Lambda_5579(
            &mut detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_610a0 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_32_5_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_458a9(
        f: *mut BytecodeOperandsBase_32_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_df3f { __base_: __tuple_impl_90c6 { _empty: 0 } };
        apply_Lambda_c998(
            &mut detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_c09bc { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_5bc86(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_32_Lambda,
    ) {
        let filtered_ops = tuple_df3f { __base_: __tuple_impl_90c6 { _empty: 0 } };
        apply_Lambda_f7d3(
            &mut detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_06d27 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_38_4_10 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_fd3f9(
        f: *mut BytecodeOperandsBase_38_4_10_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_be60 { __base_: __tuple_impl_fab5 { _empty: 0 } };
        apply_Lambda_fd0b(
            &mut detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_a204d { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_f4cff(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_38_Lambda,
    ) {
        let filtered_ops = tuple_be60 { __base_: __tuple_impl_fab5 { _empty: 0 } };
        apply_Lambda_77da(
            &mut detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_45295 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_20_3_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_d2f97(
        f: *mut BytecodeOperandsBase_20_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_27af { __base_: __tuple_impl_9f81 { _empty: 0 } };
        apply_Lambda_218a(
            &mut detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_08fe5 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_c546b(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_20_Lambda,
    ) {
        let filtered_ops = tuple_27af { __base_: __tuple_impl_9f81 { _empty: 0 } };
        apply_Lambda_e54a(
            &mut detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_cf77f { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_22_3_2_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_9bb57(
        f: *mut BytecodeOperandsBase_22_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_65e8 { __base_: __tuple_impl_40a5 { _empty: 0 } };
        apply_Lambda_6e2b(
            &mut detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_fd134 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_a75b3(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_22_Lambda,
    ) {
        let filtered_ops = tuple_65e8 { __base_: __tuple_impl_40a5 { _empty: 0 } };
        apply_Lambda_5104(
            &mut detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_20992 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_28_3_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_66c2e(
        f: *mut BytecodeOperandsBase_28_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_a801 { __base_: __tuple_impl_8222 { _empty: 0 } };
        apply_Lambda_5bac(
            &mut detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_2b98f { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_2628a(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_28_Lambda,
    ) {
        let filtered_ops = tuple_a801 { __base_: __tuple_impl_8222 { _empty: 0 } };
        apply_Lambda_688f(
            &mut detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_e4d96 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_25_3_3_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_81f11(
        f: *mut BytecodeOperandsBase_25_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_8474 { __base_: __tuple_impl_bede { _empty: 0 } };
        apply_Lambda_90ee(
            &mut detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_c39d2 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_beb27(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_25_Lambda,
    ) {
        let filtered_ops = tuple_8474 { __base_: __tuple_impl_bede { _empty: 0 } };
        apply_Lambda_c5da(
            &mut detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_56914 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_27_3_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_4d324(
        f: *mut BytecodeOperandsBase_27_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_6eba { __base_: __tuple_impl_2ba4 { _empty: 0 } };
        apply_Lambda_53ef(
            &mut detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_afe65 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_8b2fe(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_27_Lambda,
    ) {
        let filtered_ops = tuple_6eba { __base_: __tuple_impl_2ba4 { _empty: 0 } };
        apply_Lambda_bb81(
            &mut detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_386c1 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_26_3_3_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_a4eb7(
        f: *mut BytecodeOperandsBase_26_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_dcce { __base_: __tuple_impl_e9a0 { _empty: 0 } };
        apply_Lambda_7e8a(
            &mut detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_f809c { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_4cf8b(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_26_Lambda,
    ) {
        let filtered_ops = tuple_dcce { __base_: __tuple_impl_e9a0 { _empty: 0 } };
        apply_Lambda_afb4(
            &mut detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_6b009 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_34_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_cc775(
        f: *mut BytecodeOperandsBase_34_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_1d309 { __base_: __tuple_impl_5802 { _empty: 0 } };
        apply_Lambda_497e(
            &mut detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_0196c { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_baedb(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_34_Lambda,
    ) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_1d309 { __base_: __tuple_impl_5802 { _empty: 0 } };
        apply_Lambda_cc98(
            &mut detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_cf0cb { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_44_2_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_1da29(
        f: *mut BytecodeOperandsBase_44_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_06aa { __base_: __tuple_impl_73a5 { _empty: 0 } };
        apply_Lambda_9307(
            &mut detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_ce3b0 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_b90c8(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_44_Lambda,
    ) {
        let filtered_ops = tuple_06aa { __base_: __tuple_impl_73a5 { _empty: 0 } };
        apply_Lambda_d8e3(
            &mut detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_633a0 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_33_5_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_8ee60(
        f: *mut BytecodeOperandsBase_33_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_def0 { __base_: __tuple_impl_e162 { _empty: 0 } };
        apply_Lambda_c074(
            &mut detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_10b39 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_1f5a7(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_33_Lambda,
    ) {
        let filtered_ops = tuple_def0 { __base_: __tuple_impl_e162 { _empty: 0 } };
        apply_Lambda_5997(
            &mut detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_b982a { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_48_7_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_3f8ef(
        f: *mut BytecodeOperandsBase_48_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_d13f { __base_: __tuple_impl_91e1 { _empty: 0 } };
        apply_Lambda_b9a3(
            &mut detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_6db11 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_ae8d6(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_48_Lambda,
    ) {
        let filtered_ops = tuple_d13f { __base_: __tuple_impl_91e1 { _empty: 0 } };
        apply_Lambda_720e(
            &mut detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_660d0 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_51_7_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_ef3e6(
        f: *mut BytecodeOperandsBase_51_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_24c6 { __base_: __tuple_impl_066d { _empty: 0 } };
        apply_Lambda_0329(
            &mut detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_77ccb { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_42093(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_51_Lambda,
    ) {
        let filtered_ops = tuple_24c6 { __base_: __tuple_impl_066d { _empty: 0 } };
        apply_Lambda_2ef8(
            &mut detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_069bb { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_49_7_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_2bf3b(
        f: *mut BytecodeOperandsBase_49_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_63be { __base_: __tuple_impl_2aba { _empty: 0 } };
        apply_Lambda_9464(
            &mut detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_34419 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_93c03(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_49_Lambda,
    ) {
        let filtered_ops = tuple_63be { __base_: __tuple_impl_2aba { _empty: 0 } };
        apply_Lambda_9b8e(
            &mut detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_d2c4c { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_52_7_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_1a29d(
        f: *mut BytecodeOperandsBase_52_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_5491 { __base_: __tuple_impl_1c2c { _empty: 0 } };
        apply_Lambda_bc99(
            &mut detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_c2b5a { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_cd56f(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_52_Lambda,
    ) {
        let filtered_ops = tuple_5491 { __base_: __tuple_impl_1c2c { _empty: 0 } };
        apply_Lambda_88ba(
            &mut detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_a7d04 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_50_7_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_5e9b4(
        f: *mut BytecodeOperandsBase_50_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_1cf7 { __base_: __tuple_impl_3f3b { _empty: 0 } };
        apply_Lambda_fbf3(
            &mut detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_6af83 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_923f8(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_50_Lambda,
    ) {
        let filtered_ops = tuple_1cf7 { __base_: __tuple_impl_3f3b { _empty: 0 } };
        apply_Lambda_b3ed(
            &mut detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_e3eb6 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_53_7_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_c3a2a(
        f: *mut BytecodeOperandsBase_53_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_396f { __base_: __tuple_impl_daff { _empty: 0 } };
        apply_Lambda_5c78(
            &mut detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_40272 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_f4f37(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_53_Lambda,
    ) {
        let filtered_ops = tuple_396f { __base_: __tuple_impl_daff { _empty: 0 } };
        apply_Lambda_dd6d(
            &mut detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_053c2 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_21_3_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_8b24d(
        f: *mut BytecodeOperandsBase_21_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_d7c3 { __base_: __tuple_impl_2189 { _empty: 0 } };
        apply_Lambda_0763(
            &mut detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_bc159 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_fbd27(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_21_Lambda,
    ) {
        let filtered_ops = tuple_d7c3 { __base_: __tuple_impl_2189 { _empty: 0 } };
        apply_Lambda_0ba0(
            &mut detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_858d2 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_23_3_2_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_14c9c(
        f: *mut BytecodeOperandsBase_23_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_f16a { __base_: __tuple_impl_09bf { _empty: 0 } };
        apply_Lambda_98c9(
            &mut detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_98058 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_66372(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_23_Lambda,
    ) {
        let filtered_ops = tuple_f16a { __base_: __tuple_impl_09bf { _empty: 0 } };
        apply_Lambda_cace(
            &mut detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_f7692 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_24_3_3_3_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_01f04(
        f: *mut BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_b53e { __base_: __tuple_impl_2e8e { _empty: 0 } };
        apply_Lambda_0e28(
            &mut detail_BytecodeOperandsBase_24_3_3_3_4_ForEachOperand_Lambda_Lambda_216_0ec18 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_8613d(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_24_Lambda,
    ) {
        let filtered_ops = tuple_b53e { __base_: __tuple_impl_2e8e { _empty: 0 } };
        apply_Lambda_b81b(
            &mut detail_BytecodeOperandsBase_24_3_3_3_4_ForEachOperand_Lambda_Lambda_216_16c84 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_18_5_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_24e45(
        f: *mut BytecodeOperandsBase_18_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_ad12 { __base_: __tuple_impl_606a { _empty: 0 } };
        apply_Lambda_c322(
            &mut detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_bf769 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_0032c(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_18_Lambda,
    ) {
        let filtered_ops = tuple_ad12 { __base_: __tuple_impl_606a { _empty: 0 } };
        apply_Lambda_4887(
            &mut detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_27a16 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_19_9_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_15543(
        f: *mut BytecodeOperandsBase_19_9_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_bf85 { __base_: __tuple_impl_4f11 { _empty: 0 } };
        apply_Lambda_18b6(
            &mut detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_5e21c { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_efd65(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_19_Lambda,
    ) {
        let filtered_ops = tuple_bf85 { __base_: __tuple_impl_4f11 { _empty: 0 } };
        apply_Lambda_5f4f(
            &mut detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_16cb4 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_8_7_7 {
    #[inline]
    pub unsafe fn ForEachOperand_Lambda(f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_8_Lambda) {
        let filtered_ops = tuple_fb5d { __base_: __tuple_impl_53d7 { _empty: 0 } };
        apply_Lambda_e981(&mut BytecodeOperandsBase_8_7_7_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_16_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_533d8(
        f: *mut BytecodeOperandsBase_16_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_5f720 { __base_: __tuple_impl_309a { _empty: 0 } };
        apply_Lambda_274b(
            &mut detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_a03fd { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_4f58c(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_16_Lambda,
    ) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_5f720 { __base_: __tuple_impl_309a { _empty: 0 } };
        apply_Lambda_b44f(
            &mut detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_75eb1 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_31_7_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_6443c(
        f: *mut BytecodeOperandsBase_31_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_f406 { __base_: __tuple_impl_75c3 { _empty: 0 } };
        apply_Lambda_3e08(
            &mut detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_5035f { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_47233(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_31_Lambda,
    ) {
        let filtered_ops = tuple_f406 { __base_: __tuple_impl_75c3 { _empty: 0 } };
        apply_Lambda_a725(
            &mut detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_7ccca { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_30_7_1_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_96124(
        f: *mut BytecodeOperandsBase_30_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_0b2f { __base_: __tuple_impl_8396 { _empty: 0 } };
        apply_Lambda_b2a4(
            &mut detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_12f2b { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_e152c(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_30_Lambda,
    ) {
        let filtered_ops = tuple_0b2f { __base_: __tuple_impl_8396 { _empty: 0 } };
        apply_Lambda_8d54(
            &mut detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_c6a24 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_29_7_1_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_5ab59(
        f: *mut BytecodeOperandsBase_29_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_a6ac { __base_: __tuple_impl_54c5 { _empty: 0 } };
        apply_Lambda_bfb5(
            &mut detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_ecb30 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_3a58f(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_29_Lambda,
    ) {
        let filtered_ops = tuple_a6ac { __base_: __tuple_impl_54c5 { _empty: 0 } };
        apply_Lambda_8cd0(
            &mut detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_8cb99 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_39_5_6_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_cd409(
        f: *mut BytecodeOperandsBase_39_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_d4ed { __base_: __tuple_impl_7ccd { _empty: 0 } };
        apply_Lambda_6306(
            &mut detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_a37dc { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_4ab86(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_39_Lambda,
    ) {
        let filtered_ops = tuple_d4ed { __base_: __tuple_impl_7ccd { _empty: 0 } };
        apply_Lambda_83d0(
            &mut detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_fb118 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_40_5 {
    #[inline]
    pub unsafe fn ForEachOperand_Lambda(f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_40_Lambda) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_af647 { __base_: __tuple_impl_52f5 { _empty: 0 } };
        apply_Lambda_9927(&mut BytecodeOperandsBase_40_5_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_41_5_6_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_40226(
        f: *mut BytecodeOperandsBase_41_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_ee69 { __base_: __tuple_impl_438a { _empty: 0 } };
        apply_Lambda_df6a(
            &mut detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_3fdd6 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_e174b(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_41_Lambda,
    ) {
        let filtered_ops = tuple_ee69 { __base_: __tuple_impl_438a { _empty: 0 } };
        apply_Lambda_5116(
            &mut detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_6fcdf { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_42_5 {
    #[inline]
    pub unsafe fn ForEachOperand_Lambda(f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_42_Lambda) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_ca893 { __base_: __tuple_impl_7955 { _empty: 0 } };
        apply_Lambda_6032(&mut BytecodeOperandsBase_42_5_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_17_5_6_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_11b72(
        f: *mut BytecodeOperandsBase_17_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_efd7 { __base_: __tuple_impl_27b2 { _empty: 0 } };
        apply_Lambda_6f27(
            &mut detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_ec200 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_49d87(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_17_Lambda,
    ) {
        let filtered_ops = tuple_efd7 { __base_: __tuple_impl_27b2 { _empty: 0 } };
        apply_Lambda_4313(
            &mut detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_6d504 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_37_5 {
    #[inline]
    pub unsafe fn ForEachOperand_Lambda(f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_37_Lambda) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_6f992 { __base_: __tuple_impl_08fc { _empty: 0 } };
        apply_Lambda_829d(&mut BytecodeOperandsBase_37_5_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_12_7 {
    #[inline]
    pub unsafe fn ForEachOperand_Lambda(f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_12_Lambda) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_3f62c { __base_: __tuple_impl_8a71 { _empty: 0 } };
        apply_Lambda_59e6(&mut BytecodeOperandsBase_12_7_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_2_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_12455(
        f: *mut BytecodeOperandsBase_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_d4f72 { __base_: __tuple_impl_795b { _empty: 0 } };
        apply_Lambda_40ea(
            &mut detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_5e204 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_4643e(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_2_Lambda,
    ) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_d4f72 { __base_: __tuple_impl_795b { _empty: 0 } };
        apply_Lambda_589c(
            &mut detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_e6a9e { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_11_7_8 {
    #[inline]
    pub unsafe fn ForEachOperand_Lambda(f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_11_Lambda) {
        let filtered_ops = tuple_fdaf { __base_: __tuple_impl_10f4 { _empty: 0 } };
        apply_Lambda_403e(&mut BytecodeOperandsBase_11_7_8_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_4_7 {
    #[inline]
    pub unsafe fn ForEachOperand_Lambda(f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_4_Lambda) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_ea02f { __base_: __tuple_impl_bdc1 { _empty: 0 } };
        apply_Lambda_1a9e(&mut BytecodeOperandsBase_4_7_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_6_7 {
    #[inline]
    pub unsafe fn ForEachOperand_Lambda(f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_6_Lambda) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_628f8 { __base_: __tuple_impl_cf94 { _empty: 0 } };
        apply_Lambda_17bb(&mut BytecodeOperandsBase_6_7_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_35_5 {
    #[inline]
    pub unsafe fn ForEachOperand_Lambda(f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_35_Lambda) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_00b4e { __base_: __tuple_impl_f03d { _empty: 0 } };
        apply_Lambda_c79f(&mut BytecodeOperandsBase_35_5_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_7_7_1 {
    #[inline]
    pub unsafe fn ForEachOperand_Lambda(f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_7_Lambda) {
        let filtered_ops = tuple_49dd { __base_: __tuple_impl_ee85 { _empty: 0 } };
        apply_Lambda_c335(&mut BytecodeOperandsBase_7_7_1_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_54_5_5_10_6_4_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_082c6(
        f: *mut BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_c3a7 { __base_: __tuple_impl_d967 { _empty: 0 } };
        apply_Lambda_e032(
            &mut detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_05d5c { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_a176d(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_54_Lambda,
    ) {
        let filtered_ops = tuple_c3a7 { __base_: __tuple_impl_d967 { _empty: 0 } };
        apply_Lambda_3ce6(
            &mut detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_e15f2 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_56_5_5_3_6_4_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_15822(
        f: *mut BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_6df8 { __base_: __tuple_impl_dfce { _empty: 0 } };
        apply_Lambda_6fc3(
            &mut detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_babbb { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_17028(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_56_Lambda,
    ) {
        let filtered_ops = tuple_6df8 { __base_: __tuple_impl_dfce { _empty: 0 } };
        apply_Lambda_1a15(
            &mut detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5c59f { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_55_5_5_3_2_6_4_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_d28c2(
        f: *mut BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_1b0e { __base_: __tuple_impl_151b { _empty: 0 } };
        apply_Lambda_db11(
            &mut detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_88e69 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_da94c(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_55_Lambda,
    ) {
        let filtered_ops = tuple_1b0e { __base_: __tuple_impl_151b { _empty: 0 } };
        apply_Lambda_a142(
            &mut detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_89bad { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_57_5_5_3_3_6_4_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_703a8(
        f: *mut BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_eecd { __base_: __tuple_impl_c75c { _empty: 0 } };
        apply_Lambda_7d2d(
            &mut detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_83b9f { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_893ad(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_57_Lambda,
    ) {
        let filtered_ops = tuple_eecd { __base_: __tuple_impl_c75c { _empty: 0 } };
        apply_Lambda_c805(
            &mut detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5df26 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_58_5_5_3_10_6_4_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_27443(
        f: *mut BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_8173 { __base_: __tuple_impl_bc2e { _empty: 0 } };
        apply_Lambda_1317(
            &mut detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_aa955 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_357ca(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_58_Lambda,
    ) {
        let filtered_ops = tuple_8173 { __base_: __tuple_impl_bc2e { _empty: 0 } };
        apply_Lambda_0b99(
            &mut detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_6b79e { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_c851e(
        f: *mut BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_a53f { __base_: __tuple_impl_7230 { _empty: 0 } };
        apply_Lambda_a5b0(
            &mut detail_BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperand_Lambda_Lambda_216_5cacd { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_ccf0f(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda,
    ) {
        let filtered_ops = tuple_a53f { __base_: __tuple_impl_7230 { _empty: 0 } };
        apply_Lambda_d2f4(
            &mut detail_BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperand_Lambda_Lambda_216_1f9f8 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1 {
    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_99a16(
        f: *mut BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_8601 { __base_: __tuple_impl_1cb3 { _empty: 0 } };
        apply_Lambda_8d27(
            &mut detail_BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperand_Lambda_Lambda_216_b333c { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_bd361(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda,
    ) {
        let filtered_ops = tuple_8601 { __base_: __tuple_impl_1cb3 { _empty: 0 } };
        apply_Lambda_05c5(
            &mut detail_BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperand_Lambda_Lambda_216_ab28d { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_3_7_5 {
    #[inline]
    pub unsafe fn ForEachOperand_Lambda(f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_3_Lambda) {
        let filtered_ops = tuple_ee9b { __base_: __tuple_impl_e939 { _empty: 0 } };
        apply_Lambda_3fb1(&mut BytecodeOperandsBase_3_7_5_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_5_7 {
    #[inline]
    pub unsafe fn ForEachOperand_Lambda(f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_5_Lambda) {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_5aad7 { __base_: __tuple_impl_c715 { _empty: 0 } };
        apply_Lambda_fe77(&mut BytecodeOperandsBase_5_7_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_5_7_ForEachOperand_Lambda_Lambda {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_5_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_5035f {
    pub f: *mut BytecodeOperandsBase_31_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_a37dc {
    pub f: *mut BytecodeOperandsBase_39_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_6db11 {
    pub f: *mut BytecodeOperandsBase_48_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_f809c {
    pub f: *mut BytecodeOperandsBase_26_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_7935a {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_45_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_aa955 {
    pub f: *mut BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_e4d96 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_28_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_12_7_ForEachOperand_Lambda_Lambda {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_12_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_37_5_ForEachOperand_Lambda_Lambda {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_37_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_fd134 {
    pub f: *mut BytecodeOperandsBase_22_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_36_0_ForEachOperand_Lambda_Lambda {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_36_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_34419 {
    pub f: *mut BytecodeOperandsBase_49_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_16cb4 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_19_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_386c1 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_27_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_2b98f {
    pub f: *mut BytecodeOperandsBase_28_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_83b9f {
    pub f: *mut BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_c09bc {
    pub f: *mut BytecodeOperandsBase_32_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_27a16 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_18_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_5e21c {
    pub f: *mut BytecodeOperandsBase_19_9_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_e15f2 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_54_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_6_7_ForEachOperand_Lambda_Lambda {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_6_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_0196c {
    pub f: *mut BytecodeOperandsBase_34_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_05d5c {
    pub f: *mut BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_56914 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_25_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_20992 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_22_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_40_5_ForEachOperand_Lambda_Lambda {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_40_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_a0529 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_47_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_49620 {
    pub f: *mut BytecodeOperandsBase_46_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_11_7_8_ForEachOperand_Lambda_Lambda {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_11_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_3fdd6 {
    pub f: *mut BytecodeOperandsBase_41_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_e3eb6 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_50_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_35_5_ForEachOperand_Lambda_Lambda {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_35_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_24_3_3_3_4_ForEachOperand_Lambda_Lambda_216_0ec18 {
    pub f: *mut BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_15_5_ForEachOperand_Lambda_Lambda {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_15_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_f7692 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_23_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_610a0 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_43_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_88e69 {
    pub f: *mut BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_45295 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_38_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_98058 {
    pub f: *mut BytecodeOperandsBase_23_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_3_7_5_ForEachOperand_Lambda_Lambda {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_3_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_bf769 {
    pub f: *mut BytecodeOperandsBase_18_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_babbb {
    pub f: *mut BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5c59f {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_56_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_42_5_ForEachOperand_Lambda_Lambda {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_42_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_24_3_3_3_4_ForEachOperand_Lambda_Lambda_216_16c84 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_24_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_7ccca {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_31_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_1c73a {
    pub f: *mut BytecodeOperandsBase_47_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_660d0 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_48_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_858d2 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_21_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_c39d2 {
    pub f: *mut BytecodeOperandsBase_25_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_cf0cb {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_34_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_c6a24 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_30_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_8cb99 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_29_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_4_7_ForEachOperand_Lambda_Lambda {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_4_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_fb118 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_39_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_053c2 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_53_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_61e28 {
    pub f: *mut BytecodeOperandsBase_43_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5df26 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_57_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_6b79e {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_58_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_12f2b {
    pub f: *mut BytecodeOperandsBase_30_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_6fcdf {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_41_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperand_Lambda_Lambda_216_5cacd {
    pub f: *mut BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_a03fd {
    pub f: *mut BytecodeOperandsBase_16_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_6af83 {
    pub f: *mut BytecodeOperandsBase_50_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_a7d04 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_52_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperand_Lambda_Lambda_216_1f9f8 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_08fe5 {
    pub f: *mut BytecodeOperandsBase_20_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_ec200 {
    pub f: *mut BytecodeOperandsBase_17_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_a204d {
    pub f: *mut BytecodeOperandsBase_38_4_10_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_89bad {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_55_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_6b009 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_26_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_75eb1 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_16_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_afe65 {
    pub f: *mut BytecodeOperandsBase_27_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_bc159 {
    pub f: *mut BytecodeOperandsBase_21_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_8_7_7_ForEachOperand_Lambda_Lambda {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_8_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_cf77f {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_20_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_069bb {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_51_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_9_7_5_ForEachOperand_Lambda_Lambda {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_9_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_b982a {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_33_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_77ccb {
    pub f: *mut BytecodeOperandsBase_51_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_5e204 {
    pub f: *mut BytecodeOperandsBase_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_10b39 {
    pub f: *mut BytecodeOperandsBase_33_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_7_7_1_ForEachOperand_Lambda_Lambda {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_7_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_40272 {
    pub f: *mut BytecodeOperandsBase_53_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_633a0 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_44_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_06d27 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperand_Lambda_Lambda_216_ab28d {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_e6a9e {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_2_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_04163 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_46_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_8b7bc {
    pub f: *mut BytecodeOperandsBase_45_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_d2c4c {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_49_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_ecb30 {
    pub f: *mut BytecodeOperandsBase_29_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_c2b5a {
    pub f: *mut BytecodeOperandsBase_52_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperand_Lambda_Lambda_216_b333c {
    pub f: *mut BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_ce3b0 {
    pub f: *mut BytecodeOperandsBase_44_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_6d504 {
    pub f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_17_Lambda,
}

impl detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_1c73a {
    #[inline]
    pub unsafe fn call_83ac(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3e3bb,
        ops_2: __Cr_integral_constant_Operand_1_67e68,
    ) {
        BytecodeOperandsBase_47_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_a0529 {
    #[inline]
    pub unsafe fn call_5684(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3e3bb,
        ops_2: __Cr_integral_constant_Operand_1_67e68,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_47_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_47_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_15_5_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_23b62) {
        RegExpBytecodeDisassembleSingle_Lambda_call_15_Lambda::call_0((*this).f);
    }
}

impl BytecodeOperandsBase_9_7_5_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_e7d1(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_a71af,
        ops_2: __Cr_integral_constant_Operand_1_5ee1c,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_9_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_9_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_8b7bc {
    #[inline]
    pub unsafe fn call_abbf(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e618b,
        ops_2: __Cr_integral_constant_Operand_1_f44d1,
        ops_3: __Cr_integral_constant_Operand_2_3c1fb,
    ) {
        BytecodeOperandsBase_45_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_7935a {
    #[inline]
    pub unsafe fn call_47d4(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e618b,
        ops_2: __Cr_integral_constant_Operand_1_f44d1,
        ops_3: __Cr_integral_constant_Operand_2_3c1fb,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_45_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_45_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_45_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_49620 {
    #[inline]
    pub unsafe fn call_5e51(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e142f,
        ops_2: __Cr_integral_constant_Operand_1_6c66f,
        ops_3: __Cr_integral_constant_Operand_2_a857b,
    ) {
        BytecodeOperandsBase_46_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_04163 {
    #[inline]
    pub unsafe fn call_ca57(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e142f,
        ops_2: __Cr_integral_constant_Operand_1_6c66f,
        ops_3: __Cr_integral_constant_Operand_2_a857b,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_46_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_46_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_46_Lambda::call_2((*this).f);
    }
}

impl BytecodeOperandsBase_36_0_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_4b42c) {
        RegExpBytecodeDisassembleSingle_Lambda_call_36_Lambda::call_0((*this).f);
    }
}

impl detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_61e28 {
    #[inline]
    pub unsafe fn call_500f(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_87995,
        ops_2: __Cr_integral_constant_Operand_1_3d933,
    ) {
        BytecodeOperandsBase_43_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_610a0 {
    #[inline]
    pub unsafe fn call_aa7b(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_87995,
        ops_2: __Cr_integral_constant_Operand_1_3d933,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_43_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_43_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_c09bc {
    #[inline]
    pub unsafe fn call_113e(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_56ad1,
        ops_2: __Cr_integral_constant_Operand_1_77354,
    ) {
        BytecodeOperandsBase_32_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_06d27 {
    #[inline]
    pub unsafe fn call_887d(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_56ad1,
        ops_2: __Cr_integral_constant_Operand_1_77354,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_32_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_32_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_a204d {
    #[inline]
    pub unsafe fn call_005f(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6adcc,
        ops_2: __Cr_integral_constant_Operand_1_f4ee0,
    ) {
        BytecodeOperandsBase_38_4_10_ForEachOperandOfType_4_Lambda_ref_Lambda::call_0((*this).f);
    }
}

impl detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_45295 {
    #[inline]
    pub unsafe fn call_9f1b(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6adcc,
        ops_2: __Cr_integral_constant_Operand_1_f4ee0,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_38_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_38_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_08fe5 {
    #[inline]
    pub unsafe fn call_b357(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_25fe5,
        ops_2: __Cr_integral_constant_Operand_1_2cf43,
    ) {
        BytecodeOperandsBase_20_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_cf77f {
    #[inline]
    pub unsafe fn call_df66(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_25fe5,
        ops_2: __Cr_integral_constant_Operand_1_2cf43,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_20_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_20_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_fd134 {
    #[inline]
    pub unsafe fn call_49f9(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_62aba,
        ops_2: __Cr_integral_constant_Operand_1_75611,
        ops_3: __Cr_integral_constant_Operand_2_0dd4e,
    ) {
        BytecodeOperandsBase_22_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_20992 {
    #[inline]
    pub unsafe fn call_0d72(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_62aba,
        ops_2: __Cr_integral_constant_Operand_1_75611,
        ops_3: __Cr_integral_constant_Operand_2_0dd4e,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_22_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_22_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_22_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_2b98f {
    #[inline]
    pub unsafe fn call_eef6(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_93b07,
        ops_2: __Cr_integral_constant_Operand_1_84dd7,
    ) {
        BytecodeOperandsBase_28_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_e4d96 {
    #[inline]
    pub unsafe fn call_079c(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_93b07,
        ops_2: __Cr_integral_constant_Operand_1_84dd7,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_28_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_28_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_c39d2 {
    #[inline]
    pub unsafe fn call_2b47(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_073ae,
        ops_2: __Cr_integral_constant_Operand_1_1d35c,
        ops_3: __Cr_integral_constant_Operand_2_ba331,
    ) {
        BytecodeOperandsBase_25_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_56914 {
    #[inline]
    pub unsafe fn call_5492(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_073ae,
        ops_2: __Cr_integral_constant_Operand_1_1d35c,
        ops_3: __Cr_integral_constant_Operand_2_ba331,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_25_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_25_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_25_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_afe65 {
    #[inline]
    pub unsafe fn call_9cfd(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_48856,
        ops_2: __Cr_integral_constant_Operand_1_479cc,
    ) {
        BytecodeOperandsBase_27_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_386c1 {
    #[inline]
    pub unsafe fn call_5da6(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_48856,
        ops_2: __Cr_integral_constant_Operand_1_479cc,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_27_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_27_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_f809c {
    #[inline]
    pub unsafe fn call_6f40(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3f4e1,
        ops_2: __Cr_integral_constant_Operand_1_96421,
        ops_3: __Cr_integral_constant_Operand_2_4daa1,
    ) {
        BytecodeOperandsBase_26_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_6b009 {
    #[inline]
    pub unsafe fn call_887d(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3f4e1,
        ops_2: __Cr_integral_constant_Operand_1_96421,
        ops_3: __Cr_integral_constant_Operand_2_4daa1,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_26_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_26_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_26_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_0196c {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_5fb1a) {
        BytecodeOperandsBase_34_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_0((*this).f);
    }
}

impl detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_cf0cb {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_5fb1a) {
        RegExpBytecodeDisassembleSingle_Lambda_call_34_Lambda::call_0((*this).f);
    }
}

impl detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_ce3b0 {
    #[inline]
    pub unsafe fn call_7325(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_f111e,
        ops_2: __Cr_integral_constant_Operand_1_ec36b,
    ) {
        BytecodeOperandsBase_44_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_633a0 {
    #[inline]
    pub unsafe fn call_b7d0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_f111e,
        ops_2: __Cr_integral_constant_Operand_1_ec36b,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_44_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_44_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_10b39 {
    #[inline]
    pub unsafe fn call_6adf(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3236e,
        ops_2: __Cr_integral_constant_Operand_1_034f9,
    ) {
        BytecodeOperandsBase_33_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_b982a {
    #[inline]
    pub unsafe fn call_88cb(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3236e,
        ops_2: __Cr_integral_constant_Operand_1_034f9,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_33_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_33_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_6db11 {
    #[inline]
    pub unsafe fn call_964c(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e8e77,
        ops_2: __Cr_integral_constant_Operand_1_a8ae3,
    ) {
        BytecodeOperandsBase_48_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_660d0 {
    #[inline]
    pub unsafe fn call_6a1d(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e8e77,
        ops_2: __Cr_integral_constant_Operand_1_a8ae3,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_48_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_48_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_77ccb {
    #[inline]
    pub unsafe fn call_bc4a(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_d4803,
        ops_2: __Cr_integral_constant_Operand_1_2595e,
    ) {
        BytecodeOperandsBase_51_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_069bb {
    #[inline]
    pub unsafe fn call_b151(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_d4803,
        ops_2: __Cr_integral_constant_Operand_1_2595e,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_51_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_51_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_34419 {
    #[inline]
    pub unsafe fn call_2b97(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_4a1bf,
        ops_2: __Cr_integral_constant_Operand_1_2831b,
    ) {
        BytecodeOperandsBase_49_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_d2c4c {
    #[inline]
    pub unsafe fn call_2c80(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_4a1bf,
        ops_2: __Cr_integral_constant_Operand_1_2831b,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_49_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_49_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_c2b5a {
    #[inline]
    pub unsafe fn call_3ff7(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_f49ce,
        ops_2: __Cr_integral_constant_Operand_1_418fa,
    ) {
        BytecodeOperandsBase_52_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_a7d04 {
    #[inline]
    pub unsafe fn call_f699(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_f49ce,
        ops_2: __Cr_integral_constant_Operand_1_418fa,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_52_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_52_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_6af83 {
    #[inline]
    pub unsafe fn call_46bc(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_8dd96,
        ops_2: __Cr_integral_constant_Operand_1_69609,
    ) {
        BytecodeOperandsBase_50_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_e3eb6 {
    #[inline]
    pub unsafe fn call_8acb(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_8dd96,
        ops_2: __Cr_integral_constant_Operand_1_69609,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_50_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_50_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_40272 {
    #[inline]
    pub unsafe fn call_e55a(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_bfeeb,
        ops_2: __Cr_integral_constant_Operand_1_94f19,
    ) {
        BytecodeOperandsBase_53_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_053c2 {
    #[inline]
    pub unsafe fn call_5837(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_bfeeb,
        ops_2: __Cr_integral_constant_Operand_1_94f19,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_53_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_53_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_bc159 {
    #[inline]
    pub unsafe fn call_d93c(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_419ab,
        ops_2: __Cr_integral_constant_Operand_1_4050f,
    ) {
        BytecodeOperandsBase_21_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_858d2 {
    #[inline]
    pub unsafe fn call_1d77(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_419ab,
        ops_2: __Cr_integral_constant_Operand_1_4050f,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_21_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_21_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_98058 {
    #[inline]
    pub unsafe fn call_50e3(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e04f6,
        ops_2: __Cr_integral_constant_Operand_1_e2104,
        ops_3: __Cr_integral_constant_Operand_2_626f3,
    ) {
        BytecodeOperandsBase_23_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_f7692 {
    #[inline]
    pub unsafe fn call_275e(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e04f6,
        ops_2: __Cr_integral_constant_Operand_1_e2104,
        ops_3: __Cr_integral_constant_Operand_2_626f3,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_23_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_23_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_23_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_24_3_3_3_4_ForEachOperand_Lambda_Lambda_216_0ec18 {
    #[inline]
    pub unsafe fn call_9d81(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_5054b,
        ops_2: __Cr_integral_constant_Operand_1_78841,
        ops_3: __Cr_integral_constant_Operand_2_003ec,
        ops_4: __Cr_integral_constant_Operand_3_1877b,
    ) {
        BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_3((*this).f);
    }
}

impl detail_BytecodeOperandsBase_24_3_3_3_4_ForEachOperand_Lambda_Lambda_216_16c84 {
    #[inline]
    pub unsafe fn call_7069(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_5054b,
        ops_2: __Cr_integral_constant_Operand_1_78841,
        ops_3: __Cr_integral_constant_Operand_2_003ec,
        ops_4: __Cr_integral_constant_Operand_3_1877b,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_24_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_24_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_24_Lambda::call_2((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_24_Lambda::call_3((*this).f);
    }
}

impl detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_bf769 {
    #[inline]
    pub unsafe fn call_ca46(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_7ad3d,
        ops_2: __Cr_integral_constant_Operand_1_d7452,
    ) {
        BytecodeOperandsBase_18_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_27a16 {
    #[inline]
    pub unsafe fn call_8291(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_7ad3d,
        ops_2: __Cr_integral_constant_Operand_1_d7452,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_18_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_18_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_5e21c {
    #[inline]
    pub unsafe fn call_c691(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_7dfd6,
        ops_2: __Cr_integral_constant_Operand_1_48df3,
    ) {
        BytecodeOperandsBase_19_9_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_16cb4 {
    #[inline]
    pub unsafe fn call_e0a6(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_7dfd6,
        ops_2: __Cr_integral_constant_Operand_1_48df3,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_19_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_19_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_8_7_7_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_a265(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_57e32,
        ops_2: __Cr_integral_constant_Operand_1_ed09c,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_8_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_8_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_a03fd {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_9ed80) {
        BytecodeOperandsBase_16_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_0((*this).f);
    }
}

impl detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_75eb1 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_9ed80) {
        RegExpBytecodeDisassembleSingle_Lambda_call_16_Lambda::call_0((*this).f);
    }
}

impl detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_5035f {
    #[inline]
    pub unsafe fn call_670b(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6da46,
        ops_2: __Cr_integral_constant_Operand_1_cbb11,
    ) {
        BytecodeOperandsBase_31_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_7ccca {
    #[inline]
    pub unsafe fn call_3256(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6da46,
        ops_2: __Cr_integral_constant_Operand_1_cbb11,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_31_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_31_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_12f2b {
    #[inline]
    pub unsafe fn call_c22e(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_82928,
        ops_2: __Cr_integral_constant_Operand_1_c6201,
        ops_3: __Cr_integral_constant_Operand_2_3408f,
    ) {
        BytecodeOperandsBase_30_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_c6a24 {
    #[inline]
    pub unsafe fn call_2dfc(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_82928,
        ops_2: __Cr_integral_constant_Operand_1_c6201,
        ops_3: __Cr_integral_constant_Operand_2_3408f,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_30_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_30_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_30_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_ecb30 {
    #[inline]
    pub unsafe fn call_2c7f(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e2c40,
        ops_2: __Cr_integral_constant_Operand_1_9a2f8,
        ops_3: __Cr_integral_constant_Operand_2_b90f2,
    ) {
        BytecodeOperandsBase_29_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_8cb99 {
    #[inline]
    pub unsafe fn call_cd7f(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e2c40,
        ops_2: __Cr_integral_constant_Operand_1_9a2f8,
        ops_3: __Cr_integral_constant_Operand_2_b90f2,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_29_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_29_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_29_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_a37dc {
    #[inline]
    pub unsafe fn call_a64c(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_4c48d,
        ops_2: __Cr_integral_constant_Operand_1_758e2,
        ops_3: __Cr_integral_constant_Operand_2_7f1db,
    ) {
        BytecodeOperandsBase_39_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_fb118 {
    #[inline]
    pub unsafe fn call_1dff(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_4c48d,
        ops_2: __Cr_integral_constant_Operand_1_758e2,
        ops_3: __Cr_integral_constant_Operand_2_7f1db,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_39_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_39_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_39_Lambda::call_2((*this).f);
    }
}

impl BytecodeOperandsBase_40_5_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_1a8fb) {
        RegExpBytecodeDisassembleSingle_Lambda_call_40_Lambda::call_0((*this).f);
    }
}

impl detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_3fdd6 {
    #[inline]
    pub unsafe fn call_320a(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_fa2a4,
        ops_2: __Cr_integral_constant_Operand_1_ad654,
        ops_3: __Cr_integral_constant_Operand_2_84f80,
    ) {
        BytecodeOperandsBase_41_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_6fcdf {
    #[inline]
    pub unsafe fn call_a738(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_fa2a4,
        ops_2: __Cr_integral_constant_Operand_1_ad654,
        ops_3: __Cr_integral_constant_Operand_2_84f80,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_41_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_41_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_41_Lambda::call_2((*this).f);
    }
}

impl BytecodeOperandsBase_42_5_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_3fc58) {
        RegExpBytecodeDisassembleSingle_Lambda_call_42_Lambda::call_0((*this).f);
    }
}

impl detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_ec200 {
    #[inline]
    pub unsafe fn call_83a8(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_ea09a,
        ops_2: __Cr_integral_constant_Operand_1_86524,
        ops_3: __Cr_integral_constant_Operand_2_34f1c,
    ) {
        BytecodeOperandsBase_17_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_2((*this).f);
    }
}

impl detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_6d504 {
    #[inline]
    pub unsafe fn call_db79(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_ea09a,
        ops_2: __Cr_integral_constant_Operand_1_86524,
        ops_3: __Cr_integral_constant_Operand_2_34f1c,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_17_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_17_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_17_Lambda::call_2((*this).f);
    }
}

impl BytecodeOperandsBase_37_5_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_cb9df) {
        RegExpBytecodeDisassembleSingle_Lambda_call_37_Lambda::call_0((*this).f);
    }
}

impl BytecodeOperandsBase_12_7_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_d2d18) {
        RegExpBytecodeDisassembleSingle_Lambda_call_12_Lambda::call_0((*this).f);
    }
}

impl detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_5e204 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_01704) {
        BytecodeOperandsBase_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_0((*this).f);
    }
}

impl detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_e6a9e {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_01704) {
        RegExpBytecodeDisassembleSingle_Lambda_call_2_Lambda::call_0((*this).f);
    }
}

impl BytecodeOperandsBase_11_7_8_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0ea8(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6ba44,
        ops_2: __Cr_integral_constant_Operand_1_b94e0,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_11_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_11_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_4_7_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_0fd61) {
        RegExpBytecodeDisassembleSingle_Lambda_call_4_Lambda::call_0((*this).f);
    }
}

impl BytecodeOperandsBase_6_7_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_c009e) {
        RegExpBytecodeDisassembleSingle_Lambda_call_6_Lambda::call_0((*this).f);
    }
}

impl BytecodeOperandsBase_35_5_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_6db59) {
        RegExpBytecodeDisassembleSingle_Lambda_call_35_Lambda::call_0((*this).f);
    }
}

impl BytecodeOperandsBase_7_7_1_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_3466(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3a810,
        ops_2: __Cr_integral_constant_Operand_1_c9cef,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_7_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_7_Lambda::call_1((*this).f);
    }
}

impl detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_05d5c {
    #[inline]
    pub unsafe fn call_5e0d(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3edd5,
        ops_2: __Cr_integral_constant_Operand_1_4f3ee,
        ops_3: __Cr_integral_constant_Operand_2_a88ca,
        ops_4: __Cr_integral_constant_Operand_3_b9fde,
        ops_5: __Cr_integral_constant_Operand_4_87536,
        ops_6: __Cr_integral_constant_Operand_5_7f29e,
    ) {
        BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_4((*this).f);
        BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_5((*this).f);
    }
}

impl detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_e15f2 {
    #[inline]
    pub unsafe fn call_2440(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3edd5,
        ops_2: __Cr_integral_constant_Operand_1_4f3ee,
        ops_3: __Cr_integral_constant_Operand_2_a88ca,
        ops_4: __Cr_integral_constant_Operand_3_b9fde,
        ops_5: __Cr_integral_constant_Operand_4_87536,
        ops_6: __Cr_integral_constant_Operand_5_7f29e,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_54_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_54_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_54_Lambda::call_2((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_54_Lambda::call_3((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_54_Lambda::call_4((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_54_Lambda::call_5((*this).f);
    }
}

impl detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_babbb {
    #[inline]
    pub unsafe fn call_cc6c(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_2b53e,
        ops_2: __Cr_integral_constant_Operand_1_60e12,
        ops_3: __Cr_integral_constant_Operand_2_414b4,
        ops_4: __Cr_integral_constant_Operand_3_5046a,
        ops_5: __Cr_integral_constant_Operand_4_4e736,
        ops_6: __Cr_integral_constant_Operand_5_c4008,
    ) {
        BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_4((*this).f);
        BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_5((*this).f);
    }
}

impl detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5c59f {
    #[inline]
    pub unsafe fn call_cb5d(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_2b53e,
        ops_2: __Cr_integral_constant_Operand_1_60e12,
        ops_3: __Cr_integral_constant_Operand_2_414b4,
        ops_4: __Cr_integral_constant_Operand_3_5046a,
        ops_5: __Cr_integral_constant_Operand_4_4e736,
        ops_6: __Cr_integral_constant_Operand_5_c4008,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_56_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_56_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_56_Lambda::call_2((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_56_Lambda::call_3((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_56_Lambda::call_4((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_56_Lambda::call_5((*this).f);
    }
}

impl detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_88e69 {
    #[inline]
    pub unsafe fn call_2dd4(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_82ada,
        ops_2: __Cr_integral_constant_Operand_1_35e36,
        ops_3: __Cr_integral_constant_Operand_2_faca5,
        ops_4: __Cr_integral_constant_Operand_3_f2816,
        ops_5: __Cr_integral_constant_Operand_4_f6283,
        ops_6: __Cr_integral_constant_Operand_5_35f80,
        ops_7: __Cr_integral_constant_Operand_6_90c0a,
    ) {
        BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_5((*this).f);
        BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_6((*this).f);
    }
}

impl detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_89bad {
    #[inline]
    pub unsafe fn call_c746(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_82ada,
        ops_2: __Cr_integral_constant_Operand_1_35e36,
        ops_3: __Cr_integral_constant_Operand_2_faca5,
        ops_4: __Cr_integral_constant_Operand_3_f2816,
        ops_5: __Cr_integral_constant_Operand_4_f6283,
        ops_6: __Cr_integral_constant_Operand_5_35f80,
        ops_7: __Cr_integral_constant_Operand_6_90c0a,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_55_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_55_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_55_Lambda::call_2((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_55_Lambda::call_3((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_55_Lambda::call_4((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_55_Lambda::call_5((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_55_Lambda::call_6((*this).f);
    }
}

impl detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_83b9f {
    #[inline]
    pub unsafe fn call_6b33(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3b4b2,
        ops_2: __Cr_integral_constant_Operand_1_b82ee,
        ops_3: __Cr_integral_constant_Operand_2_77ae8,
        ops_4: __Cr_integral_constant_Operand_3_975d4,
        ops_5: __Cr_integral_constant_Operand_4_27986,
        ops_6: __Cr_integral_constant_Operand_5_aad88,
        ops_7: __Cr_integral_constant_Operand_6_e2148,
    ) {
        BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_5((*this).f);
        BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_6((*this).f);
    }
}

impl detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5df26 {
    #[inline]
    pub unsafe fn call_e268(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3b4b2,
        ops_2: __Cr_integral_constant_Operand_1_b82ee,
        ops_3: __Cr_integral_constant_Operand_2_77ae8,
        ops_4: __Cr_integral_constant_Operand_3_975d4,
        ops_5: __Cr_integral_constant_Operand_4_27986,
        ops_6: __Cr_integral_constant_Operand_5_aad88,
        ops_7: __Cr_integral_constant_Operand_6_e2148,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_57_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_57_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_57_Lambda::call_2((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_57_Lambda::call_3((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_57_Lambda::call_4((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_57_Lambda::call_5((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_57_Lambda::call_6((*this).f);
    }
}

impl detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_aa955 {
    #[inline]
    pub unsafe fn call_78a8(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_2cdf1,
        ops_2: __Cr_integral_constant_Operand_1_bc771,
        ops_3: __Cr_integral_constant_Operand_2_f5827,
        ops_4: __Cr_integral_constant_Operand_3_91644,
        ops_5: __Cr_integral_constant_Operand_4_f0553,
        ops_6: __Cr_integral_constant_Operand_5_45252,
        ops_7: __Cr_integral_constant_Operand_6_3e766,
    ) {
        BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_5((*this).f);
        BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_6((*this).f);
    }
}

impl detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_6b79e {
    #[inline]
    pub unsafe fn call_35ab(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_2cdf1,
        ops_2: __Cr_integral_constant_Operand_1_bc771,
        ops_3: __Cr_integral_constant_Operand_2_f5827,
        ops_4: __Cr_integral_constant_Operand_3_91644,
        ops_5: __Cr_integral_constant_Operand_4_f0553,
        ops_6: __Cr_integral_constant_Operand_5_45252,
        ops_7: __Cr_integral_constant_Operand_6_3e766,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_58_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_58_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_58_Lambda::call_2((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_58_Lambda::call_3((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_58_Lambda::call_4((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_58_Lambda::call_5((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_58_Lambda::call_6((*this).f);
    }
}

impl detail_BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperand_Lambda_Lambda_216_5cacd {
    #[inline]
    pub unsafe fn call_9cd9(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_b7636,
        ops_2: __Cr_integral_constant_Operand_1_d52c1,
        ops_3: __Cr_integral_constant_Operand_2_05c73,
        ops_4: __Cr_integral_constant_Operand_3_c2ec6,
        ops_5: __Cr_integral_constant_Operand_4_d2893,
        ops_6: __Cr_integral_constant_Operand_5_95683,
        ops_7: __Cr_integral_constant_Operand_6_c5074,
        ops_8: __Cr_integral_constant_Operand_7_89e57,
        ops_9: __Cr_integral_constant_Operand_8_17634,
        ops_10: __Cr_integral_constant_Operand_9_0b1e2,
        ops_11: __Cr_integral_constant_Operand_10_1614e,
        ops_12: __Cr_integral_constant_Operand_11_4a447,
    ) {
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_9((*this).f);
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_10((*this).f);
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_11((*this).f);
    }
}

impl detail_BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperand_Lambda_Lambda_216_1f9f8 {
    #[inline]
    pub unsafe fn call_2e6b(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_b7636,
        ops_2: __Cr_integral_constant_Operand_1_d52c1,
        ops_3: __Cr_integral_constant_Operand_2_05c73,
        ops_4: __Cr_integral_constant_Operand_3_c2ec6,
        ops_5: __Cr_integral_constant_Operand_4_d2893,
        ops_6: __Cr_integral_constant_Operand_5_95683,
        ops_7: __Cr_integral_constant_Operand_6_c5074,
        ops_8: __Cr_integral_constant_Operand_7_89e57,
        ops_9: __Cr_integral_constant_Operand_8_17634,
        ops_10: __Cr_integral_constant_Operand_9_0b1e2,
        ops_11: __Cr_integral_constant_Operand_10_1614e,
        ops_12: __Cr_integral_constant_Operand_11_4a447,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda::call_2((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda::call_3((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda::call_4((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda::call_5((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda::call_6((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda::call_7((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda::call_8((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda::call_9((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda::call_10((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda::call_11((*this).f);
    }
}

impl detail_BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperand_Lambda_Lambda_216_b333c {
    #[inline]
    pub unsafe fn call_a6df(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_30e22,
        ops_2: __Cr_integral_constant_Operand_1_4af44,
        ops_3: __Cr_integral_constant_Operand_2_4557d,
        ops_4: __Cr_integral_constant_Operand_3_77bb1,
        ops_5: __Cr_integral_constant_Operand_4_a7044,
        ops_6: __Cr_integral_constant_Operand_5_cb703,
        ops_7: __Cr_integral_constant_Operand_6_c6997,
        ops_8: __Cr_integral_constant_Operand_7_87eb5,
        ops_9: __Cr_integral_constant_Operand_8_77a1d,
        ops_10: __Cr_integral_constant_Operand_9_39746,
        ops_11: __Cr_integral_constant_Operand_10_bb25b,
        ops_12: __Cr_integral_constant_Operand_11_1a069,
        ops_13: integral_constant_Operand_12,
        ops_14: integral_constant_Operand_13,
        ops_15: integral_constant_Operand_14,
        ops_16: integral_constant_Operand_15,
        ops_17: integral_constant_Operand_16,
        ops_18: integral_constant_Operand_17,
        ops_19: integral_constant_Operand_18,
        ops_20: integral_constant_Operand_19,
    ) {
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda::call_4((*this).f);
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda::call_13((*this).f);
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda::call_16((*this).f);
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda::call_19((*this).f);
    }
}

impl detail_BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperand_Lambda_Lambda_216_ab28d {
    #[inline]
    pub unsafe fn call_a4a6(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_30e22,
        ops_2: __Cr_integral_constant_Operand_1_4af44,
        ops_3: __Cr_integral_constant_Operand_2_4557d,
        ops_4: __Cr_integral_constant_Operand_3_77bb1,
        ops_5: __Cr_integral_constant_Operand_4_a7044,
        ops_6: __Cr_integral_constant_Operand_5_cb703,
        ops_7: __Cr_integral_constant_Operand_6_c6997,
        ops_8: __Cr_integral_constant_Operand_7_87eb5,
        ops_9: __Cr_integral_constant_Operand_8_77a1d,
        ops_10: __Cr_integral_constant_Operand_9_39746,
        ops_11: __Cr_integral_constant_Operand_10_bb25b,
        ops_12: __Cr_integral_constant_Operand_11_1a069,
        ops_13: integral_constant_Operand_12,
        ops_14: integral_constant_Operand_13,
        ops_15: integral_constant_Operand_14,
        ops_16: integral_constant_Operand_15,
        ops_17: integral_constant_Operand_16,
        ops_18: integral_constant_Operand_17,
        ops_19: integral_constant_Operand_18,
        ops_20: integral_constant_Operand_19,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_2((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_3((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_4((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_5((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_6((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_7((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_8((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_9((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_10((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_11((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_12((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_13((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_14((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_15((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_16((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_17((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_18((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda::call_19((*this).f);
    }
}

impl BytecodeOperandsBase_3_7_5_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_36c4(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6dd5a,
        ops_2: __Cr_integral_constant_Operand_1_a291a,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_3_Lambda::call_0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_3_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_5_7_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(this: *const Self, ops: __Cr_integral_constant_Operand_0_47f22) {
        RegExpBytecodeDisassembleSingle_Lambda_call_5_Lambda::call_0((*this).f);
    }
}

impl BytecodeOperandsBase_47_5_4 {
    // Similar to ForEachOperand, but additionally provides the current index as
    // a template argument. The index is a sequential index of operands.
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_47_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_47_5_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_47_5_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_15_5 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_15_i32_Lambda) {
        BytecodeOperandsBase_15_5_ForEachOperandWithIndex_Lambda_Lambda::call_0(
            &BytecodeOperandsBase_15_5_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_9_7_5 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_9_i32_i32_Lambda) {
        BytecodeOperandsBase_9_7_5_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_9_7_5_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_45_2_2_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_45_u32_u32_Label_ptr_Lambda) {
        BytecodeOperandsBase_45_2_2_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2(
            &BytecodeOperandsBase_45_2_2_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_46_2_2_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_46_u32_u32_Label_ptr_Lambda) {
        BytecodeOperandsBase_46_2_2_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2(
            &BytecodeOperandsBase_46_2_2_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_36_0 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_36_i32_Lambda) {
        BytecodeOperandsBase_36_0_ForEachOperandWithIndex_Lambda_Lambda::call_0(
            &BytecodeOperandsBase_36_0_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_43_2_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_43_u32_Label_ptr_Lambda) {
        BytecodeOperandsBase_43_2_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_43_2_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_32_5_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_32_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_32_5_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_32_5_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_38_4_10 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_38_Label_ptr_Handle_ByteArray_Lambda) {
        BytecodeOperandsBase_38_4_10_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_38_4_10_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_20_3_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_20_u32_Label_ptr_Lambda) {
        BytecodeOperandsBase_20_3_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_20_3_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_22_3_2_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_22_u32_u32_Label_ptr_Lambda) {
        BytecodeOperandsBase_22_3_2_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2(
            &BytecodeOperandsBase_22_3_2_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_28_3_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_28_u16_Label_ptr_Lambda) {
        BytecodeOperandsBase_28_3_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_28_3_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_25_3_3_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_25_u16_u16_Label_ptr_Lambda) {
        BytecodeOperandsBase_25_3_3_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2(
            &BytecodeOperandsBase_25_3_3_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_27_3_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_27_u16_Label_ptr_Lambda) {
        BytecodeOperandsBase_27_3_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_27_3_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_26_3_3_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_26_u16_u16_Label_ptr_Lambda) {
        BytecodeOperandsBase_26_3_3_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2(
            &BytecodeOperandsBase_26_3_3_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_34_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_34_Label_ptr_Lambda) {
        BytecodeOperandsBase_34_4_ForEachOperandWithIndex_Lambda_Lambda::call_0(
            &BytecodeOperandsBase_34_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_44_2_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_44_u32_Label_ptr_Lambda) {
        BytecodeOperandsBase_44_2_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_44_2_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_33_5_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_33_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_33_5_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_33_5_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_48_7_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_48_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_48_7_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_48_7_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_51_7_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_51_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_51_7_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_51_7_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_49_7_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_49_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_49_7_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_49_7_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_52_7_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_52_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_52_7_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_52_7_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_50_7_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_50_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_50_7_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_50_7_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_53_7_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_53_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_53_7_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_53_7_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_21_3_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_21_u32_Label_ptr_Lambda) {
        BytecodeOperandsBase_21_3_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_21_3_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_23_3_2_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_23_u32_u32_Label_ptr_Lambda) {
        BytecodeOperandsBase_23_3_2_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2(
            &BytecodeOperandsBase_23_3_2_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_24_3_3_3_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda) {
        BytecodeOperandsBase_24_3_3_3_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2_3(
            &BytecodeOperandsBase_24_3_3_3_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2_3 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_18_5_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_18_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_18_5_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_18_5_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_19_9_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_19_c001_Lambda) {
        BytecodeOperandsBase_19_9_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_19_9_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_8_7_7 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_8_i32_i32_Lambda) {
        BytecodeOperandsBase_8_7_7_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_8_7_7_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_13 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_13_Lambda) {
        BytecodeOperandsBase_13_ForEachOperandWithIndex_Lambda_Lambda::call(
            &BytecodeOperandsBase_13_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_16_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_16_Label_ptr_Lambda) {
        BytecodeOperandsBase_16_4_ForEachOperandWithIndex_Lambda_Lambda::call_0(
            &BytecodeOperandsBase_16_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_31_7_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_31_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_31_7_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_31_7_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_30_7_1_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_30_i32_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_30_7_1_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2(
            &BytecodeOperandsBase_30_7_1_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_29_7_1_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_29_i32_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_29_7_1_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2(
            &BytecodeOperandsBase_29_7_1_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_39_5_6_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_39_i32_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_39_5_6_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2(
            &BytecodeOperandsBase_39_5_6_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_40_5 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_40_i32_Lambda) {
        BytecodeOperandsBase_40_5_ForEachOperandWithIndex_Lambda_Lambda::call_0(
            &BytecodeOperandsBase_40_5_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_41_5_6_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_41_i32_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_41_5_6_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2(
            &BytecodeOperandsBase_41_5_6_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_42_5 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_42_i32_Lambda) {
        BytecodeOperandsBase_42_5_ForEachOperandWithIndex_Lambda_Lambda::call_0(
            &BytecodeOperandsBase_42_5_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_17_5_6_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_17_i32_i32_Label_ptr_Lambda) {
        BytecodeOperandsBase_17_5_6_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2(
            &BytecodeOperandsBase_17_5_6_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_37_5 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_37_i32_Lambda) {
        BytecodeOperandsBase_37_5_ForEachOperandWithIndex_Lambda_Lambda::call_0(
            &BytecodeOperandsBase_37_5_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_10 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_10_Lambda) {
        BytecodeOperandsBase_10_ForEachOperandWithIndex_Lambda_Lambda::call(
            &BytecodeOperandsBase_10_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_12_7 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_12_i32_Lambda) {
        BytecodeOperandsBase_12_7_ForEachOperandWithIndex_Lambda_Lambda::call_0(
            &BytecodeOperandsBase_12_7_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_2_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_2_Label_ptr_Lambda) {
        BytecodeOperandsBase_2_4_ForEachOperandWithIndex_Lambda_Lambda::call_0(
            &BytecodeOperandsBase_2_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_1 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_1_Lambda) {
        BytecodeOperandsBase_1_ForEachOperandWithIndex_Lambda_Lambda::call(
            &BytecodeOperandsBase_1_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_11_7_8 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_11_i32_StackCheckFlag_Lambda) {
        BytecodeOperandsBase_11_7_8_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_11_7_8_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_4_7 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_4_i32_Lambda) {
        BytecodeOperandsBase_4_7_ForEachOperandWithIndex_Lambda_Lambda::call_0(
            &BytecodeOperandsBase_4_7_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_6_7 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_6_i32_Lambda) {
        BytecodeOperandsBase_6_7_ForEachOperandWithIndex_Lambda_Lambda::call_0(
            &BytecodeOperandsBase_6_7_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_35_5 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_35_i32_Lambda) {
        BytecodeOperandsBase_35_5_ForEachOperandWithIndex_Lambda_Lambda::call_0(
            &BytecodeOperandsBase_35_5_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_7_7_1 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_7_i32_i32_Lambda) {
        BytecodeOperandsBase_7_7_1_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_7_7_1_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_54_5_5_10_6_4_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda) {
        BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2_3_4_5(
            &BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2_3_4_5 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_56_5_5_3_6_4_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda) {
        BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2_3_4_5(
            &BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2_3_4_5 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_55_5_5_3_2_6_4_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_55_i32_i32_u32_c59e_Lambda) {
        BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2_3_4_5_6(
            &BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2_3_4_5_6 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_57_5_5_3_3_6_4_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_57_i32_i32_u32_2cfd_Lambda) {
        BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2_3_4_5_6(
            &BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2_3_4_5_6 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda) {
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2_3_4_5_6_7_8_9_10_11(&BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandWithIndex_Lambda_Lambda { f }, integer_sequence_usize_0_1_2_3_4_5_6_7_8_9_10_11 { _empty: 0 });
    }
}

impl BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_60_i32_i32_68af_Lambda) {
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2_3_4_5_6_7_bf24(
            &BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2_3_4_8db0 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_14 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_14_Lambda) {
        BytecodeOperandsBase_14_ForEachOperandWithIndex_Lambda_Lambda::call(
            &BytecodeOperandsBase_14_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_3_7_5 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_3_i32_i32_Lambda) {
        BytecodeOperandsBase_3_7_5_ForEachOperandWithIndex_Lambda_Lambda::call_0_1(
            &BytecodeOperandsBase_3_7_5_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1 { _empty: 0 },
        );
    }
}

impl BytecodeOperandsBase_5_7 {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_5_i32_Lambda) {
        BytecodeOperandsBase_5_7_ForEachOperandWithIndex_Lambda_Lambda::call_0(
            &BytecodeOperandsBase_5_7_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_53_7_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_53_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_26_3_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_26_u16_u16_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_3_7_5_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_3_i32_i32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_29_7_1_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_29_i32_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_7_7_1_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_7_i32_i32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_8_7_7_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_8_i32_i32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_30_7_1_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_30_i32_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_17_5_6_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_17_i32_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_16_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_16_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_14_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_14_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_23_3_2_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_23_u32_u32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_25_3_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_25_u16_u16_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_49_7_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_49_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_42_5_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_42_i32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_21_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_21_u32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_34_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_34_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_57_i32_i32_u32_2cfd_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_55_i32_i32_u32_c59e_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_46_2_2_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_46_u32_u32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_13_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_13_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_43_2_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_43_u32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_39_5_6_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_39_i32_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_22_3_2_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_22_u32_u32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_44_2_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_44_u32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_41_5_6_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_41_i32_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_12_7_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_12_i32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_32_5_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_32_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_60_i32_i32_68af_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_19_9_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_19_c001_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_40_5_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_40_i32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_5_7_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_5_i32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_52_7_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_52_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_11_7_8_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_11_i32_StackCheckFlag_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_6_7_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_6_i32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_18_5_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_18_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_35_5_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_35_i32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_31_7_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_31_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_27_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_27_u16_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_47_5_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_47_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_50_7_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_50_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_9_7_5_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_9_i32_i32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_24_3_3_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_15_5_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_15_i32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_2_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_2_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_33_5_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_33_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_38_4_10_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_38_Label_ptr_Handle_ByteArray_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_51_7_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_51_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_10_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_10_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_45_2_2_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_45_u32_u32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_20_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_20_u32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_37_5_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_37_i32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_1_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_1_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_4_7_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_4_i32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_36_0_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_36_i32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_28_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_28_u16_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_48_7_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_48_i32_Label_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda,
}

impl BytecodeOperandsBase_47_5_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_47_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_47_i32_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_15_5_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self, p1: integer_sequence_usize_0) {
        BytecodeWriter_Emit_15_i32_Lambda::call_0_0((*this).f);
    }
}

impl BytecodeOperandsBase_9_7_5_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_9_i32_i32_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_9_i32_i32_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_45_2_2_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2(this: *const Self, p1: integer_sequence_usize_0_1_2) {
        BytecodeWriter_Emit_45_u32_u32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_45_u32_u32_Label_ptr_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_45_u32_u32_Label_ptr_Lambda::call_2_2((*this).f);
    }
}

impl BytecodeOperandsBase_46_2_2_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2(this: *const Self, p1: integer_sequence_usize_0_1_2) {
        BytecodeWriter_Emit_46_u32_u32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_46_u32_u32_Label_ptr_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_46_u32_u32_Label_ptr_Lambda::call_2_2((*this).f);
    }
}

impl BytecodeOperandsBase_36_0_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self, p1: integer_sequence_usize_0) {
        BytecodeWriter_Emit_36_i32_Lambda::call_0_0((*this).f);
    }
}

impl BytecodeOperandsBase_43_2_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_43_u32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_43_u32_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_32_5_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_32_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_32_i32_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_38_4_10_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_38_Label_ptr_Handle_ByteArray_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_38_Label_ptr_Handle_ByteArray_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_20_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_20_u32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_20_u32_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_22_3_2_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2(this: *const Self, p1: integer_sequence_usize_0_1_2) {
        BytecodeWriter_Emit_22_u32_u32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_22_u32_u32_Label_ptr_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_22_u32_u32_Label_ptr_Lambda::call_2_2((*this).f);
    }
}

impl BytecodeOperandsBase_28_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_28_u16_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_28_u16_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_25_3_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2(this: *const Self, p1: integer_sequence_usize_0_1_2) {
        BytecodeWriter_Emit_25_u16_u16_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_25_u16_u16_Label_ptr_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_25_u16_u16_Label_ptr_Lambda::call_2_2((*this).f);
    }
}

impl BytecodeOperandsBase_27_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_27_u16_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_27_u16_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_26_3_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2(this: *const Self, p1: integer_sequence_usize_0_1_2) {
        BytecodeWriter_Emit_26_u16_u16_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_26_u16_u16_Label_ptr_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_26_u16_u16_Label_ptr_Lambda::call_2_2((*this).f);
    }
}

impl BytecodeOperandsBase_34_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self, p1: integer_sequence_usize_0) {
        BytecodeWriter_Emit_34_Label_ptr_Lambda::call_0_0((*this).f);
    }
}

impl BytecodeOperandsBase_44_2_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_44_u32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_44_u32_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_33_5_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_33_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_33_i32_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_48_7_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_48_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_48_i32_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_51_7_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_51_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_51_i32_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_49_7_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_49_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_49_i32_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_52_7_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_52_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_52_i32_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_50_7_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_50_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_50_i32_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_53_7_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_53_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_53_i32_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_21_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_21_u32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_21_u32_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_23_3_2_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2(this: *const Self, p1: integer_sequence_usize_0_1_2) {
        BytecodeWriter_Emit_23_u32_u32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_23_u32_u32_Label_ptr_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_23_u32_u32_Label_ptr_Lambda::call_2_2((*this).f);
    }
}

impl BytecodeOperandsBase_24_3_3_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2_3(this: *const Self, p1: integer_sequence_usize_0_1_2_3) {
        BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda::call_2_2((*this).f);
        BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda::call_3_3((*this).f);
    }
}

impl BytecodeOperandsBase_18_5_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_18_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_18_i32_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_19_9_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_19_c001_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_19_c001_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_8_7_7_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_8_i32_i32_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_8_i32_i32_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_13_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: integer_sequence_usize) {}
}

impl BytecodeOperandsBase_16_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self, p1: integer_sequence_usize_0) {
        BytecodeWriter_Emit_16_Label_ptr_Lambda::call_0_0((*this).f);
    }
}

impl BytecodeOperandsBase_31_7_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_31_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_31_i32_Label_ptr_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_30_7_1_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2(this: *const Self, p1: integer_sequence_usize_0_1_2) {
        BytecodeWriter_Emit_30_i32_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_30_i32_i32_Label_ptr_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_30_i32_i32_Label_ptr_Lambda::call_2_2((*this).f);
    }
}

impl BytecodeOperandsBase_29_7_1_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2(this: *const Self, p1: integer_sequence_usize_0_1_2) {
        BytecodeWriter_Emit_29_i32_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_29_i32_i32_Label_ptr_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_29_i32_i32_Label_ptr_Lambda::call_2_2((*this).f);
    }
}

impl BytecodeOperandsBase_39_5_6_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2(this: *const Self, p1: integer_sequence_usize_0_1_2) {
        BytecodeWriter_Emit_39_i32_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_39_i32_i32_Label_ptr_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_39_i32_i32_Label_ptr_Lambda::call_2_2((*this).f);
    }
}

impl BytecodeOperandsBase_40_5_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self, p1: integer_sequence_usize_0) {
        BytecodeWriter_Emit_40_i32_Lambda::call_0_0((*this).f);
    }
}

impl BytecodeOperandsBase_41_5_6_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2(this: *const Self, p1: integer_sequence_usize_0_1_2) {
        BytecodeWriter_Emit_41_i32_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_41_i32_i32_Label_ptr_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_41_i32_i32_Label_ptr_Lambda::call_2_2((*this).f);
    }
}

impl BytecodeOperandsBase_42_5_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self, p1: integer_sequence_usize_0) {
        BytecodeWriter_Emit_42_i32_Lambda::call_0_0((*this).f);
    }
}

impl BytecodeOperandsBase_17_5_6_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2(this: *const Self, p1: integer_sequence_usize_0_1_2) {
        BytecodeWriter_Emit_17_i32_i32_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_17_i32_i32_Label_ptr_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_17_i32_i32_Label_ptr_Lambda::call_2_2((*this).f);
    }
}

impl BytecodeOperandsBase_37_5_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self, p1: integer_sequence_usize_0) {
        BytecodeWriter_Emit_37_i32_Lambda::call_0_0((*this).f);
    }
}

impl BytecodeOperandsBase_10_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: integer_sequence_usize) {}
}

impl BytecodeOperandsBase_12_7_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self, p1: integer_sequence_usize_0) {
        BytecodeWriter_Emit_12_i32_Lambda::call_0_0((*this).f);
    }
}

impl BytecodeOperandsBase_2_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self, p1: integer_sequence_usize_0) {
        BytecodeWriter_Emit_2_Label_ptr_Lambda::call_0_0((*this).f);
    }
}

impl BytecodeOperandsBase_1_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: integer_sequence_usize) {}
}

impl BytecodeOperandsBase_11_7_8_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_11_i32_StackCheckFlag_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_11_i32_StackCheckFlag_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_4_7_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self, p1: integer_sequence_usize_0) {
        BytecodeWriter_Emit_4_i32_Lambda::call_0_0((*this).f);
    }
}

impl BytecodeOperandsBase_6_7_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self, p1: integer_sequence_usize_0) {
        BytecodeWriter_Emit_6_i32_Lambda::call_0_0((*this).f);
    }
}

impl BytecodeOperandsBase_35_5_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self, p1: integer_sequence_usize_0) {
        BytecodeWriter_Emit_35_i32_Lambda::call_0_0((*this).f);
    }
}

impl BytecodeOperandsBase_7_7_1_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_7_i32_i32_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_7_i32_i32_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2_3_4_5(this: *const Self, p1: integer_sequence_usize_0_1_2_3_4_5) {
        BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda::call_2_2((*this).f);
        BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda::call_3_3((*this).f);
        BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda::call_4_4((*this).f);
        BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda::call_5_5((*this).f);
    }
}

impl BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2_3_4_5(this: *const Self, p1: integer_sequence_usize_0_1_2_3_4_5) {
        BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda::call_2_2((*this).f);
        BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda::call_3_3((*this).f);
        BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda::call_4_4((*this).f);
        BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda::call_5_5((*this).f);
    }
}

impl BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2_3_4_5_6(this: *const Self, p1: integer_sequence_usize_0_1_2_3_4_5_6) {
        BytecodeWriter_Emit_55_i32_i32_u32_c59e_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_55_i32_i32_u32_c59e_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_55_i32_i32_u32_c59e_Lambda::call_2_2((*this).f);
        BytecodeWriter_Emit_55_i32_i32_u32_c59e_Lambda::call_3_3((*this).f);
        BytecodeWriter_Emit_55_i32_i32_u32_c59e_Lambda::call_4_4((*this).f);
        BytecodeWriter_Emit_55_i32_i32_u32_c59e_Lambda::call_5_5((*this).f);
        BytecodeWriter_Emit_55_i32_i32_u32_c59e_Lambda::call_6_6((*this).f);
    }
}

impl BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2_3_4_5_6(this: *const Self, p1: integer_sequence_usize_0_1_2_3_4_5_6) {
        BytecodeWriter_Emit_57_i32_i32_u32_2cfd_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_57_i32_i32_u32_2cfd_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_57_i32_i32_u32_2cfd_Lambda::call_2_2((*this).f);
        BytecodeWriter_Emit_57_i32_i32_u32_2cfd_Lambda::call_3_3((*this).f);
        BytecodeWriter_Emit_57_i32_i32_u32_2cfd_Lambda::call_4_4((*this).f);
        BytecodeWriter_Emit_57_i32_i32_u32_2cfd_Lambda::call_5_5((*this).f);
        BytecodeWriter_Emit_57_i32_i32_u32_2cfd_Lambda::call_6_6((*this).f);
    }
}

impl BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2_3_4_5_6_7_8_9_10_11(
        this: *const Self,
        p1: integer_sequence_usize_0_1_2_3_4_5_6_7_8_9_10_11,
    ) {
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_2_2((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_3_3((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_4_4((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_5_5((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_6_6((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_7_7((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_8_8((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_9_9((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_10_10((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_11_11((*this).f);
    }
}

impl BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2_3_4_5_6_7_bf24(this: *const Self, p1: integer_sequence_usize_0_1_2_3_4_8db0) {
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_2_2((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_3_3((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_4_4((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_5_5((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_6_6((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_7_7((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_8_8((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_9_9((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_10_10((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_11_11((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_12_12((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_13_13((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_14_14((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_15_15((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_16_16((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_17_17((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_18_18((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_19_19((*this).f);
    }
}

impl BytecodeOperandsBase_14_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: integer_sequence_usize) {}
}

impl BytecodeOperandsBase_3_7_5_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1(this: *const Self, p1: integer_sequence_usize_0_1) {
        BytecodeWriter_Emit_3_i32_i32_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_3_i32_i32_Lambda::call_1_1((*this).f);
    }
}

impl BytecodeOperandsBase_5_7_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self, p1: integer_sequence_usize_0) {
        BytecodeWriter_Emit_5_i32_Lambda::call_0_0((*this).f);
    }
}

impl BytecodeOperandsBase_47_5_4 {
    // Similar to above, but calls |f| only for operands of a given type.
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_47_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_8a7c4(
            &mut BytecodeOperandsBase_47_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_45_2_2_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_45_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_485c9(
            &mut BytecodeOperandsBase_45_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_46_2_2_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_46_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_8f829(
            &mut BytecodeOperandsBase_46_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_43_2_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_43_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_231cc(
            &mut BytecodeOperandsBase_43_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_32_5_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_32_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_458a9(
            &mut BytecodeOperandsBase_32_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_38_4_10 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_38_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_fd3f9(
            &mut BytecodeOperandsBase_38_4_10_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_20_3_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_20_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_d2f97(
            &mut BytecodeOperandsBase_20_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_22_3_2_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_22_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_9bb57(
            &mut BytecodeOperandsBase_22_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_28_3_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_28_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_66c2e(
            &mut BytecodeOperandsBase_28_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_25_3_3_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_25_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_81f11(
            &mut BytecodeOperandsBase_25_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_27_3_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_27_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_4d324(
            &mut BytecodeOperandsBase_27_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_26_3_3_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_26_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_a4eb7(
            &mut BytecodeOperandsBase_26_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_34_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_34_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_cc775(
            &mut BytecodeOperandsBase_34_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_44_2_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_44_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_1da29(
            &mut BytecodeOperandsBase_44_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_33_5_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_33_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_8ee60(
            &mut BytecodeOperandsBase_33_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_48_7_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_48_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_3f8ef(
            &mut BytecodeOperandsBase_48_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_51_7_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_51_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_ef3e6(
            &mut BytecodeOperandsBase_51_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_49_7_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_49_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_2bf3b(
            &mut BytecodeOperandsBase_49_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_52_7_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_52_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_1a29d(
            &mut BytecodeOperandsBase_52_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_50_7_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_50_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_5e9b4(
            &mut BytecodeOperandsBase_50_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_53_7_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_53_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_c3a2a(
            &mut BytecodeOperandsBase_53_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_21_3_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_21_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_8b24d(
            &mut BytecodeOperandsBase_21_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_23_3_2_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_23_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_14c9c(
            &mut BytecodeOperandsBase_23_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_24_3_3_3_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_24_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_01f04(
            &mut BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_18_5_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_18_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_24e45(
            &mut BytecodeOperandsBase_18_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_19_9_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_19_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_15543(
            &mut BytecodeOperandsBase_19_9_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_16_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_16_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_533d8(
            &mut BytecodeOperandsBase_16_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_31_7_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_31_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_6443c(
            &mut BytecodeOperandsBase_31_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_30_7_1_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_30_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_96124(
            &mut BytecodeOperandsBase_30_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_29_7_1_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_29_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_5ab59(
            &mut BytecodeOperandsBase_29_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_39_5_6_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_39_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_cd409(
            &mut BytecodeOperandsBase_39_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_41_5_6_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_41_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_40226(
            &mut BytecodeOperandsBase_41_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_17_5_6_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_17_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_11b72(
            &mut BytecodeOperandsBase_17_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_2_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_2_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_12455(
            &mut BytecodeOperandsBase_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_54_5_5_10_6_4_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_54_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_082c6(
            &mut BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_56_5_5_3_6_4_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_56_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_15822(
            &mut BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_55_5_5_3_2_6_4_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_55_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_d28c2(
            &mut BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_57_5_5_3_3_6_4_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_57_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_703a8(
            &mut BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_58_5_5_3_10_6_4_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_58_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_27443(
            &mut BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_59_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_c851e(
            &mut BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

impl BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1 {
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_60_Lambda) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_99a16(
            &mut BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_44_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_44_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_17_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_17_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_24_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_18_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_18_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_46_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_46_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_30_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_30_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_25_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_25_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_45_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_45_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_51_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_51_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_39_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_39_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_19_9_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_19_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_60_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_50_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_50_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_55_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_57_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_53_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_53_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_26_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_26_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_33_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_33_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_54_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_34_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_34_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_27_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_27_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_16_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_16_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_43_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_43_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_21_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_21_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_59_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_2_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_31_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_31_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_49_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_49_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_41_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_41_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_56_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_32_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_22_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_22_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_23_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_23_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_58_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_20_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_20_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_28_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_28_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_38_4_10_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_38_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_48_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_48_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_47_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_47_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_29_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_29_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_52_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_52_Lambda,
}

impl BytecodeOperandsBase_47_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_47_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_45_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_45_Lambda::call_2((*this).f);
    }
}

impl BytecodeOperandsBase_46_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_46_Lambda::call_2((*this).f);
    }
}

impl BytecodeOperandsBase_43_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_43_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_32_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_32_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_38_4_10_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_38_Lambda::call_0((*this).f);
    }
}

impl BytecodeOperandsBase_20_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_20_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_22_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_22_Lambda::call_2((*this).f);
    }
}

impl BytecodeOperandsBase_28_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_28_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_25_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_25_Lambda::call_2((*this).f);
    }
}

impl BytecodeOperandsBase_27_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_27_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_26_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_26_Lambda::call_2((*this).f);
    }
}

impl BytecodeOperandsBase_34_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_34_Lambda::call_0((*this).f);
    }
}

impl BytecodeOperandsBase_44_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_44_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_33_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_33_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_48_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_48_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_51_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_51_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_49_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_49_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_52_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_52_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_50_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_50_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_53_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_53_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_21_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_21_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_23_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_23_Lambda::call_2((*this).f);
    }
}

impl BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_24_Lambda::call_3((*this).f);
    }
}

impl BytecodeOperandsBase_18_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_18_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_19_9_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_19_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_16_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_16_Lambda::call_0((*this).f);
    }
}

impl BytecodeOperandsBase_31_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_31_Lambda::call_1((*this).f);
    }
}

impl BytecodeOperandsBase_30_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_30_Lambda::call_2((*this).f);
    }
}

impl BytecodeOperandsBase_29_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_29_Lambda::call_2((*this).f);
    }
}

impl BytecodeOperandsBase_39_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_39_Lambda::call_2((*this).f);
    }
}

impl BytecodeOperandsBase_41_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_41_Lambda::call_2((*this).f);
    }
}

impl BytecodeOperandsBase_17_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_17_Lambda::call_2((*this).f);
    }
}

impl BytecodeOperandsBase_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) { CodeGenerator_PreVisitBytecodes_Lambda_call_2_Lambda::call_0((*this).f); }
}

impl BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_54_Lambda::call_4((*this).f);
    }

    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_54_Lambda::call_5((*this).f);
    }
}

impl BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_56_Lambda::call_4((*this).f);
    }

    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_56_Lambda::call_5((*this).f);
    }
}

impl BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_55_Lambda::call_5((*this).f);
    }

    #[inline]
    pub unsafe fn call_6(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_55_Lambda::call_6((*this).f);
    }
}

impl BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_57_Lambda::call_5((*this).f);
    }

    #[inline]
    pub unsafe fn call_6(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_57_Lambda::call_6((*this).f);
    }
}

impl BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_58_Lambda::call_5((*this).f);
    }

    #[inline]
    pub unsafe fn call_6(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_58_Lambda::call_6((*this).f);
    }
}

impl BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_11(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_59_Lambda::call_11((*this).f);
    }

    #[inline]
    pub unsafe fn call_9(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_59_Lambda::call_9((*this).f);
    }

    #[inline]
    pub unsafe fn call_10(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_59_Lambda::call_10((*this).f);
    }
}

impl BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_60_Lambda::call_4((*this).f);
    }

    #[inline]
    pub unsafe fn call_13(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_60_Lambda::call_13((*this).f);
    }

    #[inline]
    pub unsafe fn call_16(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_60_Lambda::call_16((*this).f);
    }

    #[inline]
    pub unsafe fn call_19(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_60_Lambda::call_19((*this).f);
    }
}

impl BytecodeOperandsBase_47_5_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_15_5 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }
}

impl BytecodeOperandsBase_9_7_5 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_45_2_2_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 12;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_46_2_2_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 12;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_36_0 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }
}

impl BytecodeOperandsBase_43_2_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_32_5_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_38_4_10 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_20_3_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_22_3_2_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_28_3_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_25_3_3_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_27_3_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_26_3_3_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_34_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_44_2_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_33_5_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_48_7_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_51_7_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_49_7_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_52_7_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_50_7_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_53_7_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_21_3_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_23_3_2_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_24_3_3_3_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 6;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_3(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_18_5_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_19_9_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> StandardCharacterSet {
        let offset: i32 = 1;
        *(pc.offset(offset as isize) as *const StandardCharacterSet)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_8_7_7 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_16_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_31_7_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_30_7_1_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> i32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const i32)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_29_7_1_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> i32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const i32)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_39_5_6_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> i32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const i32)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_40_5 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }
}

impl BytecodeOperandsBase_41_5_6_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> i32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const i32)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_42_5 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }
}

impl BytecodeOperandsBase_17_5_6_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> i32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const i32)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_37_5 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }
}

impl BytecodeOperandsBase_12_7 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_2_4 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_11_7_8 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> RegExpMacroAssembler_StackCheckFlag {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const RegExpMacroAssembler_StackCheckFlag)
    }
}

impl BytecodeOperandsBase_4_7 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_6_7 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_35_5 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }
}

impl BytecodeOperandsBase_7_7_1 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> i32 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const i32)
    }
}

impl BytecodeOperandsBase_54_5_5_10_6_4_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_3(pc: *const u8, no_gc: DisallowGarbageCollection) -> i32 {
        let offset: i32 = 24;
        *(pc.offset(offset as isize) as *const i32)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_4(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 28;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_5(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 32;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_56_5_5_3_6_4_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_3(pc: *const u8, no_gc: DisallowGarbageCollection) -> i32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const i32)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 6;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_4(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 12;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_5(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 16;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_55_5_5_3_2_6_4_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_4(pc: *const u8, no_gc: DisallowGarbageCollection) -> i32 {
        let offset: i32 = 12;
        *(pc.offset(offset as isize) as *const i32)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 6;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_3(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_5(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 16;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_6(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 20;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_57_5_5_3_3_6_4_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_4(pc: *const u8, no_gc: DisallowGarbageCollection) -> i32 {
        let offset: i32 = 12;
        *(pc.offset(offset as isize) as *const i32)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 6;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_3(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_5(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 16;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_6(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 20;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_58_5_5_3_10_6_4_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_4(pc: *const u8, no_gc: DisallowGarbageCollection) -> i32 {
        let offset: i32 = 24;
        *(pc.offset(offset as isize) as *const i32)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 6;
        *(pc.offset(offset as isize) as *const u16)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_5(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 28;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_6(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 32;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 8;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_3(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 12;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_5(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 20;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_7(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 28;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_6(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 24;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_8(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 32;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_4(pc: *const u8, no_gc: DisallowGarbageCollection) -> i32 {
        let offset: i32 = 16;
        *(pc.offset(offset as isize) as *const i32)
    }

    #[inline]
    pub unsafe fn Get_11(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 44;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_9(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 36;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_10(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 40;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_3(pc: *const u8, no_gc: DisallowGarbageCollection) -> i32 {
        let offset: i32 = 24;
        *(pc.offset(offset as isize) as *const i32)
    }

    #[inline]
    pub unsafe fn Get_5(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 32;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_4(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 28;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_6(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 36;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_7(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 40;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_8(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 44;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_9(pc: *const u8, no_gc: DisallowGarbageCollection) -> i32 {
        let offset: i32 = 48;
        *(pc.offset(offset as isize) as *const i32)
    }

    #[inline]
    pub unsafe fn Get_10(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 52;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_11(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 56;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_12(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 60;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_13(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 64;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_14(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 68;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_15(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 72;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_16(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 76;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_17(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 80;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_18(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 84;
        *(pc.offset(offset as isize) as *const u32)
    }

    #[inline]
    pub unsafe fn Get_19(pc: *const u8, no_gc: DisallowGarbageCollection) -> u32 {
        let offset: i32 = 88;
        *(pc.offset(offset as isize) as *const u32)
    }
}

impl BytecodeOperandsBase_3_7_5 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> i16 {
        let offset: i32 = 4;
        *(pc.offset(offset as isize) as *const i16)
    }

    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_5_7 {
    #[inline]
    pub unsafe fn Get_0(pc: *const u8, no_gc: DisallowGarbageCollection) -> u16 {
        let offset: i32 = 2;
        *(pc.offset(offset as isize) as *const u16)
    }
}

impl BytecodeOperandsBase_47_5_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_15_5 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_9_7_5 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_45_2_2_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_46_2_2_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_36_0 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_43_2_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_32_5_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_38_4_10 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_20_3_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_22_3_2_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_28_3_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_25_3_3_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_27_3_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_26_3_3_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_34_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_44_2_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_33_5_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_48_7_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_51_7_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_49_7_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_52_7_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_50_7_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_53_7_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_21_3_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_23_3_2_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_24_3_3_3_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_3_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_3(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_18_5_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_19_9_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> StandardCharacterSet {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_8_7_7 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_16_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_31_7_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_30_7_1_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_29_7_1_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_39_5_6_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_40_5 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_41_5_6_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_42_5 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_17_5_6_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_37_5 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_12_7 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_2_4 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_11_7_8 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> RegExpMacroAssembler_StackCheckFlag {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_4_7 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_6_7 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_35_5 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_7_7_1 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_54_5_5_10_6_4_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_3_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_3(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_4_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_4(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_5_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_5(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_56_5_5_3_6_4_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_3_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_3(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_4_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_4(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_5_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_5(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_55_5_5_3_2_6_4_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_4_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_4(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_3_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_3(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_5_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_5(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_6_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_6(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_57_5_5_3_3_6_4_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_4_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_4(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_3_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_3(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_5_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_5(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_6_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_6(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_58_5_5_3_10_6_4_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_4_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_4(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_5_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_5(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_6_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_6(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_2(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_3_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_3(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_5_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_5(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_7_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_7(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_6_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_6(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_8_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_8(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_4_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_4(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_11_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_11(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_9_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_9(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_10_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_10(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_3_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_3(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_5_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_5(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_4_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_4(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_6_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_6(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_7_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_7(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_8_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_8(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_9_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_9(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_10_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_10(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_11_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_11(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_12_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_12(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_13_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_13(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_14_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_14(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_15_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_15(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_16_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_16(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_17_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_17(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_18_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_18(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_19_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u32 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_19(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_3_7_5 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> i16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_1(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_5_7 {
    #[inline]
    pub unsafe fn Get_0_DirectHandle_TrustedByteArray(
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) -> u16 {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::Get_0(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_38_4_10 {
    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: DisallowGarbageCollection) -> *const u8 {
        let offset: i32 = 8;
        pc.offset(offset as isize)
    }
}

impl BytecodeOperandsBase_54_5_5_10_6_4_4 {
    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> *const u8 {
        let offset: i32 = 8;
        pc.offset(offset as isize)
    }
}

impl BytecodeOperandsBase_58_5_5_3_10_6_4_4 {
    #[inline]
    pub unsafe fn Get_3(pc: *const u8, no_gc: DisallowGarbageCollection) -> *const u8 {
        let offset: i32 = 8;
        pc.offset(offset as isize)
    }
}

impl BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1 {
    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: DisallowGarbageCollection) -> *const u8 {
        let offset: i32 = 8;
        pc.offset(offset as isize)
    }
}

impl BytecodeOperandsBase_38_4_10 {
    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        ret: *mut ZoneVector_u8,
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) {
        let op_offset: i32 = 8;
        let start = PrimitiveArrayBase_TrustedByteArray_4388::begin(
            bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
        )
        .offset(offset as isize)
        .offset(op_offset as isize) as *const u8;
        let end: *const u8 = start.add(16);
        *ret = ZoneVector_u8::new_const_u8_ptr_6ac1(start, end, zone);
    }
}

impl BytecodeOperandsBase_54_5_5_10_6_4_4 {
    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        ret: *mut ZoneVector_u8,
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) {
        let op_offset: i32 = 8;
        let start = PrimitiveArrayBase_TrustedByteArray_4388::begin(
            bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
        )
        .offset(offset as isize)
        .offset(op_offset as isize) as *const u8;
        let end: *const u8 = start.add(16);
        *ret = ZoneVector_u8::new_const_u8_ptr_6ac1(start, end, zone);
    }
}

impl BytecodeOperandsBase_58_5_5_3_10_6_4_4 {
    #[inline]
    pub unsafe fn Get_3_DirectHandle_TrustedByteArray(
        ret: *mut ZoneVector_u8,
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) {
        let op_offset: i32 = 8;
        let start = PrimitiveArrayBase_TrustedByteArray_4388::begin(
            bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
        )
        .offset(offset as isize)
        .offset(op_offset as isize) as *const u8;
        let end: *const u8 = start.add(16);
        *ret = ZoneVector_u8::new_const_u8_ptr_6ac1(start, end, zone);
    }
}

impl BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1 {
    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        ret: *mut ZoneVector_u8,
        bytecode: DirectHandle_TrustedByteArray,
        offset: i32,
        zone: *mut Zone,
    ) {
        let op_offset: i32 = 8;
        let start = PrimitiveArrayBase_TrustedByteArray_4388::begin(
            bytecode.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
        )
        .offset(offset as isize)
        .offset(op_offset as isize) as *const u8;
        let end: *const u8 = start.add(16);
        *ret = ZoneVector_u8::new_const_u8_ptr_6ac1(start, end, zone);
    }
}

pub static kBytecodeNames: rt::Const<[*const i8; 61]> = rt::Const::new([
    c"Break".as_ptr(),
    c"PushCurrentPosition".as_ptr(),
    c"PushBacktrack".as_ptr(),
    c"WriteCurrentPositionToRegister".as_ptr(),
    c"ReadCurrentPositionFromRegister".as_ptr(),
    c"WriteStackPointerToRegister".as_ptr(),
    c"ReadStackPointerFromRegister".as_ptr(),
    c"SetRegister".as_ptr(),
    c"ClearRegisters".as_ptr(),
    c"AdvanceRegister".as_ptr(),
    c"PopCurrentPosition".as_ptr(),
    c"PushRegister".as_ptr(),
    c"PopRegister".as_ptr(),
    c"Fail".as_ptr(),
    c"Succeed".as_ptr(),
    c"AdvanceCurrentPosition".as_ptr(),
    c"GoTo".as_ptr(),
    c"LoadCurrentCharacter".as_ptr(),
    c"CheckPosition".as_ptr(),
    c"CheckSpecialClassRanges".as_ptr(),
    c"CheckCharacter".as_ptr(),
    c"CheckNotCharacter".as_ptr(),
    c"CheckCharacterAfterAnd".as_ptr(),
    c"CheckNotCharacterAfterAnd".as_ptr(),
    c"CheckNotCharacterAfterMinusAnd".as_ptr(),
    c"CheckCharacterInRange".as_ptr(),
    c"CheckCharacterNotInRange".as_ptr(),
    c"CheckCharacterLT".as_ptr(),
    c"CheckCharacterGT".as_ptr(),
    c"IfRegisterLT".as_ptr(),
    c"IfRegisterGE".as_ptr(),
    c"IfRegisterEqPos".as_ptr(),
    c"CheckAtStart".as_ptr(),
    c"CheckNotAtStart".as_ptr(),
    c"CheckFixedLengthLoop".as_ptr(),
    c"SetCurrentPositionFromEnd".as_ptr(),
    c"Backtrack".as_ptr(),
    c"LoadCurrentCharacterUnchecked".as_ptr(),
    c"CheckBitInTable".as_ptr(),
    c"Load2CurrentChars".as_ptr(),
    c"Load2CurrentCharsUnchecked".as_ptr(),
    c"Load4CurrentChars".as_ptr(),
    c"Load4CurrentCharsUnchecked".as_ptr(),
    c"Check4Chars".as_ptr(),
    c"CheckNot4Chars".as_ptr(),
    c"AndCheck4Chars".as_ptr(),
    c"AndCheckNot4Chars".as_ptr(),
    c"AdvanceCpAndGoto".as_ptr(),
    c"CheckNotBackRef".as_ptr(),
    c"CheckNotBackRefNoCase".as_ptr(),
    c"CheckNotBackRefNoCaseUnicode".as_ptr(),
    c"CheckNotBackRefBackward".as_ptr(),
    c"CheckNotBackRefNoCaseBackward".as_ptr(),
    c"CheckNotBackRefNoCaseUnicodeBackward".as_ptr(),
    c"SkipUntilBitInTable".as_ptr(),
    c"SkipUntilCharAnd".as_ptr(),
    c"SkipUntilChar".as_ptr(),
    c"SkipUntilCharOrChar".as_ptr(),
    c"SkipUntilGtOrNotBitInTable".as_ptr(),
    c"SkipUntilOneOfMasked".as_ptr(),
    c"SkipUntilOneOfMasked3".as_ptr(),
]);

pub static kBytecodeSizes: rt::Const<[u8; 61]> = rt::Const::new([
    BytecodeOperandsBase_0::kTotalSize as u8,
    BytecodeOperandsBase_1::kTotalSize as u8,
    BytecodeOperandsBase_2_4::kTotalSize as u8,
    BytecodeOperandsBase_3_7_5::kTotalSize as u8,
    BytecodeOperandsBase_4_7::kTotalSize as u8,
    BytecodeOperandsBase_5_7::kTotalSize as u8,
    BytecodeOperandsBase_6_7::kTotalSize as u8,
    BytecodeOperandsBase_7_7_1::kTotalSize as u8,
    BytecodeOperandsBase_8_7_7::kTotalSize as u8,
    BytecodeOperandsBase_9_7_5::kTotalSize as u8,
    BytecodeOperandsBase_10::kTotalSize as u8,
    BytecodeOperandsBase_11_7_8::kTotalSize as u8,
    BytecodeOperandsBase_12_7::kTotalSize as u8,
    BytecodeOperandsBase_13::kTotalSize as u8,
    BytecodeOperandsBase_14::kTotalSize as u8,
    BytecodeOperandsBase_15_5::kTotalSize as u8,
    BytecodeOperandsBase_16_4::kTotalSize as u8,
    BytecodeOperandsBase_17_5_6_4::kTotalSize as u8,
    BytecodeOperandsBase_18_5_4::kTotalSize as u8,
    BytecodeOperandsBase_19_9_4::kTotalSize as u8,
    BytecodeOperandsBase_20_3_4::kTotalSize as u8,
    BytecodeOperandsBase_21_3_4::kTotalSize as u8,
    BytecodeOperandsBase_22_3_2_4::kTotalSize as u8,
    BytecodeOperandsBase_23_3_2_4::kTotalSize as u8,
    BytecodeOperandsBase_24_3_3_3_4::kTotalSize as u8,
    BytecodeOperandsBase_25_3_3_4::kTotalSize as u8,
    BytecodeOperandsBase_26_3_3_4::kTotalSize as u8,
    BytecodeOperandsBase_27_3_4::kTotalSize as u8,
    BytecodeOperandsBase_28_3_4::kTotalSize as u8,
    BytecodeOperandsBase_29_7_1_4::kTotalSize as u8,
    BytecodeOperandsBase_30_7_1_4::kTotalSize as u8,
    BytecodeOperandsBase_31_7_4::kTotalSize as u8,
    BytecodeOperandsBase_32_5_4::kTotalSize as u8,
    BytecodeOperandsBase_33_5_4::kTotalSize as u8,
    BytecodeOperandsBase_34_4::kTotalSize as u8,
    BytecodeOperandsBase_35_5::kTotalSize as u8,
    BytecodeOperandsBase_36_0::kTotalSize as u8,
    BytecodeOperandsBase_37_5::kTotalSize as u8,
    BytecodeOperandsBase_38_4_10::kTotalSize as u8,
    BytecodeOperandsBase_39_5_6_4::kTotalSize as u8,
    BytecodeOperandsBase_40_5::kTotalSize as u8,
    BytecodeOperandsBase_41_5_6_4::kTotalSize as u8,
    BytecodeOperandsBase_42_5::kTotalSize as u8,
    BytecodeOperandsBase_43_2_4::kTotalSize as u8,
    BytecodeOperandsBase_44_2_4::kTotalSize as u8,
    BytecodeOperandsBase_45_2_2_4::kTotalSize as u8,
    BytecodeOperandsBase_46_2_2_4::kTotalSize as u8,
    BytecodeOperandsBase_47_5_4::kTotalSize as u8,
    BytecodeOperandsBase_48_7_4::kTotalSize as u8,
    BytecodeOperandsBase_49_7_4::kTotalSize as u8,
    BytecodeOperandsBase_50_7_4::kTotalSize as u8,
    BytecodeOperandsBase_51_7_4::kTotalSize as u8,
    BytecodeOperandsBase_52_7_4::kTotalSize as u8,
    BytecodeOperandsBase_53_7_4::kTotalSize as u8,
    BytecodeOperandsBase_54_5_5_10_6_4_4::kTotalSize as u8,
    BytecodeOperandsBase_55_5_5_3_2_6_4_4::kTotalSize as u8,
    BytecodeOperandsBase_56_5_5_3_6_4_4::kTotalSize as u8,
    BytecodeOperandsBase_57_5_5_3_3_6_4_4::kTotalSize as u8,
    BytecodeOperandsBase_58_5_5_3_10_6_4_4::kTotalSize as u8,
    BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::kTotalSize as u8,
    BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::kTotalSize as u8,
]);

pub static kOperandTypeSizes: rt::Const<[u8; 11]> = rt::Const::new([
    OperandTypeTraits_0::kSize,
    OperandTypeTraits_1::kSize,
    OperandTypeTraits_2::kSize,
    OperandTypeTraits_3::kSize,
    OperandTypeTraits_4::kSize,
    OperandTypeTraits_5::kSize,
    OperandTypeTraits_6::kSize,
    OperandTypeTraits_7::kSize,
    OperandTypeTraits_8::kSize,
    OperandTypeTraits_9::kSize,
    OperandTypeTraits_10::kSize,
]);

impl Bytecodes {
    // static
    pub unsafe fn regexp_DispatchOnBytecode_Lambda_Bytecode_Lambda_ref_334_0b8a5(
        bytecode: Bytecode,
        f: *mut RegExpBytecodeDisassembleSingle_Lambda,
    ) {
        match bytecode {
            bytecode::kBreak => return,
            bytecode::kPushCurrentPosition => return,
            bytecode::kPushBacktrack => {
                RegExpBytecodeDisassembleSingle_Lambda::call_2(f);
                return;
            }
            bytecode::kWriteCurrentPositionToRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_3(f);
                return;
            }
            bytecode::kReadCurrentPositionFromRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_4(f);
                return;
            }
            bytecode::kWriteStackPointerToRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_5(f);
                return;
            }
            bytecode::kReadStackPointerFromRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_6(f);
                return;
            }
            bytecode::kSetRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_7(f);
                return;
            }
            bytecode::kClearRegisters => {
                RegExpBytecodeDisassembleSingle_Lambda::call_8(f);
                return;
            }
            bytecode::kAdvanceRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_9(f);
                return;
            }
            bytecode::kPopCurrentPosition => return,
            bytecode::kPushRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_11(f);
                return;
            }
            bytecode::kPopRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_12(f);
                return;
            }
            bytecode::kFail => return,
            bytecode::kSucceed => return,
            bytecode::kAdvanceCurrentPosition => {
                RegExpBytecodeDisassembleSingle_Lambda::call_15(f);
                return;
            }
            bytecode::kGoTo => {
                RegExpBytecodeDisassembleSingle_Lambda::call_16(f);
                return;
            }
            bytecode::kLoadCurrentCharacter => {
                RegExpBytecodeDisassembleSingle_Lambda::call_17(f);
                return;
            }
            bytecode::kCheckPosition => {
                RegExpBytecodeDisassembleSingle_Lambda::call_18(f);
                return;
            }
            bytecode::kCheckSpecialClassRanges => {
                RegExpBytecodeDisassembleSingle_Lambda::call_19(f);
                return;
            }
            bytecode::kCheckCharacter => {
                RegExpBytecodeDisassembleSingle_Lambda::call_20(f);
                return;
            }
            bytecode::kCheckNotCharacter => {
                RegExpBytecodeDisassembleSingle_Lambda::call_21(f);
                return;
            }
            bytecode::kCheckCharacterAfterAnd => {
                RegExpBytecodeDisassembleSingle_Lambda::call_22(f);
                return;
            }
            bytecode::kCheckNotCharacterAfterAnd => {
                RegExpBytecodeDisassembleSingle_Lambda::call_23(f);
                return;
            }
            bytecode::kCheckNotCharacterAfterMinusAnd => {
                RegExpBytecodeDisassembleSingle_Lambda::call_24(f);
                return;
            }
            bytecode::kCheckCharacterInRange => {
                RegExpBytecodeDisassembleSingle_Lambda::call_25(f);
                return;
            }
            bytecode::kCheckCharacterNotInRange => {
                RegExpBytecodeDisassembleSingle_Lambda::call_26(f);
                return;
            }
            bytecode::kCheckCharacterLT => {
                RegExpBytecodeDisassembleSingle_Lambda::call_27(f);
                return;
            }
            bytecode::kCheckCharacterGT => {
                RegExpBytecodeDisassembleSingle_Lambda::call_28(f);
                return;
            }
            bytecode::kIfRegisterLT => {
                RegExpBytecodeDisassembleSingle_Lambda::call_29(f);
                return;
            }
            bytecode::kIfRegisterGE => {
                RegExpBytecodeDisassembleSingle_Lambda::call_30(f);
                return;
            }
            bytecode::kIfRegisterEqPos => {
                RegExpBytecodeDisassembleSingle_Lambda::call_31(f);
                return;
            }
            bytecode::kCheckAtStart => {
                RegExpBytecodeDisassembleSingle_Lambda::call_32(f);
                return;
            }
            bytecode::kCheckNotAtStart => {
                RegExpBytecodeDisassembleSingle_Lambda::call_33(f);
                return;
            }
            bytecode::kCheckFixedLengthLoop => {
                RegExpBytecodeDisassembleSingle_Lambda::call_34(f);
                return;
            }
            bytecode::kSetCurrentPositionFromEnd => {
                RegExpBytecodeDisassembleSingle_Lambda::call_35(f);
                return;
            }
            bytecode::kBacktrack => {
                RegExpBytecodeDisassembleSingle_Lambda::call_36(f);
                return;
            }
            bytecode::kLoadCurrentCharacterUnchecked => {
                RegExpBytecodeDisassembleSingle_Lambda::call_37(f);
                return;
            }
            bytecode::kCheckBitInTable => {
                RegExpBytecodeDisassembleSingle_Lambda::call_38(f);
                return;
            }
            bytecode::kLoad2CurrentChars => {
                RegExpBytecodeDisassembleSingle_Lambda::call_39(f);
                return;
            }
            bytecode::kLoad2CurrentCharsUnchecked => {
                RegExpBytecodeDisassembleSingle_Lambda::call_40(f);
                return;
            }
            bytecode::kLoad4CurrentChars => {
                RegExpBytecodeDisassembleSingle_Lambda::call_41(f);
                return;
            }
            bytecode::kLoad4CurrentCharsUnchecked => {
                RegExpBytecodeDisassembleSingle_Lambda::call_42(f);
                return;
            }
            bytecode::kCheck4Chars => {
                RegExpBytecodeDisassembleSingle_Lambda::call_43(f);
                return;
            }
            bytecode::kCheckNot4Chars => {
                RegExpBytecodeDisassembleSingle_Lambda::call_44(f);
                return;
            }
            bytecode::kAndCheck4Chars => {
                RegExpBytecodeDisassembleSingle_Lambda::call_45(f);
                return;
            }
            bytecode::kAndCheckNot4Chars => {
                RegExpBytecodeDisassembleSingle_Lambda::call_46(f);
                return;
            }
            bytecode::kAdvanceCpAndGoto => {
                RegExpBytecodeDisassembleSingle_Lambda::call_47(f);
                return;
            }
            bytecode::kCheckNotBackRef => {
                RegExpBytecodeDisassembleSingle_Lambda::call_48(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCase => {
                RegExpBytecodeDisassembleSingle_Lambda::call_49(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseUnicode => {
                RegExpBytecodeDisassembleSingle_Lambda::call_50(f);
                return;
            }
            bytecode::kCheckNotBackRefBackward => {
                RegExpBytecodeDisassembleSingle_Lambda::call_51(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseBackward => {
                RegExpBytecodeDisassembleSingle_Lambda::call_52(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseUnicodeBackward => {
                RegExpBytecodeDisassembleSingle_Lambda::call_53(f);
                return;
            }
            bytecode::kSkipUntilBitInTable => {
                RegExpBytecodeDisassembleSingle_Lambda::call_54(f);
                return;
            }
            bytecode::kSkipUntilCharAnd => {
                RegExpBytecodeDisassembleSingle_Lambda::call_55(f);
                return;
            }
            bytecode::kSkipUntilChar => {
                RegExpBytecodeDisassembleSingle_Lambda::call_56(f);
                return;
            }
            bytecode::kSkipUntilCharOrChar => {
                RegExpBytecodeDisassembleSingle_Lambda::call_57(f);
                return;
            }
            bytecode::kSkipUntilGtOrNotBitInTable => {
                RegExpBytecodeDisassembleSingle_Lambda::call_58(f);
                return;
            }
            bytecode::kSkipUntilOneOfMasked => {
                RegExpBytecodeDisassembleSingle_Lambda::call_59(f);
                return;
            }
            bytecode::kSkipUntilOneOfMasked3 => {
                RegExpBytecodeDisassembleSingle_Lambda::call_60(f);
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn DispatchOnBytecode_Lambda_ref(bytecode: Bytecode, f: *mut CodeGenerator_PreVisitBytecodes_Lambda) {
        match bytecode {
            bytecode::kBreak => return,
            bytecode::kPushCurrentPosition => return,
            bytecode::kPushBacktrack => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_2(f);
                return;
            }
            bytecode::kWriteCurrentPositionToRegister => return,
            bytecode::kReadCurrentPositionFromRegister => return,
            bytecode::kWriteStackPointerToRegister => return,
            bytecode::kReadStackPointerFromRegister => return,
            bytecode::kSetRegister => return,
            bytecode::kClearRegisters => return,
            bytecode::kAdvanceRegister => return,
            bytecode::kPopCurrentPosition => return,
            bytecode::kPushRegister => return,
            bytecode::kPopRegister => return,
            bytecode::kFail => return,
            bytecode::kSucceed => return,
            bytecode::kAdvanceCurrentPosition => return,
            bytecode::kGoTo => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_16(f);
                return;
            }
            bytecode::kLoadCurrentCharacter => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_17(f);
                return;
            }
            bytecode::kCheckPosition => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_18(f);
                return;
            }
            bytecode::kCheckSpecialClassRanges => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_19(f);
                return;
            }
            bytecode::kCheckCharacter => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_20(f);
                return;
            }
            bytecode::kCheckNotCharacter => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_21(f);
                return;
            }
            bytecode::kCheckCharacterAfterAnd => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_22(f);
                return;
            }
            bytecode::kCheckNotCharacterAfterAnd => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_23(f);
                return;
            }
            bytecode::kCheckNotCharacterAfterMinusAnd => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_24(f);
                return;
            }
            bytecode::kCheckCharacterInRange => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_25(f);
                return;
            }
            bytecode::kCheckCharacterNotInRange => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_26(f);
                return;
            }
            bytecode::kCheckCharacterLT => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_27(f);
                return;
            }
            bytecode::kCheckCharacterGT => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_28(f);
                return;
            }
            bytecode::kIfRegisterLT => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_29(f);
                return;
            }
            bytecode::kIfRegisterGE => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_30(f);
                return;
            }
            bytecode::kIfRegisterEqPos => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_31(f);
                return;
            }
            bytecode::kCheckAtStart => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_32(f);
                return;
            }
            bytecode::kCheckNotAtStart => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_33(f);
                return;
            }
            bytecode::kCheckFixedLengthLoop => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_34(f);
                return;
            }
            bytecode::kSetCurrentPositionFromEnd => return,
            bytecode::kBacktrack => return,
            bytecode::kLoadCurrentCharacterUnchecked => return,
            bytecode::kCheckBitInTable => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_38(f);
                return;
            }
            bytecode::kLoad2CurrentChars => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_39(f);
                return;
            }
            bytecode::kLoad2CurrentCharsUnchecked => return,
            bytecode::kLoad4CurrentChars => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_41(f);
                return;
            }
            bytecode::kLoad4CurrentCharsUnchecked => return,
            bytecode::kCheck4Chars => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_43(f);
                return;
            }
            bytecode::kCheckNot4Chars => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_44(f);
                return;
            }
            bytecode::kAndCheck4Chars => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_45(f);
                return;
            }
            bytecode::kAndCheckNot4Chars => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_46(f);
                return;
            }
            bytecode::kAdvanceCpAndGoto => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_47(f);
                return;
            }
            bytecode::kCheckNotBackRef => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_48(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCase => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_49(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseUnicode => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_50(f);
                return;
            }
            bytecode::kCheckNotBackRefBackward => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_51(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseBackward => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_52(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseUnicodeBackward => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_53(f);
                return;
            }
            bytecode::kSkipUntilBitInTable => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_54(f);
                return;
            }
            bytecode::kSkipUntilCharAnd => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_55(f);
                return;
            }
            bytecode::kSkipUntilChar => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_56(f);
                return;
            }
            bytecode::kSkipUntilCharOrChar => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_57(f);
                return;
            }
            bytecode::kSkipUntilGtOrNotBitInTable => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_58(f);
                return;
            }
            bytecode::kSkipUntilOneOfMasked => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_59(f);
                return;
            }
            bytecode::kSkipUntilOneOfMasked3 => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_60(f);
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn regexp_DispatchOnBytecode_Lambda_Bytecode_Lambda_ref_334_91527(
        bytecode: Bytecode,
        f: *mut CodeGenerator_VisitBytecodes_Lambda,
    ) {
        match bytecode {
            bytecode::kBreak => {
                CodeGenerator_VisitBytecodes_Lambda::call_0(f);
                return;
            }
            bytecode::kPushCurrentPosition => {
                CodeGenerator_VisitBytecodes_Lambda::call_1(f);
                return;
            }
            bytecode::kPushBacktrack => {
                CodeGenerator_VisitBytecodes_Lambda::call_2(f);
                return;
            }
            bytecode::kWriteCurrentPositionToRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_3(f);
                return;
            }
            bytecode::kReadCurrentPositionFromRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_4(f);
                return;
            }
            bytecode::kWriteStackPointerToRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_5(f);
                return;
            }
            bytecode::kReadStackPointerFromRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_6(f);
                return;
            }
            bytecode::kSetRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_7(f);
                return;
            }
            bytecode::kClearRegisters => {
                CodeGenerator_VisitBytecodes_Lambda::call_8(f);
                return;
            }
            bytecode::kAdvanceRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_9(f);
                return;
            }
            bytecode::kPopCurrentPosition => {
                CodeGenerator_VisitBytecodes_Lambda::call_10(f);
                return;
            }
            bytecode::kPushRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_11(f);
                return;
            }
            bytecode::kPopRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_12(f);
                return;
            }
            bytecode::kFail => {
                CodeGenerator_VisitBytecodes_Lambda::call_13(f);
                return;
            }
            bytecode::kSucceed => {
                CodeGenerator_VisitBytecodes_Lambda::call_14(f);
                return;
            }
            bytecode::kAdvanceCurrentPosition => {
                CodeGenerator_VisitBytecodes_Lambda::call_15(f);
                return;
            }
            bytecode::kGoTo => {
                CodeGenerator_VisitBytecodes_Lambda::call_16(f);
                return;
            }
            bytecode::kLoadCurrentCharacter => {
                CodeGenerator_VisitBytecodes_Lambda::call_17(f);
                return;
            }
            bytecode::kCheckPosition => {
                CodeGenerator_VisitBytecodes_Lambda::call_18(f);
                return;
            }
            bytecode::kCheckSpecialClassRanges => {
                CodeGenerator_VisitBytecodes_Lambda::call_19(f);
                return;
            }
            bytecode::kCheckCharacter => {
                CodeGenerator_VisitBytecodes_Lambda::call_20(f);
                return;
            }
            bytecode::kCheckNotCharacter => {
                CodeGenerator_VisitBytecodes_Lambda::call_21(f);
                return;
            }
            bytecode::kCheckCharacterAfterAnd => {
                CodeGenerator_VisitBytecodes_Lambda::call_22(f);
                return;
            }
            bytecode::kCheckNotCharacterAfterAnd => {
                CodeGenerator_VisitBytecodes_Lambda::call_23(f);
                return;
            }
            bytecode::kCheckNotCharacterAfterMinusAnd => {
                CodeGenerator_VisitBytecodes_Lambda::call_24(f);
                return;
            }
            bytecode::kCheckCharacterInRange => {
                CodeGenerator_VisitBytecodes_Lambda::call_25(f);
                return;
            }
            bytecode::kCheckCharacterNotInRange => {
                CodeGenerator_VisitBytecodes_Lambda::call_26(f);
                return;
            }
            bytecode::kCheckCharacterLT => {
                CodeGenerator_VisitBytecodes_Lambda::call_27(f);
                return;
            }
            bytecode::kCheckCharacterGT => {
                CodeGenerator_VisitBytecodes_Lambda::call_28(f);
                return;
            }
            bytecode::kIfRegisterLT => {
                CodeGenerator_VisitBytecodes_Lambda::call_29(f);
                return;
            }
            bytecode::kIfRegisterGE => {
                CodeGenerator_VisitBytecodes_Lambda::call_30(f);
                return;
            }
            bytecode::kIfRegisterEqPos => {
                CodeGenerator_VisitBytecodes_Lambda::call_31(f);
                return;
            }
            bytecode::kCheckAtStart => {
                CodeGenerator_VisitBytecodes_Lambda::call_32(f);
                return;
            }
            bytecode::kCheckNotAtStart => {
                CodeGenerator_VisitBytecodes_Lambda::call_33(f);
                return;
            }
            bytecode::kCheckFixedLengthLoop => {
                CodeGenerator_VisitBytecodes_Lambda::call_34(f);
                return;
            }
            bytecode::kSetCurrentPositionFromEnd => {
                CodeGenerator_VisitBytecodes_Lambda::call_35(f);
                return;
            }
            bytecode::kBacktrack => {
                CodeGenerator_VisitBytecodes_Lambda::call_36(f);
                return;
            }
            bytecode::kLoadCurrentCharacterUnchecked => {
                CodeGenerator_VisitBytecodes_Lambda::call_37(f);
                return;
            }
            bytecode::kCheckBitInTable => {
                CodeGenerator_VisitBytecodes_Lambda::call_38(f);
                return;
            }
            bytecode::kLoad2CurrentChars => {
                CodeGenerator_VisitBytecodes_Lambda::call_39(f);
                return;
            }
            bytecode::kLoad2CurrentCharsUnchecked => {
                CodeGenerator_VisitBytecodes_Lambda::call_40(f);
                return;
            }
            bytecode::kLoad4CurrentChars => {
                CodeGenerator_VisitBytecodes_Lambda::call_41(f);
                return;
            }
            bytecode::kLoad4CurrentCharsUnchecked => {
                CodeGenerator_VisitBytecodes_Lambda::call_42(f);
                return;
            }
            bytecode::kCheck4Chars => {
                CodeGenerator_VisitBytecodes_Lambda::call_43(f);
                return;
            }
            bytecode::kCheckNot4Chars => {
                CodeGenerator_VisitBytecodes_Lambda::call_44(f);
                return;
            }
            bytecode::kAndCheck4Chars => {
                CodeGenerator_VisitBytecodes_Lambda::call_45(f);
                return;
            }
            bytecode::kAndCheckNot4Chars => {
                CodeGenerator_VisitBytecodes_Lambda::call_46(f);
                return;
            }
            bytecode::kAdvanceCpAndGoto => {
                CodeGenerator_VisitBytecodes_Lambda::call_47(f);
                return;
            }
            bytecode::kCheckNotBackRef => {
                CodeGenerator_VisitBytecodes_Lambda::call_48(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCase => {
                CodeGenerator_VisitBytecodes_Lambda::call_49(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseUnicode => {
                CodeGenerator_VisitBytecodes_Lambda::call_50(f);
                return;
            }
            bytecode::kCheckNotBackRefBackward => {
                CodeGenerator_VisitBytecodes_Lambda::call_51(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseBackward => {
                CodeGenerator_VisitBytecodes_Lambda::call_52(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseUnicodeBackward => {
                CodeGenerator_VisitBytecodes_Lambda::call_53(f);
                return;
            }
            bytecode::kSkipUntilBitInTable => {
                CodeGenerator_VisitBytecodes_Lambda::call_54(f);
                return;
            }
            bytecode::kSkipUntilCharAnd => {
                CodeGenerator_VisitBytecodes_Lambda::call_55(f);
                return;
            }
            bytecode::kSkipUntilChar => {
                CodeGenerator_VisitBytecodes_Lambda::call_56(f);
                return;
            }
            bytecode::kSkipUntilCharOrChar => {
                CodeGenerator_VisitBytecodes_Lambda::call_57(f);
                return;
            }
            bytecode::kSkipUntilGtOrNotBitInTable => {
                CodeGenerator_VisitBytecodes_Lambda::call_58(f);
                return;
            }
            bytecode::kSkipUntilOneOfMasked => {
                CodeGenerator_VisitBytecodes_Lambda::call_59(f);
                return;
            }
            bytecode::kSkipUntilOneOfMasked3 => {
                CodeGenerator_VisitBytecodes_Lambda::call_60(f);
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // static
    #[inline]
    pub unsafe fn Name_Bytecode(bytecode: Bytecode) -> *const i8 { Self::Name(Self::ToByte(bytecode)) }

    // static
    #[inline]
    pub unsafe fn Name(bytecode: u8) -> *const i8 {
        *(kBytecodeNames.p() as *const *const i8).offset(bytecode as isize)
    }

    // static
    #[inline]
    pub unsafe fn Size_Bytecode(bytecode: Bytecode) -> u8 { Self::Size(Self::ToByte(bytecode)) }

    // The interpreter asks this of bytecodes that it knows. By an index Rattle takes the number out of the table then, by a pointer that the bytecode is added to it doesn't.
    #[inline(always)]
    pub unsafe fn Size(bytecode: u8) -> u8 { (*kBytecodeSizes.p())[bytecode as usize] }

    // static
    #[inline]
    pub unsafe fn Size_BytecodeOperandType(type_: BytecodeOperandType) -> u8 {
        *(kOperandTypeSizes.p() as *const u8).offset(type_ as isize)
    }
}

pub unsafe fn op_shl(os: *mut ostream, val: RegExpMacroAssembler_StackCheckFlag) -> *mut ostream {
    match val {
        reg_exp_macro_assembler_stack_check_flag::kNoStackLimitCheck => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NoCheck".as_ptr());
        }
        reg_exp_macro_assembler_stack_check_flag::kCheckStackLimit => {
            return op_shl_char_traits_i8_i8_ptr(os, c"Check".as_ptr());
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl_StandardCharacterSet(os: *mut ostream, val: StandardCharacterSet) -> *mut ostream {
    match val {
        standard_character_set::kWhitespace => return op_shl_char_traits_i8_i8_ptr(os, c"Whitespace".as_ptr()),
        standard_character_set::kNotWhitespace => return op_shl_char_traits_i8_i8_ptr(os, c"NotWhitespace".as_ptr()),
        standard_character_set::kDigit => return op_shl_char_traits_i8_i8_ptr(os, c"Digit".as_ptr()),
        standard_character_set::kNotDigit => return op_shl_char_traits_i8_i8_ptr(os, c"NotDigit".as_ptr()),
        standard_character_set::kLineTerminator => return op_shl_char_traits_i8_i8_ptr(os, c"LineTerminator".as_ptr()),
        standard_character_set::kNotLineTerminator => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NotLineTerminator".as_ptr());
        }
        standard_character_set::kWord => return op_shl_char_traits_i8_i8_ptr(os, c"Word".as_ptr()),
        standard_character_set::kNotWord => return op_shl_char_traits_i8_i8_ptr(os, c"NotWord".as_ptr()),
        standard_character_set::kEverything => return op_shl_char_traits_i8_i8_ptr(os, c"Everything".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn RegExpBytecodeDisassembleSingle(code_base: *const u8, mut pc: *const u8) {
    rt::large!(os, StdoutStream);
    StdoutStream::ctor(os);
    let _os = rt::guard(os);
    let mut no_gc = DisallowGarbageCollection::new();
    let bytecode = Bytecodes::FromPtr(pc as *const rt::c_void);
    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, Bytecodes::Name_Bytecode(bytecode));
    Bytecodes::regexp_DispatchOnBytecode_Lambda_Bytecode_Lambda_ref_334_0b8a5(
        bytecode,
        &mut RegExpBytecodeDisassembleSingle_Lambda { os, pc: &raw mut pc, no_gc: &raw mut no_gc },
    );
    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"\n".as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RegExpBytecodeDisassembleSingle_Lambda {
    #[inline]
    pub unsafe fn call_47(this: *const Self) {
        BytecodeOperandsBase_47_5_4::detail_ForEachOperand_Lambda_Lambda_ref_214_3c2fa(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_47_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_15(this: *const Self) {
        BytecodeOperandsBase_15_5::ForEachOperand_Lambda(&mut RegExpBytecodeDisassembleSingle_Lambda_call_15_Lambda {
            os: (*this).os,
            pc: (*this).pc,
            no_gc: (*this).no_gc,
        });
    }

    #[inline]
    pub unsafe fn call_9(this: *const Self) {
        BytecodeOperandsBase_9_7_5::ForEachOperand_Lambda(&mut RegExpBytecodeDisassembleSingle_Lambda_call_9_Lambda {
            os: (*this).os,
            pc: (*this).pc,
            no_gc: (*this).no_gc,
        });
    }

    #[inline]
    pub unsafe fn call_45(this: *const Self) {
        BytecodeOperandsBase_45_2_2_4::detail_ForEachOperand_Lambda_Lambda_ref_214_c501a(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_45_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_46(this: *const Self) {
        BytecodeOperandsBase_46_2_2_4::detail_ForEachOperand_Lambda_Lambda_ref_214_80d80(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_46_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_36(this: *const Self) {
        BytecodeOperandsBase_36_0::ForEachOperand_Lambda(&mut RegExpBytecodeDisassembleSingle_Lambda_call_36_Lambda {
            os: (*this).os,
            pc: (*this).pc,
            no_gc: (*this).no_gc,
        });
    }

    #[inline]
    pub unsafe fn call_43(this: *const Self) {
        BytecodeOperandsBase_43_2_4::detail_ForEachOperand_Lambda_Lambda_ref_214_6eaf9(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_43_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_32(this: *const Self) {
        BytecodeOperandsBase_32_5_4::detail_ForEachOperand_Lambda_Lambda_ref_214_5bc86(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_32_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_38(this: *const Self) {
        BytecodeOperandsBase_38_4_10::detail_ForEachOperand_Lambda_Lambda_ref_214_f4cff(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_38_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_20(this: *const Self) {
        BytecodeOperandsBase_20_3_4::detail_ForEachOperand_Lambda_Lambda_ref_214_c546b(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_20_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_22(this: *const Self) {
        BytecodeOperandsBase_22_3_2_4::detail_ForEachOperand_Lambda_Lambda_ref_214_a75b3(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_22_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_28(this: *const Self) {
        BytecodeOperandsBase_28_3_4::detail_ForEachOperand_Lambda_Lambda_ref_214_2628a(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_28_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_25(this: *const Self) {
        BytecodeOperandsBase_25_3_3_4::detail_ForEachOperand_Lambda_Lambda_ref_214_beb27(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_25_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_27(this: *const Self) {
        BytecodeOperandsBase_27_3_4::detail_ForEachOperand_Lambda_Lambda_ref_214_8b2fe(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_27_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_26(this: *const Self) {
        BytecodeOperandsBase_26_3_3_4::detail_ForEachOperand_Lambda_Lambda_ref_214_4cf8b(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_26_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_34(this: *const Self) {
        BytecodeOperandsBase_34_4::detail_ForEachOperand_Lambda_Lambda_ref_214_baedb(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_34_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_44(this: *const Self) {
        BytecodeOperandsBase_44_2_4::detail_ForEachOperand_Lambda_Lambda_ref_214_b90c8(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_44_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_33(this: *const Self) {
        BytecodeOperandsBase_33_5_4::detail_ForEachOperand_Lambda_Lambda_ref_214_1f5a7(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_33_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_48(this: *const Self) {
        BytecodeOperandsBase_48_7_4::detail_ForEachOperand_Lambda_Lambda_ref_214_ae8d6(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_48_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_51(this: *const Self) {
        BytecodeOperandsBase_51_7_4::detail_ForEachOperand_Lambda_Lambda_ref_214_42093(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_51_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_49(this: *const Self) {
        BytecodeOperandsBase_49_7_4::detail_ForEachOperand_Lambda_Lambda_ref_214_93c03(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_49_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_52(this: *const Self) {
        BytecodeOperandsBase_52_7_4::detail_ForEachOperand_Lambda_Lambda_ref_214_cd56f(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_52_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_50(this: *const Self) {
        BytecodeOperandsBase_50_7_4::detail_ForEachOperand_Lambda_Lambda_ref_214_923f8(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_50_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_53(this: *const Self) {
        BytecodeOperandsBase_53_7_4::detail_ForEachOperand_Lambda_Lambda_ref_214_f4f37(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_53_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_21(this: *const Self) {
        BytecodeOperandsBase_21_3_4::detail_ForEachOperand_Lambda_Lambda_ref_214_fbd27(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_21_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_23(this: *const Self) {
        BytecodeOperandsBase_23_3_2_4::detail_ForEachOperand_Lambda_Lambda_ref_214_66372(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_23_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_24(this: *const Self) {
        BytecodeOperandsBase_24_3_3_3_4::detail_ForEachOperand_Lambda_Lambda_ref_214_8613d(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_24_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_18(this: *const Self) {
        BytecodeOperandsBase_18_5_4::detail_ForEachOperand_Lambda_Lambda_ref_214_0032c(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_18_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_19(this: *const Self) {
        BytecodeOperandsBase_19_9_4::detail_ForEachOperand_Lambda_Lambda_ref_214_efd65(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_19_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_8(this: *const Self) {
        BytecodeOperandsBase_8_7_7::ForEachOperand_Lambda(&mut RegExpBytecodeDisassembleSingle_Lambda_call_8_Lambda {
            os: (*this).os,
            pc: (*this).pc,
            no_gc: (*this).no_gc,
        });
    }

    #[inline]
    pub unsafe fn call_16(this: *const Self) {
        BytecodeOperandsBase_16_4::detail_ForEachOperand_Lambda_Lambda_ref_214_4f58c(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_16_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_31(this: *const Self) {
        BytecodeOperandsBase_31_7_4::detail_ForEachOperand_Lambda_Lambda_ref_214_47233(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_31_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_30(this: *const Self) {
        BytecodeOperandsBase_30_7_1_4::detail_ForEachOperand_Lambda_Lambda_ref_214_e152c(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_30_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_29(this: *const Self) {
        BytecodeOperandsBase_29_7_1_4::detail_ForEachOperand_Lambda_Lambda_ref_214_3a58f(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_29_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_39(this: *const Self) {
        BytecodeOperandsBase_39_5_6_4::detail_ForEachOperand_Lambda_Lambda_ref_214_4ab86(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_39_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_40(this: *const Self) {
        BytecodeOperandsBase_40_5::ForEachOperand_Lambda(&mut RegExpBytecodeDisassembleSingle_Lambda_call_40_Lambda {
            os: (*this).os,
            pc: (*this).pc,
            no_gc: (*this).no_gc,
        });
    }

    #[inline]
    pub unsafe fn call_41(this: *const Self) {
        BytecodeOperandsBase_41_5_6_4::detail_ForEachOperand_Lambda_Lambda_ref_214_e174b(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_41_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_42(this: *const Self) {
        BytecodeOperandsBase_42_5::ForEachOperand_Lambda(&mut RegExpBytecodeDisassembleSingle_Lambda_call_42_Lambda {
            os: (*this).os,
            pc: (*this).pc,
            no_gc: (*this).no_gc,
        });
    }

    #[inline]
    pub unsafe fn call_17(this: *const Self) {
        BytecodeOperandsBase_17_5_6_4::detail_ForEachOperand_Lambda_Lambda_ref_214_49d87(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_17_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_37(this: *const Self) {
        BytecodeOperandsBase_37_5::ForEachOperand_Lambda(&mut RegExpBytecodeDisassembleSingle_Lambda_call_37_Lambda {
            os: (*this).os,
            pc: (*this).pc,
            no_gc: (*this).no_gc,
        });
    }

    #[inline]
    pub unsafe fn call_12(this: *const Self) {
        BytecodeOperandsBase_12_7::ForEachOperand_Lambda(&mut RegExpBytecodeDisassembleSingle_Lambda_call_12_Lambda {
            os: (*this).os,
            pc: (*this).pc,
            no_gc: (*this).no_gc,
        });
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        BytecodeOperandsBase_2_4::detail_ForEachOperand_Lambda_Lambda_ref_214_4643e(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_2_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_11(this: *const Self) {
        BytecodeOperandsBase_11_7_8::ForEachOperand_Lambda(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_11_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        BytecodeOperandsBase_4_7::ForEachOperand_Lambda(&mut RegExpBytecodeDisassembleSingle_Lambda_call_4_Lambda {
            os: (*this).os,
            pc: (*this).pc,
            no_gc: (*this).no_gc,
        });
    }

    #[inline]
    pub unsafe fn call_6(this: *const Self) {
        BytecodeOperandsBase_6_7::ForEachOperand_Lambda(&mut RegExpBytecodeDisassembleSingle_Lambda_call_6_Lambda {
            os: (*this).os,
            pc: (*this).pc,
            no_gc: (*this).no_gc,
        });
    }

    #[inline]
    pub unsafe fn call_35(this: *const Self) {
        BytecodeOperandsBase_35_5::ForEachOperand_Lambda(&mut RegExpBytecodeDisassembleSingle_Lambda_call_35_Lambda {
            os: (*this).os,
            pc: (*this).pc,
            no_gc: (*this).no_gc,
        });
    }

    #[inline]
    pub unsafe fn call_7(this: *const Self) {
        BytecodeOperandsBase_7_7_1::ForEachOperand_Lambda(&mut RegExpBytecodeDisassembleSingle_Lambda_call_7_Lambda {
            os: (*this).os,
            pc: (*this).pc,
            no_gc: (*this).no_gc,
        });
    }

    #[inline]
    pub unsafe fn call_54(this: *const Self) {
        BytecodeOperandsBase_54_5_5_10_6_4_4::detail_ForEachOperand_Lambda_Lambda_ref_214_a176d(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_54_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_56(this: *const Self) {
        BytecodeOperandsBase_56_5_5_3_6_4_4::detail_ForEachOperand_Lambda_Lambda_ref_214_17028(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_56_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_55(this: *const Self) {
        BytecodeOperandsBase_55_5_5_3_2_6_4_4::detail_ForEachOperand_Lambda_Lambda_ref_214_da94c(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_55_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_57(this: *const Self) {
        BytecodeOperandsBase_57_5_5_3_3_6_4_4::detail_ForEachOperand_Lambda_Lambda_ref_214_893ad(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_57_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_58(this: *const Self) {
        BytecodeOperandsBase_58_5_5_3_10_6_4_4::detail_ForEachOperand_Lambda_Lambda_ref_214_357ca(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_58_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_60(this: *const Self) {
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::detail_ForEachOperand_Lambda_Lambda_ref_214_bd361(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_59(this: *const Self) {
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::detail_ForEachOperand_Lambda_Lambda_ref_214_ccf0f(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        BytecodeOperandsBase_3_7_5::ForEachOperand_Lambda(&mut RegExpBytecodeDisassembleSingle_Lambda_call_3_Lambda {
            os: (*this).os,
            pc: (*this).pc,
            no_gc: (*this).no_gc,
        });
    }

    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        BytecodeOperandsBase_5_7::ForEachOperand_Lambda(&mut RegExpBytecodeDisassembleSingle_Lambda_call_5_Lambda {
            os: (*this).os,
            pc: (*this).pc,
            no_gc: (*this).no_gc,
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_5_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_45_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_28_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_12_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_37_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_36_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_19_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_27_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_18_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_54_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_6_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_25_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_22_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_40_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_47_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_11_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_50_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_35_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_15_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_23_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_43_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_38_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_3_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_56_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_42_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_24_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_31_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_48_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_21_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_34_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_30_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_29_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_4_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_39_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_53_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_57_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_58_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_41_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_52_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_55_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_26_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_16_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_8_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_20_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_51_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_9_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_33_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_7_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_44_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_32_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_2_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_46_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_49_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_17_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_47_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_47_5_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_47_5_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_47_5_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_47_5_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_15_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_15_5::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_15_5::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_9_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_9_7_5::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_9_7_5::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_9_7_5::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_9_7_5::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_45_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_45_2_2_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_45_2_2_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_45_2_2_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_45_2_2_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_45_2_2_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_45_2_2_4::Get_2(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_46_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_46_2_2_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_46_2_2_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_46_2_2_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_46_2_2_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_46_2_2_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_46_2_2_4::Get_2(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_36_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_36_0::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_36_0::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_43_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_43_2_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_43_2_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_43_2_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_43_2_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_32_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_32_5_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_32_5_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_32_5_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_32_5_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_38_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_38_4_10::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_38_4_10::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_38_4_10::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_38_4_10::Get_1(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            crate::src::utils::ostreams::op_shl(
                (*this).os as *mut ostream,
                &AsHex::new(*val.offset(i as isize) as usize, 2, false),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_20_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_20_3_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_20_3_4::Get_0(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_20_3_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_20_3_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_22_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_22_3_2_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_22_3_2_4::Get_0(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_22_3_2_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_22_3_2_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_22_3_2_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_22_3_2_4::Get_2(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_28_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_28_3_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_28_3_4::Get_0(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_28_3_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_28_3_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_25_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_25_3_3_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_25_3_3_4::Get_0(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_25_3_3_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_25_3_3_4::Get_2(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_25_3_3_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_25_3_3_4::Get_1(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_27_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_27_3_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_27_3_4::Get_0(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_27_3_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_27_3_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_26_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_26_3_3_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_26_3_3_4::Get_0(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_26_3_3_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_26_3_3_4::Get_2(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_26_3_3_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_26_3_3_4::Get_1(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_34_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_34_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_34_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_44_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_44_2_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_44_2_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_44_2_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_44_2_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_33_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_33_5_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_33_5_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_33_5_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_33_5_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_48_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_48_7_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_48_7_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_48_7_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_48_7_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_51_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_51_7_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_51_7_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_51_7_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_51_7_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_49_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_49_7_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_49_7_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_49_7_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_49_7_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_52_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_52_7_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_52_7_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_52_7_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_52_7_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_50_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_50_7_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_50_7_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_50_7_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_50_7_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_53_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_53_7_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_53_7_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_53_7_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_53_7_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_21_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_21_3_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_21_3_4::Get_0(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_21_3_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_21_3_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_23_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_23_3_2_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_23_3_2_4::Get_0(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_23_3_2_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_23_3_2_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_23_3_2_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_23_3_2_4::Get_2(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_24_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_24_3_3_3_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_24_3_3_3_4::Get_0(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_24_3_3_3_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_24_3_3_3_4::Get_2(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_24_3_3_3_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_24_3_3_3_4::Get_1(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_24_3_3_3_4::Name(3),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_24_3_3_3_4::Get_3(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_18_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_18_5_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_18_5_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_18_5_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_18_5_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_19_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_19_9_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_19_9_4::Get_0(*(*this).pc, *(*this).no_gc);
        op_shl_StandardCharacterSet((*this).os as *mut ostream, val);
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_19_9_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_19_9_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_8_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_8_7_7::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_8_7_7::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_8_7_7::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_8_7_7::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_16_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_16_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_16_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_31_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_31_7_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_31_7_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_31_7_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_31_7_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_30_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_30_7_1_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_30_7_1_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_30_7_1_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_30_7_1_4::Get_2(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_30_7_1_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_30_7_1_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_29_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_29_7_1_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_29_7_1_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_29_7_1_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_29_7_1_4::Get_2(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_29_7_1_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_29_7_1_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_39_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_39_5_6_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_39_5_6_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_39_5_6_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_39_5_6_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_39_5_6_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_39_5_6_4::Get_2(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_40_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_40_5::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_40_5::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_41_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_41_5_6_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_41_5_6_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_41_5_6_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_41_5_6_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_41_5_6_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_41_5_6_4::Get_2(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_42_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_42_5::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_42_5::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_17_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_17_5_6_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_17_5_6_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_17_5_6_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_17_5_6_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_17_5_6_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_17_5_6_4::Get_2(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_37_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_37_5::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_37_5::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_12_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_12_7::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_12_7::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_2_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_11_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_11_7_8::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_11_7_8::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_11_7_8::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_11_7_8::Get_1(*(*this).pc, *(*this).no_gc);
        op_shl((*this).os as *mut ostream, val);
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_4_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_4_7::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_4_7::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_6_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_6_7::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_6_7::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_35_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_35_5::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_35_5::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_7_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_7_7_1::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_7_7_1::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_7_7_1::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_7_7_1::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_54_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_54_5_5_10_6_4_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_54_5_5_10_6_4_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_54_5_5_10_6_4_4::Name(3),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_54_5_5_10_6_4_4::Get_3(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_54_5_5_10_6_4_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_54_5_5_10_6_4_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_54_5_5_10_6_4_4::Name(4),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_54_5_5_10_6_4_4::Get_4(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_54_5_5_10_6_4_4::Name(5),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_54_5_5_10_6_4_4::Get_5(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_54_5_5_10_6_4_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_54_5_5_10_6_4_4::Get_2(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            crate::src::utils::ostreams::op_shl(
                (*this).os as *mut ostream,
                &AsHex::new(*val.offset(i as isize) as usize, 2, false),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_56_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_56_5_5_3_6_4_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_56_5_5_3_6_4_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_56_5_5_3_6_4_4::Name(3),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_56_5_5_3_6_4_4::Get_3(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_56_5_5_3_6_4_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_56_5_5_3_6_4_4::Get_2(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_56_5_5_3_6_4_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_56_5_5_3_6_4_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_56_5_5_3_6_4_4::Name(4),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_56_5_5_3_6_4_4::Get_4(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_56_5_5_3_6_4_4::Name(5),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_56_5_5_3_6_4_4::Get_5(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_55_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_55_5_5_3_2_6_4_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_55_5_5_3_2_6_4_4::Name(4),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_4(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_55_5_5_3_2_6_4_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_2(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_55_5_5_3_2_6_4_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_55_5_5_3_2_6_4_4::Name(3),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_3(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_55_5_5_3_2_6_4_4::Name(5),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_5(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_6(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_55_5_5_3_2_6_4_4::Name(6),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_6(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_57_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_57_5_5_3_3_6_4_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_57_5_5_3_3_6_4_4::Name(4),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_4(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_57_5_5_3_3_6_4_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_2(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_57_5_5_3_3_6_4_4::Name(3),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_3(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_57_5_5_3_3_6_4_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_57_5_5_3_3_6_4_4::Name(5),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_5(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_6(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_57_5_5_3_3_6_4_4::Name(6),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_6(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_58_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_58_5_5_3_10_6_4_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_58_5_5_3_10_6_4_4::Name(4),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_4(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_58_5_5_3_10_6_4_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_2(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_58_5_5_3_10_6_4_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_58_5_5_3_10_6_4_4::Name(5),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_5(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_6(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_58_5_5_3_10_6_4_4::Name(6),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_6(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_58_5_5_3_10_6_4_4::Name(3),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_3(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            crate::src::utils::ostreams::op_shl(
                (*this).os as *mut ostream,
                &AsHex::new(*val.offset(i as isize) as usize, 2, false),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_60_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_2(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            crate::src::utils::ostreams::op_shl(
                (*this).os as *mut ostream,
                &AsHex::new(*val.offset(i as isize) as usize, 2, false),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(3),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_3(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(5),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_5(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(4),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_4(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_6(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(6),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_6(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_7(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(7),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_7(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_8(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(8),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_8(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_9(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(9),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_9(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_10(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(10),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_10(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_11(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(11),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_11(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_12(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(12),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_12(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_13(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(13),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_13(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_14(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(14),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_14(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_15(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(15),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_15(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_16(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(16),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_16(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_17(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(17),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_17(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_18(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(18),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_18(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_19(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(19),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_19(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_59_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_2(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Name(3),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_3(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Name(5),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_5(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_7(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Name(7),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_7(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_6(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Name(6),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_6(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_8(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Name(8),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_8(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Name(4),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_4(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_11(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Name(11),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_11(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_9(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Name(9),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_9(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_10(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Name(10),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_10(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_3_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_3_7_5::Name(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_3_7_5::Get_1(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_3_7_5::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_3_7_5::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_5_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_5_7::Name(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_5_7::Get_0(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

pub unsafe fn RegExpBytecodeDisassemble(code_base: *const u8, length: u32, pattern: *const i8) {
    PrintF(c"[generated bytecode for regexp pattern: '%s']\n".as_ptr(), rt::va!(pattern));
    let mut offset: u32 = 0;
    // TODO(pthier): Consider using the BytecodeIterator.
    while offset < length {
        let pc: *const u8 = code_base.offset(offset as isize);
        PrintF(c"%p  %4x  ".as_ptr(), rt::va!(pc, offset));
        RegExpBytecodeDisassembleSingle(code_base, pc);
        offset = offset.wrapping_add(Bytecodes::Size_Bytecode(Bytecodes::FromPtr(pc as *const rt::c_void)) as u32);
    }
}

pub type BytecodeOperandType = u8;
pub mod bytecode_operand_type {
    pub const kInt16: u8 = 0;
    pub const kInt32: u8 = 1;
    pub const kUint32: u8 = 2;
    pub const kChar: u8 = 3;
    pub const kJumpTarget: u8 = 4;
    pub const kOffset: u8 = 5;
    pub const kBoundsCheckOffset: u8 = 6;
    pub const kRegister: u8 = 7;
    pub const kStackCheckFlag: u8 = 8;
    pub const kStandardCharacterSet: u8 = 9;
    pub const kBitTable: u8 = 10;
}

pub type Bytecode = u8;
pub mod bytecode {
    pub const kBreak: u8 = 0;
    pub const kPushCurrentPosition: u8 = 1;
    pub const kPushBacktrack: u8 = 2;
    pub const kWriteCurrentPositionToRegister: u8 = 3;
    pub const kReadCurrentPositionFromRegister: u8 = 4;
    pub const kWriteStackPointerToRegister: u8 = 5;
    pub const kReadStackPointerFromRegister: u8 = 6;
    pub const kSetRegister: u8 = 7;
    pub const kClearRegisters: u8 = 8;
    pub const kAdvanceRegister: u8 = 9;
    pub const kPopCurrentPosition: u8 = 10;
    pub const kPushRegister: u8 = 11;
    pub const kPopRegister: u8 = 12;
    pub const kFail: u8 = 13;
    pub const kSucceed: u8 = 14;
    pub const kAdvanceCurrentPosition: u8 = 15;
    pub const kGoTo: u8 = 16;
    pub const kLoadCurrentCharacter: u8 = 17;
    pub const kCheckPosition: u8 = 18;
    pub const kCheckSpecialClassRanges: u8 = 19;
    pub const kCheckCharacter: u8 = 20;
    pub const kCheckNotCharacter: u8 = 21;
    pub const kCheckCharacterAfterAnd: u8 = 22;
    pub const kCheckNotCharacterAfterAnd: u8 = 23;
    pub const kCheckNotCharacterAfterMinusAnd: u8 = 24;
    pub const kCheckCharacterInRange: u8 = 25;
    pub const kCheckCharacterNotInRange: u8 = 26;
    pub const kCheckCharacterLT: u8 = 27;
    pub const kCheckCharacterGT: u8 = 28;
    pub const kIfRegisterLT: u8 = 29;
    pub const kIfRegisterGE: u8 = 30;
    pub const kIfRegisterEqPos: u8 = 31;
    pub const kCheckAtStart: u8 = 32;
    pub const kCheckNotAtStart: u8 = 33;
    pub const kCheckFixedLengthLoop: u8 = 34;
    pub const kSetCurrentPositionFromEnd: u8 = 35;
    pub const kBacktrack: u8 = 36;
    pub const kLoadCurrentCharacterUnchecked: u8 = 37;
    pub const kCheckBitInTable: u8 = 38;
    pub const kLoad2CurrentChars: u8 = 39;
    pub const kLoad2CurrentCharsUnchecked: u8 = 40;
    pub const kLoad4CurrentChars: u8 = 41;
    pub const kLoad4CurrentCharsUnchecked: u8 = 42;
    pub const kCheck4Chars: u8 = 43;
    pub const kCheckNot4Chars: u8 = 44;
    pub const kAndCheck4Chars: u8 = 45;
    pub const kAndCheckNot4Chars: u8 = 46;
    pub const kAdvanceCpAndGoto: u8 = 47;
    pub const kCheckNotBackRef: u8 = 48;
    pub const kCheckNotBackRefNoCase: u8 = 49;
    pub const kCheckNotBackRefNoCaseUnicode: u8 = 50;
    pub const kCheckNotBackRefBackward: u8 = 51;
    pub const kCheckNotBackRefNoCaseBackward: u8 = 52;
    pub const kCheckNotBackRefNoCaseUnicodeBackward: u8 = 53;
    pub const kSkipUntilBitInTable: u8 = 54;
    pub const kSkipUntilCharAnd: u8 = 55;
    pub const kSkipUntilChar: u8 = 56;
    pub const kSkipUntilCharOrChar: u8 = 57;
    pub const kSkipUntilGtOrNotBitInTable: u8 = 58;
    pub const kSkipUntilOneOfMasked: u8 = 59;
    pub const kSkipUntilOneOfMasked3: u8 = 60;
    pub const kLast: u8 = (-1i32
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1) as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bytecodes {
    pub _empty: u8,
}

impl Bytecodes {
    pub const kCount: i32 = bytecode::kLast as i32 + 1;

    #[inline]
    pub unsafe fn ToByte(bc: Bytecode) -> u8 { bc }

    #[inline]
    pub unsafe fn FromByte(byte: u8) -> Bytecode { byte }

    // Extract the bytecode from the given `ptr`, which must point at the
    // word32-aligned region containing the bytecode. Endian-ness independent.
    #[inline]
    pub unsafe fn FromPtr(ptr: *const rt::c_void) -> Bytecode { Self::FromByte(*(ptr as *const u8)) }

    #[inline]
    pub unsafe fn IsValid(byte: u8) -> bool { (byte as i32) < Self::kCount }

    #[inline]
    pub unsafe fn IsValidJumpTarget(byte: u8) -> bool {
        Self::IsValid(byte) && Self::FromByte(byte) != bytecode::kBreak
    }
}
