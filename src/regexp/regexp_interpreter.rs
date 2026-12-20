// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-interpreter.cc, src/regexp/regexp-interpreter.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::bounds::IsInRange_u32_i8;
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal};
use crate::src::base::small_vector::SmallVector_i32_64;
use crate::src::base::strings::kUC16Size;
use crate::src::base::vector::{Vector_const_u16, Vector_const_u8};
use crate::src::common::assert_scope::{DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::common::globals::{kBitsPerByte, kBitsPerByteLog2};
use crate::src::copies::base::logging::{CmpGEImpl_i32_i32, CmpLEImpl_u16_u16, CmpLTImpl_usize_i32};
use crate::src::copies::lib::__memory::allocator::allocator_i32;
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;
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
    __tuple_impl_ee85, __tuple_impl_f03d, __tuple_impl_f1d4, __tuple_impl_f527, __tuple_impl_fab5, apply_Lambda_0266,
    apply_Lambda_0278, apply_Lambda_02f6, apply_Lambda_07fd, apply_Lambda_09a0, apply_Lambda_0a77, apply_Lambda_0d50,
    apply_Lambda_138a, apply_Lambda_1524, apply_Lambda_19fe, apply_Lambda_1e8c, apply_Lambda_1ef6, apply_Lambda_2315,
    apply_Lambda_2557, apply_Lambda_2631, apply_Lambda_2649, apply_Lambda_2686, apply_Lambda_2af6, apply_Lambda_2b95,
    apply_Lambda_2d0b, apply_Lambda_2d38, apply_Lambda_2e41, apply_Lambda_2f44, apply_Lambda_335f, apply_Lambda_3420,
    apply_Lambda_3641, apply_Lambda_37f6, apply_Lambda_38c9, apply_Lambda_3bcf, apply_Lambda_3c59, apply_Lambda_3c9e,
    apply_Lambda_42e4, apply_Lambda_44be, apply_Lambda_44f5, apply_Lambda_4727, apply_Lambda_47e5, apply_Lambda_4b1b,
    apply_Lambda_4b65, apply_Lambda_4fca, apply_Lambda_5271, apply_Lambda_52b1, apply_Lambda_5391, apply_Lambda_53ec,
    apply_Lambda_5519, apply_Lambda_5547, apply_Lambda_5980, apply_Lambda_6245, apply_Lambda_6a13, apply_Lambda_6b11,
    apply_Lambda_6bf9, apply_Lambda_6c8d, apply_Lambda_7133, apply_Lambda_714a, apply_Lambda_74f2, apply_Lambda_77a4,
    apply_Lambda_77c5, apply_Lambda_781a, apply_Lambda_7be7, apply_Lambda_7f09, apply_Lambda_8130, apply_Lambda_86f4,
    apply_Lambda_8791, apply_Lambda_8bd5, apply_Lambda_8c1e, apply_Lambda_9099, apply_Lambda_90ba, apply_Lambda_90c0,
    apply_Lambda_9227, apply_Lambda_92e0, apply_Lambda_93c0, apply_Lambda_93e0, apply_Lambda_9591, apply_Lambda_9a90,
    apply_Lambda_9b8d, apply_Lambda_9e1d, apply_Lambda_a2e8, apply_Lambda_a315, apply_Lambda_a832, apply_Lambda_a890,
    apply_Lambda_a8d1, apply_Lambda_ab9a, apply_Lambda_abb7, apply_Lambda_b312, apply_Lambda_b32e, apply_Lambda_b55a,
    apply_Lambda_c07d, apply_Lambda_c3db, apply_Lambda_c54f, apply_Lambda_c93e, apply_Lambda_cb97, apply_Lambda_d332,
    apply_Lambda_d340, apply_Lambda_d3bf, apply_Lambda_d4a8, apply_Lambda_d6fc, apply_Lambda_d9bf, apply_Lambda_e065,
    apply_Lambda_e620, apply_Lambda_e68f, apply_Lambda_ead8, apply_Lambda_ebbf, apply_Lambda_ec50, apply_Lambda_ed9a,
    apply_Lambda_ee1a, apply_Lambda_ef14, apply_Lambda_ef4c, apply_Lambda_f41c, apply_Lambda_f4ca, apply_Lambda_f516,
    apply_Lambda_f978, apply_Lambda_fccb, apply_Lambda_ff5b, get_0_StandardCharacterSet_u32, get_0_i16,
    get_0_i16_i16_8377, get_0_i16_i16_f40b, get_0_i16_i16_u16_73f0, get_0_i16_i16_u16_i32_u32_u32,
    get_0_i16_i16_u16_u16_i32_u32_u32, get_0_i16_i16_u16_u32_i32_u32_u32, get_0_i16_i16_u32_ecb3, get_0_i16_i32_u32,
    get_0_i16_u32, get_0_u16, get_0_u16_StackCheckFlag, get_0_u16_i16, get_0_u16_i32, get_0_u16_i32_u32, get_0_u16_u16,
    get_0_u16_u16_u16_u32, get_0_u16_u16_u32, get_0_u16_u32, get_0_u16_u32_u32, get_0_u32_1102, get_0_u32_const_u8_ptr,
    get_0_u32_u32, get_0_u32_u32_u32_1102, get_10_i16_i16_f85f, get_10_i16_i16_u32_f83d, get_11_i16_i16_7ab4,
    get_11_i16_i16_u32_444b, get_12_i16_i16_2ddb, get_13_i16_i16_d389, get_14_i16_i16_4040, get_15_i16_i16_0c57,
    get_16_i16_i16_ae8f, get_17_i16_i16_476f, get_18_i16_i16_df20, get_19_i16_i16_a535, get_1_StandardCharacterSet_u32,
    get_1_i16_i16_9658, get_1_i16_i16_b1a5, get_1_i16_i16_u16_3fea, get_1_i16_i16_u16_i32_u32_u32,
    get_1_i16_i16_u16_u16_i32_u32_u32, get_1_i16_i16_u16_u32_i32_u32_u32, get_1_i16_i16_u32_cefa, get_1_i16_i32_u32,
    get_1_i16_u32, get_1_u16_StackCheckFlag, get_1_u16_i16, get_1_u16_i32, get_1_u16_i32_u32, get_1_u16_u16,
    get_1_u16_u16_u16_u32, get_1_u16_u16_u32, get_1_u16_u32, get_1_u16_u32_u32, get_1_u32_const_u8_ptr, get_1_u32_u32,
    get_1_u32_u32_u32_1102, get_2_i16_i16_69b3, get_2_i16_i16_95d0, get_2_i16_i16_u16_044b,
    get_2_i16_i16_u16_i32_u32_u32, get_2_i16_i16_u16_u16_i32_u32_u32, get_2_i16_i16_u16_u32_i32_u32_u32,
    get_2_i16_i16_u32_24ae, get_2_i16_i32_u32, get_2_u16_i32_u32, get_2_u16_u16_u16_u32, get_2_u16_u16_u32,
    get_2_u16_u32_u32, get_2_u32_u32_u32_1102, get_3_i16_i16_8b36, get_3_i16_i16_ee6d, get_3_i16_i16_u16_0370,
    get_3_i16_i16_u16_i32_u32_u32, get_3_i16_i16_u16_u16_i32_u32_u32, get_3_i16_i16_u16_u32_i32_u32_u32,
    get_3_i16_i16_u32_0fcb, get_3_u16_u16_u16_u32, get_4_i16_i16_27e0, get_4_i16_i16_48e5, get_4_i16_i16_u16_a47b,
    get_4_i16_i16_u16_i32_u32_u32, get_4_i16_i16_u16_u16_i32_u32_u32, get_4_i16_i16_u16_u32_i32_u32_u32,
    get_4_i16_i16_u32_90e8, get_5_i16_i16_1dc3, get_5_i16_i16_bbf2, get_5_i16_i16_u16_55e0,
    get_5_i16_i16_u16_i32_u32_u32, get_5_i16_i16_u16_u16_i32_u32_u32, get_5_i16_i16_u16_u32_i32_u32_u32,
    get_5_i16_i16_u32_4b70, get_6_i16_i16_657a, get_6_i16_i16_u16_e447, get_6_i16_i16_u16_u16_i32_u32_u32,
    get_6_i16_i16_u16_u32_i32_u32_u32, get_6_i16_i16_u32_f77b, get_7_i16_i16_0e5b, get_7_i16_i16_u32_c52c,
    get_8_i16_i16_fc34, get_8_i16_i16_u32_c161, get_9_i16_i16_3479, get_9_i16_i16_u32_96a6,
    make_tuple_StandardCharacterSet_u32, make_tuple_i16, make_tuple_i16_i16_const_u8_ptr_i32_u32_u32,
    make_tuple_i16_i16_d476, make_tuple_i16_i16_u16_378e, make_tuple_i16_i16_u16_i32_u32_u32,
    make_tuple_i16_i16_u16_u16_i32_u32_u32, make_tuple_i16_i16_u16_u32_i32_u32_u32, make_tuple_i16_i16_u32_u32_000e,
    make_tuple_i16_i32_u32, make_tuple_i16_u32, make_tuple_u16, make_tuple_u16_StackCheckFlag, make_tuple_u16_i16,
    make_tuple_u16_i32, make_tuple_u16_i32_u32, make_tuple_u16_u16, make_tuple_u16_u16_u16_u32, make_tuple_u16_u16_u32,
    make_tuple_u16_u32, make_tuple_u16_u32_u32, make_tuple_u32, make_tuple_u32_const_u8_ptr, make_tuple_u32_u32,
    make_tuple_u32_u32_u32, tuple_06aa, tuple_0b2f, tuple_1b0e, tuple_1cf7, tuple_24c6, tuple_27af, tuple_30e5,
    tuple_396f, tuple_49dd, tuple_5491, tuple_63be, tuple_65e8, tuple_6df8, tuple_6eba, tuple_8173, tuple_8474,
    tuple_8562, tuple_8601, tuple_StandardCharacterSet_u32, tuple_a53f, tuple_a6ac, tuple_a801, tuple_ab11, tuple_ad12,
    tuple_b53e, tuple_be60, tuple_bf85, tuple_c3a7, tuple_d13f, tuple_d4ed, tuple_d7c3, tuple_dcce, tuple_def0,
    tuple_df3f, tuple_e09b, tuple_eb78, tuple_ee69, tuple_ee9b, tuple_eecd, tuple_efd7, tuple_f16a, tuple_f406,
    tuple_fb5d, tuple_fdaf, tuple_i16, tuple_i16_i16_3642, tuple_i16_i16_const_u8_ptr_i32_u32_u32,
    tuple_i16_i16_u16_3bcd, tuple_i16_i16_u16_i32_u32_u32, tuple_i16_i16_u16_u16_i32_u32_u32,
    tuple_i16_i16_u16_u32_i32_u32_u32, tuple_i16_i16_u32_u32_5949, tuple_i16_i32_u32, tuple_i16_u32, tuple_u16,
    tuple_u16_StackCheckFlag, tuple_u16_i16, tuple_u16_i32, tuple_u16_i32_u32, tuple_u16_u16, tuple_u16_u16_u16_u32,
    tuple_u16_u16_u32, tuple_u16_u32, tuple_u16_u32_u32, tuple_u32, tuple_u32_const_u8_ptr, tuple_u32_u32,
    tuple_u32_u32_u32,
};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_IrRegExpData, DirectHandle_String_, DirectHandle_TrustedByteArray, HandleScope,
};
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::casting::{
    Cast_String__Object_Tagged, SbxCast_IrRegExpData_298e, TrustedCast_TrustedObject_Object_Tagged,
};
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_TrustedByteArray_4388;
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp, RegExpData};
use crate::src::objects::oddball_predicates::IsExceptionHole;
use crate::src::objects::string::{String_, String__FlatContent};
use crate::src::objects::tagged::{Tagged_IrRegExpData, Tagged_Object, Tagged_String_, Tagged_TrustedByteArray};
use crate::src::regexp::regexp::{RegExp, RegExp_CallOrigin};
use crate::src::regexp::regexp_ast::{StandardCharacterSet, standard_character_set};
use crate::src::regexp::regexp_bytecodes::{
    Bytecode, BytecodeOperandsBase_11_7_8, BytecodeOperandsBase_12_7, BytecodeOperandsBase_15_5,
    BytecodeOperandsBase_16_4, BytecodeOperandsBase_17_5_6_4, BytecodeOperandsBase_18_5_4, BytecodeOperandsBase_19_9_4,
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
    BytecodeOperandsBase_8_7_7, BytecodeOperandsBase_9_7_5, Bytecodes, bytecode,
};
use crate::src::regexp::regexp_flags::IsEitherUnicode;
use crate::src::regexp::regexp_macro_assembler::{RegExpMacroAssembler, RegExpMacroAssembler_StackCheckFlag};
use crate::src::regexp::regexp_stack::Stack;
use crate::src::regexp::regexp_utils::Utils;
use crate::src::sandbox::hardware_support::ExitSandboxScope;
use crate::src::utils::memcopy::MemCopy;
use crate::src::utils::utils::{CompareCharsEqual_u16_u16, CompareCharsEqual_u8_u8};

pub unsafe fn BackRefMatchesNoCase_Vector_const_u16(
    isolate: *mut Isolate,
    from: i32,
    current: i32,
    len: i32,
    subject: Vector_const_u16,
    unicode: bool,
) -> bool {
    let offset_a = subject.at(from as usize) as *mut u16 as usize;
    let offset_b = subject.at(current as usize) as *mut u16 as usize;
    let length = len.wrapping_mul(kUC16Size) as usize;
    let result: bool = if unicode {
        RegExpMacroAssembler::CaseInsensitiveCompareUnicode(offset_a, offset_b, length, isolate)
    } else {
        RegExpMacroAssembler::CaseInsensitiveCompareNonUnicode(offset_a, offset_b, length, isolate)
    } != 0;
    result as i32 == 1
}

pub unsafe fn BackRefMatchesNoCase(
    isolate: *mut Isolate,
    mut from: i32,
    mut current: i32,
    len: i32,
    subject: Vector_const_u8,
    unicode: bool,
) -> bool {
    // For Latin1 characters the unicode flag makes no difference.
    for _ in 0..len {
        let mut old_char = *subject.op_index(from as usize) as u32;
        from = from.wrapping_add(1);
        let mut new_char = *subject.op_index(current as usize) as u32;
        current = current.wrapping_add(1);
        if old_char == new_char {
            continue;
        }
        // Convert both characters to lower case.
        old_char |= 0x20;
        new_char |= 0x20;
        if old_char != new_char {
            return false;
        }
        // Not letters in the ASCII range and Latin-1 range.
        if old_char.wrapping_sub(b'a' as u32) > (b'z' as i32 - b'a' as i32) as u32
            && !(old_char.wrapping_sub(224) <= (254i32 - 224) as u32 && old_char != 247)
        {
            return false;
        }
    }
    true
}

#[inline]
pub unsafe fn BitsPerChar_u8() -> i32 { (kBitsPerByte as usize * size_of::<u8>()) as i32 }

#[inline]
pub unsafe fn BitsPerChar_u16() -> i32 { (kBitsPerByte as usize * size_of::<u16>()) as i32 }

pub unsafe fn Load2Characters_u8(string: Vector_const_u8, index: i32) -> u32 {
    (*string.op_index(index as usize) as i32
        | (*string.op_index(index.wrapping_add(1) as usize) as i32).wrapping_shl(BitsPerChar_u8() as u32)) as u32
}

pub unsafe fn Load2Characters_u16(string: Vector_const_u16, index: i32) -> u32 {
    (*string.op_index(index as usize) as i32
        | (*string.op_index(index.wrapping_add(1) as usize) as i32).wrapping_shl(BitsPerChar_u16() as u32)) as u32
}

pub unsafe fn Load4Characters(string: Vector_const_u8, index: i32) -> u32 {
    (*string.op_index(index as usize) as i32
        | ((*string.op_index(index.wrapping_add(1) as usize) as i32) << 8)
        | ((*string.op_index(index.wrapping_add(2) as usize) as i32) << 16)
        | ((*string.op_index(index.wrapping_add(3) as usize) as i32) << 24)) as u32
}

pub unsafe fn Load4Characters_Vector_const_u16_ref(p1: *const Vector_const_u16, p2: i32) -> u32 {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

// A simple abstraction over the backtracking stack used by the interpreter.
//
// Despite the name 'backtracking' stack, it's actually used as a generic stack
// that stores both program counters (= offsets into the bytecode) and generic
// integer values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BacktrackStack {
    pub data_: SmallVector_i32_64,
}

impl rt::Destroy for BacktrackStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut BacktrackStack) { BacktrackStack::dtor(this) }
}

impl BacktrackStack {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SmallVector_i32_64::dtor(&raw mut (*this).data_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) { SmallVector_i32_64::ctor(&raw mut (*this).data_); }

    #[inline]
    pub unsafe fn push(this: *mut Self, mut v: i32) -> bool {
        SmallVector_i32_64::emplace_back_i32_ref(&raw mut (*this).data_, &raw mut v);
        SmallVector_i32_64::size(&raw const (*this).data_) as i32 <= Self::kMaxSize
    }

    #[inline]
    pub unsafe fn peek(this: *const Self) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(!SmallVector_i32_64::empty(&raw const (*this).data_), V8_Fatal, c"!data_.empty()");
        *SmallVector_i32_64::back(&raw const (*this).data_)
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) -> i32 {
        let v = Self::peek(this);
        SmallVector_i32_64::pop_back(&raw mut (*this).data_, 1);
        v
    }

    // The 'sp' is the index of the first empty element in the stack.
    #[inline]
    pub unsafe fn sp(this: *const Self) -> i32 { SmallVector_i32_64::size(&raw const (*this).data_) as i32 }

    #[inline]
    pub unsafe fn set_sp(this: *mut Self, new_sp: u32) {
        SmallVector_i32_64::resize(&raw mut (*this).data_, new_sp as usize);
    }

    pub const kMaxSize: i32 = (Stack::kMaximumStackSize / size_of::<i32>()) as i32;
}

// Registers used during interpreter execution. These consist of output
// registers in indices [0, output_register_count[ which will contain matcher
// results as a {start,end} index tuple for each capture (where the whole match
// counts as implicit capture 0); and internal registers in indices
// [output_register_count, total_register_count[.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterRegisters {
    pub registers_: SmallVector_i32_64,
    pub output_registers_: *mut i32,
    pub total_register_count_: i32,
    pub output_register_count_: i32,
}

impl rt::Destroy for InterpreterRegisters {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterRegisters) { InterpreterRegisters::dtor(this) }
}

impl InterpreterRegisters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SmallVector_i32_64::dtor(&raw mut (*this).registers_); }

    pub const kNoMatchValue: i32 = -1;
}

pub static InterpreterRegisters_kNoMatchValue_: rt::Const<i32> = rt::Const::new(InterpreterRegisters::kNoMatchValue);

impl InterpreterRegisters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        total_register_count: i32,
        output_registers: *mut i32,
        output_register_count: i32,
    ) {
        SmallVector_i32_64::ctor_usize(
            &raw mut (*this).registers_,
            total_register_count as usize,
            InterpreterRegisters_kNoMatchValue_.p(),
            rt::zeroed!(allocator_i32),
        );
        (*this).output_registers_ = output_registers;
        (*this).total_register_count_ = total_register_count;
        (*this).output_register_count_ = output_register_count;
        // TODO(jgruber): Use int32_t consistently for registers. Currently, CSA
        // uses int32_t while runtime uses int.
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpGEImpl_i32_i32(output_register_count, 2);
        rt::check!(_cmp, V8_Fatal, c"output_register_count >= 2");
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpGEImpl_i32_i32(total_register_count, output_register_count);
        rt::check!(_cmp, V8_Fatal, c"total_register_count >= output_register_count");
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLEImpl_i32_i32(total_register_count, RegExpMacroAssembler::kMaxRegisterCount);
        rt::check!(_cmp, V8_Fatal, c"total_register_count <= RegExpMacroAssembler::kMaxRegisterCount");
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_usize_i32(index, (*this).total_register_count_);
        rt::check!(_cmp, V8_Fatal, c"index < total_register_count_");
        SmallVector_i32_64::op_index(&raw mut (*this).registers_, index)
    }

    #[inline]
    pub unsafe fn CopyToOutputRegisters(this: *mut Self) {
        MemCopy(
            (*this).output_registers_ as *mut rt::c_void,
            SmallVector_i32_64::data(&raw mut (*this).registers_) as *const rt::c_void,
            ((*this).output_register_count_ as usize).wrapping_mul(size_of::<i32>()),
        );
    }
}

pub unsafe fn ThrowStackOverflow(isolate: *mut Isolate, call_origin: RegExp_CallOrigin) -> IrregexpInterpreter_Result_ {
    rt::check!(call_origin == RegExp::kFromRuntime, V8_Fatal, c"call_origin == RegExp::CallOrigin::kFromRuntime");
    // We abort interpreter execution after the stack overflow is thrown, and thus
    // allow allocation here despite the outer DisallowGarbageCollectionScope.
    Isolate::StackOverflow(isolate);
    IrregexpInterpreter::EXCEPTION
}

// Only throws if called from the runtime, otherwise just returns the EXCEPTION
// status code.
pub unsafe fn MaybeThrowStackOverflow(
    isolate: *mut Isolate,
    call_origin: RegExp_CallOrigin,
) -> IrregexpInterpreter_Result_ {
    if call_origin == RegExp::kFromRuntime {
        ThrowStackOverflow(isolate, call_origin)
    } else {
        IrregexpInterpreter::EXCEPTION
    }
}

pub unsafe fn UpdateCodeAndSubjectReferences_u8(
    isolate: *mut Isolate,
    code_array: DirectHandle_TrustedByteArray,
    subject_string: DirectHandle_String_,
    code_array_out: *mut Tagged_TrustedByteArray,
    code_base_out: *mut *const u8,
    pc_out: *mut *const u8,
    subject_string_out: *mut Tagged_String_,
    subject_string_vector_out: *mut Vector_const_u8,
) {
    let no_gc = DisallowGarbageCollection::new();
    if *code_base_out
        != PrimitiveArrayBase_TrustedByteArray_4388::begin(
            code_array.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
        ) as *const u8
    {
        *code_array_out = code_array.op_deref();
        let pc_offset: isize = rt::ptr_diff(*pc_out, *code_base_out);
        *code_base_out = PrimitiveArrayBase_TrustedByteArray_4388::begin(
            code_array.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
        );
        *pc_out = (*code_base_out).offset(pc_offset);
    }
    *subject_string_out = subject_string.op_deref();
    *subject_string_vector_out =
        String_::GetCharVector_u8(subject_string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
}

pub unsafe fn UpdateCodeAndSubjectReferences_u16(
    isolate: *mut Isolate,
    code_array: DirectHandle_TrustedByteArray,
    subject_string: DirectHandle_String_,
    code_array_out: *mut Tagged_TrustedByteArray,
    code_base_out: *mut *const u8,
    pc_out: *mut *const u8,
    subject_string_out: *mut Tagged_String_,
    subject_string_vector_out: *mut Vector_const_u16,
) {
    let no_gc = DisallowGarbageCollection::new();
    if *code_base_out
        != PrimitiveArrayBase_TrustedByteArray_4388::begin(
            code_array.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
        ) as *const u8
    {
        *code_array_out = code_array.op_deref();
        let pc_offset: isize = rt::ptr_diff(*pc_out, *code_base_out);
        *code_base_out = PrimitiveArrayBase_TrustedByteArray_4388::begin(
            code_array.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
        );
        *pc_out = (*code_base_out).offset(pc_offset);
    }
    *subject_string_out = subject_string.op_deref();
    *subject_string_vector_out =
        String_::GetCharVector_u16(subject_string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
}

// Runs all pending interrupts and updates unhandlified object references if
// necessary.
pub unsafe fn HandleInterrupts_u8(
    isolate: *mut Isolate,
    call_origin: RegExp_CallOrigin,
    code_array_out: *mut Tagged_TrustedByteArray,
    subject_string_out: *mut Tagged_String_,
    code_base_out: *mut *const u8,
    subject_string_vector_out: *mut Vector_const_u8,
    pc_out: *mut *const u8,
) -> IrregexpInterpreter_Result_ {
    let mut check = StackLimitCheck::new(isolate);
    let js_has_overflowed = StackLimitCheck::JsHasOverflowed(&raw const check, 0);
    if call_origin == RegExp::kFromJs {
        // Direct calls from JavaScript can be interrupted in two ways:
        // 1. A real stack overflow, in which case we let the caller throw the
        //    exception.
        // 2. The stack guard was used to interrupt execution for another purpose,
        //    forcing the call through the runtime system.
        if js_has_overflowed {
            return IrregexpInterpreter::EXCEPTION;
        } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
            return IrregexpInterpreter::RETRY;
        }
    } else {
        // Prepare for possible GC.
        let _handles = rt::scoped(HandleScope::new(isolate));
        let code_handle = DirectHandle_TrustedByteArray::new_Tagged_TrustedByteArray(*code_array_out, isolate);
        let subject_handle = DirectHandle_String_::new_Tagged_String__Isolate_ptr(*subject_string_out, isolate);
        if js_has_overflowed {
            return ThrowStackOverflow(isolate, call_origin);
        } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
            let was_one_byte = String_::IsOneByteRepresentationUnderneath(*subject_string_out);
            let mut result = Tagged_Object::new();
            result =
                StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect);
            if IsExceptionHole(result) {
                return IrregexpInterpreter::EXCEPTION;
            }
            // If we changed between a LATIN1 and a UC16 string, we need to
            // restart regexp matching with the appropriate template instantiation of
            // RawMatch.
            if String_::IsOneByteRepresentationUnderneath(subject_handle.op_deref()) != was_one_byte {
                return IrregexpInterpreter::RETRY;
            }
            UpdateCodeAndSubjectReferences_u8(
                isolate,
                code_handle,
                subject_handle,
                code_array_out,
                code_base_out,
                pc_out,
                subject_string_out,
                subject_string_vector_out,
            );
        }
    }
    IrregexpInterpreter::SUCCESS
}

pub unsafe fn HandleInterrupts_u16(
    isolate: *mut Isolate,
    call_origin: RegExp_CallOrigin,
    code_array_out: *mut Tagged_TrustedByteArray,
    subject_string_out: *mut Tagged_String_,
    code_base_out: *mut *const u8,
    subject_string_vector_out: *mut Vector_const_u16,
    pc_out: *mut *const u8,
) -> IrregexpInterpreter_Result_ {
    let mut check = StackLimitCheck::new(isolate);
    let js_has_overflowed = StackLimitCheck::JsHasOverflowed(&raw const check, 0);
    if call_origin == RegExp::kFromJs {
        // Direct calls from JavaScript can be interrupted in two ways:
        // 1. A real stack overflow, in which case we let the caller throw the
        //    exception.
        // 2. The stack guard was used to interrupt execution for another purpose,
        //    forcing the call through the runtime system.
        if js_has_overflowed {
            return IrregexpInterpreter::EXCEPTION;
        } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
            return IrregexpInterpreter::RETRY;
        }
    } else {
        // Prepare for possible GC.
        let _handles = rt::scoped(HandleScope::new(isolate));
        let code_handle = DirectHandle_TrustedByteArray::new_Tagged_TrustedByteArray(*code_array_out, isolate);
        let subject_handle = DirectHandle_String_::new_Tagged_String__Isolate_ptr(*subject_string_out, isolate);
        if js_has_overflowed {
            return ThrowStackOverflow(isolate, call_origin);
        } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
            let was_one_byte = String_::IsOneByteRepresentationUnderneath(*subject_string_out);
            let mut result = Tagged_Object::new();
            result =
                StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect);
            if IsExceptionHole(result) {
                return IrregexpInterpreter::EXCEPTION;
            }
            // If we changed between a LATIN1 and a UC16 string, we need to
            // restart regexp matching with the appropriate template instantiation of
            // RawMatch.
            if String_::IsOneByteRepresentationUnderneath(subject_handle.op_deref()) != was_one_byte {
                return IrregexpInterpreter::RETRY;
            }
            UpdateCodeAndSubjectReferences_u16(
                isolate,
                code_handle,
                subject_handle,
                code_array_out,
                code_base_out,
                pc_out,
                subject_string_out,
                subject_string_vector_out,
            );
        }
    }
    IrregexpInterpreter::SUCCESS
}

pub unsafe fn CheckBitInTable(current_char: u32, table: *const u8) -> bool {
    let mask: i32 = RegExpMacroAssembler::kTableMask;
    let b = *table.offset((current_char & mask as u32).wrapping_shr(kBitsPerByteLog2 as u32) as isize) as i32;
    let bit = (current_char & (kBitsPerByte - 1) as u32) as i32;
    (b & 1i32.wrapping_shl(bit as u32)) != 0
}

// Returns true iff 0 <= index < length.
pub unsafe fn IndexIsInBounds(index: i32, length: i32) -> bool { (index as usize) < length as usize }

pub unsafe fn CheckSpecialClassRanges_u8(current_char: u32, character_set: StandardCharacterSet) -> bool {
    let is_one_byte: bool = size_of::<u8>() == 1;
    match character_set {
        standard_character_set::kWhitespace => {
            if current_char == b' ' as u32 || IsInRange_u32_i8(current_char, 9, 13) || current_char == 0xA0 {
                return true;
            }
            return false;
        }
        standard_character_set::kNotWhitespace => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        standard_character_set::kWord => {
            let word_character_map = RegExpMacroAssembler::word_character_map();
            return *word_character_map.op_index(current_char as usize) != 0;
        }
        standard_character_set::kNotWord => {
            let word_character_map = RegExpMacroAssembler::word_character_map();
            return *word_character_map.op_index(current_char as usize) == 0;
        }
        standard_character_set::kDigit => {
            if IsInRange_u32_i8(current_char, b'0' as i8, b'9' as i8) {
                return true;
            }
            return false;
        }
        standard_character_set::kNotDigit => {
            if IsInRange_u32_i8(current_char, b'0' as i8, b'9' as i8) {
                return false;
            }
            return true;
        }
        standard_character_set::kLineTerminator => {
            if current_char == b'\n' as u32 || current_char == 13 {
                return true;
            }
            return false;
        }
        standard_character_set::kNotLineTerminator => {
            let is_one_byte_match: bool = current_char != b'\n' as u32 && current_char != 13;
            if is_one_byte_match {
                return true;
            }
            return false;
        }
        standard_character_set::kEverything => return true,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn CheckSpecialClassRanges_u16(current_char: u32, character_set: StandardCharacterSet) -> bool {
    let is_one_byte: bool = size_of::<u16>() == 1;
    match character_set {
        standard_character_set::kWhitespace => {
            if current_char == b' ' as u32 || IsInRange_u32_i8(current_char, 9, 13) || current_char == 0xA0 {
                return true;
            }
            return false;
        }
        standard_character_set::kNotWhitespace => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        standard_character_set::kWord => {
            if current_char > b'z' as u32 {
                return false;
            }
            let word_character_map = RegExpMacroAssembler::word_character_map();
            return *word_character_map.op_index(current_char as usize) != 0;
        }
        standard_character_set::kNotWord => {
            if current_char > b'z' as u32 {
                return true;
            }
            let word_character_map = RegExpMacroAssembler::word_character_map();
            return *word_character_map.op_index(current_char as usize) == 0;
        }
        standard_character_set::kDigit => {
            if IsInRange_u32_i8(current_char, b'0' as i8, b'9' as i8) {
                return true;
            }
            return false;
        }
        standard_character_set::kNotDigit => {
            if IsInRange_u32_i8(current_char, b'0' as i8, b'9' as i8) {
                return false;
            }
            return true;
        }
        standard_character_set::kLineTerminator => {
            if current_char == b'\n' as u32 || current_char == 13 {
                return true;
            }
            if current_char == 0x2028 || current_char == 0x2029 {
                return true;
            }
            return false;
        }
        standard_character_set::kNotLineTerminator => {
            let is_one_byte_match: bool = current_char != b'\n' as u32 && current_char != 13;
            if is_one_byte_match && current_char != 0x2028 && current_char != 0x2029 {
                return true;
            }
            return false;
        }
        standard_character_set::kEverything => return true,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn RawMatch_u8(
    isolate: *mut Isolate,
    code_array: *mut Tagged_TrustedByteArray,
    subject_string: *mut Tagged_String_,
    mut subject: Vector_const_u8,
    output_registers: *mut i32,
    output_register_count: i32,
    total_register_count: i32,
    mut current: i32,
    mut current_char: u32,
    call_origin: RegExp_CallOrigin,
    backtrack_limit: u32,
) -> IrregexpInterpreter_Result_ {
    let mut no_gc = DisallowGarbageCollection::new();
    let mut pc = PrimitiveArrayBase_TrustedByteArray_4388::begin(
        (*code_array).op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
    ) as *const u8;
    let mut code_base = pc;
    rt::large!(registers, InterpreterRegisters);
    InterpreterRegisters::ctor(registers, total_register_count, output_registers, output_register_count);
    let _registers = rt::guard(registers);
    rt::large!(backtrack_stack, BacktrackStack);
    BacktrackStack::ctor(backtrack_stack);
    let _backtrack_stack = rt::guard(backtrack_stack);
    let mut backtrack_count: u32 = 0;
    loop {
        let mut next_pc = pc;
        'switch_dispatch_continuation: {
            match Bytecodes::FromPtr(pc as *const rt::c_void) {
                bytecode::kBreak => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                bytecode::kPushCurrentPosition => {
                    let current_bc: Bytecode = bytecode::kPushCurrentPosition;
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    if !BacktrackStack::push(backtrack_stack, current) {
                        return MaybeThrowStackOverflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                bytecode::kPushBacktrack => {
                    let current_bc: Bytecode = bytecode::kPushBacktrack;
                    let argument_tuple = apply_Lambda_f978(
                        &mut RawMatch_u8_Lambda_585 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_d4f72 { __base_: __tuple_impl_795b { _empty: 0 } },
                    );
                    let mut parts = argument_tuple;
                    let label: *mut u32 = get_0_u32_1102(&raw mut parts);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    if !BacktrackStack::push(backtrack_stack, *label as i32) {
                        return MaybeThrowStackOverflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                bytecode::kPushRegister => {
                    let current_bc: Bytecode = bytecode::kPushRegister;
                    let argument_tuple = apply_Lambda_19fe(
                        &mut RawMatch_u8_Lambda_592 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_fdaf { __base_: __tuple_impl_10f4 { _empty: 0 } },
                    );
                    let mut parts_2 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16_StackCheckFlag(&raw mut parts_2);
                    let stack_check: *mut RegExpMacroAssembler_StackCheckFlag =
                        get_1_u16_StackCheckFlag(&raw mut parts_2);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    if !BacktrackStack::push(
                        backtrack_stack,
                        *InterpreterRegisters::op_index(registers, *register_index as usize),
                    ) {
                        return MaybeThrowStackOverflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                bytecode::kSetRegister => {
                    let current_bc: Bytecode = bytecode::kSetRegister;
                    let argument_tuple = apply_Lambda_335f(
                        &mut RawMatch_u8_Lambda_600 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_49dd { __base_: __tuple_impl_ee85 { _empty: 0 } },
                    );
                    let mut parts_3 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16_i32(&raw mut parts_3);
                    let value: *mut i32 = get_1_u16_i32(&raw mut parts_3);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) = *value;
                    pc = next_pc;
                }
                bytecode::kClearRegisters => {
                    let current_bc: Bytecode = bytecode::kClearRegisters;
                    let argument_tuple = apply_Lambda_2557(
                        &mut RawMatch_u8_Lambda_605 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_fb5d { __base_: __tuple_impl_53d7 { _empty: 0 } },
                    );
                    let mut parts_4 = argument_tuple;
                    let from_register: *mut u16 = get_0_u16_u16(&raw mut parts_4);
                    let to_register: *mut u16 = get_1_u16_u16(&raw mut parts_4);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                        &raw mut no_sandbox_access,
                        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                    );
                    let _cmp = CmpLEImpl_u16_u16(*from_register, *to_register);
                    rt::check!(_cmp, V8_Fatal, c"from_register <= to_register");
                    let mut i = *from_register;
                    while i <= *to_register {
                        *InterpreterRegisters::op_index(registers, i as usize) = InterpreterRegisters::kNoMatchValue;
                        i = i.wrapping_add(1);
                    }
                    pc = next_pc;
                }
                bytecode::kAdvanceRegister => {
                    let current_bc: Bytecode = bytecode::kAdvanceRegister;
                    let argument_tuple = apply_Lambda_6c8d(
                        &mut RawMatch_u8_Lambda_613 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_8562 { __base_: __tuple_impl_f1d4 { _empty: 0 } },
                    );
                    let mut parts_5 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16_i16(&raw mut parts_5);
                    let by: *mut i16 = get_1_u16_i16(&raw mut parts_5);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let v_1 = *by as i32;
                    let p_2 = InterpreterRegisters::op_index(registers, *register_index as usize);
                    *p_2 = (*p_2).wrapping_add(v_1);
                    pc = next_pc;
                }
                bytecode::kWriteCurrentPositionToRegister => {
                    let current_bc: Bytecode = bytecode::kWriteCurrentPositionToRegister;
                    let argument_tuple = apply_Lambda_74f2(
                        &mut RawMatch_u8_Lambda_618 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_ee9b { __base_: __tuple_impl_e939 { _empty: 0 } },
                    );
                    let mut parts_6 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16_i16(&raw mut parts_6);
                    let cp_offset: *mut i16 = get_1_u16_i16(&raw mut parts_6);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) =
                        current.wrapping_add(*cp_offset as i32);
                    pc = next_pc;
                }
                bytecode::kReadCurrentPositionFromRegister => {
                    let current_bc: Bytecode = bytecode::kReadCurrentPositionFromRegister;
                    let argument_tuple = apply_Lambda_52b1(
                        &mut RawMatch_u8_Lambda_623 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_ea02f { __base_: __tuple_impl_bdc1 { _empty: 0 } },
                    );
                    let mut parts_7 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16(&raw mut parts_7);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    current = *InterpreterRegisters::op_index(registers, *register_index as usize);
                    pc = next_pc;
                }
                bytecode::kWriteStackPointerToRegister => {
                    let current_bc: Bytecode = bytecode::kWriteStackPointerToRegister;
                    let argument_tuple = apply_Lambda_ee1a(
                        &mut RawMatch_u8_Lambda_628 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_5aad7 { __base_: __tuple_impl_c715 { _empty: 0 } },
                    );
                    let mut parts_8 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16(&raw mut parts_8);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) =
                        BacktrackStack::sp(backtrack_stack);
                    pc = next_pc;
                }
                bytecode::kReadStackPointerFromRegister => {
                    let current_bc: Bytecode = bytecode::kReadStackPointerFromRegister;
                    let argument_tuple = apply_Lambda_4727(
                        &mut RawMatch_u8_Lambda_633 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_628f8 { __base_: __tuple_impl_cf94 { _empty: 0 } },
                    );
                    let mut parts_9 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16(&raw mut parts_9);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    BacktrackStack::set_sp(
                        backtrack_stack,
                        *InterpreterRegisters::op_index(registers, *register_index as usize) as u32,
                    );
                    pc = next_pc;
                }
                bytecode::kPopCurrentPosition => {
                    let current_bc: Bytecode = bytecode::kPopCurrentPosition;
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    current = BacktrackStack::pop(backtrack_stack);
                    pc = next_pc;
                }
                bytecode::kBacktrack => {
                    let argument_tuple = apply_Lambda_0a77(
                        &mut RawMatch_u8_Lambda_643 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_c3228 { __base_: __tuple_impl_3248 { _empty: 0 } },
                    );
                    let mut parts_10 = argument_tuple;
                    let return_code: *mut i16 = get_0_i16(&raw mut parts_10);
                    backtrack_count = backtrack_count.wrapping_add(1);
                    if backtrack_count == backtrack_limit {
                        return *return_code as IrregexpInterpreter_Result_;
                    }
                    let result = HandleInterrupts_u8(
                        isolate,
                        call_origin,
                        code_array,
                        subject_string,
                        &raw mut code_base,
                        &raw mut subject,
                        &raw mut pc,
                    );
                    if result != IrregexpInterpreter::SUCCESS {
                        return result;
                    }
                    next_pc = code_base.offset(BacktrackStack::pop(backtrack_stack) as isize);
                    pc = next_pc;
                }
                bytecode::kPopRegister => {
                    let current_bc: Bytecode = bytecode::kPopRegister;
                    let argument_tuple = apply_Lambda_b312(
                        &mut RawMatch_u8_Lambda_657 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_3f62c { __base_: __tuple_impl_8a71 { _empty: 0 } },
                    );
                    let mut parts_11 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16(&raw mut parts_11);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) =
                        BacktrackStack::pop(backtrack_stack);
                    pc = next_pc;
                }
                bytecode::kFail => {
                    Histogram::AddSample(
                        Counters::regexp_backtracks(Isolate::counters(isolate)),
                        backtrack_count as i32,
                    );
                    return IrregexpInterpreter::FAILURE;
                }
                bytecode::kSucceed => {
                    Histogram::AddSample(
                        Counters::regexp_backtracks(Isolate::counters(isolate)),
                        backtrack_count as i32,
                    );
                    InterpreterRegisters::CopyToOutputRegisters(registers);
                    return IrregexpInterpreter::SUCCESS;
                }
                bytecode::kAdvanceCurrentPosition => {
                    let current_bc: Bytecode = bytecode::kAdvanceCurrentPosition;
                    let argument_tuple = apply_Lambda_5271(
                        &mut RawMatch_u8_Lambda_673 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_939ff { __base_: __tuple_impl_9a02 { _empty: 0 } },
                    );
                    let mut parts_12 = argument_tuple;
                    let by: *mut i16 = get_0_i16(&raw mut parts_12);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    current = current.wrapping_add(*by as i32);
                    pc = next_pc;
                }
                bytecode::kGoTo => {
                    let argument_tuple = apply_Lambda_9099(
                        &mut RawMatch_u8_Lambda_678 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_5f720 { __base_: __tuple_impl_309a { _empty: 0 } },
                    );
                    let mut parts_13 = argument_tuple;
                    let label: *mut u32 = get_0_u32_1102(&raw mut parts_13);
                    next_pc = code_base.offset(*label as isize);
                    pc = next_pc;
                }
                bytecode::kAdvanceCpAndGoto => {
                    let argument_tuple = apply_Lambda_8130(
                        &mut RawMatch_u8_Lambda_682 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_e09b { __base_: __tuple_impl_6ac1 { _empty: 0 } },
                    );
                    let mut parts_14 = argument_tuple;
                    let by: *mut i16 = get_0_i16_u32(&raw mut parts_14);
                    let on_goto: *mut u32 = get_1_i16_u32(&raw mut parts_14);
                    next_pc = code_base.offset(*on_goto as isize);
                    current = current.wrapping_add(*by as i32);
                    pc = next_pc;
                }
                bytecode::kCheckFixedLengthLoop => {
                    let current_bc: Bytecode = bytecode::kCheckFixedLengthLoop;
                    let argument_tuple = apply_Lambda_8bd5(
                        &mut RawMatch_u8_Lambda_687 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_1d309 { __base_: __tuple_impl_5802 { _empty: 0 } },
                    );
                    let mut parts_15 = argument_tuple;
                    let on_tos_equals_current_position: *mut u32 = get_0_u32_1102(&raw mut parts_15);
                    if current == BacktrackStack::peek(backtrack_stack) {
                        next_pc = code_base.offset(*on_tos_equals_current_position as isize);
                        BacktrackStack::pop(backtrack_stack);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kLoadCurrentCharacter => {
                    let current_bc: Bytecode = bytecode::kLoadCurrentCharacter;
                    let argument_tuple = apply_Lambda_a832(
                        &mut RawMatch_u8_Lambda_696 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_efd7 { __base_: __tuple_impl_27b2 { _empty: 0 } },
                    );
                    let mut parts_16 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i32_u32(&raw mut parts_16);
                    let bounds_check_offset: *mut i32 = get_1_i16_i32_u32(&raw mut parts_16);
                    let on_failure: *mut u32 = get_2_i16_i32_u32(&raw mut parts_16);
                    if !IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                    }
                    pc = next_pc;
                }
                bytecode::kLoadCurrentCharacterUnchecked => {
                    let current_bc: Bytecode = bytecode::kLoadCurrentCharacterUnchecked;
                    let argument_tuple = apply_Lambda_3420(
                        &mut RawMatch_u8_Lambda_705 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_6f992 { __base_: __tuple_impl_08fc { _empty: 0 } },
                    );
                    let mut parts_17 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16(&raw mut parts_17);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let mut pos: i32 = current.wrapping_add(*cp_offset as i32);
                    current_char = *subject.op_index(pos as usize) as u32;
                    pc = next_pc;
                }
                bytecode::kLoad2CurrentChars => {
                    let current_bc: Bytecode = bytecode::kLoad2CurrentChars;
                    let argument_tuple = apply_Lambda_5980(
                        &mut RawMatch_u8_Lambda_711 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_d4ed { __base_: __tuple_impl_7ccd { _empty: 0 } },
                    );
                    let mut parts_18 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i32_u32(&raw mut parts_18);
                    let bounds_check_offset: *mut i32 = get_1_i16_i32_u32(&raw mut parts_18);
                    let on_failure: *mut u32 = get_2_i16_i32_u32(&raw mut parts_18);
                    if !IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                        current_char = Load2Characters_u8(subject, current.wrapping_add(*cp_offset as i32));
                    }
                    pc = next_pc;
                }
                bytecode::kLoad2CurrentCharsUnchecked => {
                    let current_bc: Bytecode = bytecode::kLoad2CurrentCharsUnchecked;
                    let argument_tuple = apply_Lambda_a2e8(
                        &mut RawMatch_u8_Lambda_720 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_af647 { __base_: __tuple_impl_52f5 { _empty: 0 } },
                    );
                    let mut parts_19 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16(&raw mut parts_19);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let mut pos: i32 = current.wrapping_add(*cp_offset as i32);
                    current_char = Load2Characters_u8(subject, pos);
                    pc = next_pc;
                }
                bytecode::kLoad4CurrentChars => {
                    let current_bc: Bytecode = bytecode::kLoad4CurrentChars;
                    let argument_tuple = apply_Lambda_47e5(
                        &mut RawMatch_u8_Lambda_726 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_ee69 { __base_: __tuple_impl_438a { _empty: 0 } },
                    );
                    let mut parts_20 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i32_u32(&raw mut parts_20);
                    let bounds_check_offset: *mut i32 = get_1_i16_i32_u32(&raw mut parts_20);
                    let on_failure: *mut u32 = get_2_i16_i32_u32(&raw mut parts_20);
                    if !IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                        current_char = Load4Characters(subject, current.wrapping_add(*cp_offset as i32));
                    }
                    pc = next_pc;
                }
                bytecode::kLoad4CurrentCharsUnchecked => {
                    let current_bc: Bytecode = bytecode::kLoad4CurrentCharsUnchecked;
                    let argument_tuple = apply_Lambda_42e4(
                        &mut RawMatch_u8_Lambda_736 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_ca893 { __base_: __tuple_impl_7955 { _empty: 0 } },
                    );
                    let mut parts_21 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16(&raw mut parts_21);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let mut pos: i32 = current.wrapping_add(*cp_offset as i32);
                    current_char = Load4Characters(subject, pos);
                    pc = next_pc;
                }
                bytecode::kCheck4Chars => {
                    let current_bc: Bytecode = bytecode::kCheck4Chars;
                    let argument_tuple = apply_Lambda_9227(
                        &mut RawMatch_u8_Lambda_743 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_eb78 { __base_: __tuple_impl_3ff6 { _empty: 0 } },
                    );
                    let mut parts_22 = argument_tuple;
                    let characters: *mut u32 = get_0_u32_u32(&raw mut parts_22);
                    let on_equal: *mut u32 = get_1_u32_u32(&raw mut parts_22);
                    if *characters == current_char {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacter => {
                    let current_bc: Bytecode = bytecode::kCheckCharacter;
                    let argument_tuple = apply_Lambda_138a(
                        &mut RawMatch_u8_Lambda_751 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_27af { __base_: __tuple_impl_9f81 { _empty: 0 } },
                    );
                    let mut parts_23 = argument_tuple;
                    let character: *mut u16 = get_0_u16_u32(&raw mut parts_23);
                    let on_equal: *mut u32 = get_1_u16_u32(&raw mut parts_23);
                    if *character as u32 == current_char {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNot4Chars => {
                    let current_bc: Bytecode = bytecode::kCheckNot4Chars;
                    let argument_tuple = apply_Lambda_77c5(
                        &mut RawMatch_u8_Lambda_759 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_06aa { __base_: __tuple_impl_73a5 { _empty: 0 } },
                    );
                    let mut parts_24 = argument_tuple;
                    let characters: *mut u32 = get_0_u32_u32(&raw mut parts_24);
                    let on_not_equal: *mut u32 = get_1_u32_u32(&raw mut parts_24);
                    if *characters != current_char {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotCharacter => {
                    let current_bc: Bytecode = bytecode::kCheckNotCharacter;
                    let argument_tuple = apply_Lambda_2e41(
                        &mut RawMatch_u8_Lambda_767 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_d7c3 { __base_: __tuple_impl_2189 { _empty: 0 } },
                    );
                    let mut parts_25 = argument_tuple;
                    let character: *mut u16 = get_0_u16_u32(&raw mut parts_25);
                    let on_not_equal: *mut u32 = get_1_u16_u32(&raw mut parts_25);
                    if *character as u32 != current_char {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kAndCheck4Chars => {
                    let current_bc: Bytecode = bytecode::kAndCheck4Chars;
                    let argument_tuple = apply_Lambda_cb97(
                        &mut RawMatch_u8_Lambda_775 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_ab11 { __base_: __tuple_impl_f527 { _empty: 0 } },
                    );
                    let mut parts_26 = argument_tuple;
                    let characters: *mut u32 = get_0_u32_u32_u32_1102(&raw mut parts_26);
                    let mask: *mut u32 = get_1_u32_u32_u32_1102(&raw mut parts_26);
                    let on_equal: *mut u32 = get_2_u32_u32_u32_1102(&raw mut parts_26);
                    if *characters == (current_char & *mask) {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterAfterAnd => {
                    let current_bc: Bytecode = bytecode::kCheckCharacterAfterAnd;
                    let argument_tuple = apply_Lambda_92e0(
                        &mut RawMatch_u8_Lambda_783 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_65e8 { __base_: __tuple_impl_40a5 { _empty: 0 } },
                    );
                    let mut parts_27 = argument_tuple;
                    let character: *mut u16 = get_0_u16_u32_u32(&raw mut parts_27);
                    let mask: *mut u32 = get_1_u16_u32_u32(&raw mut parts_27);
                    let on_equal: *mut u32 = get_2_u16_u32_u32(&raw mut parts_27);
                    if *character as u32 == (current_char & *mask) {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kAndCheckNot4Chars => {
                    let current_bc: Bytecode = bytecode::kAndCheckNot4Chars;
                    let argument_tuple = apply_Lambda_4b1b(
                        &mut RawMatch_u8_Lambda_791 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_30e5 { __base_: __tuple_impl_7d59 { _empty: 0 } },
                    );
                    let mut parts_28 = argument_tuple;
                    let characters: *mut u32 = get_0_u32_u32_u32_1102(&raw mut parts_28);
                    let mask: *mut u32 = get_1_u32_u32_u32_1102(&raw mut parts_28);
                    let on_not_equal: *mut u32 = get_2_u32_u32_u32_1102(&raw mut parts_28);
                    if *characters != (current_char & *mask) {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotCharacterAfterAnd => {
                    let current_bc: Bytecode = bytecode::kCheckNotCharacterAfterAnd;
                    let argument_tuple = apply_Lambda_0266(
                        &mut RawMatch_u8_Lambda_799 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_f16a { __base_: __tuple_impl_09bf { _empty: 0 } },
                    );
                    let mut parts_29 = argument_tuple;
                    let character: *mut u16 = get_0_u16_u32_u32(&raw mut parts_29);
                    let mask: *mut u32 = get_1_u16_u32_u32(&raw mut parts_29);
                    let on_not_equal: *mut u32 = get_2_u16_u32_u32(&raw mut parts_29);
                    if *character as u32 != (current_char & *mask) {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotCharacterAfterMinusAnd => {
                    let current_bc: Bytecode = bytecode::kCheckNotCharacterAfterMinusAnd;
                    let argument_tuple = apply_Lambda_0d50(
                        &mut RawMatch_u8_Lambda_807 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_b53e { __base_: __tuple_impl_2e8e { _empty: 0 } },
                    );
                    let mut parts_30 = argument_tuple;
                    let character: *mut u16 = get_0_u16_u16_u16_u32(&raw mut parts_30);
                    let minus: *mut u16 = get_1_u16_u16_u16_u32(&raw mut parts_30);
                    let mask: *mut u16 = get_2_u16_u16_u16_u32(&raw mut parts_30);
                    let on_not_equal: *mut u32 = get_3_u16_u16_u16_u32(&raw mut parts_30);
                    if *character as u32 != (current_char.wrapping_sub(*minus as u32) & *mask as u32) {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterInRange => {
                    let current_bc: Bytecode = bytecode::kCheckCharacterInRange;
                    let argument_tuple = apply_Lambda_714a(
                        &mut RawMatch_u8_Lambda_816 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_8474 { __base_: __tuple_impl_bede { _empty: 0 } },
                    );
                    let mut parts_31 = argument_tuple;
                    let from: *mut u16 = get_0_u16_u16_u32(&raw mut parts_31);
                    let to: *mut u16 = get_1_u16_u16_u32(&raw mut parts_31);
                    let on_in_range: *mut u32 = get_2_u16_u16_u32(&raw mut parts_31);
                    if *from as u32 <= current_char && current_char <= *to as u32 {
                        next_pc = code_base.offset(*on_in_range as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterNotInRange => {
                    let current_bc: Bytecode = bytecode::kCheckCharacterNotInRange;
                    let argument_tuple = apply_Lambda_90ba(
                        &mut RawMatch_u8_Lambda_824 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_dcce { __base_: __tuple_impl_e9a0 { _empty: 0 } },
                    );
                    let mut parts_32 = argument_tuple;
                    let from: *mut u16 = get_0_u16_u16_u32(&raw mut parts_32);
                    let to: *mut u16 = get_1_u16_u16_u32(&raw mut parts_32);
                    let on_not_in_range: *mut u32 = get_2_u16_u16_u32(&raw mut parts_32);
                    if *from as u32 > current_char || current_char > *to as u32 {
                        next_pc = code_base.offset(*on_not_in_range as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckBitInTable => {
                    let current_bc: Bytecode = bytecode::kCheckBitInTable;
                    let argument_tuple = apply_Lambda_d9bf(
                        &mut RawMatch_u8_Lambda_832 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_be60 { __base_: __tuple_impl_fab5 { _empty: 0 } },
                    );
                    let mut parts_33 = argument_tuple;
                    let on_bit_set: *mut u32 = get_0_u32_const_u8_ptr(&raw mut parts_33);
                    let table: *mut *const u8 = get_1_u32_const_u8_ptr(&raw mut parts_33);
                    if CheckBitInTable(current_char, *table) {
                        next_pc = code_base.offset(*on_bit_set as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterLT => {
                    let current_bc: Bytecode = bytecode::kCheckCharacterLT;
                    let argument_tuple = apply_Lambda_c54f(
                        &mut RawMatch_u8_Lambda_840 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_6eba { __base_: __tuple_impl_2ba4 { _empty: 0 } },
                    );
                    let mut parts_34 = argument_tuple;
                    let limit: *mut u16 = get_0_u16_u32(&raw mut parts_34);
                    let on_less: *mut u32 = get_1_u16_u32(&raw mut parts_34);
                    if current_char < *limit as u32 {
                        next_pc = code_base.offset(*on_less as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterGT => {
                    let current_bc: Bytecode = bytecode::kCheckCharacterGT;
                    let argument_tuple = apply_Lambda_9e1d(
                        &mut RawMatch_u8_Lambda_848 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_a801 { __base_: __tuple_impl_8222 { _empty: 0 } },
                    );
                    let mut parts_35 = argument_tuple;
                    let limit: *mut u16 = get_0_u16_u32(&raw mut parts_35);
                    let on_greater: *mut u32 = get_1_u16_u32(&raw mut parts_35);
                    if current_char > *limit as u32 {
                        next_pc = code_base.offset(*on_greater as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kIfRegisterLT => {
                    let current_bc: Bytecode = bytecode::kIfRegisterLT;
                    let argument_tuple = apply_Lambda_e68f(
                        &mut RawMatch_u8_Lambda_856 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_a6ac { __base_: __tuple_impl_54c5 { _empty: 0 } },
                    );
                    let mut parts_36 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16_i32_u32(&raw mut parts_36);
                    let comparand: *mut i32 = get_1_u16_i32_u32(&raw mut parts_36);
                    let on_less_than: *mut u32 = get_2_u16_i32_u32(&raw mut parts_36);
                    if *InterpreterRegisters::op_index(registers, *register_index as usize) < *comparand {
                        next_pc = code_base.offset(*on_less_than as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kIfRegisterGE => {
                    let current_bc: Bytecode = bytecode::kIfRegisterGE;
                    let argument_tuple = apply_Lambda_90c0(
                        &mut RawMatch_u8_Lambda_864 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_0b2f { __base_: __tuple_impl_8396 { _empty: 0 } },
                    );
                    let mut parts_37 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16_i32_u32(&raw mut parts_37);
                    let comparand: *mut i32 = get_1_u16_i32_u32(&raw mut parts_37);
                    let on_greater_or_equal: *mut u32 = get_2_u16_i32_u32(&raw mut parts_37);
                    if *InterpreterRegisters::op_index(registers, *register_index as usize) >= *comparand {
                        next_pc = code_base.offset(*on_greater_or_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kIfRegisterEqPos => {
                    let current_bc: Bytecode = bytecode::kIfRegisterEqPos;
                    let argument_tuple = apply_Lambda_781a(
                        &mut RawMatch_u8_Lambda_872 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_f406 { __base_: __tuple_impl_75c3 { _empty: 0 } },
                    );
                    let mut parts_38 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16_u32(&raw mut parts_38);
                    let on_eq: *mut u32 = get_1_u16_u32(&raw mut parts_38);
                    if *InterpreterRegisters::op_index(registers, *register_index as usize) == current {
                        next_pc = code_base.offset(*on_eq as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRef => {
                    let current_bc: Bytecode = bytecode::kCheckNotBackRef;
                    let argument_tuple = apply_Lambda_44be(
                        &mut RawMatch_u8_Lambda_880 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_d13f { __base_: __tuple_impl_91e1 { _empty: 0 } },
                    );
                    let mut parts_39 = argument_tuple;
                    let start_reg: *mut u16 = get_0_u16_u32(&raw mut parts_39);
                    let on_not_equal: *mut u32 = get_1_u16_u32(&raw mut parts_39);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len: i32 =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !CompareCharsEqual_u8_u8(
                                subject.op_index(from as usize),
                                subject.op_index(current as usize),
                                len as usize,
                            )
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefBackward => {
                    let current_bc: Bytecode = bytecode::kCheckNotBackRefBackward;
                    let argument_tuple = apply_Lambda_a315(
                        &mut RawMatch_u8_Lambda_894 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_24c6 { __base_: __tuple_impl_066d { _empty: 0 } },
                    );
                    let mut parts_40 = argument_tuple;
                    let start_reg: *mut u16 = get_0_u16_u32(&raw mut parts_40);
                    let on_not_equal: *mut u32 = get_1_u16_u32(&raw mut parts_40);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len: i32 =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !CompareCharsEqual_u8_u8(
                                subject.op_index(from as usize),
                                subject.op_index(current.wrapping_sub(len) as usize),
                                len as usize,
                            )
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCaseUnicode => {
                    let current_bc: Bytecode = bytecode::kCheckNotBackRefNoCaseUnicode;
                    let argument_tuple = apply_Lambda_a8d1(
                        &mut RawMatch_u8_Lambda_908 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_1cf7 { __base_: __tuple_impl_3f3b { _empty: 0 } },
                    );
                    let mut parts_41 = argument_tuple;
                    let start_reg: *mut u16 = get_0_u16_u32(&raw mut parts_41);
                    let on_not_equal: *mut u32 = get_1_u16_u32(&raw mut parts_41);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len: i32 =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !BackRefMatchesNoCase(isolate, from, current, len, subject, true)
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCase => {
                    let current_bc: Bytecode = bytecode::kCheckNotBackRefNoCase;
                    let argument_tuple = apply_Lambda_8c1e(
                        &mut RawMatch_u8_Lambda_922 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_63be { __base_: __tuple_impl_2aba { _empty: 0 } },
                    );
                    let mut parts_42 = argument_tuple;
                    let start_reg: *mut u16 = get_0_u16_u32(&raw mut parts_42);
                    let on_not_equal: *mut u32 = get_1_u16_u32(&raw mut parts_42);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len: i32 =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !BackRefMatchesNoCase(isolate, from, current, len, subject, false)
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCaseUnicodeBackward => {
                    let current_bc: Bytecode = bytecode::kCheckNotBackRefNoCaseUnicodeBackward;
                    let argument_tuple = apply_Lambda_d3bf(
                        &mut RawMatch_u8_Lambda_937 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_396f { __base_: __tuple_impl_daff { _empty: 0 } },
                    );
                    let mut parts_43 = argument_tuple;
                    let start_reg: *mut u16 = get_0_u16_u32(&raw mut parts_43);
                    let on_not_equal: *mut u32 = get_1_u16_u32(&raw mut parts_43);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len: i32 =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !BackRefMatchesNoCase(isolate, from, current.wrapping_sub(len), len, subject, true)
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCaseBackward => {
                    let current_bc: Bytecode = bytecode::kCheckNotBackRefNoCaseBackward;
                    let argument_tuple = apply_Lambda_f4ca(
                        &mut RawMatch_u8_Lambda_952 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_5491 { __base_: __tuple_impl_1c2c { _empty: 0 } },
                    );
                    let mut parts_44 = argument_tuple;
                    let start_reg: *mut u16 = get_0_u16_u32(&raw mut parts_44);
                    let on_not_equal: *mut u32 = get_1_u16_u32(&raw mut parts_44);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len: i32 =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !BackRefMatchesNoCase(isolate, from, current.wrapping_sub(len), len, subject, false)
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckAtStart => {
                    let current_bc: Bytecode = bytecode::kCheckAtStart;
                    let argument_tuple = apply_Lambda_2b95(
                        &mut RawMatch_u8_Lambda_967 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_df3f { __base_: __tuple_impl_90c6 { _empty: 0 } },
                    );
                    let mut parts_45 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_u32(&raw mut parts_45);
                    let on_at_start: *mut u32 = get_1_i16_u32(&raw mut parts_45);
                    if current.wrapping_add(*cp_offset as i32) == 0 {
                        next_pc = code_base.offset(*on_at_start as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotAtStart => {
                    let current_bc: Bytecode = bytecode::kCheckNotAtStart;
                    let argument_tuple = apply_Lambda_2686(
                        &mut RawMatch_u8_Lambda_975 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_def0 { __base_: __tuple_impl_e162 { _empty: 0 } },
                    );
                    let mut parts_46 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_u32(&raw mut parts_46);
                    let on_not_at_start: *mut u32 = get_1_i16_u32(&raw mut parts_46);
                    if current.wrapping_add(*cp_offset as i32) == 0 {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    } else {
                        next_pc = code_base.offset(*on_not_at_start as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kSetCurrentPositionFromEnd => {
                    let current_bc: Bytecode = bytecode::kSetCurrentPositionFromEnd;
                    let argument_tuple = apply_Lambda_d6fc(
                        &mut RawMatch_u8_Lambda_983 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_00b4e { __base_: __tuple_impl_f03d { _empty: 0 } },
                    );
                    let mut parts_47 = argument_tuple;
                    let by: *mut i16 = get_0_i16(&raw mut parts_47);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    if subject.length().wrapping_sub(current) > *by as i32 {
                        current = subject.length().wrapping_sub(*by as i32);
                        current_char = *subject.op_index(current.wrapping_sub(1) as usize) as u32;
                    }
                    pc = next_pc;
                }
                bytecode::kCheckPosition => {
                    let current_bc: Bytecode = bytecode::kCheckPosition;
                    let argument_tuple = apply_Lambda_ef4c(
                        &mut RawMatch_u8_Lambda_991 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_ad12 { __base_: __tuple_impl_606a { _empty: 0 } },
                    );
                    let mut parts_48 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_u32(&raw mut parts_48);
                    let on_failure: *mut u32 = get_1_i16_u32(&raw mut parts_48);
                    let mut pos: i32 = current.wrapping_add(*cp_offset as i32);
                    if pos >= subject.length() || pos < 0 {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckSpecialClassRanges => {
                    let current_bc: Bytecode = bytecode::kCheckSpecialClassRanges;
                    let argument_tuple = apply_Lambda_b32e(
                        &mut RawMatch_u8_Lambda_1000 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_bf85 { __base_: __tuple_impl_4f11 { _empty: 0 } },
                    );
                    let mut parts_49 = argument_tuple;
                    let character_set: *mut StandardCharacterSet = get_0_StandardCharacterSet_u32(&raw mut parts_49);
                    let on_no_match: *mut u32 = get_1_StandardCharacterSet_u32(&raw mut parts_49);
                    let match_ = CheckSpecialClassRanges_u8(current_char, *character_set);
                    if match_ {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    } else {
                        next_pc = code_base.offset(*on_no_match as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kSkipUntilChar => {
                    let argument_tuple = apply_Lambda_2af6(
                        &mut RawMatch_u8_Lambda_1010 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_6df8 { __base_: __tuple_impl_dfce { _empty: 0 } },
                    );
                    let mut parts_50 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let advance_by: *mut i16 = get_1_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let character: *mut u16 = get_2_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let bounds_check_offset: *mut i32 = get_3_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let on_match: *mut u32 = get_4_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let on_no_match: *mut u32 = get_5_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if *character as u32 == current_char {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilCharAnd => {
                    let argument_tuple = apply_Lambda_02f6(
                        &mut RawMatch_u8_Lambda_1023 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_1b0e { __base_: __tuple_impl_151b { _empty: 0 } },
                    );
                    let mut parts_51 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let advance_by: *mut i16 = get_1_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let character: *mut u16 = get_2_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let mask: *mut u32 = get_3_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let bounds_check_offset: *mut i32 = get_4_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let on_match: *mut u32 = get_5_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let on_no_match: *mut u32 = get_6_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if *character as u32 == (current_char & *mask) {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilBitInTable => {
                    let argument_tuple = apply_Lambda_c07d(
                        &mut RawMatch_u8_Lambda_1036 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_c3a7 { __base_: __tuple_impl_d967 { _empty: 0 } },
                    );
                    let mut parts_52 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i16_f40b(&raw mut parts_52);
                    let advance_by: *mut i16 = get_1_i16_i16_b1a5(&raw mut parts_52);
                    let table: *mut *const u8 = get_2_i16_i16_95d0(&raw mut parts_52);
                    let bounds_check_offset: *mut i32 = get_3_i16_i16_8b36(&raw mut parts_52);
                    let on_match: *mut u32 = get_4_i16_i16_27e0(&raw mut parts_52);
                    let on_no_match: *mut u32 = get_5_i16_i16_bbf2(&raw mut parts_52);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if CheckBitInTable(current_char, *table) {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilGtOrNotBitInTable => {
                    let argument_tuple = apply_Lambda_86f4(
                        &mut RawMatch_u8_Lambda_1049 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_8173 { __base_: __tuple_impl_bc2e { _empty: 0 } },
                    );
                    let mut parts_53 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i16_u16_73f0(&raw mut parts_53);
                    let advance_by: *mut i16 = get_1_i16_i16_u16_3fea(&raw mut parts_53);
                    let character: *mut u16 = get_2_i16_i16_u16_044b(&raw mut parts_53);
                    let table: *mut *const u8 = get_3_i16_i16_u16_0370(&raw mut parts_53);
                    let bounds_check_offset: *mut i32 = get_4_i16_i16_u16_a47b(&raw mut parts_53);
                    let on_match: *mut u32 = get_5_i16_i16_u16_55e0(&raw mut parts_53);
                    let on_no_match: *mut u32 = get_6_i16_i16_u16_e447(&raw mut parts_53);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if current_char > *character as u32 {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        if !CheckBitInTable(current_char, *table) {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilCharOrChar => {
                    let argument_tuple = apply_Lambda_2315(
                        &mut RawMatch_u8_Lambda_1066 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_eecd { __base_: __tuple_impl_c75c { _empty: 0 } },
                    );
                    let mut parts_54 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let advance_by: *mut i16 = get_1_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let char1: *mut u16 = get_2_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let char2: *mut u16 = get_3_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let bounds_check_offset: *mut i32 = get_4_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let on_match: *mut u32 = get_5_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let on_no_match: *mut u32 = get_6_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        // The two if-statements below are split up intentionally, as combining
                        // them seems to result in register allocation behaving quite
                        // differently and slowing down the resulting code.
                        if *char1 as u32 == current_char {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        if *char2 as u32 == current_char {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilOneOfMasked => {
                    let argument_tuple = apply_Lambda_b55a(
                        &mut RawMatch_u8_Lambda_1086 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_a53f { __base_: __tuple_impl_7230 { _empty: 0 } },
                    );
                    let mut parts_55 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i16_u32_ecb3(&raw mut parts_55);
                    let advance_by: *mut i16 = get_1_i16_i16_u32_cefa(&raw mut parts_55);
                    let both_chars: *mut u32 = get_2_i16_i16_u32_24ae(&raw mut parts_55);
                    let both_mask: *mut u32 = get_3_i16_i16_u32_0fcb(&raw mut parts_55);
                    let max_offset: *mut i32 = get_4_i16_i16_u32_90e8(&raw mut parts_55);
                    let chars1: *mut u32 = get_5_i16_i16_u32_4b70(&raw mut parts_55);
                    let mask1: *mut u32 = get_6_i16_i16_u32_f77b(&raw mut parts_55);
                    let chars2: *mut u32 = get_7_i16_i16_u32_c52c(&raw mut parts_55);
                    let mask2: *mut u32 = get_8_i16_i16_u32_c161(&raw mut parts_55);
                    let on_match1: *mut u32 = get_9_i16_i16_u32_96a6(&raw mut parts_55);
                    let on_match2: *mut u32 = get_10_i16_i16_u32_f83d(&raw mut parts_55);
                    let on_failure: *mut u32 = get_11_i16_i16_u32_444b(&raw mut parts_55);
                    while IndexIsInBounds(current.wrapping_add(*max_offset), subject.length()) {
                        let mut pos: i32 = current.wrapping_add(*cp_offset as i32);
                        current_char = Load4Characters(subject, pos);
                        if *both_chars == (current_char & *both_mask) {
                            if *chars1 == (current_char & *mask1) {
                                next_pc = code_base.offset(*on_match1 as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            if *chars2 == (current_char & *mask2) {
                                next_pc = code_base.offset(*on_match2 as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_failure as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilOneOfMasked3 => {
                    let argument_tuple = apply_Lambda_7133(
                        &mut RawMatch_u8_Lambda_1111 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_8601 { __base_: __tuple_impl_1cb3 { _empty: 0 } },
                    );
                    let mut parts_56 = argument_tuple;
                    let bc0_cp_offset: *mut i16 = get_0_i16_i16_8377(&raw mut parts_56);
                    let bc0_advance_by: *mut i16 = get_1_i16_i16_9658(&raw mut parts_56);
                    let bc0_table: *mut *const u8 = get_2_i16_i16_69b3(&raw mut parts_56);
                    let bc1_bounds_check_offset: *mut i32 = get_3_i16_i16_ee6d(&raw mut parts_56);
                    let bc1_on_failure: *mut u32 = get_4_i16_i16_48e5(&raw mut parts_56);
                    let bc1_cp_offset: *mut i16 = get_5_i16_i16_1dc3(&raw mut parts_56);
                    let bc2_characters: *mut u32 = get_6_i16_i16_657a(&raw mut parts_56);
                    let bc2_mask: *mut u32 = get_7_i16_i16_0e5b(&raw mut parts_56);
                    let bc3_by: *mut i16 = get_8_i16_i16_fc34(&raw mut parts_56);
                    let bc4_bounds_check_offset: *mut i32 = get_9_i16_i16_3479(&raw mut parts_56);
                    let bc4_cp_offset: *mut i16 = get_10_i16_i16_f85f(&raw mut parts_56);
                    let bc5_characters: *mut u32 = get_11_i16_i16_7ab4(&raw mut parts_56);
                    let bc5_mask: *mut u32 = get_12_i16_i16_2ddb(&raw mut parts_56);
                    let bc5_on_equal: *mut u32 = get_13_i16_i16_d389(&raw mut parts_56);
                    let bc6_characters: *mut u32 = get_14_i16_i16_4040(&raw mut parts_56);
                    let bc6_mask: *mut u32 = get_15_i16_i16_0c57(&raw mut parts_56);
                    let bc6_on_equal: *mut u32 = get_16_i16_i16_ae8f(&raw mut parts_56);
                    let bc7_characters: *mut u32 = get_17_i16_i16_476f(&raw mut parts_56);
                    let bc7_mask: *mut u32 = get_18_i16_i16_df20(&raw mut parts_56);
                    let fallthrough_jump_target: *mut u32 = get_19_i16_i16_a535(&raw mut parts_56);
                    loop {
                        // bc0: kSkipUntilBitInTable
                        // on_match and on_no_match are constrained to jump to bc1.
                        while IndexIsInBounds(current.wrapping_add(*bc0_cp_offset as i32), subject.length()) {
                            current_char =
                                *subject.op_index(current.wrapping_add(*bc0_cp_offset as i32) as usize) as u32;
                            if CheckBitInTable(current_char, *bc0_table) {
                                break;
                            }
                            current = current.wrapping_add(*bc0_advance_by as i32);
                        }
                        // bc1: kLoad4CurrentChars
                        if !IndexIsInBounds(current.wrapping_add(*bc1_bounds_check_offset), subject.length()) {
                            next_pc = code_base.offset(*bc1_on_failure as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        // Load 4 characters
                        let mut pos: i32 = current.wrapping_add(*bc1_cp_offset as i32);
                        current_char = Load4Characters(subject, pos);
                        // bc2: AndCheck4Chars
                        // on_equal is constrained to jump to bc4.
                        if *bc2_characters == (current_char & *bc2_mask) {
                            // bc4: Load4CurrentChars
                            // on_failure is constrained to jump to bc3 (AdvanceCpAndGoto).
                            if !IndexIsInBounds(current.wrapping_add(*bc4_bounds_check_offset), subject.length()) {
                                current = current.wrapping_add(*bc3_by as i32);
                                continue;
                            }
                            // TODO(jgruber): Usually we can reuse some of the bytes loaded above.
                            pos = current.wrapping_add(*bc4_cp_offset as i32);
                            current_char = Load4Characters(subject, pos);
                            // bc5: AndCheck4Chars
                            if *bc5_characters == (current_char & *bc5_mask) {
                                next_pc = code_base.offset(*bc5_on_equal as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            // bc6: AndCheck4Chars
                            if *bc6_characters == (current_char & *bc6_mask) {
                                next_pc = code_base.offset(*bc6_on_equal as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            // bc7: AndCheckNot4Chars
                            // on_not_equal is constrained to jump to bc3.
                            if *bc7_characters == (current_char & *bc7_mask) {
                                next_pc = code_base.offset(*fallthrough_jump_target as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                        }
                        current = current.wrapping_add(*bc3_by as i32);
                    }
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        // Label we jump to in DISPATCH(). There must be no instructions between the
        // end of the switch, this label and the end of the loop.
    }
}

pub unsafe fn RawMatch_u16(
    isolate: *mut Isolate,
    code_array: *mut Tagged_TrustedByteArray,
    subject_string: *mut Tagged_String_,
    mut subject: Vector_const_u16,
    output_registers: *mut i32,
    output_register_count: i32,
    total_register_count: i32,
    mut current: i32,
    mut current_char: u32,
    call_origin: RegExp_CallOrigin,
    backtrack_limit: u32,
) -> IrregexpInterpreter_Result_ {
    let mut no_gc = DisallowGarbageCollection::new();
    let mut pc = PrimitiveArrayBase_TrustedByteArray_4388::begin(
        (*code_array).op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
    ) as *const u8;
    let mut code_base = pc;
    rt::large!(registers, InterpreterRegisters);
    InterpreterRegisters::ctor(registers, total_register_count, output_registers, output_register_count);
    let _registers = rt::guard(registers);
    rt::large!(backtrack_stack, BacktrackStack);
    BacktrackStack::ctor(backtrack_stack);
    let _backtrack_stack = rt::guard(backtrack_stack);
    let mut backtrack_count: u32 = 0;
    loop {
        let mut next_pc = pc;
        'switch_dispatch_continuation: {
            match Bytecodes::FromPtr(pc as *const rt::c_void) {
                bytecode::kBreak => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                bytecode::kPushCurrentPosition => {
                    let current_bc: Bytecode = bytecode::kPushCurrentPosition;
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    if !BacktrackStack::push(backtrack_stack, current) {
                        return MaybeThrowStackOverflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                bytecode::kPushBacktrack => {
                    let current_bc: Bytecode = bytecode::kPushBacktrack;
                    let argument_tuple = apply_Lambda_3641(
                        &mut RawMatch_u16_Lambda_585 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_d4f72 { __base_: __tuple_impl_795b { _empty: 0 } },
                    );
                    let mut parts = argument_tuple;
                    let label: *mut u32 = get_0_u32_1102(&raw mut parts);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    if !BacktrackStack::push(backtrack_stack, *label as i32) {
                        return MaybeThrowStackOverflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                bytecode::kPushRegister => {
                    let current_bc: Bytecode = bytecode::kPushRegister;
                    let argument_tuple = apply_Lambda_c93e(
                        &mut RawMatch_u16_Lambda_592 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_fdaf { __base_: __tuple_impl_10f4 { _empty: 0 } },
                    );
                    let mut parts_2 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16_StackCheckFlag(&raw mut parts_2);
                    let stack_check: *mut RegExpMacroAssembler_StackCheckFlag =
                        get_1_u16_StackCheckFlag(&raw mut parts_2);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    if !BacktrackStack::push(
                        backtrack_stack,
                        *InterpreterRegisters::op_index(registers, *register_index as usize),
                    ) {
                        return MaybeThrowStackOverflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                bytecode::kSetRegister => {
                    let current_bc: Bytecode = bytecode::kSetRegister;
                    let argument_tuple = apply_Lambda_44f5(
                        &mut RawMatch_u16_Lambda_600 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_49dd { __base_: __tuple_impl_ee85 { _empty: 0 } },
                    );
                    let mut parts_3 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16_i32(&raw mut parts_3);
                    let value: *mut i32 = get_1_u16_i32(&raw mut parts_3);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) = *value;
                    pc = next_pc;
                }
                bytecode::kClearRegisters => {
                    let current_bc: Bytecode = bytecode::kClearRegisters;
                    let argument_tuple = apply_Lambda_6a13(
                        &mut RawMatch_u16_Lambda_605 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_fb5d { __base_: __tuple_impl_53d7 { _empty: 0 } },
                    );
                    let mut parts_4 = argument_tuple;
                    let from_register: *mut u16 = get_0_u16_u16(&raw mut parts_4);
                    let to_register: *mut u16 = get_1_u16_u16(&raw mut parts_4);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                        &raw mut no_sandbox_access,
                        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                    );
                    let _cmp = CmpLEImpl_u16_u16(*from_register, *to_register);
                    rt::check!(_cmp, V8_Fatal, c"from_register <= to_register");
                    let mut i = *from_register;
                    while i <= *to_register {
                        *InterpreterRegisters::op_index(registers, i as usize) = InterpreterRegisters::kNoMatchValue;
                        i = i.wrapping_add(1);
                    }
                    pc = next_pc;
                }
                bytecode::kAdvanceRegister => {
                    let current_bc: Bytecode = bytecode::kAdvanceRegister;
                    let argument_tuple = apply_Lambda_5519(
                        &mut RawMatch_u16_Lambda_613 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_8562 { __base_: __tuple_impl_f1d4 { _empty: 0 } },
                    );
                    let mut parts_5 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16_i16(&raw mut parts_5);
                    let by: *mut i16 = get_1_u16_i16(&raw mut parts_5);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let v_1 = *by as i32;
                    let p_2 = InterpreterRegisters::op_index(registers, *register_index as usize);
                    *p_2 = (*p_2).wrapping_add(v_1);
                    pc = next_pc;
                }
                bytecode::kWriteCurrentPositionToRegister => {
                    let current_bc: Bytecode = bytecode::kWriteCurrentPositionToRegister;
                    let argument_tuple = apply_Lambda_4fca(
                        &mut RawMatch_u16_Lambda_618 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_ee9b { __base_: __tuple_impl_e939 { _empty: 0 } },
                    );
                    let mut parts_6 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16_i16(&raw mut parts_6);
                    let cp_offset: *mut i16 = get_1_u16_i16(&raw mut parts_6);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) =
                        current.wrapping_add(*cp_offset as i32);
                    pc = next_pc;
                }
                bytecode::kReadCurrentPositionFromRegister => {
                    let current_bc: Bytecode = bytecode::kReadCurrentPositionFromRegister;
                    let argument_tuple = apply_Lambda_8791(
                        &mut RawMatch_u16_Lambda_623 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_ea02f { __base_: __tuple_impl_bdc1 { _empty: 0 } },
                    );
                    let mut parts_7 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16(&raw mut parts_7);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    current = *InterpreterRegisters::op_index(registers, *register_index as usize);
                    pc = next_pc;
                }
                bytecode::kWriteStackPointerToRegister => {
                    let current_bc: Bytecode = bytecode::kWriteStackPointerToRegister;
                    let argument_tuple = apply_Lambda_2d0b(
                        &mut RawMatch_u16_Lambda_628 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_5aad7 { __base_: __tuple_impl_c715 { _empty: 0 } },
                    );
                    let mut parts_8 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16(&raw mut parts_8);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) =
                        BacktrackStack::sp(backtrack_stack);
                    pc = next_pc;
                }
                bytecode::kReadStackPointerFromRegister => {
                    let current_bc: Bytecode = bytecode::kReadStackPointerFromRegister;
                    let argument_tuple = apply_Lambda_ef14(
                        &mut RawMatch_u16_Lambda_633 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_628f8 { __base_: __tuple_impl_cf94 { _empty: 0 } },
                    );
                    let mut parts_9 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16(&raw mut parts_9);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    BacktrackStack::set_sp(
                        backtrack_stack,
                        *InterpreterRegisters::op_index(registers, *register_index as usize) as u32,
                    );
                    pc = next_pc;
                }
                bytecode::kPopCurrentPosition => {
                    let current_bc: Bytecode = bytecode::kPopCurrentPosition;
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    current = BacktrackStack::pop(backtrack_stack);
                    pc = next_pc;
                }
                bytecode::kBacktrack => {
                    let argument_tuple = apply_Lambda_4b65(
                        &mut RawMatch_u16_Lambda_643 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_c3228 { __base_: __tuple_impl_3248 { _empty: 0 } },
                    );
                    let mut parts_10 = argument_tuple;
                    let return_code: *mut i16 = get_0_i16(&raw mut parts_10);
                    backtrack_count = backtrack_count.wrapping_add(1);
                    if backtrack_count == backtrack_limit {
                        return *return_code as IrregexpInterpreter_Result_;
                    }
                    let result = HandleInterrupts_u16(
                        isolate,
                        call_origin,
                        code_array,
                        subject_string,
                        &raw mut code_base,
                        &raw mut subject,
                        &raw mut pc,
                    );
                    if result != IrregexpInterpreter::SUCCESS {
                        return result;
                    }
                    next_pc = code_base.offset(BacktrackStack::pop(backtrack_stack) as isize);
                    pc = next_pc;
                }
                bytecode::kPopRegister => {
                    let current_bc: Bytecode = bytecode::kPopRegister;
                    let argument_tuple = apply_Lambda_38c9(
                        &mut RawMatch_u16_Lambda_657 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_3f62c { __base_: __tuple_impl_8a71 { _empty: 0 } },
                    );
                    let mut parts_11 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16(&raw mut parts_11);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) =
                        BacktrackStack::pop(backtrack_stack);
                    pc = next_pc;
                }
                bytecode::kFail => {
                    Histogram::AddSample(
                        Counters::regexp_backtracks(Isolate::counters(isolate)),
                        backtrack_count as i32,
                    );
                    return IrregexpInterpreter::FAILURE;
                }
                bytecode::kSucceed => {
                    Histogram::AddSample(
                        Counters::regexp_backtracks(Isolate::counters(isolate)),
                        backtrack_count as i32,
                    );
                    InterpreterRegisters::CopyToOutputRegisters(registers);
                    return IrregexpInterpreter::SUCCESS;
                }
                bytecode::kAdvanceCurrentPosition => {
                    let current_bc: Bytecode = bytecode::kAdvanceCurrentPosition;
                    let argument_tuple = apply_Lambda_f41c(
                        &mut RawMatch_u16_Lambda_673 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_939ff { __base_: __tuple_impl_9a02 { _empty: 0 } },
                    );
                    let mut parts_12 = argument_tuple;
                    let by: *mut i16 = get_0_i16(&raw mut parts_12);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    current = current.wrapping_add(*by as i32);
                    pc = next_pc;
                }
                bytecode::kGoTo => {
                    let argument_tuple = apply_Lambda_fccb(
                        &mut RawMatch_u16_Lambda_678 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_5f720 { __base_: __tuple_impl_309a { _empty: 0 } },
                    );
                    let mut parts_13 = argument_tuple;
                    let label: *mut u32 = get_0_u32_1102(&raw mut parts_13);
                    next_pc = code_base.offset(*label as isize);
                    pc = next_pc;
                }
                bytecode::kAdvanceCpAndGoto => {
                    let argument_tuple = apply_Lambda_ead8(
                        &mut RawMatch_u16_Lambda_682 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_e09b { __base_: __tuple_impl_6ac1 { _empty: 0 } },
                    );
                    let mut parts_14 = argument_tuple;
                    let by: *mut i16 = get_0_i16_u32(&raw mut parts_14);
                    let on_goto: *mut u32 = get_1_i16_u32(&raw mut parts_14);
                    next_pc = code_base.offset(*on_goto as isize);
                    current = current.wrapping_add(*by as i32);
                    pc = next_pc;
                }
                bytecode::kCheckFixedLengthLoop => {
                    let current_bc: Bytecode = bytecode::kCheckFixedLengthLoop;
                    let argument_tuple = apply_Lambda_d4a8(
                        &mut RawMatch_u16_Lambda_687 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_1d309 { __base_: __tuple_impl_5802 { _empty: 0 } },
                    );
                    let mut parts_15 = argument_tuple;
                    let on_tos_equals_current_position: *mut u32 = get_0_u32_1102(&raw mut parts_15);
                    if current == BacktrackStack::peek(backtrack_stack) {
                        next_pc = code_base.offset(*on_tos_equals_current_position as isize);
                        BacktrackStack::pop(backtrack_stack);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kLoadCurrentCharacter => {
                    let current_bc: Bytecode = bytecode::kLoadCurrentCharacter;
                    let argument_tuple = apply_Lambda_3bcf(
                        &mut RawMatch_u16_Lambda_696 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_efd7 { __base_: __tuple_impl_27b2 { _empty: 0 } },
                    );
                    let mut parts_16 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i32_u32(&raw mut parts_16);
                    let bounds_check_offset: *mut i32 = get_1_i16_i32_u32(&raw mut parts_16);
                    let on_failure: *mut u32 = get_2_i16_i32_u32(&raw mut parts_16);
                    if !IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                    }
                    pc = next_pc;
                }
                bytecode::kLoadCurrentCharacterUnchecked => {
                    let current_bc: Bytecode = bytecode::kLoadCurrentCharacterUnchecked;
                    let argument_tuple = apply_Lambda_ff5b(
                        &mut RawMatch_u16_Lambda_705 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_6f992 { __base_: __tuple_impl_08fc { _empty: 0 } },
                    );
                    let mut parts_17 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16(&raw mut parts_17);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let mut pos: i32 = current.wrapping_add(*cp_offset as i32);
                    current_char = *subject.op_index(pos as usize) as u32;
                    pc = next_pc;
                }
                bytecode::kLoad2CurrentChars => {
                    let current_bc: Bytecode = bytecode::kLoad2CurrentChars;
                    let argument_tuple = apply_Lambda_0278(
                        &mut RawMatch_u16_Lambda_711 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_d4ed { __base_: __tuple_impl_7ccd { _empty: 0 } },
                    );
                    let mut parts_18 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i32_u32(&raw mut parts_18);
                    let bounds_check_offset: *mut i32 = get_1_i16_i32_u32(&raw mut parts_18);
                    let on_failure: *mut u32 = get_2_i16_i32_u32(&raw mut parts_18);
                    if !IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                        current_char = Load2Characters_u16(subject, current.wrapping_add(*cp_offset as i32));
                    }
                    pc = next_pc;
                }
                bytecode::kLoad2CurrentCharsUnchecked => {
                    let current_bc: Bytecode = bytecode::kLoad2CurrentCharsUnchecked;
                    let argument_tuple = apply_Lambda_c3db(
                        &mut RawMatch_u16_Lambda_720 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_af647 { __base_: __tuple_impl_52f5 { _empty: 0 } },
                    );
                    let mut parts_19 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16(&raw mut parts_19);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let mut pos: i32 = current.wrapping_add(*cp_offset as i32);
                    current_char = Load2Characters_u16(subject, pos);
                    pc = next_pc;
                }
                bytecode::kLoad4CurrentChars => {
                    let current_bc: Bytecode = bytecode::kLoad4CurrentChars;
                    let argument_tuple = apply_Lambda_2f44(
                        &mut RawMatch_u16_Lambda_726 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_ee69 { __base_: __tuple_impl_438a { _empty: 0 } },
                    );
                    let mut parts_20 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i32_u32(&raw mut parts_20);
                    let bounds_check_offset: *mut i32 = get_1_i16_i32_u32(&raw mut parts_20);
                    let on_failure: *mut u32 = get_2_i16_i32_u32(&raw mut parts_20);
                    if !IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                        current_char = Load4Characters_Vector_const_u16_ref(
                            &raw const subject,
                            current.wrapping_add(*cp_offset as i32),
                        );
                    }
                    pc = next_pc;
                }
                bytecode::kLoad4CurrentCharsUnchecked => {
                    let current_bc: Bytecode = bytecode::kLoad4CurrentCharsUnchecked;
                    let argument_tuple = apply_Lambda_3c9e(
                        &mut RawMatch_u16_Lambda_736 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_ca893 { __base_: __tuple_impl_7955 { _empty: 0 } },
                    );
                    let mut parts_21 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16(&raw mut parts_21);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let mut pos: i32 = current.wrapping_add(*cp_offset as i32);
                    current_char = Load4Characters_Vector_const_u16_ref(&raw const subject, pos);
                    pc = next_pc;
                }
                bytecode::kCheck4Chars => {
                    let current_bc: Bytecode = bytecode::kCheck4Chars;
                    let argument_tuple = apply_Lambda_1524(
                        &mut RawMatch_u16_Lambda_743 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_eb78 { __base_: __tuple_impl_3ff6 { _empty: 0 } },
                    );
                    let mut parts_22 = argument_tuple;
                    let characters: *mut u32 = get_0_u32_u32(&raw mut parts_22);
                    let on_equal: *mut u32 = get_1_u32_u32(&raw mut parts_22);
                    if *characters == current_char {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacter => {
                    let current_bc: Bytecode = bytecode::kCheckCharacter;
                    let argument_tuple = apply_Lambda_09a0(
                        &mut RawMatch_u16_Lambda_751 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_27af { __base_: __tuple_impl_9f81 { _empty: 0 } },
                    );
                    let mut parts_23 = argument_tuple;
                    let character: *mut u16 = get_0_u16_u32(&raw mut parts_23);
                    let on_equal: *mut u32 = get_1_u16_u32(&raw mut parts_23);
                    if *character as u32 == current_char {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNot4Chars => {
                    let current_bc: Bytecode = bytecode::kCheckNot4Chars;
                    let argument_tuple = apply_Lambda_1e8c(
                        &mut RawMatch_u16_Lambda_759 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_06aa { __base_: __tuple_impl_73a5 { _empty: 0 } },
                    );
                    let mut parts_24 = argument_tuple;
                    let characters: *mut u32 = get_0_u32_u32(&raw mut parts_24);
                    let on_not_equal: *mut u32 = get_1_u32_u32(&raw mut parts_24);
                    if *characters != current_char {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotCharacter => {
                    let current_bc: Bytecode = bytecode::kCheckNotCharacter;
                    let argument_tuple = apply_Lambda_93c0(
                        &mut RawMatch_u16_Lambda_767 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_d7c3 { __base_: __tuple_impl_2189 { _empty: 0 } },
                    );
                    let mut parts_25 = argument_tuple;
                    let character: *mut u16 = get_0_u16_u32(&raw mut parts_25);
                    let on_not_equal: *mut u32 = get_1_u16_u32(&raw mut parts_25);
                    if *character as u32 != current_char {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kAndCheck4Chars => {
                    let current_bc: Bytecode = bytecode::kAndCheck4Chars;
                    let argument_tuple = apply_Lambda_ed9a(
                        &mut RawMatch_u16_Lambda_775 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_ab11 { __base_: __tuple_impl_f527 { _empty: 0 } },
                    );
                    let mut parts_26 = argument_tuple;
                    let characters: *mut u32 = get_0_u32_u32_u32_1102(&raw mut parts_26);
                    let mask: *mut u32 = get_1_u32_u32_u32_1102(&raw mut parts_26);
                    let on_equal: *mut u32 = get_2_u32_u32_u32_1102(&raw mut parts_26);
                    if *characters == (current_char & *mask) {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterAfterAnd => {
                    let current_bc: Bytecode = bytecode::kCheckCharacterAfterAnd;
                    let argument_tuple = apply_Lambda_abb7(
                        &mut RawMatch_u16_Lambda_783 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_65e8 { __base_: __tuple_impl_40a5 { _empty: 0 } },
                    );
                    let mut parts_27 = argument_tuple;
                    let character: *mut u16 = get_0_u16_u32_u32(&raw mut parts_27);
                    let mask: *mut u32 = get_1_u16_u32_u32(&raw mut parts_27);
                    let on_equal: *mut u32 = get_2_u16_u32_u32(&raw mut parts_27);
                    if *character as u32 == (current_char & *mask) {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kAndCheckNot4Chars => {
                    let current_bc: Bytecode = bytecode::kAndCheckNot4Chars;
                    let argument_tuple = apply_Lambda_e065(
                        &mut RawMatch_u16_Lambda_791 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_30e5 { __base_: __tuple_impl_7d59 { _empty: 0 } },
                    );
                    let mut parts_28 = argument_tuple;
                    let characters: *mut u32 = get_0_u32_u32_u32_1102(&raw mut parts_28);
                    let mask: *mut u32 = get_1_u32_u32_u32_1102(&raw mut parts_28);
                    let on_not_equal: *mut u32 = get_2_u32_u32_u32_1102(&raw mut parts_28);
                    if *characters != (current_char & *mask) {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotCharacterAfterAnd => {
                    let current_bc: Bytecode = bytecode::kCheckNotCharacterAfterAnd;
                    let argument_tuple = apply_Lambda_2d38(
                        &mut RawMatch_u16_Lambda_799 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_f16a { __base_: __tuple_impl_09bf { _empty: 0 } },
                    );
                    let mut parts_29 = argument_tuple;
                    let character: *mut u16 = get_0_u16_u32_u32(&raw mut parts_29);
                    let mask: *mut u32 = get_1_u16_u32_u32(&raw mut parts_29);
                    let on_not_equal: *mut u32 = get_2_u16_u32_u32(&raw mut parts_29);
                    if *character as u32 != (current_char & *mask) {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotCharacterAfterMinusAnd => {
                    let current_bc: Bytecode = bytecode::kCheckNotCharacterAfterMinusAnd;
                    let argument_tuple = apply_Lambda_1ef6(
                        &mut RawMatch_u16_Lambda_807 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_b53e { __base_: __tuple_impl_2e8e { _empty: 0 } },
                    );
                    let mut parts_30 = argument_tuple;
                    let character: *mut u16 = get_0_u16_u16_u16_u32(&raw mut parts_30);
                    let minus: *mut u16 = get_1_u16_u16_u16_u32(&raw mut parts_30);
                    let mask: *mut u16 = get_2_u16_u16_u16_u32(&raw mut parts_30);
                    let on_not_equal: *mut u32 = get_3_u16_u16_u16_u32(&raw mut parts_30);
                    if *character as u32 != (current_char.wrapping_sub(*minus as u32) & *mask as u32) {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterInRange => {
                    let current_bc: Bytecode = bytecode::kCheckCharacterInRange;
                    let argument_tuple = apply_Lambda_6b11(
                        &mut RawMatch_u16_Lambda_816 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_8474 { __base_: __tuple_impl_bede { _empty: 0 } },
                    );
                    let mut parts_31 = argument_tuple;
                    let from: *mut u16 = get_0_u16_u16_u32(&raw mut parts_31);
                    let to: *mut u16 = get_1_u16_u16_u32(&raw mut parts_31);
                    let on_in_range: *mut u32 = get_2_u16_u16_u32(&raw mut parts_31);
                    if *from as u32 <= current_char && current_char <= *to as u32 {
                        next_pc = code_base.offset(*on_in_range as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterNotInRange => {
                    let current_bc: Bytecode = bytecode::kCheckCharacterNotInRange;
                    let argument_tuple = apply_Lambda_e620(
                        &mut RawMatch_u16_Lambda_824 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_dcce { __base_: __tuple_impl_e9a0 { _empty: 0 } },
                    );
                    let mut parts_32 = argument_tuple;
                    let from: *mut u16 = get_0_u16_u16_u32(&raw mut parts_32);
                    let to: *mut u16 = get_1_u16_u16_u32(&raw mut parts_32);
                    let on_not_in_range: *mut u32 = get_2_u16_u16_u32(&raw mut parts_32);
                    if *from as u32 > current_char || current_char > *to as u32 {
                        next_pc = code_base.offset(*on_not_in_range as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckBitInTable => {
                    let current_bc: Bytecode = bytecode::kCheckBitInTable;
                    let argument_tuple = apply_Lambda_9b8d(
                        &mut RawMatch_u16_Lambda_832 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_be60 { __base_: __tuple_impl_fab5 { _empty: 0 } },
                    );
                    let mut parts_33 = argument_tuple;
                    let on_bit_set: *mut u32 = get_0_u32_const_u8_ptr(&raw mut parts_33);
                    let table: *mut *const u8 = get_1_u32_const_u8_ptr(&raw mut parts_33);
                    if CheckBitInTable(current_char, *table) {
                        next_pc = code_base.offset(*on_bit_set as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterLT => {
                    let current_bc: Bytecode = bytecode::kCheckCharacterLT;
                    let argument_tuple = apply_Lambda_37f6(
                        &mut RawMatch_u16_Lambda_840 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_6eba { __base_: __tuple_impl_2ba4 { _empty: 0 } },
                    );
                    let mut parts_34 = argument_tuple;
                    let limit: *mut u16 = get_0_u16_u32(&raw mut parts_34);
                    let on_less: *mut u32 = get_1_u16_u32(&raw mut parts_34);
                    if current_char < *limit as u32 {
                        next_pc = code_base.offset(*on_less as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterGT => {
                    let current_bc: Bytecode = bytecode::kCheckCharacterGT;
                    let argument_tuple = apply_Lambda_53ec(
                        &mut RawMatch_u16_Lambda_848 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_a801 { __base_: __tuple_impl_8222 { _empty: 0 } },
                    );
                    let mut parts_35 = argument_tuple;
                    let limit: *mut u16 = get_0_u16_u32(&raw mut parts_35);
                    let on_greater: *mut u32 = get_1_u16_u32(&raw mut parts_35);
                    if current_char > *limit as u32 {
                        next_pc = code_base.offset(*on_greater as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kIfRegisterLT => {
                    let current_bc: Bytecode = bytecode::kIfRegisterLT;
                    let argument_tuple = apply_Lambda_ab9a(
                        &mut RawMatch_u16_Lambda_856 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_a6ac { __base_: __tuple_impl_54c5 { _empty: 0 } },
                    );
                    let mut parts_36 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16_i32_u32(&raw mut parts_36);
                    let comparand: *mut i32 = get_1_u16_i32_u32(&raw mut parts_36);
                    let on_less_than: *mut u32 = get_2_u16_i32_u32(&raw mut parts_36);
                    if *InterpreterRegisters::op_index(registers, *register_index as usize) < *comparand {
                        next_pc = code_base.offset(*on_less_than as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kIfRegisterGE => {
                    let current_bc: Bytecode = bytecode::kIfRegisterGE;
                    let argument_tuple = apply_Lambda_9591(
                        &mut RawMatch_u16_Lambda_864 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_0b2f { __base_: __tuple_impl_8396 { _empty: 0 } },
                    );
                    let mut parts_37 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16_i32_u32(&raw mut parts_37);
                    let comparand: *mut i32 = get_1_u16_i32_u32(&raw mut parts_37);
                    let on_greater_or_equal: *mut u32 = get_2_u16_i32_u32(&raw mut parts_37);
                    if *InterpreterRegisters::op_index(registers, *register_index as usize) >= *comparand {
                        next_pc = code_base.offset(*on_greater_or_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kIfRegisterEqPos => {
                    let current_bc: Bytecode = bytecode::kIfRegisterEqPos;
                    let argument_tuple = apply_Lambda_6bf9(
                        &mut RawMatch_u16_Lambda_872 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_f406 { __base_: __tuple_impl_75c3 { _empty: 0 } },
                    );
                    let mut parts_38 = argument_tuple;
                    let register_index: *mut u16 = get_0_u16_u32(&raw mut parts_38);
                    let on_eq: *mut u32 = get_1_u16_u32(&raw mut parts_38);
                    if *InterpreterRegisters::op_index(registers, *register_index as usize) == current {
                        next_pc = code_base.offset(*on_eq as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRef => {
                    let current_bc: Bytecode = bytecode::kCheckNotBackRef;
                    let argument_tuple = apply_Lambda_ebbf(
                        &mut RawMatch_u16_Lambda_880 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_d13f { __base_: __tuple_impl_91e1 { _empty: 0 } },
                    );
                    let mut parts_39 = argument_tuple;
                    let start_reg: *mut u16 = get_0_u16_u32(&raw mut parts_39);
                    let on_not_equal: *mut u32 = get_1_u16_u32(&raw mut parts_39);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len: i32 =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !CompareCharsEqual_u16_u16(
                                subject.op_index(from as usize),
                                subject.op_index(current as usize),
                                len as usize,
                            )
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefBackward => {
                    let current_bc: Bytecode = bytecode::kCheckNotBackRefBackward;
                    let argument_tuple = apply_Lambda_6245(
                        &mut RawMatch_u16_Lambda_894 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_24c6 { __base_: __tuple_impl_066d { _empty: 0 } },
                    );
                    let mut parts_40 = argument_tuple;
                    let start_reg: *mut u16 = get_0_u16_u32(&raw mut parts_40);
                    let on_not_equal: *mut u32 = get_1_u16_u32(&raw mut parts_40);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len: i32 =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !CompareCharsEqual_u16_u16(
                                subject.op_index(from as usize),
                                subject.op_index(current.wrapping_sub(len) as usize),
                                len as usize,
                            )
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCaseUnicode => {
                    let current_bc: Bytecode = bytecode::kCheckNotBackRefNoCaseUnicode;
                    let argument_tuple = apply_Lambda_7f09(
                        &mut RawMatch_u16_Lambda_908 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_1cf7 { __base_: __tuple_impl_3f3b { _empty: 0 } },
                    );
                    let mut parts_41 = argument_tuple;
                    let start_reg: *mut u16 = get_0_u16_u32(&raw mut parts_41);
                    let on_not_equal: *mut u32 = get_1_u16_u32(&raw mut parts_41);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len: i32 =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !BackRefMatchesNoCase_Vector_const_u16(isolate, from, current, len, subject, true)
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCase => {
                    let current_bc: Bytecode = bytecode::kCheckNotBackRefNoCase;
                    let argument_tuple = apply_Lambda_2649(
                        &mut RawMatch_u16_Lambda_922 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_63be { __base_: __tuple_impl_2aba { _empty: 0 } },
                    );
                    let mut parts_42 = argument_tuple;
                    let start_reg: *mut u16 = get_0_u16_u32(&raw mut parts_42);
                    let on_not_equal: *mut u32 = get_1_u16_u32(&raw mut parts_42);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len: i32 =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !BackRefMatchesNoCase_Vector_const_u16(isolate, from, current, len, subject, false)
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCaseUnicodeBackward => {
                    let current_bc: Bytecode = bytecode::kCheckNotBackRefNoCaseUnicodeBackward;
                    let argument_tuple = apply_Lambda_5547(
                        &mut RawMatch_u16_Lambda_937 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_396f { __base_: __tuple_impl_daff { _empty: 0 } },
                    );
                    let mut parts_43 = argument_tuple;
                    let start_reg: *mut u16 = get_0_u16_u32(&raw mut parts_43);
                    let on_not_equal: *mut u32 = get_1_u16_u32(&raw mut parts_43);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len: i32 =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !BackRefMatchesNoCase_Vector_const_u16(
                                isolate,
                                from,
                                current.wrapping_sub(len),
                                len,
                                subject,
                                true,
                            )
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCaseBackward => {
                    let current_bc: Bytecode = bytecode::kCheckNotBackRefNoCaseBackward;
                    let argument_tuple = apply_Lambda_3c59(
                        &mut RawMatch_u16_Lambda_952 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_5491 { __base_: __tuple_impl_1c2c { _empty: 0 } },
                    );
                    let mut parts_44 = argument_tuple;
                    let start_reg: *mut u16 = get_0_u16_u32(&raw mut parts_44);
                    let on_not_equal: *mut u32 = get_1_u16_u32(&raw mut parts_44);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len: i32 =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !BackRefMatchesNoCase_Vector_const_u16(
                                isolate,
                                from,
                                current.wrapping_sub(len),
                                len,
                                subject,
                                false,
                            )
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckAtStart => {
                    let current_bc: Bytecode = bytecode::kCheckAtStart;
                    let argument_tuple = apply_Lambda_a890(
                        &mut RawMatch_u16_Lambda_967 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_df3f { __base_: __tuple_impl_90c6 { _empty: 0 } },
                    );
                    let mut parts_45 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_u32(&raw mut parts_45);
                    let on_at_start: *mut u32 = get_1_i16_u32(&raw mut parts_45);
                    if current.wrapping_add(*cp_offset as i32) == 0 {
                        next_pc = code_base.offset(*on_at_start as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotAtStart => {
                    let current_bc: Bytecode = bytecode::kCheckNotAtStart;
                    let argument_tuple = apply_Lambda_7be7(
                        &mut RawMatch_u16_Lambda_975 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_def0 { __base_: __tuple_impl_e162 { _empty: 0 } },
                    );
                    let mut parts_46 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_u32(&raw mut parts_46);
                    let on_not_at_start: *mut u32 = get_1_i16_u32(&raw mut parts_46);
                    if current.wrapping_add(*cp_offset as i32) == 0 {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    } else {
                        next_pc = code_base.offset(*on_not_at_start as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kSetCurrentPositionFromEnd => {
                    let current_bc: Bytecode = bytecode::kSetCurrentPositionFromEnd;
                    let argument_tuple = apply_Lambda_ec50(
                        &mut RawMatch_u16_Lambda_983 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut __Cr_tuple_integral_constant_Operand_0_00b4e { __base_: __tuple_impl_f03d { _empty: 0 } },
                    );
                    let mut parts_47 = argument_tuple;
                    let by: *mut i16 = get_0_i16(&raw mut parts_47);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    if subject.length().wrapping_sub(current) > *by as i32 {
                        current = subject.length().wrapping_sub(*by as i32);
                        current_char = *subject.op_index(current.wrapping_sub(1) as usize) as u32;
                    }
                    pc = next_pc;
                }
                bytecode::kCheckPosition => {
                    let current_bc: Bytecode = bytecode::kCheckPosition;
                    let argument_tuple = apply_Lambda_f516(
                        &mut RawMatch_u16_Lambda_991 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_ad12 { __base_: __tuple_impl_606a { _empty: 0 } },
                    );
                    let mut parts_48 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_u32(&raw mut parts_48);
                    let on_failure: *mut u32 = get_1_i16_u32(&raw mut parts_48);
                    let mut pos: i32 = current.wrapping_add(*cp_offset as i32);
                    if pos >= subject.length() || pos < 0 {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckSpecialClassRanges => {
                    let current_bc: Bytecode = bytecode::kCheckSpecialClassRanges;
                    let argument_tuple = apply_Lambda_d332(
                        &mut RawMatch_u16_Lambda_1000 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_bf85 { __base_: __tuple_impl_4f11 { _empty: 0 } },
                    );
                    let mut parts_49 = argument_tuple;
                    let character_set: *mut StandardCharacterSet = get_0_StandardCharacterSet_u32(&raw mut parts_49);
                    let on_no_match: *mut u32 = get_1_StandardCharacterSet_u32(&raw mut parts_49);
                    let match_ = CheckSpecialClassRanges_u16(current_char, *character_set);
                    if match_ {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    } else {
                        next_pc = code_base.offset(*on_no_match as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kSkipUntilChar => {
                    let argument_tuple = apply_Lambda_9a90(
                        &mut RawMatch_u16_Lambda_1010 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_6df8 { __base_: __tuple_impl_dfce { _empty: 0 } },
                    );
                    let mut parts_50 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let advance_by: *mut i16 = get_1_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let character: *mut u16 = get_2_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let bounds_check_offset: *mut i32 = get_3_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let on_match: *mut u32 = get_4_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let on_no_match: *mut u32 = get_5_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if *character as u32 == current_char {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilCharAnd => {
                    let argument_tuple = apply_Lambda_77a4(
                        &mut RawMatch_u16_Lambda_1023 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_1b0e { __base_: __tuple_impl_151b { _empty: 0 } },
                    );
                    let mut parts_51 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let advance_by: *mut i16 = get_1_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let character: *mut u16 = get_2_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let mask: *mut u32 = get_3_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let bounds_check_offset: *mut i32 = get_4_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let on_match: *mut u32 = get_5_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let on_no_match: *mut u32 = get_6_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if *character as u32 == (current_char & *mask) {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilBitInTable => {
                    let argument_tuple = apply_Lambda_d340(
                        &mut RawMatch_u16_Lambda_1036 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_c3a7 { __base_: __tuple_impl_d967 { _empty: 0 } },
                    );
                    let mut parts_52 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i16_f40b(&raw mut parts_52);
                    let advance_by: *mut i16 = get_1_i16_i16_b1a5(&raw mut parts_52);
                    let table: *mut *const u8 = get_2_i16_i16_95d0(&raw mut parts_52);
                    let bounds_check_offset: *mut i32 = get_3_i16_i16_8b36(&raw mut parts_52);
                    let on_match: *mut u32 = get_4_i16_i16_27e0(&raw mut parts_52);
                    let on_no_match: *mut u32 = get_5_i16_i16_bbf2(&raw mut parts_52);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if CheckBitInTable(current_char, *table) {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilGtOrNotBitInTable => {
                    let argument_tuple = apply_Lambda_07fd(
                        &mut RawMatch_u16_Lambda_1049 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_8173 { __base_: __tuple_impl_bc2e { _empty: 0 } },
                    );
                    let mut parts_53 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i16_u16_73f0(&raw mut parts_53);
                    let advance_by: *mut i16 = get_1_i16_i16_u16_3fea(&raw mut parts_53);
                    let character: *mut u16 = get_2_i16_i16_u16_044b(&raw mut parts_53);
                    let table: *mut *const u8 = get_3_i16_i16_u16_0370(&raw mut parts_53);
                    let bounds_check_offset: *mut i32 = get_4_i16_i16_u16_a47b(&raw mut parts_53);
                    let on_match: *mut u32 = get_5_i16_i16_u16_55e0(&raw mut parts_53);
                    let on_no_match: *mut u32 = get_6_i16_i16_u16_e447(&raw mut parts_53);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if current_char > *character as u32 {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        if !CheckBitInTable(current_char, *table) {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilCharOrChar => {
                    let argument_tuple = apply_Lambda_2631(
                        &mut RawMatch_u16_Lambda_1066 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_eecd { __base_: __tuple_impl_c75c { _empty: 0 } },
                    );
                    let mut parts_54 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let advance_by: *mut i16 = get_1_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let char1: *mut u16 = get_2_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let char2: *mut u16 = get_3_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let bounds_check_offset: *mut i32 = get_4_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let on_match: *mut u32 = get_5_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let on_no_match: *mut u32 = get_6_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        // The two if-statements below are split up intentionally, as combining
                        // them seems to result in register allocation behaving quite
                        // differently and slowing down the resulting code.
                        if *char1 as u32 == current_char {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        if *char2 as u32 == current_char {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilOneOfMasked => {
                    let argument_tuple = apply_Lambda_5391(
                        &mut RawMatch_u16_Lambda_1086 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_a53f { __base_: __tuple_impl_7230 { _empty: 0 } },
                    );
                    let mut parts_55 = argument_tuple;
                    let cp_offset: *mut i16 = get_0_i16_i16_u32_ecb3(&raw mut parts_55);
                    let advance_by: *mut i16 = get_1_i16_i16_u32_cefa(&raw mut parts_55);
                    let both_chars: *mut u32 = get_2_i16_i16_u32_24ae(&raw mut parts_55);
                    let both_mask: *mut u32 = get_3_i16_i16_u32_0fcb(&raw mut parts_55);
                    let max_offset: *mut i32 = get_4_i16_i16_u32_90e8(&raw mut parts_55);
                    let chars1: *mut u32 = get_5_i16_i16_u32_4b70(&raw mut parts_55);
                    let mask1: *mut u32 = get_6_i16_i16_u32_f77b(&raw mut parts_55);
                    let chars2: *mut u32 = get_7_i16_i16_u32_c52c(&raw mut parts_55);
                    let mask2: *mut u32 = get_8_i16_i16_u32_c161(&raw mut parts_55);
                    let on_match1: *mut u32 = get_9_i16_i16_u32_96a6(&raw mut parts_55);
                    let on_match2: *mut u32 = get_10_i16_i16_u32_f83d(&raw mut parts_55);
                    let on_failure: *mut u32 = get_11_i16_i16_u32_444b(&raw mut parts_55);
                    while IndexIsInBounds(current.wrapping_add(*max_offset), subject.length()) {
                        let mut pos: i32 = current.wrapping_add(*cp_offset as i32);
                        current_char = Load4Characters_Vector_const_u16_ref(&raw const subject, pos);
                        if *both_chars == (current_char & *both_mask) {
                            if *chars1 == (current_char & *mask1) {
                                next_pc = code_base.offset(*on_match1 as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            if *chars2 == (current_char & *mask2) {
                                next_pc = code_base.offset(*on_match2 as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_failure as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilOneOfMasked3 => {
                    let argument_tuple = apply_Lambda_93e0(
                        &mut RawMatch_u16_Lambda_1111 { pc: &raw mut pc, no_gc: &raw mut no_gc },
                        &mut tuple_8601 { __base_: __tuple_impl_1cb3 { _empty: 0 } },
                    );
                    let mut parts_56 = argument_tuple;
                    let bc0_cp_offset: *mut i16 = get_0_i16_i16_8377(&raw mut parts_56);
                    let bc0_advance_by: *mut i16 = get_1_i16_i16_9658(&raw mut parts_56);
                    let bc0_table: *mut *const u8 = get_2_i16_i16_69b3(&raw mut parts_56);
                    let bc1_bounds_check_offset: *mut i32 = get_3_i16_i16_ee6d(&raw mut parts_56);
                    let bc1_on_failure: *mut u32 = get_4_i16_i16_48e5(&raw mut parts_56);
                    let bc1_cp_offset: *mut i16 = get_5_i16_i16_1dc3(&raw mut parts_56);
                    let bc2_characters: *mut u32 = get_6_i16_i16_657a(&raw mut parts_56);
                    let bc2_mask: *mut u32 = get_7_i16_i16_0e5b(&raw mut parts_56);
                    let bc3_by: *mut i16 = get_8_i16_i16_fc34(&raw mut parts_56);
                    let bc4_bounds_check_offset: *mut i32 = get_9_i16_i16_3479(&raw mut parts_56);
                    let bc4_cp_offset: *mut i16 = get_10_i16_i16_f85f(&raw mut parts_56);
                    let bc5_characters: *mut u32 = get_11_i16_i16_7ab4(&raw mut parts_56);
                    let bc5_mask: *mut u32 = get_12_i16_i16_2ddb(&raw mut parts_56);
                    let bc5_on_equal: *mut u32 = get_13_i16_i16_d389(&raw mut parts_56);
                    let bc6_characters: *mut u32 = get_14_i16_i16_4040(&raw mut parts_56);
                    let bc6_mask: *mut u32 = get_15_i16_i16_0c57(&raw mut parts_56);
                    let bc6_on_equal: *mut u32 = get_16_i16_i16_ae8f(&raw mut parts_56);
                    let bc7_characters: *mut u32 = get_17_i16_i16_476f(&raw mut parts_56);
                    let bc7_mask: *mut u32 = get_18_i16_i16_df20(&raw mut parts_56);
                    let fallthrough_jump_target: *mut u32 = get_19_i16_i16_a535(&raw mut parts_56);
                    loop {
                        // bc0: kSkipUntilBitInTable
                        // on_match and on_no_match are constrained to jump to bc1.
                        while IndexIsInBounds(current.wrapping_add(*bc0_cp_offset as i32), subject.length()) {
                            current_char =
                                *subject.op_index(current.wrapping_add(*bc0_cp_offset as i32) as usize) as u32;
                            if CheckBitInTable(current_char, *bc0_table) {
                                break;
                            }
                            current = current.wrapping_add(*bc0_advance_by as i32);
                        }
                        // bc1: kLoad4CurrentChars
                        if !IndexIsInBounds(current.wrapping_add(*bc1_bounds_check_offset), subject.length()) {
                            next_pc = code_base.offset(*bc1_on_failure as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        // Load 4 characters
                        let mut pos: i32 = current.wrapping_add(*bc1_cp_offset as i32);
                        current_char = Load4Characters_Vector_const_u16_ref(&raw const subject, pos);
                        // bc2: AndCheck4Chars
                        // on_equal is constrained to jump to bc4.
                        if *bc2_characters == (current_char & *bc2_mask) {
                            // bc4: Load4CurrentChars
                            // on_failure is constrained to jump to bc3 (AdvanceCpAndGoto).
                            if !IndexIsInBounds(current.wrapping_add(*bc4_bounds_check_offset), subject.length()) {
                                current = current.wrapping_add(*bc3_by as i32);
                                continue;
                            }
                            // TODO(jgruber): Usually we can reuse some of the bytes loaded above.
                            pos = current.wrapping_add(*bc4_cp_offset as i32);
                            current_char = Load4Characters_Vector_const_u16_ref(&raw const subject, pos);
                            // bc5: AndCheck4Chars
                            if *bc5_characters == (current_char & *bc5_mask) {
                                next_pc = code_base.offset(*bc5_on_equal as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            // bc6: AndCheck4Chars
                            if *bc6_characters == (current_char & *bc6_mask) {
                                next_pc = code_base.offset(*bc6_on_equal as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            // bc7: AndCheckNot4Chars
                            // on_not_equal is constrained to jump to bc3.
                            if *bc7_characters == (current_char & *bc7_mask) {
                                next_pc = code_base.offset(*fallthrough_jump_target as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                        }
                        current = current.wrapping_add(*bc3_by as i32);
                    }
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        // Label we jump to in DISPATCH(). There must be no instructions between the
        // end of the switch, this label and the end of the loop.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_585 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_585 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_585 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_01704,
    ) -> tuple_u32 {
        make_tuple_u32(BytecodeOperandsBase_2_4::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

impl RawMatch_u16_Lambda_585 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_01704,
    ) -> tuple_u32 {
        make_tuple_u32(BytecodeOperandsBase_2_4::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_592 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_592 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_592 {
    #[inline]
    pub unsafe fn call_23a4(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6ba44,
        ops_2: __Cr_integral_constant_Operand_1_b94e0,
    ) -> tuple_u16_StackCheckFlag {
        make_tuple_u16_StackCheckFlag(
            BytecodeOperandsBase_11_7_8::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_11_7_8::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_592 {
    #[inline]
    pub unsafe fn call_f246(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6ba44,
        ops_2: __Cr_integral_constant_Operand_1_b94e0,
    ) -> tuple_u16_StackCheckFlag {
        make_tuple_u16_StackCheckFlag(
            BytecodeOperandsBase_11_7_8::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_11_7_8::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_600 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_600 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_600 {
    #[inline]
    pub unsafe fn call_7181(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3a810,
        ops_2: __Cr_integral_constant_Operand_1_c9cef,
    ) -> tuple_u16_i32 {
        make_tuple_u16_i32(
            BytecodeOperandsBase_7_7_1::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_7_7_1::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_600 {
    #[inline]
    pub unsafe fn call_2d83(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3a810,
        ops_2: __Cr_integral_constant_Operand_1_c9cef,
    ) -> tuple_u16_i32 {
        make_tuple_u16_i32(
            BytecodeOperandsBase_7_7_1::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_7_7_1::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_605 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_605 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_605 {
    #[inline]
    pub unsafe fn call_0533(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_57e32,
        ops_2: __Cr_integral_constant_Operand_1_ed09c,
    ) -> tuple_u16_u16 {
        make_tuple_u16_u16(
            BytecodeOperandsBase_8_7_7::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_8_7_7::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_605 {
    #[inline]
    pub unsafe fn call_ff49(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_57e32,
        ops_2: __Cr_integral_constant_Operand_1_ed09c,
    ) -> tuple_u16_u16 {
        make_tuple_u16_u16(
            BytecodeOperandsBase_8_7_7::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_8_7_7::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_613 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_613 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_613 {
    #[inline]
    pub unsafe fn call_ca47(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_a71af,
        ops_2: __Cr_integral_constant_Operand_1_5ee1c,
    ) -> tuple_u16_i16 {
        make_tuple_u16_i16(
            BytecodeOperandsBase_9_7_5::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_9_7_5::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_613 {
    #[inline]
    pub unsafe fn call_1ea9(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_a71af,
        ops_2: __Cr_integral_constant_Operand_1_5ee1c,
    ) -> tuple_u16_i16 {
        make_tuple_u16_i16(
            BytecodeOperandsBase_9_7_5::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_9_7_5::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_618 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_618 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_618 {
    #[inline]
    pub unsafe fn call_97dc(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6dd5a,
        ops_2: __Cr_integral_constant_Operand_1_a291a,
    ) -> tuple_u16_i16 {
        make_tuple_u16_i16(
            BytecodeOperandsBase_3_7_5::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_3_7_5::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_618 {
    #[inline]
    pub unsafe fn call_9d77(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6dd5a,
        ops_2: __Cr_integral_constant_Operand_1_a291a,
    ) -> tuple_u16_i16 {
        make_tuple_u16_i16(
            BytecodeOperandsBase_3_7_5::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_3_7_5::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_623 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_623 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_623 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_0fd61,
    ) -> tuple_u16 {
        make_tuple_u16(BytecodeOperandsBase_4_7::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

impl RawMatch_u16_Lambda_623 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_0fd61,
    ) -> tuple_u16 {
        make_tuple_u16(BytecodeOperandsBase_4_7::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_628 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_628 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_628 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_47f22,
    ) -> tuple_u16 {
        make_tuple_u16(BytecodeOperandsBase_5_7::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

impl RawMatch_u16_Lambda_628 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_47f22,
    ) -> tuple_u16 {
        make_tuple_u16(BytecodeOperandsBase_5_7::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_633 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_633 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_633 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_c009e,
    ) -> tuple_u16 {
        make_tuple_u16(BytecodeOperandsBase_6_7::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

impl RawMatch_u16_Lambda_633 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_c009e,
    ) -> tuple_u16 {
        make_tuple_u16(BytecodeOperandsBase_6_7::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_643 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_643 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_643 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_4b42c,
    ) -> tuple_i16 {
        make_tuple_i16(BytecodeOperandsBase_36_0::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

impl RawMatch_u16_Lambda_643 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_4b42c,
    ) -> tuple_i16 {
        make_tuple_i16(BytecodeOperandsBase_36_0::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_657 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_657 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_657 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_d2d18,
    ) -> tuple_u16 {
        make_tuple_u16(BytecodeOperandsBase_12_7::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

impl RawMatch_u16_Lambda_657 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_d2d18,
    ) -> tuple_u16 {
        make_tuple_u16(BytecodeOperandsBase_12_7::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_673 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_673 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_673 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_23b62,
    ) -> tuple_i16 {
        make_tuple_i16(BytecodeOperandsBase_15_5::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

impl RawMatch_u16_Lambda_673 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_23b62,
    ) -> tuple_i16 {
        make_tuple_i16(BytecodeOperandsBase_15_5::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_678 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_678 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_678 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_9ed80,
    ) -> tuple_u32 {
        make_tuple_u32(BytecodeOperandsBase_16_4::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

impl RawMatch_u16_Lambda_678 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_9ed80,
    ) -> tuple_u32 {
        make_tuple_u32(BytecodeOperandsBase_16_4::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_682 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_682 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_682 {
    #[inline]
    pub unsafe fn call_1b43(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3e3bb,
        ops_2: __Cr_integral_constant_Operand_1_67e68,
    ) -> tuple_i16_u32 {
        make_tuple_i16_u32(
            BytecodeOperandsBase_47_5_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_47_5_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_682 {
    #[inline]
    pub unsafe fn call_4acf(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3e3bb,
        ops_2: __Cr_integral_constant_Operand_1_67e68,
    ) -> tuple_i16_u32 {
        make_tuple_i16_u32(
            BytecodeOperandsBase_47_5_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_47_5_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_687 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_687 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_687 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_5fb1a,
    ) -> tuple_u32 {
        make_tuple_u32(BytecodeOperandsBase_34_4::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

impl RawMatch_u16_Lambda_687 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_5fb1a,
    ) -> tuple_u32 {
        make_tuple_u32(BytecodeOperandsBase_34_4::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_696 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_696 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_696 {
    #[inline]
    pub unsafe fn call_3ddb(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_ea09a,
        ops_2: __Cr_integral_constant_Operand_1_86524,
        ops_3: __Cr_integral_constant_Operand_2_34f1c,
    ) -> tuple_i16_i32_u32 {
        make_tuple_i16_i32_u32(
            BytecodeOperandsBase_17_5_6_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_17_5_6_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_17_5_6_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_696 {
    #[inline]
    pub unsafe fn call_4f41(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_ea09a,
        ops_2: __Cr_integral_constant_Operand_1_86524,
        ops_3: __Cr_integral_constant_Operand_2_34f1c,
    ) -> tuple_i16_i32_u32 {
        make_tuple_i16_i32_u32(
            BytecodeOperandsBase_17_5_6_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_17_5_6_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_17_5_6_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_705 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_705 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_705 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_cb9df,
    ) -> tuple_i16 {
        make_tuple_i16(BytecodeOperandsBase_37_5::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

impl RawMatch_u16_Lambda_705 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_cb9df,
    ) -> tuple_i16 {
        make_tuple_i16(BytecodeOperandsBase_37_5::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_711 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_711 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_711 {
    #[inline]
    pub unsafe fn call_10fd(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_4c48d,
        ops_2: __Cr_integral_constant_Operand_1_758e2,
        ops_3: __Cr_integral_constant_Operand_2_7f1db,
    ) -> tuple_i16_i32_u32 {
        make_tuple_i16_i32_u32(
            BytecodeOperandsBase_39_5_6_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_39_5_6_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_39_5_6_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_711 {
    #[inline]
    pub unsafe fn call_5572(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_4c48d,
        ops_2: __Cr_integral_constant_Operand_1_758e2,
        ops_3: __Cr_integral_constant_Operand_2_7f1db,
    ) -> tuple_i16_i32_u32 {
        make_tuple_i16_i32_u32(
            BytecodeOperandsBase_39_5_6_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_39_5_6_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_39_5_6_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_720 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_720 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_720 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_1a8fb,
    ) -> tuple_i16 {
        make_tuple_i16(BytecodeOperandsBase_40_5::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

impl RawMatch_u16_Lambda_720 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_1a8fb,
    ) -> tuple_i16 {
        make_tuple_i16(BytecodeOperandsBase_40_5::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_726 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_726 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_726 {
    #[inline]
    pub unsafe fn call_a7be(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_fa2a4,
        ops_2: __Cr_integral_constant_Operand_1_ad654,
        ops_3: __Cr_integral_constant_Operand_2_84f80,
    ) -> tuple_i16_i32_u32 {
        make_tuple_i16_i32_u32(
            BytecodeOperandsBase_41_5_6_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_41_5_6_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_41_5_6_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_726 {
    #[inline]
    pub unsafe fn call_29ff(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_fa2a4,
        ops_2: __Cr_integral_constant_Operand_1_ad654,
        ops_3: __Cr_integral_constant_Operand_2_84f80,
    ) -> tuple_i16_i32_u32 {
        make_tuple_i16_i32_u32(
            BytecodeOperandsBase_41_5_6_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_41_5_6_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_41_5_6_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_736 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_736 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_736 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3fc58,
    ) -> tuple_i16 {
        make_tuple_i16(BytecodeOperandsBase_42_5::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

impl RawMatch_u16_Lambda_736 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3fc58,
    ) -> tuple_i16 {
        make_tuple_i16(BytecodeOperandsBase_42_5::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_743 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_743 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_743 {
    #[inline]
    pub unsafe fn call_8e40(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_87995,
        ops_2: __Cr_integral_constant_Operand_1_3d933,
    ) -> tuple_u32_u32 {
        make_tuple_u32_u32(
            BytecodeOperandsBase_43_2_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_43_2_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_743 {
    #[inline]
    pub unsafe fn call_ddfd(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_87995,
        ops_2: __Cr_integral_constant_Operand_1_3d933,
    ) -> tuple_u32_u32 {
        make_tuple_u32_u32(
            BytecodeOperandsBase_43_2_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_43_2_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_751 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_751 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_751 {
    #[inline]
    pub unsafe fn call_59d0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_25fe5,
        ops_2: __Cr_integral_constant_Operand_1_2cf43,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_20_3_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_20_3_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_751 {
    #[inline]
    pub unsafe fn call_6edf(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_25fe5,
        ops_2: __Cr_integral_constant_Operand_1_2cf43,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_20_3_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_20_3_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_759 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_759 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_759 {
    #[inline]
    pub unsafe fn call_4096(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_f111e,
        ops_2: __Cr_integral_constant_Operand_1_ec36b,
    ) -> tuple_u32_u32 {
        make_tuple_u32_u32(
            BytecodeOperandsBase_44_2_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_44_2_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_759 {
    #[inline]
    pub unsafe fn call_eb79(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_f111e,
        ops_2: __Cr_integral_constant_Operand_1_ec36b,
    ) -> tuple_u32_u32 {
        make_tuple_u32_u32(
            BytecodeOperandsBase_44_2_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_44_2_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_767 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_767 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_767 {
    #[inline]
    pub unsafe fn call_6854(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_419ab,
        ops_2: __Cr_integral_constant_Operand_1_4050f,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_21_3_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_21_3_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_767 {
    #[inline]
    pub unsafe fn call_921d(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_419ab,
        ops_2: __Cr_integral_constant_Operand_1_4050f,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_21_3_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_21_3_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_775 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_775 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_775 {
    #[inline]
    pub unsafe fn call_a52c(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e618b,
        ops_2: __Cr_integral_constant_Operand_1_f44d1,
        ops_3: __Cr_integral_constant_Operand_2_3c1fb,
    ) -> tuple_u32_u32_u32 {
        make_tuple_u32_u32_u32(
            BytecodeOperandsBase_45_2_2_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_45_2_2_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_45_2_2_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_775 {
    #[inline]
    pub unsafe fn call_fcdd(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e618b,
        ops_2: __Cr_integral_constant_Operand_1_f44d1,
        ops_3: __Cr_integral_constant_Operand_2_3c1fb,
    ) -> tuple_u32_u32_u32 {
        make_tuple_u32_u32_u32(
            BytecodeOperandsBase_45_2_2_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_45_2_2_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_45_2_2_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_783 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_783 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_783 {
    #[inline]
    pub unsafe fn call_51aa(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_62aba,
        ops_2: __Cr_integral_constant_Operand_1_75611,
        ops_3: __Cr_integral_constant_Operand_2_0dd4e,
    ) -> tuple_u16_u32_u32 {
        make_tuple_u16_u32_u32(
            BytecodeOperandsBase_22_3_2_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_22_3_2_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_22_3_2_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_783 {
    #[inline]
    pub unsafe fn call_1f10(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_62aba,
        ops_2: __Cr_integral_constant_Operand_1_75611,
        ops_3: __Cr_integral_constant_Operand_2_0dd4e,
    ) -> tuple_u16_u32_u32 {
        make_tuple_u16_u32_u32(
            BytecodeOperandsBase_22_3_2_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_22_3_2_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_22_3_2_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_791 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_791 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_791 {
    #[inline]
    pub unsafe fn call_30a3(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e142f,
        ops_2: __Cr_integral_constant_Operand_1_6c66f,
        ops_3: __Cr_integral_constant_Operand_2_a857b,
    ) -> tuple_u32_u32_u32 {
        make_tuple_u32_u32_u32(
            BytecodeOperandsBase_46_2_2_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_46_2_2_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_46_2_2_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_791 {
    #[inline]
    pub unsafe fn call_0787(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e142f,
        ops_2: __Cr_integral_constant_Operand_1_6c66f,
        ops_3: __Cr_integral_constant_Operand_2_a857b,
    ) -> tuple_u32_u32_u32 {
        make_tuple_u32_u32_u32(
            BytecodeOperandsBase_46_2_2_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_46_2_2_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_46_2_2_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_799 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_799 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_799 {
    #[inline]
    pub unsafe fn call_fe1a(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e04f6,
        ops_2: __Cr_integral_constant_Operand_1_e2104,
        ops_3: __Cr_integral_constant_Operand_2_626f3,
    ) -> tuple_u16_u32_u32 {
        make_tuple_u16_u32_u32(
            BytecodeOperandsBase_23_3_2_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_23_3_2_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_23_3_2_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_799 {
    #[inline]
    pub unsafe fn call_cf9c(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e04f6,
        ops_2: __Cr_integral_constant_Operand_1_e2104,
        ops_3: __Cr_integral_constant_Operand_2_626f3,
    ) -> tuple_u16_u32_u32 {
        make_tuple_u16_u32_u32(
            BytecodeOperandsBase_23_3_2_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_23_3_2_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_23_3_2_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_807 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_807 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_807 {
    #[inline]
    pub unsafe fn call_4f45(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_5054b,
        ops_2: __Cr_integral_constant_Operand_1_78841,
        ops_3: __Cr_integral_constant_Operand_2_003ec,
        ops_4: __Cr_integral_constant_Operand_3_1877b,
    ) -> tuple_u16_u16_u16_u32 {
        make_tuple_u16_u16_u16_u32(
            BytecodeOperandsBase_24_3_3_3_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_24_3_3_3_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_24_3_3_3_4::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_24_3_3_3_4::Get_3(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_807 {
    #[inline]
    pub unsafe fn call_d8fe(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_5054b,
        ops_2: __Cr_integral_constant_Operand_1_78841,
        ops_3: __Cr_integral_constant_Operand_2_003ec,
        ops_4: __Cr_integral_constant_Operand_3_1877b,
    ) -> tuple_u16_u16_u16_u32 {
        make_tuple_u16_u16_u16_u32(
            BytecodeOperandsBase_24_3_3_3_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_24_3_3_3_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_24_3_3_3_4::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_24_3_3_3_4::Get_3(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_816 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_816 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_816 {
    #[inline]
    pub unsafe fn call_4aa7(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_073ae,
        ops_2: __Cr_integral_constant_Operand_1_1d35c,
        ops_3: __Cr_integral_constant_Operand_2_ba331,
    ) -> tuple_u16_u16_u32 {
        make_tuple_u16_u16_u32(
            BytecodeOperandsBase_25_3_3_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_25_3_3_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_25_3_3_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_816 {
    #[inline]
    pub unsafe fn call_18ac(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_073ae,
        ops_2: __Cr_integral_constant_Operand_1_1d35c,
        ops_3: __Cr_integral_constant_Operand_2_ba331,
    ) -> tuple_u16_u16_u32 {
        make_tuple_u16_u16_u32(
            BytecodeOperandsBase_25_3_3_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_25_3_3_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_25_3_3_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_824 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_824 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_824 {
    #[inline]
    pub unsafe fn call_dd1e(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3f4e1,
        ops_2: __Cr_integral_constant_Operand_1_96421,
        ops_3: __Cr_integral_constant_Operand_2_4daa1,
    ) -> tuple_u16_u16_u32 {
        make_tuple_u16_u16_u32(
            BytecodeOperandsBase_26_3_3_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_26_3_3_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_26_3_3_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_824 {
    #[inline]
    pub unsafe fn call_990e(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3f4e1,
        ops_2: __Cr_integral_constant_Operand_1_96421,
        ops_3: __Cr_integral_constant_Operand_2_4daa1,
    ) -> tuple_u16_u16_u32 {
        make_tuple_u16_u16_u32(
            BytecodeOperandsBase_26_3_3_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_26_3_3_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_26_3_3_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_832 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_832 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_832 {
    #[inline]
    pub unsafe fn call_51eb(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6adcc,
        ops_2: __Cr_integral_constant_Operand_1_f4ee0,
    ) -> tuple_u32_const_u8_ptr {
        make_tuple_u32_const_u8_ptr(
            BytecodeOperandsBase_38_4_10::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_38_4_10::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_832 {
    #[inline]
    pub unsafe fn call_bc07(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6adcc,
        ops_2: __Cr_integral_constant_Operand_1_f4ee0,
    ) -> tuple_u32_const_u8_ptr {
        make_tuple_u32_const_u8_ptr(
            BytecodeOperandsBase_38_4_10::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_38_4_10::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_840 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_840 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_840 {
    #[inline]
    pub unsafe fn call_65be(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_48856,
        ops_2: __Cr_integral_constant_Operand_1_479cc,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_27_3_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_27_3_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_840 {
    #[inline]
    pub unsafe fn call_10ce(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_48856,
        ops_2: __Cr_integral_constant_Operand_1_479cc,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_27_3_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_27_3_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_848 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_848 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_848 {
    #[inline]
    pub unsafe fn call_d20b(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_93b07,
        ops_2: __Cr_integral_constant_Operand_1_84dd7,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_28_3_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_28_3_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_848 {
    #[inline]
    pub unsafe fn call_305a(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_93b07,
        ops_2: __Cr_integral_constant_Operand_1_84dd7,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_28_3_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_28_3_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_856 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_856 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_856 {
    #[inline]
    pub unsafe fn call_7f52(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e2c40,
        ops_2: __Cr_integral_constant_Operand_1_9a2f8,
        ops_3: __Cr_integral_constant_Operand_2_b90f2,
    ) -> tuple_u16_i32_u32 {
        make_tuple_u16_i32_u32(
            BytecodeOperandsBase_29_7_1_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_29_7_1_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_29_7_1_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_856 {
    #[inline]
    pub unsafe fn call_837c(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e2c40,
        ops_2: __Cr_integral_constant_Operand_1_9a2f8,
        ops_3: __Cr_integral_constant_Operand_2_b90f2,
    ) -> tuple_u16_i32_u32 {
        make_tuple_u16_i32_u32(
            BytecodeOperandsBase_29_7_1_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_29_7_1_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_29_7_1_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_864 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_864 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_864 {
    #[inline]
    pub unsafe fn call_cad7(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_82928,
        ops_2: __Cr_integral_constant_Operand_1_c6201,
        ops_3: __Cr_integral_constant_Operand_2_3408f,
    ) -> tuple_u16_i32_u32 {
        make_tuple_u16_i32_u32(
            BytecodeOperandsBase_30_7_1_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_30_7_1_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_30_7_1_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_864 {
    #[inline]
    pub unsafe fn call_8597(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_82928,
        ops_2: __Cr_integral_constant_Operand_1_c6201,
        ops_3: __Cr_integral_constant_Operand_2_3408f,
    ) -> tuple_u16_i32_u32 {
        make_tuple_u16_i32_u32(
            BytecodeOperandsBase_30_7_1_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_30_7_1_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_30_7_1_4::Get_2(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_872 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_872 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_872 {
    #[inline]
    pub unsafe fn call_1263(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6da46,
        ops_2: __Cr_integral_constant_Operand_1_cbb11,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_31_7_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_31_7_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_872 {
    #[inline]
    pub unsafe fn call_892d(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6da46,
        ops_2: __Cr_integral_constant_Operand_1_cbb11,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_31_7_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_31_7_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_880 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_880 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_880 {
    #[inline]
    pub unsafe fn call_ab1d(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e8e77,
        ops_2: __Cr_integral_constant_Operand_1_a8ae3,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_48_7_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_48_7_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_880 {
    #[inline]
    pub unsafe fn call_79a8(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_e8e77,
        ops_2: __Cr_integral_constant_Operand_1_a8ae3,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_48_7_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_48_7_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_894 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_894 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_894 {
    #[inline]
    pub unsafe fn call_1e77(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_d4803,
        ops_2: __Cr_integral_constant_Operand_1_2595e,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_51_7_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_51_7_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_894 {
    #[inline]
    pub unsafe fn call_7e12(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_d4803,
        ops_2: __Cr_integral_constant_Operand_1_2595e,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_51_7_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_51_7_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_908 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_908 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_908 {
    #[inline]
    pub unsafe fn call_1171(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_8dd96,
        ops_2: __Cr_integral_constant_Operand_1_69609,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_50_7_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_50_7_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_908 {
    #[inline]
    pub unsafe fn call_aef3(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_8dd96,
        ops_2: __Cr_integral_constant_Operand_1_69609,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_50_7_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_50_7_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_922 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_922 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_922 {
    #[inline]
    pub unsafe fn call_50b0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_4a1bf,
        ops_2: __Cr_integral_constant_Operand_1_2831b,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_49_7_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_49_7_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_922 {
    #[inline]
    pub unsafe fn call_ea2c(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_4a1bf,
        ops_2: __Cr_integral_constant_Operand_1_2831b,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_49_7_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_49_7_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_937 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_937 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_937 {
    #[inline]
    pub unsafe fn call_a386(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_bfeeb,
        ops_2: __Cr_integral_constant_Operand_1_94f19,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_53_7_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_53_7_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_937 {
    #[inline]
    pub unsafe fn call_b021(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_bfeeb,
        ops_2: __Cr_integral_constant_Operand_1_94f19,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_53_7_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_53_7_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_952 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_952 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_952 {
    #[inline]
    pub unsafe fn call_0302(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_f49ce,
        ops_2: __Cr_integral_constant_Operand_1_418fa,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_52_7_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_52_7_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_952 {
    #[inline]
    pub unsafe fn call_0139(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_f49ce,
        ops_2: __Cr_integral_constant_Operand_1_418fa,
    ) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_52_7_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_52_7_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_967 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_967 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_967 {
    #[inline]
    pub unsafe fn call_6912(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_56ad1,
        ops_2: __Cr_integral_constant_Operand_1_77354,
    ) -> tuple_i16_u32 {
        make_tuple_i16_u32(
            BytecodeOperandsBase_32_5_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_32_5_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_967 {
    #[inline]
    pub unsafe fn call_a00a(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_56ad1,
        ops_2: __Cr_integral_constant_Operand_1_77354,
    ) -> tuple_i16_u32 {
        make_tuple_i16_u32(
            BytecodeOperandsBase_32_5_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_32_5_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_975 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_975 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_975 {
    #[inline]
    pub unsafe fn call_7b92(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3236e,
        ops_2: __Cr_integral_constant_Operand_1_034f9,
    ) -> tuple_i16_u32 {
        make_tuple_i16_u32(
            BytecodeOperandsBase_33_5_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_33_5_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_975 {
    #[inline]
    pub unsafe fn call_5689(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3236e,
        ops_2: __Cr_integral_constant_Operand_1_034f9,
    ) -> tuple_i16_u32 {
        make_tuple_i16_u32(
            BytecodeOperandsBase_33_5_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_33_5_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_983 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_983 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_983 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6db59,
    ) -> tuple_i16 {
        make_tuple_i16(BytecodeOperandsBase_35_5::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

impl RawMatch_u16_Lambda_983 {
    #[inline]
    pub unsafe fn call_integral_constant_Operand_0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_6db59,
    ) -> tuple_i16 {
        make_tuple_i16(BytecodeOperandsBase_35_5::Get_0(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_991 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_991 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_991 {
    #[inline]
    pub unsafe fn call_5bdb(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_7ad3d,
        ops_2: __Cr_integral_constant_Operand_1_d7452,
    ) -> tuple_i16_u32 {
        make_tuple_i16_u32(
            BytecodeOperandsBase_18_5_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_18_5_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_991 {
    #[inline]
    pub unsafe fn call_b488(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_7ad3d,
        ops_2: __Cr_integral_constant_Operand_1_d7452,
    ) -> tuple_i16_u32 {
        make_tuple_i16_u32(
            BytecodeOperandsBase_18_5_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_18_5_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_1000 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_1000 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_1000 {
    #[inline]
    pub unsafe fn call_ad86(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_7dfd6,
        ops_2: __Cr_integral_constant_Operand_1_48df3,
    ) -> tuple_StandardCharacterSet_u32 {
        make_tuple_StandardCharacterSet_u32(
            BytecodeOperandsBase_19_9_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_19_9_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_1000 {
    #[inline]
    pub unsafe fn call_67fa(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_7dfd6,
        ops_2: __Cr_integral_constant_Operand_1_48df3,
    ) -> tuple_StandardCharacterSet_u32 {
        make_tuple_StandardCharacterSet_u32(
            BytecodeOperandsBase_19_9_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_19_9_4::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_1010 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_1010 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_1010 {
    #[inline]
    pub unsafe fn call_f8a6(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_2b53e,
        ops_2: __Cr_integral_constant_Operand_1_60e12,
        ops_3: __Cr_integral_constant_Operand_2_414b4,
        ops_4: __Cr_integral_constant_Operand_3_5046a,
        ops_5: __Cr_integral_constant_Operand_4_4e736,
        ops_6: __Cr_integral_constant_Operand_5_c4008,
    ) -> tuple_i16_i16_u16_i32_u32_u32 {
        make_tuple_i16_i16_u16_i32_u32_u32(
            BytecodeOperandsBase_56_5_5_3_6_4_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_56_5_5_3_6_4_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_56_5_5_3_6_4_4::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_56_5_5_3_6_4_4::Get_3(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_56_5_5_3_6_4_4::Get_4(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_56_5_5_3_6_4_4::Get_5(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_1010 {
    #[inline]
    pub unsafe fn call_a71b(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_2b53e,
        ops_2: __Cr_integral_constant_Operand_1_60e12,
        ops_3: __Cr_integral_constant_Operand_2_414b4,
        ops_4: __Cr_integral_constant_Operand_3_5046a,
        ops_5: __Cr_integral_constant_Operand_4_4e736,
        ops_6: __Cr_integral_constant_Operand_5_c4008,
    ) -> tuple_i16_i16_u16_i32_u32_u32 {
        make_tuple_i16_i16_u16_i32_u32_u32(
            BytecodeOperandsBase_56_5_5_3_6_4_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_56_5_5_3_6_4_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_56_5_5_3_6_4_4::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_56_5_5_3_6_4_4::Get_3(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_56_5_5_3_6_4_4::Get_4(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_56_5_5_3_6_4_4::Get_5(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_1023 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_1023 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_1023 {
    #[inline]
    pub unsafe fn call_22c6(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_82ada,
        ops_2: __Cr_integral_constant_Operand_1_35e36,
        ops_3: __Cr_integral_constant_Operand_2_faca5,
        ops_4: __Cr_integral_constant_Operand_3_f2816,
        ops_5: __Cr_integral_constant_Operand_4_f6283,
        ops_6: __Cr_integral_constant_Operand_5_35f80,
        ops_7: __Cr_integral_constant_Operand_6_90c0a,
    ) -> tuple_i16_i16_u16_u32_i32_u32_u32 {
        make_tuple_i16_i16_u16_u32_i32_u32_u32(
            BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_3(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_4(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_5(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_6(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_1023 {
    #[inline]
    pub unsafe fn call_d0c0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_82ada,
        ops_2: __Cr_integral_constant_Operand_1_35e36,
        ops_3: __Cr_integral_constant_Operand_2_faca5,
        ops_4: __Cr_integral_constant_Operand_3_f2816,
        ops_5: __Cr_integral_constant_Operand_4_f6283,
        ops_6: __Cr_integral_constant_Operand_5_35f80,
        ops_7: __Cr_integral_constant_Operand_6_90c0a,
    ) -> tuple_i16_i16_u16_u32_i32_u32_u32 {
        make_tuple_i16_i16_u16_u32_i32_u32_u32(
            BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_3(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_4(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_5(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_55_5_5_3_2_6_4_4::Get_6(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_1036 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_1036 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_1036 {
    #[inline]
    pub unsafe fn call_36e2(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3edd5,
        ops_2: __Cr_integral_constant_Operand_1_4f3ee,
        ops_3: __Cr_integral_constant_Operand_2_a88ca,
        ops_4: __Cr_integral_constant_Operand_3_b9fde,
        ops_5: __Cr_integral_constant_Operand_4_87536,
        ops_6: __Cr_integral_constant_Operand_5_7f29e,
    ) -> tuple_i16_i16_const_u8_ptr_i32_u32_u32 {
        make_tuple_i16_i16_const_u8_ptr_i32_u32_u32(
            BytecodeOperandsBase_54_5_5_10_6_4_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_54_5_5_10_6_4_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_54_5_5_10_6_4_4::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_54_5_5_10_6_4_4::Get_3(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_54_5_5_10_6_4_4::Get_4(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_54_5_5_10_6_4_4::Get_5(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_1036 {
    #[inline]
    pub unsafe fn call_b19c(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3edd5,
        ops_2: __Cr_integral_constant_Operand_1_4f3ee,
        ops_3: __Cr_integral_constant_Operand_2_a88ca,
        ops_4: __Cr_integral_constant_Operand_3_b9fde,
        ops_5: __Cr_integral_constant_Operand_4_87536,
        ops_6: __Cr_integral_constant_Operand_5_7f29e,
    ) -> tuple_i16_i16_const_u8_ptr_i32_u32_u32 {
        make_tuple_i16_i16_const_u8_ptr_i32_u32_u32(
            BytecodeOperandsBase_54_5_5_10_6_4_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_54_5_5_10_6_4_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_54_5_5_10_6_4_4::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_54_5_5_10_6_4_4::Get_3(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_54_5_5_10_6_4_4::Get_4(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_54_5_5_10_6_4_4::Get_5(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_1049 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_1049 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_1049 {
    #[inline]
    pub unsafe fn call_a1b7(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_2cdf1,
        ops_2: __Cr_integral_constant_Operand_1_bc771,
        ops_3: __Cr_integral_constant_Operand_2_f5827,
        ops_4: __Cr_integral_constant_Operand_3_91644,
        ops_5: __Cr_integral_constant_Operand_4_f0553,
        ops_6: __Cr_integral_constant_Operand_5_45252,
        ops_7: __Cr_integral_constant_Operand_6_3e766,
    ) -> tuple_i16_i16_u16_3bcd {
        make_tuple_i16_i16_u16_378e(
            BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_3(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_4(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_5(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_6(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_1049 {
    #[inline]
    pub unsafe fn call_65b5(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_2cdf1,
        ops_2: __Cr_integral_constant_Operand_1_bc771,
        ops_3: __Cr_integral_constant_Operand_2_f5827,
        ops_4: __Cr_integral_constant_Operand_3_91644,
        ops_5: __Cr_integral_constant_Operand_4_f0553,
        ops_6: __Cr_integral_constant_Operand_5_45252,
        ops_7: __Cr_integral_constant_Operand_6_3e766,
    ) -> tuple_i16_i16_u16_3bcd {
        make_tuple_i16_i16_u16_378e(
            BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_3(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_4(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_5(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_58_5_5_3_10_6_4_4::Get_6(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_1066 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_1066 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_1066 {
    #[inline]
    pub unsafe fn call_0cd0(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3b4b2,
        ops_2: __Cr_integral_constant_Operand_1_b82ee,
        ops_3: __Cr_integral_constant_Operand_2_77ae8,
        ops_4: __Cr_integral_constant_Operand_3_975d4,
        ops_5: __Cr_integral_constant_Operand_4_27986,
        ops_6: __Cr_integral_constant_Operand_5_aad88,
        ops_7: __Cr_integral_constant_Operand_6_e2148,
    ) -> tuple_i16_i16_u16_u16_i32_u32_u32 {
        make_tuple_i16_i16_u16_u16_i32_u32_u32(
            BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_3(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_4(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_5(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_6(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_1066 {
    #[inline]
    pub unsafe fn call_37c6(
        this: *const Self,
        ops: __Cr_integral_constant_Operand_0_3b4b2,
        ops_2: __Cr_integral_constant_Operand_1_b82ee,
        ops_3: __Cr_integral_constant_Operand_2_77ae8,
        ops_4: __Cr_integral_constant_Operand_3_975d4,
        ops_5: __Cr_integral_constant_Operand_4_27986,
        ops_6: __Cr_integral_constant_Operand_5_aad88,
        ops_7: __Cr_integral_constant_Operand_6_e2148,
    ) -> tuple_i16_i16_u16_u16_i32_u32_u32 {
        make_tuple_i16_i16_u16_u16_i32_u32_u32(
            BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_3(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_4(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_5(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_57_5_5_3_3_6_4_4::Get_6(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_1086 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_1086 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_1086 {
    #[inline]
    pub unsafe fn call_d925(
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
    ) -> tuple_i16_i16_u32_u32_5949 {
        make_tuple_i16_i16_u32_u32_000e(
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_3(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_4(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_5(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_6(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_7(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_8(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_9(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_10(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_11(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_1086 {
    #[inline]
    pub unsafe fn call_cdf7(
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
    ) -> tuple_i16_i16_u32_u32_5949 {
        make_tuple_i16_i16_u32_u32_000e(
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_3(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_4(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_5(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_6(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_7(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_8(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_9(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_10(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_11(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u16_Lambda_1111 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_u8_Lambda_1111 {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RawMatch_u8_Lambda_1111 {
    #[inline]
    pub unsafe fn call_73b0(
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
    ) -> tuple_i16_i16_3642 {
        make_tuple_i16_i16_d476(
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_3(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_4(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_5(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_6(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_7(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_8(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_9(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_10(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_11(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_12(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_13(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_14(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_15(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_16(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_17(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_18(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_19(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl RawMatch_u16_Lambda_1111 {
    #[inline]
    pub unsafe fn call_2501(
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
    ) -> tuple_i16_i16_3642 {
        make_tuple_i16_i16_d476(
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_0(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_1(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_3(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_4(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_5(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_6(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_7(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_8(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_9(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_10(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_11(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_12(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_13(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_14(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_15(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_16(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_17(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_18(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_19(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl IrregexpInterpreter {
    // static
    pub unsafe fn Match(
        isolate: *mut Isolate,
        regexp_data: Tagged_IrRegExpData,
        mut subject_string: Tagged_String_,
        output_registers: *mut i32,
        output_register_count: i32,
        mut start_position: i32,
        call_origin: RegExp_CallOrigin,
    ) -> i32 {
        if (*v8_flags.p()).regexp_tier_up.to_bool() {
            IrRegExpData::TierUpTick(regexp_data.op_arrow());
        }
        let is_any_unicode =
            IsEitherUnicode(JSRegExp::AsRegExpFlags(RegExpData::flags(regexp_data.op_arrow() as *const RegExpData)));
        let is_one_byte = String_::IsOneByteRepresentationUnderneath(subject_string);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            IrRegExpData::has_bytecode(regexp_data.op_arrow(), is_one_byte),
            V8_Fatal,
            c"regexp_data->has_bytecode(is_one_byte)"
        );
        let mut code_array = IrRegExpData::bytecode(regexp_data.op_arrow(), is_one_byte);
        let total_register_count = IrRegExpData::max_register_count(regexp_data.op_arrow());
        // MatchInternal only supports returning a single match per call. In global
        // mode, i.e. when output_registers has space for more than one match, we
        // need to keep running until all matches are filled in.
        let registers_per_match =
            JSRegExp::RegistersForCaptureCount(IrRegExpData::capture_count(regexp_data.op_arrow()));
        let number_of_matches_in_output_registers: i32 = rt::div(output_register_count, registers_per_match);
        let backtrack_limit = IrRegExpData::backtrack_limit(regexp_data.op_arrow());
        let mut num_matches: i32 = 0;
        let mut current_output_registers = output_registers;
        for _ in 0..number_of_matches_in_output_registers {
            let current_result = Self::MatchInternal(
                isolate,
                &raw mut code_array,
                &raw mut subject_string,
                current_output_registers,
                registers_per_match,
                total_register_count,
                start_position,
                call_origin,
                backtrack_limit as u32,
            );
            if current_result != Self::SUCCESS {
                if current_result == Self::FAILURE {
                    break;
                } else {
                    return current_result;
                }
            }
            num_matches = num_matches.wrapping_add(1);
            let mut next_start_position = *current_output_registers.add(1);
            if next_start_position == *current_output_registers.add(0) {
                // Zero-length matches.
                // TODO(jgruber): Use AdvanceStringIndex based on flat contents instead.
                next_start_position =
                    Utils::AdvanceStringIndex(subject_string, next_start_position as usize, is_any_unicode) as i32;
                if next_start_position > String_::length(subject_string.op_arrow()) as i32 {
                    break;
                }
            }
            start_position = next_start_position;
            current_output_registers = current_output_registers.offset(registers_per_match as isize);
        }
        num_matches
    }

    pub unsafe fn MatchInternal(
        isolate: *mut Isolate,
        code_array: *mut Tagged_TrustedByteArray,
        subject_string: *mut Tagged_String_,
        output_registers: *mut i32,
        output_register_count: i32,
        total_register_count: i32,
        start_position: i32,
        call_origin: RegExp_CallOrigin,
        backtrack_limit: u32,
    ) -> IrregexpInterpreter_Result_ {
        // Note: Heap allocation *is* allowed in two situations if calling from
        // Runtime:
        // 1. When creating & throwing a stack overflow exception. The interpreter
        //    aborts afterwards, and thus possible-moved objects are never used.
        // 2. When handling interrupts. We manually relocate unhandlified references
        //    after interrupts have run.
        let no_gc = DisallowGarbageCollection::new();
        let mut previous_char = b'\n' as u16;
        let mut subject_content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut subject_content, (*subject_string).op_arrow(), &raw const no_gc);
        // Because interrupts can result in GC and string content relocation, the
        // checksum verification in FlatContent may fail even though this code is
        // safe. See (2) above.
        if String__FlatContent::IsOneByte(&raw const subject_content) {
            let subject_vector = String__FlatContent::ToOneByteVector(&raw const subject_content);
            if start_position != 0 {
                previous_char = *subject_vector.op_index(start_position.wrapping_sub(1) as usize) as u16;
            }
            RawMatch_u8(
                isolate,
                code_array,
                subject_string,
                subject_vector,
                output_registers,
                output_register_count,
                total_register_count,
                start_position,
                previous_char as u32,
                call_origin,
                backtrack_limit,
            )
        } else {
            let subject_vector = String__FlatContent::ToUC16Vector(&raw const subject_content);
            if start_position != 0 {
                previous_char = *subject_vector.op_index(start_position.wrapping_sub(1) as usize);
            }
            RawMatch_u16(
                isolate,
                code_array,
                subject_string,
                subject_vector,
                output_registers,
                output_register_count,
                total_register_count,
                start_position,
                previous_char as u32,
                call_origin,
                backtrack_limit,
            )
        }
    }

    pub unsafe fn MatchForCallFromJs(
        subject: usize,
        start_position: i32,
        p3: usize,
        p4: usize,
        output_registers: *mut i32,
        output_register_count: i32,
        call_origin: RegExp_CallOrigin,
        isolate: *mut Isolate,
        regexp_data: usize,
    ) -> i32 {
        // TODO(422992937): investigate running the interpreter in sandboxed mode.
        let unsandboxed = ExitSandboxScope::new();
        let mut no_js = rt::room!(DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
        let _no_js = rt::guard(&raw mut no_js);
        let subject_string =
            Cast_String__Object_Tagged(Tagged_Object::new_usize(subject), SourceLocation::CurrentIfDebug());
        let regexp_data_obj = SbxCast_IrRegExpData_298e(
            TrustedCast_TrustedObject_Object_Tagged(
                Tagged_Object::new_usize(regexp_data),
                SourceLocation::CurrentIfDebug(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if IrRegExpData::MarkedForTierUp(regexp_data_obj.op_arrow()) {
            // Returning RETRY will re-enter through runtime, where actual recompilation
            // for tier-up takes place.
            return Self::RETRY;
        }
        Self::Match(
            isolate,
            regexp_data_obj,
            subject_string,
            output_registers,
            output_register_count,
            start_position,
            call_origin,
        )
    }

    pub unsafe fn MatchForCallFromRuntime(
        isolate: *mut Isolate,
        regexp_data: DirectHandle_IrRegExpData,
        subject_string: DirectHandle_String_,
        output_registers: *mut i32,
        output_register_count: i32,
        start_position: i32,
    ) -> i32 {
        Self::Match(
            isolate,
            regexp_data.op_deref(),
            subject_string.op_deref(),
            output_registers,
            output_register_count,
            start_position,
            RegExp::kFromRuntime,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrregexpInterpreter {
    pub _empty: u8,
}

pub type IrregexpInterpreter_Result_ = i32;
impl IrregexpInterpreter {
    pub const FAILURE: IrregexpInterpreter_Result_ = RegExp::kInternalRegExpFailure;
    pub const SUCCESS: IrregexpInterpreter_Result_ = RegExp::kInternalRegExpSuccess;
    pub const EXCEPTION: IrregexpInterpreter_Result_ = RegExp::kInternalRegExpException;
    pub const RETRY: IrregexpInterpreter_Result_ = RegExp::kInternalRegExpRetry;
    pub const FALLBACK_TO_EXPERIMENTAL: IrregexpInterpreter_Result_ = RegExp::kInternalRegExpFallbackToExperimental;
}
