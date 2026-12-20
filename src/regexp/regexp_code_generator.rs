// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-code-generator.cc, src/regexp/regexp-code-generator.h

use crate::imports::cout;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::label::Label;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{allocation_type, kBitsPerByte, kTaggedAligned};
use crate::src::copies::base::flags::Flags;
use crate::src::copies::base::logging::CmpLTImpl_u32_u32;
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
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
    __tuple_impl_ee85, __tuple_impl_f03d, __tuple_impl_f1d4, __tuple_impl_f527, __tuple_impl_fab5, apply_Lambda_02e9,
    apply_Lambda_0bd8, apply_Lambda_0e7e, apply_Lambda_147a, apply_Lambda_1a89, apply_Lambda_1d6e, apply_Lambda_21ba,
    apply_Lambda_2408, apply_Lambda_2cbc, apply_Lambda_2ed1, apply_Lambda_36f5, apply_Lambda_382a, apply_Lambda_42b0,
    apply_Lambda_4480, apply_Lambda_452e, apply_Lambda_4b94, apply_Lambda_5bc9, apply_Lambda_5f0b, apply_Lambda_5f88,
    apply_Lambda_6109, apply_Lambda_65b9, apply_Lambda_682a, apply_Lambda_6bbb, apply_Lambda_7587, apply_Lambda_75b6,
    apply_Lambda_7b44, apply_Lambda_7f07, apply_Lambda_81f9, apply_Lambda_8267, apply_Lambda_8d2d, apply_Lambda_8e35,
    apply_Lambda_931d, apply_Lambda_96ae, apply_Lambda_9747, apply_Lambda_97f6, apply_Lambda_9946, apply_Lambda_9a05,
    apply_Lambda_9b92, apply_Lambda_a192, apply_Lambda_a6d2, apply_Lambda_ae28, apply_Lambda_b200, apply_Lambda_be0f,
    apply_Lambda_c393, apply_Lambda_c664, apply_Lambda_cb08, apply_Lambda_d09a, apply_Lambda_d80f, apply_Lambda_d816,
    apply_Lambda_db59, apply_Lambda_dbf7, apply_Lambda_ddae, apply_Lambda_eb8b, apply_Lambda_ed3f, apply_Lambda_ee45,
    apply_Lambda_eedd, get_0_Label_ptr_1102, get_0_Label_ptr_ZoneVector_u8, get_0_StandardCharacterSet_Label_ptr_1102,
    get_0_i16, get_0_i16_Label_ptr, get_0_i16_i16_7c71, get_0_i16_i16_a5ec, get_0_i16_i16_u16_a6ca,
    get_0_i16_i16_u16_bf72, get_0_i16_i16_u16_cff4, get_0_i16_i16_u16_e362, get_0_i16_i16_u32_702e,
    get_0_i16_i32_Label_ptr, get_0_u16, get_0_u16_Label_ptr_1102, get_0_u16_StackCheckFlag, get_0_u16_i16,
    get_0_u16_i32, get_0_u16_i32_Label_ptr, get_0_u16_u16, get_0_u16_u16_Label_ptr_1102,
    get_0_u16_u16_u16_Label_ptr_1102, get_0_u16_u32_Label_ptr, get_0_u32_Label_ptr_1102, get_0_u32_u32_Label_ptr_1102,
    get_10_i16_i16_f3b9, get_10_i16_i16_u32_9c63, get_11_i16_i16_206a, get_11_i16_i16_u32_0eb7, get_12_i16_i16_389b,
    get_13_i16_i16_0607, get_14_i16_i16_6e59, get_15_i16_i16_a68e, get_16_i16_i16_e0ac, get_17_i16_i16_91a0,
    get_18_i16_i16_f000, get_19_i16_i16_80a8, get_1_Label_ptr_ZoneVector_u8, get_1_StandardCharacterSet_Label_ptr_1102,
    get_1_i16_Label_ptr, get_1_i16_i16_1c3a, get_1_i16_i16_98f9, get_1_i16_i16_u16_0af3, get_1_i16_i16_u16_57bb,
    get_1_i16_i16_u16_6c9d, get_1_i16_i16_u16_b3b5, get_1_i16_i16_u32_ca62, get_1_i16_i32_Label_ptr,
    get_1_u16_Label_ptr_1102, get_1_u16_StackCheckFlag, get_1_u16_i16, get_1_u16_i32, get_1_u16_i32_Label_ptr,
    get_1_u16_u16, get_1_u16_u16_Label_ptr_1102, get_1_u16_u16_u16_Label_ptr_1102, get_1_u16_u32_Label_ptr,
    get_1_u32_Label_ptr_1102, get_1_u32_u32_Label_ptr_1102, get_2_i16_i16_48d0, get_2_i16_i16_ec1d,
    get_2_i16_i16_u16_4749, get_2_i16_i16_u16_9e47, get_2_i16_i16_u16_a290, get_2_i16_i16_u16_ca12,
    get_2_i16_i16_u32_ef3e, get_2_i16_i32_Label_ptr, get_2_u16_i32_Label_ptr, get_2_u16_u16_Label_ptr_1102,
    get_2_u16_u16_u16_Label_ptr_1102, get_2_u16_u32_Label_ptr, get_2_u32_u32_Label_ptr_1102, get_3_i16_i16_45fa,
    get_3_i16_i16_b5e3, get_3_i16_i16_u16_1d16, get_3_i16_i16_u16_67e5, get_3_i16_i16_u16_84a6, get_3_i16_i16_u16_e052,
    get_3_i16_i16_u32_52f1, get_3_u16_u16_u16_Label_ptr_1102, get_4_i16_i16_881a, get_4_i16_i16_be3e,
    get_4_i16_i16_u16_22cd, get_4_i16_i16_u16_4d12, get_4_i16_i16_u16_870f, get_4_i16_i16_u16_eaf0,
    get_4_i16_i16_u32_5825, get_5_i16_i16_3abe, get_5_i16_i16_72ff, get_5_i16_i16_u16_0698, get_5_i16_i16_u16_0d5a,
    get_5_i16_i16_u16_1758, get_5_i16_i16_u16_1a21, get_5_i16_i16_u32_5c00, get_6_i16_i16_a1f6, get_6_i16_i16_u16_3944,
    get_6_i16_i16_u16_49bf, get_6_i16_i16_u16_c32c, get_6_i16_i16_u32_b3b3, get_7_i16_i16_f3d6, get_7_i16_i16_u32_1532,
    get_8_i16_i16_f666, get_8_i16_i16_u32_8239, get_9_i16_i16_0b49, get_9_i16_i16_u32_03a0, make_tuple_Label_ptr,
    make_tuple_Label_ptr_ZoneVector_u8, make_tuple_StandardCharacterSet_Label_ptr, make_tuple_i16,
    make_tuple_i16_Label_ptr, make_tuple_i16_i16_37ed, make_tuple_i16_i16_658a, make_tuple_i16_i16_u16_09b7,
    make_tuple_i16_i16_u16_i32_669a, make_tuple_i16_i16_u16_u16_6534, make_tuple_i16_i16_u16_u32_98b8,
    make_tuple_i16_i16_u32_u32_a5a6, make_tuple_i16_i32_Label_ptr, make_tuple_u16, make_tuple_u16_Label_ptr,
    make_tuple_u16_StackCheckFlag, make_tuple_u16_i16, make_tuple_u16_i32, make_tuple_u16_i32_Label_ptr,
    make_tuple_u16_u16, make_tuple_u16_u16_Label_ptr, make_tuple_u16_u16_u16_Label_ptr, make_tuple_u16_u32_Label_ptr,
    make_tuple_u32_Label_ptr, make_tuple_u32_u32_Label_ptr, tuple_06aa, tuple_0b2f, tuple_1b0e, tuple_1cf7, tuple_24c6,
    tuple_27af, tuple_30e5, tuple_396f, tuple_49dd, tuple_5491, tuple_63be, tuple_65e8, tuple_6df8, tuple_6eba,
    tuple_8173, tuple_8474, tuple_8562, tuple_8601, tuple_Label_ptr, tuple_Label_ptr_ZoneVector_u8,
    tuple_StandardCharacterSet_Label_ptr, tuple_a53f, tuple_a6ac, tuple_a801, tuple_ab11, tuple_ad12, tuple_b53e,
    tuple_be60, tuple_bf85, tuple_c3a7, tuple_d13f, tuple_d4ed, tuple_d7c3, tuple_dcce, tuple_def0, tuple_df3f,
    tuple_e09b, tuple_eb78, tuple_ee69, tuple_ee9b, tuple_eecd, tuple_efd7, tuple_f16a, tuple_f406, tuple_fb5d,
    tuple_fdaf, tuple_i16, tuple_i16_Label_ptr, tuple_i16_i16_586d, tuple_i16_i16_8909, tuple_i16_i16_u16_50c0,
    tuple_i16_i16_u16_i32_318b, tuple_i16_i16_u16_u16_381b, tuple_i16_i16_u16_u32_186c, tuple_i16_i16_u32_u32_35e8,
    tuple_i16_i32_Label_ptr, tuple_u16, tuple_u16_Label_ptr, tuple_u16_StackCheckFlag, tuple_u16_i16, tuple_u16_i32,
    tuple_u16_i32_Label_ptr, tuple_u16_u16, tuple_u16_u16_Label_ptr, tuple_u16_u16_u16_Label_ptr,
    tuple_u16_u32_Label_ptr, tuple_u32_Label_ptr, tuple_u32_u32_Label_ptr,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{
    DirectHandle_Code, DirectHandle_RegExpData, DirectHandle_TrustedByteArray, Handle_ByteArray,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::CheckedCast_Code_HeapObject_DirectHandle;
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_ByteArray_u8;
use crate::src::regexp::regexp_ast::StandardCharacterSet;
use crate::src::regexp::regexp_bytecode_iterator::BytecodeIterator;
use crate::src::regexp::regexp_bytecodes::{
    BytecodeOperandsBase_11_7_8, BytecodeOperandsBase_12_7, BytecodeOperandsBase_15_5, BytecodeOperandsBase_16_4,
    BytecodeOperandsBase_17_5_6_4, BytecodeOperandsBase_18_5_4, BytecodeOperandsBase_19_9_4,
    BytecodeOperandsBase_20_3_4, BytecodeOperandsBase_21_3_4, BytecodeOperandsBase_22_3_2_4,
    BytecodeOperandsBase_23_3_2_4, BytecodeOperandsBase_24_3_3_3_4, BytecodeOperandsBase_25_3_3_4,
    BytecodeOperandsBase_26_3_3_4, BytecodeOperandsBase_27_3_4, BytecodeOperandsBase_28_3_4,
    BytecodeOperandsBase_29_7_1_4, BytecodeOperandsBase_2_4, BytecodeOperandsBase_30_7_1_4,
    BytecodeOperandsBase_31_7_4, BytecodeOperandsBase_32_5_4, BytecodeOperandsBase_33_5_4, BytecodeOperandsBase_34_4,
    BytecodeOperandsBase_35_5, BytecodeOperandsBase_36_0, BytecodeOperandsBase_37_5, BytecodeOperandsBase_38_4_10,
    BytecodeOperandsBase_39_5_6_4, BytecodeOperandsBase_3_7_5, BytecodeOperandsBase_40_5,
    BytecodeOperandsBase_41_5_6_4, BytecodeOperandsBase_42_5, BytecodeOperandsBase_43_2_4, BytecodeOperandsBase_44_2_4,
    BytecodeOperandsBase_45_2_2_4, BytecodeOperandsBase_46_2_2_4, BytecodeOperandsBase_47_5_4,
    BytecodeOperandsBase_48_7_4, BytecodeOperandsBase_49_7_4, BytecodeOperandsBase_4_7, BytecodeOperandsBase_50_7_4,
    BytecodeOperandsBase_51_7_4, BytecodeOperandsBase_52_7_4, BytecodeOperandsBase_53_7_4,
    BytecodeOperandsBase_54_5_5_10_6_4_4, BytecodeOperandsBase_55_5_5_3_2_6_4_4, BytecodeOperandsBase_56_5_5_3_6_4_4,
    BytecodeOperandsBase_57_5_5_3_3_6_4_4, BytecodeOperandsBase_58_5_5_3_10_6_4_4,
    BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4, BytecodeOperandsBase_5_7,
    BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1, BytecodeOperandsBase_6_7, BytecodeOperandsBase_7_7_1,
    BytecodeOperandsBase_8_7_7, BytecodeOperandsBase_9_7_5, Bytecodes,
};
use crate::src::regexp::regexp_error::{Error, error};
use crate::src::regexp::regexp_macro_assembler::{
    RegExpMacroAssembler, RegExpMacroAssembler_SkipUntilOneOfMasked3Args, RegExpMacroAssembler_StackCheckFlag,
    RegExpMacroAssembler_vtable,
};
use crate::src::utils::bit_vector::BitVector;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector_u8;

impl CodeGenerator {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        masm: *mut RegExpMacroAssembler,
        bytecode: DirectHandle_TrustedByteArray,
    ) {
        (*this).isolate_ = isolate;
        Zone::ctor(&raw mut (*this).zone_, Isolate::allocator((*this).isolate_), c"CodeGenerator".as_ptr());
        (*this).masm_ = masm;
        (*this).bytecode_ = bytecode;
        BytecodeIterator::ctor(&raw mut (*this).iter_, (*this).bytecode_);
        (*this).labels_ = Zone::AllocateArray_Label_Label_array(
            &raw mut (*this).zone_,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*this).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )) as usize,
        );
        BitVector::ctor_i32(
            &raw mut (*this).jump_targets_,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*this).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )) as i32,
            &raw mut (*this).zone_,
        );
        BitVector::ctor_i32(
            &raw mut (*this).indirect_jump_targets_,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*this).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )) as i32,
            &raw mut (*this).zone_,
        );
        (*this).has_unsupported_bytecode_ = false;
    }

    pub unsafe fn Assemble(this: *mut Self, re_data: DirectHandle_RegExpData, flags: Flags) -> CodeGenerator_Result_ {
        Self::PreVisitBytecodes(this);
        BytecodeIterator::reset(&raw mut (*this).iter_);
        Self::VisitBytecodes(this);
        if (*this).has_unsupported_bytecode_ {
            return CodeGenerator_Result_::UnsupportedBytecode();
        }
        let code = CheckedCast_Code_HeapObject_DirectHandle(
            ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).GetCode)(
                (*this).masm_,
                rt::same_bytes(re_data),
                rt::same_bytes(flags),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        CodeGenerator_Result_::new_DirectHandle_Code(code)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_47_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_47_5_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_47_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_47_5_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_15_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_15_5::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_9_1(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_9_7_5::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_9_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_9_7_5::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_45_0(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_45_2_2_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_45_1(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_45_2_2_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_45_2(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_45_2_2_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_46_0(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_46_2_2_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_46_1(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_46_2_2_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_46_2(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_46_2_2_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_36_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_36_0::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_43_0(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_43_2_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_43_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_43_2_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_32_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_32_5_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_32_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_32_5_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_38_0(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_38_4_10::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_38_1(ret: *mut ZoneVector_u8, this: *mut Self) {
        let mut value = rt::room!(ZoneVector_u8);
        BytecodeOperandsBase_38_4_10::Get_1_DirectHandle_TrustedByteArray(
            &raw mut value,
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        ZoneVector_u8::internal_ctor_ZoneVector_u8_ref_0e736(ret, &raw mut value);
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_20_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_20_3_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_20_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_20_3_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_22_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_22_3_2_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_22_1(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_22_3_2_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_22_2(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_22_3_2_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_28_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_28_3_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_28_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_28_3_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_25_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_25_3_3_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_25_2(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_25_3_3_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_25_1(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_25_3_3_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_27_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_27_3_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_27_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_27_3_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_26_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_26_3_3_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_26_2(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_26_3_3_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_26_1(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_26_3_3_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_34_0(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_34_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_44_0(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_44_2_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_44_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_44_2_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_33_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_33_5_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_33_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_33_5_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_48_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_48_7_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_48_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_48_7_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_51_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_51_7_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_51_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_51_7_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_49_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_49_7_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_49_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_49_7_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_52_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_52_7_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_52_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_52_7_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_50_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_50_7_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_50_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_50_7_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_53_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_53_7_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_53_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_53_7_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_21_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_21_3_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_21_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_21_3_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_23_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_23_3_2_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_23_1(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_23_3_2_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_23_2(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_23_3_2_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_24_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_24_3_3_3_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_24_2(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_24_3_3_3_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_24_1(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_24_3_3_3_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_24_3(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_24_3_3_3_4::Get_3_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_18_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_18_5_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_18_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_18_5_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_19_0(this: *mut Self) -> StandardCharacterSet {
        let value = BytecodeOperandsBase_19_9_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_19_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_19_9_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_8_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_8_7_7::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_8_1(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_8_7_7::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_16_0(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_16_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_31_1(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_31_7_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_31_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_31_7_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_30_1(this: *mut Self) -> i32 {
        let value = BytecodeOperandsBase_30_7_1_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_30_2(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_30_7_1_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_30_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_30_7_1_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_29_1(this: *mut Self) -> i32 {
        let value = BytecodeOperandsBase_29_7_1_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_29_2(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_29_7_1_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_29_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_29_7_1_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_39_1(this: *mut Self) -> i32 {
        let value = BytecodeOperandsBase_39_5_6_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_39_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_39_5_6_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_39_2(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_39_5_6_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_40_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_40_5::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_41_1(this: *mut Self) -> i32 {
        let value = BytecodeOperandsBase_41_5_6_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_41_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_41_5_6_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_41_2(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_41_5_6_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_42_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_42_5::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_17_1(this: *mut Self) -> i32 {
        let value = BytecodeOperandsBase_17_5_6_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_17_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_17_5_6_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_17_2(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_17_5_6_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_37_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_37_5::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_12_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_12_7::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_2_0(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_2_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_11_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_11_7_8::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_11_1(this: *mut Self) -> RegExpMacroAssembler_StackCheckFlag {
        let value = BytecodeOperandsBase_11_7_8::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_4_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_4_7::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_6_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_6_7::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_35_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_35_5::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_7_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_7_7_1::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_7_1(this: *mut Self) -> i32 {
        let value = BytecodeOperandsBase_7_7_1::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_54_1(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_54_5_5_10_6_4_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_54_3(this: *mut Self) -> i32 {
        let value = BytecodeOperandsBase_54_5_5_10_6_4_4::Get_3_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_54_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_54_5_5_10_6_4_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_54_4(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_54_5_5_10_6_4_4::Get_4_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_54_5(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_54_5_5_10_6_4_4::Get_5_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_54_2(ret: *mut ZoneVector_u8, this: *mut Self) {
        let mut value = rt::room!(ZoneVector_u8);
        BytecodeOperandsBase_54_5_5_10_6_4_4::Get_2_DirectHandle_TrustedByteArray(
            &raw mut value,
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        ZoneVector_u8::internal_ctor_ZoneVector_u8_ref_0e736(ret, &raw mut value);
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_56_1(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_56_5_5_3_6_4_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_56_3(this: *mut Self) -> i32 {
        let value = BytecodeOperandsBase_56_5_5_3_6_4_4::Get_3_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_56_2(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_56_5_5_3_6_4_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_56_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_56_5_5_3_6_4_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_56_4(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_56_5_5_3_6_4_4::Get_4_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_56_5(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_56_5_5_3_6_4_4::Get_5_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_55_1(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_55_4(this: *mut Self) -> i32 {
        let value = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_4_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_55_2(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_55_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_55_3(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_3_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_55_5(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_5_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_55_6(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_6_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_57_1(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_57_4(this: *mut Self) -> i32 {
        let value = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_4_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_57_2(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_57_3(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_3_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_57_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_57_5(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_5_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_57_6(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_6_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_58_1(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_58_4(this: *mut Self) -> i32 {
        let value = BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_4_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_58_2(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_58_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_58_5(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_5_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_58_6(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_6_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_58_3(ret: *mut ZoneVector_u8, this: *mut Self) {
        let mut value = rt::room!(ZoneVector_u8);
        BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_3_DirectHandle_TrustedByteArray(
            &raw mut value,
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        ZoneVector_u8::internal_ctor_ZoneVector_u8_ref_0e736(ret, &raw mut value);
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_1(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_2(ret: *mut ZoneVector_u8, this: *mut Self) {
        let mut value = rt::room!(ZoneVector_u8);
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_2_DirectHandle_TrustedByteArray(
            &raw mut value,
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        ZoneVector_u8::internal_ctor_ZoneVector_u8_ref_0e736(ret, &raw mut value);
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_3(this: *mut Self) -> i32 {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_3_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_5(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_5_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_4(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_4_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_6(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_6_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_7(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_7_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_8(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_8_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_9(this: *mut Self) -> i32 {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_9_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_10(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_10_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_11(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_11_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_12(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_12_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_13(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_13_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_14(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_14_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_15(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_15_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_16(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_16_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_17(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_17_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_18(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_18_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_19(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_19_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_59_1(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_59_2(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_2_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_59_3(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_3_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_59_5(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_5_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_59_7(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_7_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_59_0(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_59_6(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_6_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_59_8(this: *mut Self) -> u32 {
        let value = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_8_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_59_4(this: *mut Self) -> i32 {
        let value = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_4_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_59_11(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_11_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_59_9(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_9_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_59_10(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_10_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_3_1(this: *mut Self) -> i16 {
        let value = BytecodeOperandsBase_3_7_5::Get_1_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_3_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_3_7_5::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_5_0(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_5_7::Get_0_DirectHandle_TrustedByteArray(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_47(this: *mut Self) -> tuple_i16_Label_ptr {
        let filtered_ops = tuple_e09b { __base_: __tuple_impl_6ac1 { _empty: 0 } };
        apply_Lambda_be0f(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_47_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_15(this: *mut Self) -> tuple_i16 {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_939ff { __base_: __tuple_impl_9a02 { _empty: 0 } };
        apply_Lambda_ddae(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_15_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_9(this: *mut Self) -> tuple_u16_i16 {
        let filtered_ops = tuple_8562 { __base_: __tuple_impl_f1d4 { _empty: 0 } };
        apply_Lambda_c664(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_9_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_45(this: *mut Self) -> tuple_u32_u32_Label_ptr {
        let filtered_ops = tuple_ab11 { __base_: __tuple_impl_f527 { _empty: 0 } };
        apply_Lambda_4b94(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_45_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_46(this: *mut Self) -> tuple_u32_u32_Label_ptr {
        let filtered_ops = tuple_30e5 { __base_: __tuple_impl_7d59 { _empty: 0 } };
        apply_Lambda_02e9(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_46_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_36(this: *mut Self) -> tuple_i16 {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_c3228 { __base_: __tuple_impl_3248 { _empty: 0 } };
        apply_Lambda_36f5(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_36_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_43(this: *mut Self) -> tuple_u32_Label_ptr {
        let filtered_ops = tuple_eb78 { __base_: __tuple_impl_3ff6 { _empty: 0 } };
        apply_Lambda_0e7e(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_43_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_32(this: *mut Self) -> tuple_i16_Label_ptr {
        let filtered_ops = tuple_df3f { __base_: __tuple_impl_90c6 { _empty: 0 } };
        apply_Lambda_7587(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_32_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_38(
        ret: *mut tuple_Label_ptr_ZoneVector_u8,
        this: *mut Self,
    ) {
        let filtered_ops = tuple_be60 { __base_: __tuple_impl_fab5 { _empty: 0 } };
        apply_Lambda_cb08(
            ret,
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_38_Lambda { this_: this },
            &raw const filtered_ops,
        );
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_20(this: *mut Self) -> tuple_u16_Label_ptr {
        let filtered_ops = tuple_27af { __base_: __tuple_impl_9f81 { _empty: 0 } };
        apply_Lambda_42b0(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_20_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_22(this: *mut Self) -> tuple_u16_u32_Label_ptr {
        let filtered_ops = tuple_65e8 { __base_: __tuple_impl_40a5 { _empty: 0 } };
        apply_Lambda_931d(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_22_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_28(this: *mut Self) -> tuple_u16_Label_ptr {
        let filtered_ops = tuple_a801 { __base_: __tuple_impl_8222 { _empty: 0 } };
        apply_Lambda_7f07(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_28_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_25(this: *mut Self) -> tuple_u16_u16_Label_ptr {
        let filtered_ops = tuple_8474 { __base_: __tuple_impl_bede { _empty: 0 } };
        apply_Lambda_0bd8(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_25_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_27(this: *mut Self) -> tuple_u16_Label_ptr {
        let filtered_ops = tuple_6eba { __base_: __tuple_impl_2ba4 { _empty: 0 } };
        apply_Lambda_65b9(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_27_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_26(this: *mut Self) -> tuple_u16_u16_Label_ptr {
        let filtered_ops = tuple_dcce { __base_: __tuple_impl_e9a0 { _empty: 0 } };
        apply_Lambda_6109(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_26_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_34(this: *mut Self) -> tuple_Label_ptr {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_1d309 { __base_: __tuple_impl_5802 { _empty: 0 } };
        apply_Lambda_ed3f(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_34_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_44(this: *mut Self) -> tuple_u32_Label_ptr {
        let filtered_ops = tuple_06aa { __base_: __tuple_impl_73a5 { _empty: 0 } };
        apply_Lambda_382a(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_44_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_33(this: *mut Self) -> tuple_i16_Label_ptr {
        let filtered_ops = tuple_def0 { __base_: __tuple_impl_e162 { _empty: 0 } };
        apply_Lambda_9747(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_33_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_48(this: *mut Self) -> tuple_u16_Label_ptr {
        let filtered_ops = tuple_d13f { __base_: __tuple_impl_91e1 { _empty: 0 } };
        apply_Lambda_452e(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_48_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_51(this: *mut Self) -> tuple_u16_Label_ptr {
        let filtered_ops = tuple_24c6 { __base_: __tuple_impl_066d { _empty: 0 } };
        apply_Lambda_b200(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_51_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_49(this: *mut Self) -> tuple_u16_Label_ptr {
        let filtered_ops = tuple_63be { __base_: __tuple_impl_2aba { _empty: 0 } };
        apply_Lambda_d816(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_49_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_52(this: *mut Self) -> tuple_u16_Label_ptr {
        let filtered_ops = tuple_5491 { __base_: __tuple_impl_1c2c { _empty: 0 } };
        apply_Lambda_a6d2(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_52_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_50(this: *mut Self) -> tuple_u16_Label_ptr {
        let filtered_ops = tuple_1cf7 { __base_: __tuple_impl_3f3b { _empty: 0 } };
        apply_Lambda_9b92(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_50_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_53(this: *mut Self) -> tuple_u16_Label_ptr {
        let filtered_ops = tuple_396f { __base_: __tuple_impl_daff { _empty: 0 } };
        apply_Lambda_9a05(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_53_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_21(this: *mut Self) -> tuple_u16_Label_ptr {
        let filtered_ops = tuple_d7c3 { __base_: __tuple_impl_2189 { _empty: 0 } };
        apply_Lambda_2408(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_21_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_23(this: *mut Self) -> tuple_u16_u32_Label_ptr {
        let filtered_ops = tuple_f16a { __base_: __tuple_impl_09bf { _empty: 0 } };
        apply_Lambda_682a(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_23_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_24(this: *mut Self) -> tuple_u16_u16_u16_Label_ptr {
        let filtered_ops = tuple_b53e { __base_: __tuple_impl_2e8e { _empty: 0 } };
        apply_Lambda_2ed1(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_24_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_18(this: *mut Self) -> tuple_i16_Label_ptr {
        let filtered_ops = tuple_ad12 { __base_: __tuple_impl_606a { _empty: 0 } };
        apply_Lambda_7b44(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_18_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_19(
        this: *mut Self,
    ) -> tuple_StandardCharacterSet_Label_ptr {
        let filtered_ops = tuple_bf85 { __base_: __tuple_impl_4f11 { _empty: 0 } };
        apply_Lambda_a192(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_19_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_8(this: *mut Self) -> tuple_u16_u16 {
        let filtered_ops = tuple_fb5d { __base_: __tuple_impl_53d7 { _empty: 0 } };
        apply_Lambda_97f6(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_8_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_16(this: *mut Self) -> tuple_Label_ptr {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_5f720 { __base_: __tuple_impl_309a { _empty: 0 } };
        apply_Lambda_c393(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_16_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_31(this: *mut Self) -> tuple_u16_Label_ptr {
        let filtered_ops = tuple_f406 { __base_: __tuple_impl_75c3 { _empty: 0 } };
        apply_Lambda_9946(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_31_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_30(this: *mut Self) -> tuple_u16_i32_Label_ptr {
        let filtered_ops = tuple_0b2f { __base_: __tuple_impl_8396 { _empty: 0 } };
        apply_Lambda_d80f(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_30_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_29(this: *mut Self) -> tuple_u16_i32_Label_ptr {
        let filtered_ops = tuple_a6ac { __base_: __tuple_impl_54c5 { _empty: 0 } };
        apply_Lambda_8e35(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_29_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_39(this: *mut Self) -> tuple_i16_i32_Label_ptr {
        let filtered_ops = tuple_d4ed { __base_: __tuple_impl_7ccd { _empty: 0 } };
        apply_Lambda_8267(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_39_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_40(this: *mut Self) -> tuple_i16 {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_af647 { __base_: __tuple_impl_52f5 { _empty: 0 } };
        apply_Lambda_eb8b(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_40_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_41(this: *mut Self) -> tuple_i16_i32_Label_ptr {
        let filtered_ops = tuple_ee69 { __base_: __tuple_impl_438a { _empty: 0 } };
        apply_Lambda_6bbb(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_41_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_42(this: *mut Self) -> tuple_i16 {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_ca893 { __base_: __tuple_impl_7955 { _empty: 0 } };
        apply_Lambda_ae28(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_42_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_17(this: *mut Self) -> tuple_i16_i32_Label_ptr {
        let filtered_ops = tuple_efd7 { __base_: __tuple_impl_27b2 { _empty: 0 } };
        apply_Lambda_2cbc(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_17_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_37(this: *mut Self) -> tuple_i16 {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_6f992 { __base_: __tuple_impl_08fc { _empty: 0 } };
        apply_Lambda_d09a(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_37_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_12(this: *mut Self) -> tuple_u16 {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_3f62c { __base_: __tuple_impl_8a71 { _empty: 0 } };
        apply_Lambda_5bc9(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_12_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_2(this: *mut Self) -> tuple_Label_ptr {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_d4f72 { __base_: __tuple_impl_795b { _empty: 0 } };
        apply_Lambda_21ba(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_2_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_11(this: *mut Self) -> tuple_u16_StackCheckFlag {
        let filtered_ops = tuple_fdaf { __base_: __tuple_impl_10f4 { _empty: 0 } };
        apply_Lambda_eedd(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_11_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_4(this: *mut Self) -> tuple_u16 {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_ea02f { __base_: __tuple_impl_bdc1 { _empty: 0 } };
        apply_Lambda_81f9(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_4_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_6(this: *mut Self) -> tuple_u16 {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_628f8 { __base_: __tuple_impl_cf94 { _empty: 0 } };
        apply_Lambda_5f88(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_6_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_35(this: *mut Self) -> tuple_i16 {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_00b4e { __base_: __tuple_impl_f03d { _empty: 0 } };
        apply_Lambda_75b6(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_35_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_7(this: *mut Self) -> tuple_u16_i32 {
        let filtered_ops = tuple_49dd { __base_: __tuple_impl_ee85 { _empty: 0 } };
        apply_Lambda_1a89(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_7_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_54(ret: *mut tuple_i16_i16_586d, this: *mut Self) {
        let filtered_ops = tuple_c3a7 { __base_: __tuple_impl_d967 { _empty: 0 } };
        apply_Lambda_5f0b(
            ret,
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_54_Lambda { this_: this },
            &raw const filtered_ops,
        );
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_56(this: *mut Self) -> tuple_i16_i16_u16_i32_318b {
        let filtered_ops = tuple_6df8 { __base_: __tuple_impl_dfce { _empty: 0 } };
        apply_Lambda_147a(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_56_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_55(this: *mut Self) -> tuple_i16_i16_u16_u32_186c {
        let filtered_ops = tuple_1b0e { __base_: __tuple_impl_151b { _empty: 0 } };
        apply_Lambda_4480(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_55_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_57(this: *mut Self) -> tuple_i16_i16_u16_u16_381b {
        let filtered_ops = tuple_eecd { __base_: __tuple_impl_c75c { _empty: 0 } };
        apply_Lambda_8d2d(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_57_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_58(ret: *mut tuple_i16_i16_u16_50c0, this: *mut Self) {
        let filtered_ops = tuple_8173 { __base_: __tuple_impl_bc2e { _empty: 0 } };
        apply_Lambda_96ae(
            ret,
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_58_Lambda { this_: this },
            &raw const filtered_ops,
        );
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_60(ret: *mut tuple_i16_i16_8909, this: *mut Self) {
        let filtered_ops = tuple_8601 { __base_: __tuple_impl_1cb3 { _empty: 0 } };
        apply_Lambda_ee45(
            ret,
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_60_Lambda { this_: this },
            &raw const filtered_ops,
        );
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_59(this: *mut Self) -> tuple_i16_i16_u32_u32_35e8 {
        let filtered_ops = tuple_a53f { __base_: __tuple_impl_7230 { _empty: 0 } };
        apply_Lambda_db59(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_59_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_3(this: *mut Self) -> tuple_u16_i16 {
        let filtered_ops = tuple_ee9b { __base_: __tuple_impl_e939 { _empty: 0 } };
        apply_Lambda_1d6e(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_3_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_5(this: *mut Self) -> tuple_u16 {
        let filtered_ops = __Cr_tuple_integral_constant_Operand_0_5aad7 { __base_: __tuple_impl_c715 { _empty: 0 } };
        apply_Lambda_dbf7(
            &mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_5_Lambda { this_: this },
            &raw const filtered_ops,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_22_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_34_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_4_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_15_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_12_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_49_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_17_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_36_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_25_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_30_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_53_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_8_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_37_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_31_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_38_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_44_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_55_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_51_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_2_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_41_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_40_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_3_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_27_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_39_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_28_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_58_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_54_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_42_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_47_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_11_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_23_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_60_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_26_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_5_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_35_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_9_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_43_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_45_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_29_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_7_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_33_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_16_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_57_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_52_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_21_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_19_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_18_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_32_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_24_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_50_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_46_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_48_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_6_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_20_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_56_Lambda {
    pub this_: *mut CodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_59_Lambda {
    pub this_: *mut CodeGenerator,
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_47_Lambda {
    #[inline]
    pub unsafe fn call_4f80(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3e3bb,
        ops_2: __Cr_integral_constant_Operand_1_67e68,
    ) -> tuple_i16_Label_ptr {
        make_tuple_i16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_47_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_47_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_15_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_23b62,
    ) -> tuple_i16 {
        make_tuple_i16(CodeGenerator::GetArgumentValue_BytecodeOperands_15_0((*this).this_))
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_9_Lambda {
    #[inline]
    pub unsafe fn call_aa97(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_a71af,
        ops_2: __Cr_integral_constant_Operand_1_5ee1c,
    ) -> tuple_u16_i16 {
        make_tuple_u16_i16(
            CodeGenerator::GetArgumentValue_BytecodeOperands_9_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_9_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_45_Lambda {
    #[inline]
    pub unsafe fn call_1748(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e618b,
        ops_2: __Cr_integral_constant_Operand_1_f44d1,
        ops_3: __Cr_integral_constant_Operand_2_3c1fb,
    ) -> tuple_u32_u32_Label_ptr {
        make_tuple_u32_u32_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_45_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_45_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_45_2((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_46_Lambda {
    #[inline]
    pub unsafe fn call_182d(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e142f,
        ops_2: __Cr_integral_constant_Operand_1_6c66f,
        ops_3: __Cr_integral_constant_Operand_2_a857b,
    ) -> tuple_u32_u32_Label_ptr {
        make_tuple_u32_u32_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_46_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_46_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_46_2((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_36_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_4b42c,
    ) -> tuple_i16 {
        make_tuple_i16(CodeGenerator::GetArgumentValue_BytecodeOperands_36_0((*this).this_))
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_43_Lambda {
    #[inline]
    pub unsafe fn call_c528(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_87995,
        ops_2: __Cr_integral_constant_Operand_1_3d933,
    ) -> tuple_u32_Label_ptr {
        make_tuple_u32_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_43_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_43_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_32_Lambda {
    #[inline]
    pub unsafe fn call_66c5(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_56ad1,
        ops_2: __Cr_integral_constant_Operand_1_77354,
    ) -> tuple_i16_Label_ptr {
        make_tuple_i16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_32_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_32_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_38_Lambda {
    #[inline]
    pub unsafe fn call_e84b(
        ret: *mut tuple_Label_ptr_ZoneVector_u8,
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6adcc,
        ops_2: __Cr_integral_constant_Operand_1_f4ee0,
    ) {
        {
            let mut t_1 = rt::room!(ZoneVector_u8);
            make_tuple_Label_ptr_ZoneVector_u8(
                ret,
                CodeGenerator::GetArgumentValue_BytecodeOperands_38_0((*this).this_),
                {
                    CodeGenerator::GetArgumentValue_BytecodeOperands_38_1(&raw mut t_1, (*this).this_);
                    &raw mut t_1
                },
            );
        }
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_20_Lambda {
    #[inline]
    pub unsafe fn call_371e(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_25fe5,
        ops_2: __Cr_integral_constant_Operand_1_2cf43,
    ) -> tuple_u16_Label_ptr {
        make_tuple_u16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_20_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_20_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_22_Lambda {
    #[inline]
    pub unsafe fn call_3d7b(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_62aba,
        ops_2: __Cr_integral_constant_Operand_1_75611,
        ops_3: __Cr_integral_constant_Operand_2_0dd4e,
    ) -> tuple_u16_u32_Label_ptr {
        make_tuple_u16_u32_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_22_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_22_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_22_2((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_28_Lambda {
    #[inline]
    pub unsafe fn call_3887(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_93b07,
        ops_2: __Cr_integral_constant_Operand_1_84dd7,
    ) -> tuple_u16_Label_ptr {
        make_tuple_u16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_28_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_28_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_25_Lambda {
    #[inline]
    pub unsafe fn call_89d8(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_073ae,
        ops_2: __Cr_integral_constant_Operand_1_1d35c,
        ops_3: __Cr_integral_constant_Operand_2_ba331,
    ) -> tuple_u16_u16_Label_ptr {
        make_tuple_u16_u16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_25_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_25_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_25_2((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_27_Lambda {
    #[inline]
    pub unsafe fn call_4811(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_48856,
        ops_2: __Cr_integral_constant_Operand_1_479cc,
    ) -> tuple_u16_Label_ptr {
        make_tuple_u16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_27_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_27_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_26_Lambda {
    #[inline]
    pub unsafe fn call_0c9b(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3f4e1,
        ops_2: __Cr_integral_constant_Operand_1_96421,
        ops_3: __Cr_integral_constant_Operand_2_4daa1,
    ) -> tuple_u16_u16_Label_ptr {
        make_tuple_u16_u16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_26_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_26_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_26_2((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_34_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_5fb1a,
    ) -> tuple_Label_ptr {
        make_tuple_Label_ptr(CodeGenerator::GetArgumentValue_BytecodeOperands_34_0((*this).this_))
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_44_Lambda {
    #[inline]
    pub unsafe fn call_af23(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_f111e,
        ops_2: __Cr_integral_constant_Operand_1_ec36b,
    ) -> tuple_u32_Label_ptr {
        make_tuple_u32_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_44_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_44_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_33_Lambda {
    #[inline]
    pub unsafe fn call_6528(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3236e,
        ops_2: __Cr_integral_constant_Operand_1_034f9,
    ) -> tuple_i16_Label_ptr {
        make_tuple_i16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_33_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_33_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_48_Lambda {
    #[inline]
    pub unsafe fn call_b1fb(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e8e77,
        ops_2: __Cr_integral_constant_Operand_1_a8ae3,
    ) -> tuple_u16_Label_ptr {
        make_tuple_u16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_48_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_48_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_51_Lambda {
    #[inline]
    pub unsafe fn call_a030(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_d4803,
        ops_2: __Cr_integral_constant_Operand_1_2595e,
    ) -> tuple_u16_Label_ptr {
        make_tuple_u16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_51_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_51_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_49_Lambda {
    #[inline]
    pub unsafe fn call_7588(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_4a1bf,
        ops_2: __Cr_integral_constant_Operand_1_2831b,
    ) -> tuple_u16_Label_ptr {
        make_tuple_u16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_49_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_49_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_52_Lambda {
    #[inline]
    pub unsafe fn call_4584(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_f49ce,
        ops_2: __Cr_integral_constant_Operand_1_418fa,
    ) -> tuple_u16_Label_ptr {
        make_tuple_u16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_52_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_52_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_50_Lambda {
    #[inline]
    pub unsafe fn call_6d20(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_8dd96,
        ops_2: __Cr_integral_constant_Operand_1_69609,
    ) -> tuple_u16_Label_ptr {
        make_tuple_u16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_50_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_50_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_53_Lambda {
    #[inline]
    pub unsafe fn call_38ab(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_bfeeb,
        ops_2: __Cr_integral_constant_Operand_1_94f19,
    ) -> tuple_u16_Label_ptr {
        make_tuple_u16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_53_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_53_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_21_Lambda {
    #[inline]
    pub unsafe fn call_e67a(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_419ab,
        ops_2: __Cr_integral_constant_Operand_1_4050f,
    ) -> tuple_u16_Label_ptr {
        make_tuple_u16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_21_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_21_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_23_Lambda {
    #[inline]
    pub unsafe fn call_1fa3(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e04f6,
        ops_2: __Cr_integral_constant_Operand_1_e2104,
        ops_3: __Cr_integral_constant_Operand_2_626f3,
    ) -> tuple_u16_u32_Label_ptr {
        make_tuple_u16_u32_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_23_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_23_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_23_2((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_24_Lambda {
    #[inline]
    pub unsafe fn call_cf3c(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_5054b,
        ops_2: __Cr_integral_constant_Operand_1_78841,
        ops_3: __Cr_integral_constant_Operand_2_003ec,
        ops_4: __Cr_integral_constant_Operand_3_1877b,
    ) -> tuple_u16_u16_u16_Label_ptr {
        make_tuple_u16_u16_u16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_24_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_24_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_24_2((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_24_3((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_18_Lambda {
    #[inline]
    pub unsafe fn call_6c39(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_7ad3d,
        ops_2: __Cr_integral_constant_Operand_1_d7452,
    ) -> tuple_i16_Label_ptr {
        make_tuple_i16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_18_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_18_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_19_Lambda {
    #[inline]
    pub unsafe fn call_b8cc(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_7dfd6,
        ops_2: __Cr_integral_constant_Operand_1_48df3,
    ) -> tuple_StandardCharacterSet_Label_ptr {
        make_tuple_StandardCharacterSet_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_19_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_19_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_8_Lambda {
    #[inline]
    pub unsafe fn call_d551(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_57e32,
        ops_2: __Cr_integral_constant_Operand_1_ed09c,
    ) -> tuple_u16_u16 {
        make_tuple_u16_u16(
            CodeGenerator::GetArgumentValue_BytecodeOperands_8_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_8_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_16_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_9ed80,
    ) -> tuple_Label_ptr {
        make_tuple_Label_ptr(CodeGenerator::GetArgumentValue_BytecodeOperands_16_0((*this).this_))
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_31_Lambda {
    #[inline]
    pub unsafe fn call_88a1(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6da46,
        ops_2: __Cr_integral_constant_Operand_1_cbb11,
    ) -> tuple_u16_Label_ptr {
        make_tuple_u16_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_31_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_31_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_30_Lambda {
    #[inline]
    pub unsafe fn call_9a4f(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_82928,
        ops_2: __Cr_integral_constant_Operand_1_c6201,
        ops_3: __Cr_integral_constant_Operand_2_3408f,
    ) -> tuple_u16_i32_Label_ptr {
        make_tuple_u16_i32_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_30_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_30_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_30_2((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_29_Lambda {
    #[inline]
    pub unsafe fn call_4d42(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e2c40,
        ops_2: __Cr_integral_constant_Operand_1_9a2f8,
        ops_3: __Cr_integral_constant_Operand_2_b90f2,
    ) -> tuple_u16_i32_Label_ptr {
        make_tuple_u16_i32_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_29_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_29_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_29_2((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_39_Lambda {
    #[inline]
    pub unsafe fn call_f147(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_4c48d,
        ops_2: __Cr_integral_constant_Operand_1_758e2,
        ops_3: __Cr_integral_constant_Operand_2_7f1db,
    ) -> tuple_i16_i32_Label_ptr {
        make_tuple_i16_i32_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_39_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_39_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_39_2((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_40_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_1a8fb,
    ) -> tuple_i16 {
        make_tuple_i16(CodeGenerator::GetArgumentValue_BytecodeOperands_40_0((*this).this_))
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_41_Lambda {
    #[inline]
    pub unsafe fn call_da36(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_fa2a4,
        ops_2: __Cr_integral_constant_Operand_1_ad654,
        ops_3: __Cr_integral_constant_Operand_2_84f80,
    ) -> tuple_i16_i32_Label_ptr {
        make_tuple_i16_i32_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_41_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_41_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_41_2((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_42_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3fc58,
    ) -> tuple_i16 {
        make_tuple_i16(CodeGenerator::GetArgumentValue_BytecodeOperands_42_0((*this).this_))
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_17_Lambda {
    #[inline]
    pub unsafe fn call_d338(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_ea09a,
        ops_2: __Cr_integral_constant_Operand_1_86524,
        ops_3: __Cr_integral_constant_Operand_2_34f1c,
    ) -> tuple_i16_i32_Label_ptr {
        make_tuple_i16_i32_Label_ptr(
            CodeGenerator::GetArgumentValue_BytecodeOperands_17_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_17_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_17_2((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_37_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_cb9df,
    ) -> tuple_i16 {
        make_tuple_i16(CodeGenerator::GetArgumentValue_BytecodeOperands_37_0((*this).this_))
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_12_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_d2d18,
    ) -> tuple_u16 {
        make_tuple_u16(CodeGenerator::GetArgumentValue_BytecodeOperands_12_0((*this).this_))
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_2_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_01704,
    ) -> tuple_Label_ptr {
        make_tuple_Label_ptr(CodeGenerator::GetArgumentValue_BytecodeOperands_2_0((*this).this_))
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_11_Lambda {
    #[inline]
    pub unsafe fn call_a490(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6ba44,
        ops_2: __Cr_integral_constant_Operand_1_b94e0,
    ) -> tuple_u16_StackCheckFlag {
        make_tuple_u16_StackCheckFlag(
            CodeGenerator::GetArgumentValue_BytecodeOperands_11_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_11_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_4_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_0fd61,
    ) -> tuple_u16 {
        make_tuple_u16(CodeGenerator::GetArgumentValue_BytecodeOperands_4_0((*this).this_))
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_6_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_c009e,
    ) -> tuple_u16 {
        make_tuple_u16(CodeGenerator::GetArgumentValue_BytecodeOperands_6_0((*this).this_))
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_35_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6db59,
    ) -> tuple_i16 {
        make_tuple_i16(CodeGenerator::GetArgumentValue_BytecodeOperands_35_0((*this).this_))
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_7_Lambda {
    #[inline]
    pub unsafe fn call_a4c4(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3a810,
        ops_2: __Cr_integral_constant_Operand_1_c9cef,
    ) -> tuple_u16_i32 {
        make_tuple_u16_i32(
            CodeGenerator::GetArgumentValue_BytecodeOperands_7_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_7_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_54_Lambda {
    #[inline]
    pub unsafe fn call_cb6d(
        ret: *mut tuple_i16_i16_586d,
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3edd5,
        ops_2: __Cr_integral_constant_Operand_1_4f3ee,
        ops_3: __Cr_integral_constant_Operand_2_a88ca,
        ops_4: __Cr_integral_constant_Operand_3_b9fde,
        ops_5: __Cr_integral_constant_Operand_4_87536,
        ops_6: __Cr_integral_constant_Operand_5_7f29e,
    ) {
        {
            let mut t_1 = rt::room!(ZoneVector_u8);
            make_tuple_i16_i16_658a(
                ret,
                CodeGenerator::GetArgumentValue_BytecodeOperands_54_0((*this).this_),
                CodeGenerator::GetArgumentValue_BytecodeOperands_54_1((*this).this_),
                {
                    CodeGenerator::GetArgumentValue_BytecodeOperands_54_2(&raw mut t_1, (*this).this_);
                    &raw mut t_1
                },
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_54_3((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_54_4((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_54_5((*this).this_),
            );
        }
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_56_Lambda {
    #[inline]
    pub unsafe fn call_108b(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_2b53e,
        ops_2: __Cr_integral_constant_Operand_1_60e12,
        ops_3: __Cr_integral_constant_Operand_2_414b4,
        ops_4: __Cr_integral_constant_Operand_3_5046a,
        ops_5: __Cr_integral_constant_Operand_4_4e736,
        ops_6: __Cr_integral_constant_Operand_5_c4008,
    ) -> tuple_i16_i16_u16_i32_318b {
        make_tuple_i16_i16_u16_i32_669a(
            CodeGenerator::GetArgumentValue_BytecodeOperands_56_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_56_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_56_2((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_56_3((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_56_4((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_56_5((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_55_Lambda {
    #[inline]
    pub unsafe fn call_2772(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_82ada,
        ops_2: __Cr_integral_constant_Operand_1_35e36,
        ops_3: __Cr_integral_constant_Operand_2_faca5,
        ops_4: __Cr_integral_constant_Operand_3_f2816,
        ops_5: __Cr_integral_constant_Operand_4_f6283,
        ops_6: __Cr_integral_constant_Operand_5_35f80,
        ops_7: __Cr_integral_constant_Operand_6_90c0a,
    ) -> tuple_i16_i16_u16_u32_186c {
        make_tuple_i16_i16_u16_u32_98b8(
            CodeGenerator::GetArgumentValue_BytecodeOperands_55_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_55_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_55_2((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_55_3((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_55_4((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_55_5((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_55_6((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_57_Lambda {
    #[inline]
    pub unsafe fn call_43fd(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3b4b2,
        ops_2: __Cr_integral_constant_Operand_1_b82ee,
        ops_3: __Cr_integral_constant_Operand_2_77ae8,
        ops_4: __Cr_integral_constant_Operand_3_975d4,
        ops_5: __Cr_integral_constant_Operand_4_27986,
        ops_6: __Cr_integral_constant_Operand_5_aad88,
        ops_7: __Cr_integral_constant_Operand_6_e2148,
    ) -> tuple_i16_i16_u16_u16_381b {
        make_tuple_i16_i16_u16_u16_6534(
            CodeGenerator::GetArgumentValue_BytecodeOperands_57_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_57_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_57_2((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_57_3((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_57_4((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_57_5((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_57_6((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_58_Lambda {
    #[inline]
    pub unsafe fn call_f830(
        ret: *mut tuple_i16_i16_u16_50c0,
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_2cdf1,
        ops_2: __Cr_integral_constant_Operand_1_bc771,
        ops_3: __Cr_integral_constant_Operand_2_f5827,
        ops_4: __Cr_integral_constant_Operand_3_91644,
        ops_5: __Cr_integral_constant_Operand_4_f0553,
        ops_6: __Cr_integral_constant_Operand_5_45252,
        ops_7: __Cr_integral_constant_Operand_6_3e766,
    ) {
        {
            let mut t_1 = rt::room!(ZoneVector_u8);
            make_tuple_i16_i16_u16_09b7(
                ret,
                CodeGenerator::GetArgumentValue_BytecodeOperands_58_0((*this).this_),
                CodeGenerator::GetArgumentValue_BytecodeOperands_58_1((*this).this_),
                CodeGenerator::GetArgumentValue_BytecodeOperands_58_2((*this).this_),
                {
                    CodeGenerator::GetArgumentValue_BytecodeOperands_58_3(&raw mut t_1, (*this).this_);
                    &raw mut t_1
                },
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_58_4((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_58_5((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_58_6((*this).this_),
            );
        }
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_60_Lambda {
    #[inline]
    pub unsafe fn call_311d(
        ret: *mut tuple_i16_i16_8909,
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
        {
            let mut t_1 = rt::room!(ZoneVector_u8);
            make_tuple_i16_i16_37ed(
                ret,
                CodeGenerator::GetArgumentValue_BytecodeOperands_60_0((*this).this_),
                CodeGenerator::GetArgumentValue_BytecodeOperands_60_1((*this).this_),
                {
                    CodeGenerator::GetArgumentValue_BytecodeOperands_60_2(&raw mut t_1, (*this).this_);
                    &raw mut t_1
                },
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_3((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_4((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_5((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_6((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_7((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_8((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_9((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_10((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_11((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_12((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_13((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_14((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_15((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_16((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_17((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_18((*this).this_),
                &mut CodeGenerator::GetArgumentValue_BytecodeOperands_60_19((*this).this_),
            );
        }
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_59_Lambda {
    #[inline]
    pub unsafe fn call_1721(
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
    ) -> tuple_i16_i16_u32_u32_35e8 {
        make_tuple_i16_i16_u32_u32_a5a6(
            CodeGenerator::GetArgumentValue_BytecodeOperands_59_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_59_1((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_59_2((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_59_3((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_59_4((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_59_5((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_59_6((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_59_7((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_59_8((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_59_9((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_59_10((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_59_11((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_3_Lambda {
    #[inline]
    pub unsafe fn call_c042(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6dd5a,
        ops_2: __Cr_integral_constant_Operand_1_a291a,
    ) -> tuple_u16_i16 {
        make_tuple_u16_i16(
            CodeGenerator::GetArgumentValue_BytecodeOperands_3_0((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_3_1((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_5_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_47f22,
    ) -> tuple_u16 {
        make_tuple_u16(CodeGenerator::GetArgumentValue_BytecodeOperands_5_0((*this).this_))
    }
}

impl CodeGenerator {
    pub unsafe fn Visit_1(this: *mut Self) {
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).PushCurrentPosition)((*this).masm_);
    }

    pub unsafe fn Visit_2(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_2(this);
        let mut parts = argument_tuple;
        let label: *mut *mut Label = get_0_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).PushBacktrack)((*this).masm_, *label);
    }

    pub unsafe fn Visit_3(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_3(this);
        let mut parts = argument_tuple;
        let register_index: *mut u16 = get_0_u16_i16(&raw mut parts);
        let cp_offset: *mut i16 = get_1_u16_i16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).WriteCurrentPositionToRegister)(
            (*this).masm_,
            *register_index as i32,
            *cp_offset as i32,
        );
    }

    pub unsafe fn Visit_4(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_4(this);
        let mut parts = argument_tuple;
        let register_index: *mut u16 = get_0_u16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).ReadCurrentPositionFromRegister)(
            (*this).masm_,
            *register_index as i32,
        );
    }

    pub unsafe fn Visit_5(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_5(this);
        let mut parts = argument_tuple;
        let register_index: *mut u16 = get_0_u16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).WriteStackPointerToRegister)(
            (*this).masm_,
            *register_index as i32,
        );
    }

    pub unsafe fn Visit_6(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_6(this);
        let mut parts = argument_tuple;
        let register_index: *mut u16 = get_0_u16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).ReadStackPointerFromRegister)(
            (*this).masm_,
            *register_index as i32,
        );
    }

    pub unsafe fn Visit_7(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_7(this);
        let mut parts = argument_tuple;
        let register_index: *mut u16 = get_0_u16_i32(&raw mut parts);
        let value: *mut i32 = get_1_u16_i32(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SetRegister)(
            (*this).masm_,
            *register_index as i32,
            *value,
        );
    }

    pub unsafe fn Visit_8(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_8(this);
        let mut parts = argument_tuple;
        let from_register: *mut u16 = get_0_u16_u16(&raw mut parts);
        let to_register: *mut u16 = get_1_u16_u16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).ClearRegisters)(
            (*this).masm_,
            *from_register as i32,
            *to_register as i32,
        );
    }

    pub unsafe fn Visit_9(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_9(this);
        let mut parts = argument_tuple;
        let register_index: *mut u16 = get_0_u16_i16(&raw mut parts);
        let by: *mut i16 = get_1_u16_i16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).AdvanceRegister)(
            (*this).masm_,
            *register_index as i32,
            *by as i32,
        );
    }

    pub unsafe fn Visit_10(this: *mut Self) {
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).PopCurrentPosition)((*this).masm_);
    }

    pub unsafe fn Visit_11(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_11(this);
        let mut parts = argument_tuple;
        let register_index: *mut u16 = get_0_u16_StackCheckFlag(&raw mut parts);
        let stack_check: *mut RegExpMacroAssembler_StackCheckFlag = get_1_u16_StackCheckFlag(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).PushRegister)(
            (*this).masm_,
            *register_index as i32,
            *stack_check,
        );
    }

    pub unsafe fn Visit_12(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_12(this);
        let mut parts = argument_tuple;
        let register_index: *mut u16 = get_0_u16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).PopRegister)(
            (*this).masm_,
            *register_index as i32,
        );
    }

    pub unsafe fn Visit_13(this: *mut Self) {
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).Fail)((*this).masm_);
    }

    pub unsafe fn Visit_14(this: *mut Self) {
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).Succeed)((*this).masm_);
    }

    pub unsafe fn Visit_15(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_15(this);
        let mut parts = argument_tuple;
        let by: *mut i16 = get_0_i16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(
            (*this).masm_,
            *by as i32,
        );
    }

    pub unsafe fn Visit_16(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_16(this);
        let mut parts = argument_tuple;
        let label: *mut *mut Label = get_0_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).GoTo)((*this).masm_, *label);
    }

    pub unsafe fn Visit_17(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_17(this);
        let mut parts = argument_tuple;
        let cp_offset: *mut i16 = get_0_i16_i32_Label_ptr(&raw mut parts);
        let bounds_check_offset: *mut i32 = get_1_i16_i32_Label_ptr(&raw mut parts);
        let on_failure: *mut *mut Label = get_2_i16_i32_Label_ptr(&raw mut parts);
        RegExpMacroAssembler::LoadCurrentCharacter(
            (*this).masm_,
            *cp_offset as i32,
            *on_failure,
            true,
            1,
            *bounds_check_offset,
        );
    }

    pub unsafe fn Visit_18(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_18(this);
        let mut parts = argument_tuple;
        let cp_offset: *mut i16 = get_0_i16_Label_ptr(&raw mut parts);
        let on_failure: *mut *mut Label = get_1_i16_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckPosition)(
            (*this).masm_,
            *cp_offset as i32,
            *on_failure,
        );
    }

    pub unsafe fn Visit_19(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_19(this);
        let mut parts = argument_tuple;
        let character_set: *mut StandardCharacterSet = get_0_StandardCharacterSet_Label_ptr_1102(&raw mut parts);
        let on_no_match: *mut *mut Label = get_1_StandardCharacterSet_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckSpecialClassRanges)(
            (*this).masm_,
            *character_set,
            *on_no_match,
        );
    }

    pub unsafe fn Visit_20(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_20(this);
        let mut parts = argument_tuple;
        let character: *mut u16 = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_equal: *mut *mut Label = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
            (*this).masm_,
            *character as u32,
            *on_equal,
        );
    }

    pub unsafe fn Visit_21(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_21(this);
        let mut parts = argument_tuple;
        let character: *mut u16 = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal: *mut *mut Label = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacter)(
            (*this).masm_,
            *character as u32,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_22(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_22(this);
        let mut parts = argument_tuple;
        let character: *mut u16 = get_0_u16_u32_Label_ptr(&raw mut parts);
        let mask: *mut u32 = get_1_u16_u32_Label_ptr(&raw mut parts);
        let on_equal: *mut *mut Label = get_2_u16_u32_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
            (*this).masm_,
            *character as u32,
            *mask,
            *on_equal,
        );
    }

    pub unsafe fn Visit_23(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_23(this);
        let mut parts = argument_tuple;
        let character: *mut u16 = get_0_u16_u32_Label_ptr(&raw mut parts);
        let mask: *mut u32 = get_1_u16_u32_Label_ptr(&raw mut parts);
        let on_not_equal: *mut *mut Label = get_2_u16_u32_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacterAfterAnd)(
            (*this).masm_,
            *character as u32,
            *mask,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_24(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_24(this);
        let mut parts = argument_tuple;
        let character: *mut u16 = get_0_u16_u16_u16_Label_ptr_1102(&raw mut parts);
        let minus: *mut u16 = get_1_u16_u16_u16_Label_ptr_1102(&raw mut parts);
        let mask: *mut u16 = get_2_u16_u16_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal: *mut *mut Label = get_3_u16_u16_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacterAfterMinusAnd)(
            (*this).masm_,
            *character,
            *minus,
            *mask,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_25(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_25(this);
        let mut parts = argument_tuple;
        let from: *mut u16 = get_0_u16_u16_Label_ptr_1102(&raw mut parts);
        let to: *mut u16 = get_1_u16_u16_Label_ptr_1102(&raw mut parts);
        let on_in_range: *mut *mut Label = get_2_u16_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacterInRange)(
            (*this).masm_,
            *from,
            *to,
            *on_in_range,
        );
    }

    pub unsafe fn Visit_26(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_26(this);
        let mut parts = argument_tuple;
        let from: *mut u16 = get_0_u16_u16_Label_ptr_1102(&raw mut parts);
        let to: *mut u16 = get_1_u16_u16_Label_ptr_1102(&raw mut parts);
        let on_not_in_range: *mut *mut Label = get_2_u16_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacterNotInRange)(
            (*this).masm_,
            *from,
            *to,
            *on_not_in_range,
        );
    }

    pub unsafe fn Visit_27(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_27(this);
        let mut parts = argument_tuple;
        let limit: *mut u16 = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_less: *mut *mut Label = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacterLT)(
            (*this).masm_,
            *limit,
            *on_less,
        );
    }

    pub unsafe fn Visit_28(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_28(this);
        let mut parts = argument_tuple;
        let limit: *mut u16 = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_greater: *mut *mut Label = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacterGT)(
            (*this).masm_,
            *limit,
            *on_greater,
        );
    }

    pub unsafe fn Visit_29(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_29(this);
        let mut parts = argument_tuple;
        let register_index: *mut u16 = get_0_u16_i32_Label_ptr(&raw mut parts);
        let comparand: *mut i32 = get_1_u16_i32_Label_ptr(&raw mut parts);
        let on_less_than: *mut *mut Label = get_2_u16_i32_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).IfRegisterLT)(
            (*this).masm_,
            *register_index as i32,
            *comparand,
            *on_less_than,
        );
    }

    pub unsafe fn Visit_30(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_30(this);
        let mut parts = argument_tuple;
        let register_index: *mut u16 = get_0_u16_i32_Label_ptr(&raw mut parts);
        let comparand: *mut i32 = get_1_u16_i32_Label_ptr(&raw mut parts);
        let on_greater_or_equal: *mut *mut Label = get_2_u16_i32_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).IfRegisterGE)(
            (*this).masm_,
            *register_index as i32,
            *comparand,
            *on_greater_or_equal,
        );
    }

    pub unsafe fn Visit_31(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_31(this);
        let mut parts = argument_tuple;
        let register_index: *mut u16 = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_eq: *mut *mut Label = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).IfRegisterEqPos)(
            (*this).masm_,
            *register_index as i32,
            *on_eq,
        );
    }

    pub unsafe fn Visit_32(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_32(this);
        let mut parts = argument_tuple;
        let cp_offset: *mut i16 = get_0_i16_Label_ptr(&raw mut parts);
        let on_at_start: *mut *mut Label = get_1_i16_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckAtStart)(
            (*this).masm_,
            *cp_offset as i32,
            *on_at_start,
        );
    }

    pub unsafe fn Visit_33(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_33(this);
        let mut parts = argument_tuple;
        let cp_offset: *mut i16 = get_0_i16_Label_ptr(&raw mut parts);
        let on_not_at_start: *mut *mut Label = get_1_i16_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotAtStart)(
            (*this).masm_,
            *cp_offset as i32,
            *on_not_at_start,
        );
    }

    pub unsafe fn Visit_34(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_34(this);
        let mut parts = argument_tuple;
        let on_tos_equals_current_position: *mut *mut Label = get_0_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckFixedLengthLoop)(
            (*this).masm_,
            *on_tos_equals_current_position,
        );
    }

    pub unsafe fn Visit_35(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_35(this);
        let mut parts = argument_tuple;
        let by: *mut i16 = get_0_i16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SetCurrentPositionFromEnd)(
            (*this).masm_,
            *by as i32,
        );
    }

    pub unsafe fn Visit_36(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_36(this);
        let mut parts = argument_tuple;
        let return_code: *mut i16 = get_0_i16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).Backtrack)((*this).masm_);
    }
}

// Convert the 16-byte (128 bit) |table_data| to a 128-byte ByteArray. Every bit
// in |table_data| is translated to its own byte (set to 0 or 1) in the
// ByteArray. Optionally also populates a nibble_table used for SIMD variants
// (see BoyerMooreLookahead::GetSkipTable).
pub unsafe fn CreateBitTableByteArray(
    isolate: *mut Isolate,
    table_data: *mut ZoneVector_u8,
    nibble_table: Handle_ByteArray,
) -> Handle_ByteArray {
    let table = FactoryBase_Factory::NewByteArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        RegExpMacroAssembler::kTableSize as u32,
        allocation_type::kYoung,
        kTaggedAligned,
    );
    let fill_nibble_table: bool = !nibble_table.base.is_null();
    if fill_nibble_table {
        let nibble_table_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*nibble_table.op_arrow().op_arrow()).base.base,
        ));
        rt::memset(
            PrimitiveArrayBase_ByteArray_u8::begin(
                nibble_table.op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8
            ) as *mut rt::c_void,
            0i32,
            nibble_table_len as usize,
        );
    }
    for i in 0..RegExpMacroAssembler::kTableSize / kBitsPerByte {
        let byte = *ZoneVector_u8::op_index_const(table_data, i as usize);
        for j in 0..kBitsPerByte {
            let bit_set: bool = (byte as i32 & 1i32.wrapping_shl(j as u32)) != 0;
            // bit_index is the ASCII char code that we want to check against.
            let bit_index: i32 = i.wrapping_mul(kBitsPerByte).wrapping_add(j);
            PrimitiveArrayBase_ByteArray_u8::set(
                table.op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8,
                bit_index,
                bit_set as u8,
            );
            if fill_nibble_table && bit_set {
                let lo_nibble: i32 = bit_index & 0x0f;
                let hi_nibble: i32 = (bit_index >> 4) & 7;
                let mut row = PrimitiveArrayBase_ByteArray_u8::get(
                    nibble_table.op_arrow().op_arrow() as *const PrimitiveArrayBase_ByteArray_u8,
                    lo_nibble,
                ) as i32;
                row |= 1i32.wrapping_shl(hi_nibble as u32);
                PrimitiveArrayBase_ByteArray_u8::set(
                    nibble_table.op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8,
                    lo_nibble,
                    row as u8,
                );
            }
        }
    }
    table
}

impl CodeGenerator {
    pub unsafe fn Visit_38(this: *mut Self) {
        let mut argument_tuple = rt::room!(tuple_Label_ptr_ZoneVector_u8);
        Self::GetArgumentValuesAsTuple_BytecodeOperands_38(&raw mut argument_tuple, this);
        let mut parts = rt::room!(tuple_Label_ptr_ZoneVector_u8);
        tuple_Label_ptr_ZoneVector_u8::ctor(&raw mut parts, &raw const argument_tuple);
        let on_bit_set: *mut *mut Label = get_0_Label_ptr_ZoneVector_u8(&raw mut parts);
        let table_data: *mut ZoneVector_u8 = get_1_Label_ptr_ZoneVector_u8(&raw mut parts);
        let table: Handle_ByteArray = {
            let mut t_1 = rt::room!(ZoneVector_u8);
            CreateBitTableByteArray(
                (*this).isolate_,
                {
                    ZoneVector_u8::internal_ctor_ZoneVector_u8_ref_07f54(&raw mut t_1, table_data);
                    &raw mut t_1
                },
                Handle_ByteArray::null(),
            )
        };
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckBitInTable)(
            (*this).masm_,
            rt::same_bytes(table),
            *on_bit_set,
        );
    }

    pub unsafe fn Visit_37(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_37(this);
        let mut parts = argument_tuple;
        let cp_offset: *mut i16 = get_0_i16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).LoadCurrentCharacterImpl)(
            (*this).masm_,
            *cp_offset as i32,
            std::ptr::null_mut::<Label>(),
            false,
            CodeGenerator_Visit_37_kChars,
            CodeGenerator_Visit_37_kChars,
        );
    }
}

pub const CodeGenerator_Visit_37_kChars: i32 = 1;

impl CodeGenerator {
    pub unsafe fn Visit_39(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_39(this);
        let mut parts = argument_tuple;
        let cp_offset: *mut i16 = get_0_i16_i32_Label_ptr(&raw mut parts);
        let bounds_check_offset: *mut i32 = get_1_i16_i32_Label_ptr(&raw mut parts);
        let on_failure: *mut *mut Label = get_2_i16_i32_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).LoadCurrentCharacterImpl)(
            (*this).masm_,
            *cp_offset as i32,
            *on_failure,
            true,
            CodeGenerator_Visit_39_kChars,
            *bounds_check_offset,
        );
    }
}

pub const CodeGenerator_Visit_39_kChars: i32 = 2;

impl CodeGenerator {
    pub unsafe fn Visit_40(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_40(this);
        let mut parts = argument_tuple;
        let cp_offset: *mut i16 = get_0_i16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).LoadCurrentCharacterImpl)(
            (*this).masm_,
            *cp_offset as i32,
            std::ptr::null_mut::<Label>(),
            false,
            CodeGenerator_Visit_40_kChars,
            CodeGenerator_Visit_40_kChars,
        );
    }
}

pub const CodeGenerator_Visit_40_kChars: i32 = 2;

impl CodeGenerator {
    pub unsafe fn Visit_41(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_41(this);
        let mut parts = argument_tuple;
        let cp_offset: *mut i16 = get_0_i16_i32_Label_ptr(&raw mut parts);
        let bounds_check_offset: *mut i32 = get_1_i16_i32_Label_ptr(&raw mut parts);
        let on_failure: *mut *mut Label = get_2_i16_i32_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).LoadCurrentCharacterImpl)(
            (*this).masm_,
            *cp_offset as i32,
            *on_failure,
            true,
            CodeGenerator_Visit_41_kChars,
            *bounds_check_offset,
        );
    }
}

pub const CodeGenerator_Visit_41_kChars: i32 = 4;

impl CodeGenerator {
    pub unsafe fn Visit_42(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_42(this);
        let mut parts = argument_tuple;
        let cp_offset: *mut i16 = get_0_i16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).LoadCurrentCharacterImpl)(
            (*this).masm_,
            *cp_offset as i32,
            std::ptr::null_mut::<Label>(),
            false,
            CodeGenerator_Visit_42_kChars,
            CodeGenerator_Visit_42_kChars,
        );
    }
}

pub const CodeGenerator_Visit_42_kChars: i32 = 4;

impl CodeGenerator {
    pub unsafe fn Visit_43(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_43(this);
        let mut parts = argument_tuple;
        let characters: *mut u32 = get_0_u32_Label_ptr_1102(&raw mut parts);
        let on_equal: *mut *mut Label = get_1_u32_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
            (*this).masm_,
            *characters,
            *on_equal,
        );
    }

    pub unsafe fn Visit_44(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_44(this);
        let mut parts = argument_tuple;
        let characters: *mut u32 = get_0_u32_Label_ptr_1102(&raw mut parts);
        let on_not_equal: *mut *mut Label = get_1_u32_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacter)(
            (*this).masm_,
            *characters,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_45(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_45(this);
        let mut parts = argument_tuple;
        let characters: *mut u32 = get_0_u32_u32_Label_ptr_1102(&raw mut parts);
        let mask: *mut u32 = get_1_u32_u32_Label_ptr_1102(&raw mut parts);
        let on_equal: *mut *mut Label = get_2_u32_u32_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
            (*this).masm_,
            *characters,
            *mask,
            *on_equal,
        );
    }

    pub unsafe fn Visit_46(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_46(this);
        let mut parts = argument_tuple;
        let characters: *mut u32 = get_0_u32_u32_Label_ptr_1102(&raw mut parts);
        let mask: *mut u32 = get_1_u32_u32_Label_ptr_1102(&raw mut parts);
        let on_not_equal: *mut *mut Label = get_2_u32_u32_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacterAfterAnd)(
            (*this).masm_,
            *characters,
            *mask,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_47(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_47(this);
        let mut parts = argument_tuple;
        let by: *mut i16 = get_0_i16_Label_ptr(&raw mut parts);
        let on_goto: *mut *mut Label = get_1_i16_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(
            (*this).masm_,
            *by as i32,
        );
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).GoTo)((*this).masm_, *on_goto);
    }

    pub unsafe fn Visit_48(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_48(this);
        let mut parts = argument_tuple;
        let start_reg: *mut u16 = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal: *mut *mut Label = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotBackReference)(
            (*this).masm_,
            *start_reg as i32,
            false,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_49(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_49(this);
        let mut parts = argument_tuple;
        let start_reg: *mut u16 = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal: *mut *mut Label = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotBackReferenceIgnoreCase)(
            (*this).masm_,
            *start_reg as i32,
            false,
            false,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_50(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_50(this);
        let mut parts = argument_tuple;
        let start_reg: *mut u16 = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal: *mut *mut Label = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotBackReferenceIgnoreCase)(
            (*this).masm_,
            *start_reg as i32,
            false,
            true,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_51(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_51(this);
        let mut parts = argument_tuple;
        let start_reg: *mut u16 = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal: *mut *mut Label = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotBackReference)(
            (*this).masm_,
            *start_reg as i32,
            true,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_52(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_52(this);
        let mut parts = argument_tuple;
        let start_reg: *mut u16 = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal: *mut *mut Label = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotBackReferenceIgnoreCase)(
            (*this).masm_,
            *start_reg as i32,
            true,
            false,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_53(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_53(this);
        let mut parts = argument_tuple;
        let start_reg: *mut u16 = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal: *mut *mut Label = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotBackReferenceIgnoreCase)(
            (*this).masm_,
            *start_reg as i32,
            true,
            true,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_54(this: *mut Self) {
        let mut argument_tuple = rt::room!(tuple_i16_i16_586d);
        Self::GetArgumentValuesAsTuple_BytecodeOperands_54(&raw mut argument_tuple, this);
        let mut parts = rt::room!(tuple_i16_i16_586d);
        tuple_i16_i16_586d::ctor(&raw mut parts, &raw const argument_tuple);
        let cp_offset: *mut i16 = get_0_i16_i16_7c71(&raw mut parts);
        let advance_by: *mut i16 = get_1_i16_i16_1c3a(&raw mut parts);
        let table_data: *mut ZoneVector_u8 = get_2_i16_i16_48d0(&raw mut parts);
        let bounds_check_offset: *mut i32 = get_3_i16_i16_b5e3(&raw mut parts);
        let on_match: *mut *mut Label = get_4_i16_i16_be3e(&raw mut parts);
        let on_no_match: *mut *mut Label = get_5_i16_i16_3abe(&raw mut parts);
        // Nibble table is optionally constructed if we use SIMD.
        let mut nibble_table = Handle_ByteArray::new();
        if ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilBitInTableUseSimd)(
            (*this).masm_,
            *advance_by as i32,
        ) {
            nibble_table = FactoryBase_Factory::NewByteArray(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                (RegExpMacroAssembler::kTableSize / kBitsPerByte) as u32,
                allocation_type::kOld,
                kTaggedAligned,
            );
        }
        let table: Handle_ByteArray = {
            let mut t_1 = rt::room!(ZoneVector_u8);
            CreateBitTableByteArray(
                (*this).isolate_,
                {
                    ZoneVector_u8::internal_ctor_ZoneVector_u8_ref_07f54(&raw mut t_1, table_data);
                    &raw mut t_1
                },
                nibble_table,
            )
        };
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilBitInTable)(
            (*this).masm_,
            *cp_offset as i32,
            rt::same_bytes(table),
            rt::same_bytes(nibble_table),
            *advance_by as i32,
            *bounds_check_offset,
            *on_match,
            *on_no_match,
        );
    }

    pub unsafe fn Visit_55(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_55(this);
        let mut parts = argument_tuple;
        let cp_offset: *mut i16 = get_0_i16_i16_u16_a6ca(&raw mut parts);
        let advance_by: *mut i16 = get_1_i16_i16_u16_0af3(&raw mut parts);
        let character: *mut u16 = get_2_i16_i16_u16_9e47(&raw mut parts);
        let mask: *mut u32 = get_3_i16_i16_u16_1d16(&raw mut parts);
        let bounds_check_offset: *mut i32 = get_4_i16_i16_u16_22cd(&raw mut parts);
        let on_match: *mut *mut Label = get_5_i16_i16_u16_0d5a(&raw mut parts);
        let on_no_match: *mut *mut Label = get_6_i16_i16_u16_c32c(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilCharAnd)(
            (*this).masm_,
            *cp_offset as i32,
            *advance_by as i32,
            *character as u32,
            *mask,
            *bounds_check_offset,
            *on_match,
            *on_no_match,
        );
    }

    pub unsafe fn Visit_56(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_56(this);
        let mut parts = argument_tuple;
        let cp_offset: *mut i16 = get_0_i16_i16_u16_cff4(&raw mut parts);
        let advance_by: *mut i16 = get_1_i16_i16_u16_b3b5(&raw mut parts);
        let character: *mut u16 = get_2_i16_i16_u16_a290(&raw mut parts);
        let bounds_check_offset: *mut i32 = get_3_i16_i16_u16_e052(&raw mut parts);
        let on_match: *mut *mut Label = get_4_i16_i16_u16_4d12(&raw mut parts);
        let on_no_match: *mut *mut Label = get_5_i16_i16_u16_1758(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilChar)(
            (*this).masm_,
            *cp_offset as i32,
            *advance_by as i32,
            *character as u32,
            *bounds_check_offset,
            *on_match,
            *on_no_match,
        );
    }

    pub unsafe fn Visit_57(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_57(this);
        let mut parts = argument_tuple;
        let cp_offset: *mut i16 = get_0_i16_i16_u16_bf72(&raw mut parts);
        let advance_by: *mut i16 = get_1_i16_i16_u16_57bb(&raw mut parts);
        let char1: *mut u16 = get_2_i16_i16_u16_ca12(&raw mut parts);
        let char2: *mut u16 = get_3_i16_i16_u16_84a6(&raw mut parts);
        let bounds_check_offset: *mut i32 = get_4_i16_i16_u16_870f(&raw mut parts);
        let on_match: *mut *mut Label = get_5_i16_i16_u16_1a21(&raw mut parts);
        let on_no_match: *mut *mut Label = get_6_i16_i16_u16_49bf(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilCharOrChar)(
            (*this).masm_,
            *cp_offset as i32,
            *advance_by as i32,
            *char1 as u32,
            *char2 as u32,
            *bounds_check_offset,
            *on_match,
            *on_no_match,
        );
    }

    pub unsafe fn Visit_58(this: *mut Self) {
        let mut argument_tuple = rt::room!(tuple_i16_i16_u16_50c0);
        Self::GetArgumentValuesAsTuple_BytecodeOperands_58(&raw mut argument_tuple, this);
        let mut parts = rt::room!(tuple_i16_i16_u16_50c0);
        tuple_i16_i16_u16_50c0::ctor(&raw mut parts, &raw const argument_tuple);
        let cp_offset: *mut i16 = get_0_i16_i16_u16_e362(&raw mut parts);
        let advance_by: *mut i16 = get_1_i16_i16_u16_6c9d(&raw mut parts);
        let character: *mut u16 = get_2_i16_i16_u16_4749(&raw mut parts);
        let table_data: *mut ZoneVector_u8 = get_3_i16_i16_u16_67e5(&raw mut parts);
        let bounds_check_offset: *mut i32 = get_4_i16_i16_u16_eaf0(&raw mut parts);
        let on_match: *mut *mut Label = get_5_i16_i16_u16_0698(&raw mut parts);
        let on_no_match: *mut *mut Label = get_6_i16_i16_u16_3944(&raw mut parts);
        let table: Handle_ByteArray = {
            let mut t_1 = rt::room!(ZoneVector_u8);
            CreateBitTableByteArray(
                (*this).isolate_,
                {
                    ZoneVector_u8::internal_ctor_ZoneVector_u8_ref_07f54(&raw mut t_1, table_data);
                    &raw mut t_1
                },
                Handle_ByteArray::null(),
            )
        };
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilGtOrNotBitInTable)(
            (*this).masm_,
            *cp_offset as i32,
            *advance_by as i32,
            *character as u32,
            rt::same_bytes(table),
            *bounds_check_offset,
            *on_match,
            *on_no_match,
        );
    }

    pub unsafe fn Visit_59(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_59(this);
        let mut parts = argument_tuple;
        let cp_offset: *mut i16 = get_0_i16_i16_u32_702e(&raw mut parts);
        let advance_by: *mut i16 = get_1_i16_i16_u32_ca62(&raw mut parts);
        let both_chars: *mut u32 = get_2_i16_i16_u32_ef3e(&raw mut parts);
        let both_mask: *mut u32 = get_3_i16_i16_u32_52f1(&raw mut parts);
        let max_offset: *mut i32 = get_4_i16_i16_u32_5825(&raw mut parts);
        let chars1: *mut u32 = get_5_i16_i16_u32_5c00(&raw mut parts);
        let mask1: *mut u32 = get_6_i16_i16_u32_b3b3(&raw mut parts);
        let chars2: *mut u32 = get_7_i16_i16_u32_1532(&raw mut parts);
        let mask2: *mut u32 = get_8_i16_i16_u32_8239(&raw mut parts);
        let on_match1: *mut *mut Label = get_9_i16_i16_u32_03a0(&raw mut parts);
        let on_match2: *mut *mut Label = get_10_i16_i16_u32_9c63(&raw mut parts);
        let on_failure: *mut *mut Label = get_11_i16_i16_u32_0eb7(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilOneOfMasked)(
            (*this).masm_,
            *cp_offset as i32,
            *advance_by as i32,
            *both_chars,
            *both_mask,
            *max_offset,
            *chars1,
            *mask1,
            *chars2,
            *mask2,
            *on_match1,
            *on_match2,
            *on_failure,
        );
    }

    pub unsafe fn Visit_60(this: *mut Self) {
        let mut argument_tuple = rt::room!(tuple_i16_i16_8909);
        Self::GetArgumentValuesAsTuple_BytecodeOperands_60(&raw mut argument_tuple, this);
        let mut parts = rt::room!(tuple_i16_i16_8909);
        tuple_i16_i16_8909::ctor(&raw mut parts, &raw const argument_tuple);
        let bc0_cp_offset: *mut i16 = get_0_i16_i16_a5ec(&raw mut parts);
        let bc0_advance_by: *mut i16 = get_1_i16_i16_98f9(&raw mut parts);
        let bc0_table: *mut ZoneVector_u8 = get_2_i16_i16_ec1d(&raw mut parts);
        let bc1_bounds_check_offset: *mut i32 = get_3_i16_i16_45fa(&raw mut parts);
        let bc1_on_failure: *mut *mut Label = get_4_i16_i16_881a(&raw mut parts);
        let bc1_cp_offset: *mut i16 = get_5_i16_i16_72ff(&raw mut parts);
        let bc2_characters: *mut u32 = get_6_i16_i16_a1f6(&raw mut parts);
        let bc2_mask: *mut u32 = get_7_i16_i16_f3d6(&raw mut parts);
        let bc3_by: *mut i16 = get_8_i16_i16_f666(&raw mut parts);
        let bc4_bounds_check_offset: *mut i32 = get_9_i16_i16_0b49(&raw mut parts);
        let bc4_cp_offset: *mut i16 = get_10_i16_i16_f3b9(&raw mut parts);
        let bc5_characters: *mut u32 = get_11_i16_i16_206a(&raw mut parts);
        let bc5_mask: *mut u32 = get_12_i16_i16_389b(&raw mut parts);
        let bc5_on_equal: *mut *mut Label = get_13_i16_i16_0607(&raw mut parts);
        let bc6_characters: *mut u32 = get_14_i16_i16_6e59(&raw mut parts);
        let bc6_mask: *mut u32 = get_15_i16_i16_a68e(&raw mut parts);
        let bc6_on_equal: *mut *mut Label = get_16_i16_i16_e0ac(&raw mut parts);
        let bc7_characters: *mut u32 = get_17_i16_i16_91a0(&raw mut parts);
        let bc7_mask: *mut u32 = get_18_i16_i16_f000(&raw mut parts);
        let fallthrough_jump_target: *mut *mut Label = get_19_i16_i16_80a8(&raw mut parts);
        let mut args = RegExpMacroAssembler_SkipUntilOneOfMasked3Args {
            bc0_cp_offset: *bc0_cp_offset as i32,
            bc0_advance_by: *bc0_advance_by as i32,
            bc0_table: Handle_ByteArray::new(),
            bc0_nibble_table: Handle_ByteArray::new(),
            bc1_bounds_check_offset: *bc1_bounds_check_offset,
            bc1_on_failure: *bc1_on_failure,
            bc1_cp_offset: *bc1_cp_offset as i32,
            bc2_characters: *bc2_characters,
            bc2_mask: *bc2_mask,
            bc3_by: *bc3_by as i32,
            bc4_bounds_check_offset: *bc4_bounds_check_offset,
            bc4_cp_offset: *bc4_cp_offset as i32,
            bc5_characters: *bc5_characters,
            bc5_mask: *bc5_mask,
            bc5_on_equal: *bc5_on_equal,
            bc6_characters: *bc6_characters,
            bc6_mask: *bc6_mask,
            bc6_on_equal: *bc6_on_equal,
            bc7_characters: *bc7_characters,
            bc7_mask: *bc7_mask,
            fallthrough_jump_target: *fallthrough_jump_target,
        };
        // The nibble table is optionally constructed if we use SIMD.
        // The fallback version without SIMD for this bytecode emits
        // SkipUntilBitInTable, which might need the nibble table as well.
        let mut nibble_table = Handle_ByteArray::new();
        if ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilOneOfMasked3UseSimd)(
            (*this).masm_,
            &raw const args,
        ) || ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilBitInTableUseSimd)(
            (*this).masm_,
            *bc0_advance_by as i32,
        ) {
            nibble_table = FactoryBase_Factory::NewByteArray(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                (RegExpMacroAssembler::kTableSize / kBitsPerByte) as u32,
                allocation_type::kOld,
                kTaggedAligned,
            );
        }
        let table: Handle_ByteArray = {
            let mut t_1 = rt::room!(ZoneVector_u8);
            CreateBitTableByteArray(
                (*this).isolate_,
                {
                    ZoneVector_u8::internal_ctor_ZoneVector_u8_ref_07f54(&raw mut t_1, bc0_table);
                    &raw mut t_1
                },
                nibble_table,
            )
        };
        args.bc0_table = table;
        args.bc0_nibble_table = nibble_table;
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilOneOfMasked3)(
            (*this).masm_,
            &raw const args,
        );
    }

    pub unsafe fn Visit_0(this: *mut Self) {
        // TODO(437003349): Remove fallback. All bytecodes need to be implemented
        // from now on.
        if FlagValues::trace_regexp_assembler.to_bool() {
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(cout.p(), c"RegExp Code Generator: Unsupported Bytecode ".as_ptr()),
                    Bytecodes::Name_Bytecode(0),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
        (*this).has_unsupported_bytecode_ = true;
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn PreVisitBytecodes(this: *mut Self) {
        let mut no_gc = DisallowGarbageCollection::new();
        BytecodeIterator::ForEachBytecode_Lambda(
            &raw mut (*this).iter_,
            &mut CodeGenerator_PreVisitBytecodes_Lambda { this_: this, no_gc: &raw mut no_gc },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl CodeGenerator_PreVisitBytecodes_Lambda {
    #[inline]
    pub unsafe fn call_47(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_47_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_47_5_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_45(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_45_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_45_2_2_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_46(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_46_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_46_2_2_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_43(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_43_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_43_2_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_32(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_32_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_32_5_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_38(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_38_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_38_4_10::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_20(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_20_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_20_3_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_22(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_22_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_22_3_2_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_28(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_28_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_28_3_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_25(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_25_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_25_3_3_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_27(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_27_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_27_3_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_26(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_26_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_26_3_3_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_34(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_34_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_34_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_44(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_44_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_44_2_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_33(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_33_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_33_5_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_48(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_48_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_48_7_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_51(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_51_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_51_7_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_49(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_49_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_49_7_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_52(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_52_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_52_7_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_50(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_50_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_50_7_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_53(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_53_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_53_7_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_21(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_21_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_21_3_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_23(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_23_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_23_3_2_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_24(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_24_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_24_3_3_3_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_18(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_18_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_18_5_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_19(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_19_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_19_9_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_16(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_16_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_16_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_31(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_31_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_31_7_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_30(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_30_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_30_7_1_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_29(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_29_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_29_7_1_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_39(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_39_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_39_5_6_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_41(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_41_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_41_5_6_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_17(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_17_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_17_5_6_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_2_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_2_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_54(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_54_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_54_5_5_10_6_4_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_56(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_56_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_56_5_5_3_6_4_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_55(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_55_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_55_5_5_3_2_6_4_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_57(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_57_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_57_5_5_3_3_6_4_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_58(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_58_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_58_5_5_3_10_6_4_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_60(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_60_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_59(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_59_Lambda { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_44_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_17_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_24_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_18_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_46_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_30_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_25_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_45_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_51_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_39_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_19_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_60_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_50_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_55_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_57_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_53_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_26_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_33_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_54_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_34_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_27_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_16_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_43_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_21_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_59_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_2_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_31_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_49_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_41_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_56_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_32_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_22_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_23_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_58_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_20_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_28_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_38_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_48_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_47_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_29_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_52_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_47_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_47_5_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_45_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_45_2_2_4::Get_2(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_46_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_46_2_2_4::Get_2(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_43_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_43_2_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_32_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_32_5_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_38_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_38_4_10::Get_0(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_20_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_20_3_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_22_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_22_3_2_4::Get_2(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_28_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_28_3_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_25_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_25_3_3_4::Get_2(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_27_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_27_3_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_26_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_26_3_3_4::Get_2(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_34_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_34_4::Get_0(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_44_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_44_2_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_33_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_33_5_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_48_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_48_7_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_51_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_51_7_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_49_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_49_7_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_52_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_52_7_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_50_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_50_7_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_53_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_53_7_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_21_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_21_3_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_23_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_23_3_2_4::Get_2(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_24_Lambda {
    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_24_3_3_3_4::Get_3(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_18_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_18_5_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_19_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_19_9_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_16_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_16_4::Get_0(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_31_Lambda {
    #[inline]
    pub unsafe fn call_1(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_31_7_4::Get_1(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_30_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_30_7_1_4::Get_2(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_29_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_29_7_1_4::Get_2(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_39_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_39_5_6_4::Get_2(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_41_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_41_5_6_4::Get_2(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_17_Lambda {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_17_5_6_4::Get_2(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_2_Lambda {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_2_4::Get_0(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            BitVector::Add(&raw mut (*(*this).this_).indirect_jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_54_Lambda {
    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_54_5_5_10_6_4_4::Get_4(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }

    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_54_5_5_10_6_4_4::Get_5(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_56_Lambda {
    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_56_5_5_3_6_4_4::Get_4(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }

    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_56_5_5_3_6_4_4::Get_5(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_55_Lambda {
    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_5(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }

    #[inline]
    pub unsafe fn call_6(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_6(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_57_Lambda {
    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_5(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }

    #[inline]
    pub unsafe fn call_6(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_6(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_58_Lambda {
    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_5(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }

    #[inline]
    pub unsafe fn call_6(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_6(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_60_Lambda {
    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_4(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }

    #[inline]
    pub unsafe fn call_13(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_13(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }

    #[inline]
    pub unsafe fn call_16(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_16(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }

    #[inline]
    pub unsafe fn call_19(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_19(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_59_Lambda {
    #[inline]
    pub unsafe fn call_11(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_11(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }

    #[inline]
    pub unsafe fn call_9(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_9(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }

    #[inline]
    pub unsafe fn call_10(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_10(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*(*(*this).this_).bytecode_.op_arrow().op_arrow().op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label: *mut Label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator {
    pub unsafe fn VisitBytecodes(this: *mut Self) {
        while !BytecodeIterator::done(&raw const (*this).iter_) && !(*this).has_unsupported_bytecode_ {
            if BitVector::Contains(
                &raw const (*this).jump_targets_,
                BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            ) {
                if BitVector::Contains(
                    &raw const (*this).indirect_jump_targets_,
                    BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
                ) {
                    ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).BindJumpTarget)(
                        (*this).masm_,
                        (*this).labels_.offset(BytecodeIterator::current_offset(&raw const (*this).iter_) as isize),
                    );
                } else {
                    ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).Bind)(
                        (*this).masm_,
                        (*this).labels_.offset(BytecodeIterator::current_offset(&raw const (*this).iter_) as isize),
                    );
                }
            }
            Bytecodes::regexp_DispatchOnBytecode_Lambda_Bytecode_Lambda_ref_334_91527(
                BytecodeIterator::current_bytecode(&raw const (*this).iter_),
                &mut CodeGenerator_VisitBytecodes_Lambda { this_: this },
            );
            BytecodeIterator::advance(&raw mut (*this).iter_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_VisitBytecodes_Lambda {
    pub this_: *mut CodeGenerator,
}

impl CodeGenerator_VisitBytecodes_Lambda {
    #[inline]
    pub unsafe fn call_47(this: *const Self) { CodeGenerator::Visit_47((*this).this_); }

    #[inline]
    pub unsafe fn call_15(this: *const Self) { CodeGenerator::Visit_15((*this).this_); }

    #[inline]
    pub unsafe fn call_9(this: *const Self) { CodeGenerator::Visit_9((*this).this_); }

    #[inline]
    pub unsafe fn call_45(this: *const Self) { CodeGenerator::Visit_45((*this).this_); }

    #[inline]
    pub unsafe fn call_46(this: *const Self) { CodeGenerator::Visit_46((*this).this_); }

    #[inline]
    pub unsafe fn call_36(this: *const Self) { CodeGenerator::Visit_36((*this).this_); }

    #[inline]
    pub unsafe fn call_0(this: *const Self) { CodeGenerator::Visit_0((*this).this_); }

    #[inline]
    pub unsafe fn call_43(this: *const Self) { CodeGenerator::Visit_43((*this).this_); }

    #[inline]
    pub unsafe fn call_32(this: *const Self) { CodeGenerator::Visit_32((*this).this_); }

    #[inline]
    pub unsafe fn call_38(this: *const Self) { CodeGenerator::Visit_38((*this).this_); }

    #[inline]
    pub unsafe fn call_20(this: *const Self) { CodeGenerator::Visit_20((*this).this_); }

    #[inline]
    pub unsafe fn call_22(this: *const Self) { CodeGenerator::Visit_22((*this).this_); }

    #[inline]
    pub unsafe fn call_28(this: *const Self) { CodeGenerator::Visit_28((*this).this_); }

    #[inline]
    pub unsafe fn call_25(this: *const Self) { CodeGenerator::Visit_25((*this).this_); }

    #[inline]
    pub unsafe fn call_27(this: *const Self) { CodeGenerator::Visit_27((*this).this_); }

    #[inline]
    pub unsafe fn call_26(this: *const Self) { CodeGenerator::Visit_26((*this).this_); }

    #[inline]
    pub unsafe fn call_34(this: *const Self) { CodeGenerator::Visit_34((*this).this_); }

    #[inline]
    pub unsafe fn call_44(this: *const Self) { CodeGenerator::Visit_44((*this).this_); }

    #[inline]
    pub unsafe fn call_33(this: *const Self) { CodeGenerator::Visit_33((*this).this_); }

    #[inline]
    pub unsafe fn call_48(this: *const Self) { CodeGenerator::Visit_48((*this).this_); }

    #[inline]
    pub unsafe fn call_51(this: *const Self) { CodeGenerator::Visit_51((*this).this_); }

    #[inline]
    pub unsafe fn call_49(this: *const Self) { CodeGenerator::Visit_49((*this).this_); }

    #[inline]
    pub unsafe fn call_52(this: *const Self) { CodeGenerator::Visit_52((*this).this_); }

    #[inline]
    pub unsafe fn call_50(this: *const Self) { CodeGenerator::Visit_50((*this).this_); }

    #[inline]
    pub unsafe fn call_53(this: *const Self) { CodeGenerator::Visit_53((*this).this_); }

    #[inline]
    pub unsafe fn call_21(this: *const Self) { CodeGenerator::Visit_21((*this).this_); }

    #[inline]
    pub unsafe fn call_23(this: *const Self) { CodeGenerator::Visit_23((*this).this_); }

    #[inline]
    pub unsafe fn call_24(this: *const Self) { CodeGenerator::Visit_24((*this).this_); }

    #[inline]
    pub unsafe fn call_18(this: *const Self) { CodeGenerator::Visit_18((*this).this_); }

    #[inline]
    pub unsafe fn call_19(this: *const Self) { CodeGenerator::Visit_19((*this).this_); }

    #[inline]
    pub unsafe fn call_8(this: *const Self) { CodeGenerator::Visit_8((*this).this_); }

    #[inline]
    pub unsafe fn call_13(this: *const Self) { CodeGenerator::Visit_13((*this).this_); }

    #[inline]
    pub unsafe fn call_16(this: *const Self) { CodeGenerator::Visit_16((*this).this_); }

    #[inline]
    pub unsafe fn call_31(this: *const Self) { CodeGenerator::Visit_31((*this).this_); }

    #[inline]
    pub unsafe fn call_30(this: *const Self) { CodeGenerator::Visit_30((*this).this_); }

    #[inline]
    pub unsafe fn call_29(this: *const Self) { CodeGenerator::Visit_29((*this).this_); }

    #[inline]
    pub unsafe fn call_39(this: *const Self) { CodeGenerator::Visit_39((*this).this_); }

    #[inline]
    pub unsafe fn call_40(this: *const Self) { CodeGenerator::Visit_40((*this).this_); }

    #[inline]
    pub unsafe fn call_41(this: *const Self) { CodeGenerator::Visit_41((*this).this_); }

    #[inline]
    pub unsafe fn call_42(this: *const Self) { CodeGenerator::Visit_42((*this).this_); }

    #[inline]
    pub unsafe fn call_17(this: *const Self) { CodeGenerator::Visit_17((*this).this_); }

    #[inline]
    pub unsafe fn call_37(this: *const Self) { CodeGenerator::Visit_37((*this).this_); }

    #[inline]
    pub unsafe fn call_10(this: *const Self) { CodeGenerator::Visit_10((*this).this_); }

    #[inline]
    pub unsafe fn call_12(this: *const Self) { CodeGenerator::Visit_12((*this).this_); }

    #[inline]
    pub unsafe fn call_2(this: *const Self) { CodeGenerator::Visit_2((*this).this_); }

    #[inline]
    pub unsafe fn call_1(this: *const Self) { CodeGenerator::Visit_1((*this).this_); }

    #[inline]
    pub unsafe fn call_11(this: *const Self) { CodeGenerator::Visit_11((*this).this_); }

    #[inline]
    pub unsafe fn call_4(this: *const Self) { CodeGenerator::Visit_4((*this).this_); }

    #[inline]
    pub unsafe fn call_6(this: *const Self) { CodeGenerator::Visit_6((*this).this_); }

    #[inline]
    pub unsafe fn call_35(this: *const Self) { CodeGenerator::Visit_35((*this).this_); }

    #[inline]
    pub unsafe fn call_7(this: *const Self) { CodeGenerator::Visit_7((*this).this_); }

    #[inline]
    pub unsafe fn call_54(this: *const Self) { CodeGenerator::Visit_54((*this).this_); }

    #[inline]
    pub unsafe fn call_56(this: *const Self) { CodeGenerator::Visit_56((*this).this_); }

    #[inline]
    pub unsafe fn call_55(this: *const Self) { CodeGenerator::Visit_55((*this).this_); }

    #[inline]
    pub unsafe fn call_57(this: *const Self) { CodeGenerator::Visit_57((*this).this_); }

    #[inline]
    pub unsafe fn call_58(this: *const Self) { CodeGenerator::Visit_58((*this).this_); }

    #[inline]
    pub unsafe fn call_60(this: *const Self) { CodeGenerator::Visit_60((*this).this_); }

    #[inline]
    pub unsafe fn call_59(this: *const Self) { CodeGenerator::Visit_59((*this).this_); }

    #[inline]
    pub unsafe fn call_14(this: *const Self) { CodeGenerator::Visit_14((*this).this_); }

    #[inline]
    pub unsafe fn call_3(this: *const Self) { CodeGenerator::Visit_3((*this).this_); }

    #[inline]
    pub unsafe fn call_5(this: *const Self) { CodeGenerator::Visit_5((*this).this_); }
}

impl CodeGenerator {
    pub unsafe fn GetLabel(this: *const Self, offset: u32) -> *mut Label { (*this).labels_.offset(offset as isize) }

    pub unsafe fn NativeMasm(this: *mut Self) -> *mut MacroAssembler {
        let masm: *mut MacroAssembler =
            ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).masm)((*this).masm_);
        masm
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator {
    pub isolate_: *mut Isolate,
    pub zone_: Zone,
    pub masm_: *mut RegExpMacroAssembler,
    pub bytecode_: DirectHandle_TrustedByteArray,
    pub iter_: BytecodeIterator,
    // Zone allocated Array of Labels for each offset. Access is only valid for
    // offsets that are jump targets (indicated by jump_targets_).
    pub labels_: *mut Label,
    // BitVector indicating if a specific offset is a valid jump target.
    // Labels are allocated for all offsets that are jump targets.
    pub jump_targets_: BitVector,
    // BitVector indicating if a specific offset is an indirect jump target.
    // Indirect Jump Targets are all targets of `PushBacktrack`.
    // This is required for CFI.
    pub indirect_jump_targets_: BitVector,
    pub has_unsupported_bytecode_: bool,
}

impl rt::Destroy for CodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeGenerator) { CodeGenerator::dtor(this) }
}

impl CodeGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeIterator::dtor(&raw mut (*this).iter_);
        Zone::dtor(&raw mut (*this).zone_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_Result_ {
    pub error_: Error,
    pub code_: DirectHandle_Code,
}

impl CodeGenerator_Result_ {
    #[inline]
    pub unsafe fn new_DirectHandle_Code(code: DirectHandle_Code) -> Self { Self { error_: error::kNone, code_: code } }

    #[inline]
    pub unsafe fn UnsupportedBytecode() -> Self { Self::new(error::kUnsupportedBytecode) }

    #[inline]
    pub unsafe fn Succeeded(self) -> bool { self.error_ == error::kNone }

    #[inline]
    pub unsafe fn code(self) -> DirectHandle_Code { self.code_ }

    #[inline]
    pub unsafe fn new(err: Error) -> Self { Self { error_: err, code_: DirectHandle_Code::new() } }
}
