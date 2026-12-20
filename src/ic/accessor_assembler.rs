// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/accessor-assembler.cc, src/ic/accessor-assembler.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::{Internals, SmiValuesAre31Bits, kHeapObjectTag, kSmiShiftSize, kSmiTagMask, kSmiTagSize};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::{nullopt, nullopt_t};
use crate::lib::source_location::source_location;
use crate::src::ast::ast::ObjectLiteral;
use crate::src::base::bit_field::{
    BitField_PropertyKind_0_1, BitField_bool_0_1, BitField_bool_17_1, BitField_bool_18_1, BitField_bool_20_1,
    BitField_bool_30_1, BitField_bool_4_1, BitField_bool_5_1, BitField_i32_0_10, BitField_i32_10_20,
    BitField_u16_19_11, BitField_u32_6_11, BitField_u32_7_23, base_BitField_Kind_0_4_7db43,
};
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::copies::lib::__functional::function::{
    __Cr_function_fn_049ba, __Cr_function_fn_07a3a, __Cr_function_fn_301a1, __Cr_function_fn_3cf56,
    __Cr_function_fn_73995, __Cr_function_fn_963e8, __Cr_function_fn_98549, __Cr_function_fn_baa93,
};
use crate::src::builtins::copies::lib::__optional::comparison::{op_eq_TNode_Smi, op_ne_TNode_JSAny_TNode_JSAny_0};
use crate::src::builtins::copies::lib::__optional::optional::{
    optional_TNode_FixedArray, optional_TNode_Float64T, optional_TNode_HeapObject, optional_TNode_Int32T,
    optional_TNode_IntPtrT, optional_TNode_JSAny, optional_TNode_JSReceiver, optional_TNode_Map, optional_TNode_Smi,
    optional_TNode_Uint32T,
};
use crate::src::builtins::copies::lib::__utility::pair::{
    make_pair_MachineType_TNode_Map_ref, make_pair_MachineType_TNode_Object,
};
use crate::src::builtins::copies::lib::initializer_list::initializer_list_CodeAssemblerVariable_ptr;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_0030a, __Cr_source_location___impl_value_0040c,
    __Cr_source_location___impl_value_006ce, __Cr_source_location___impl_value_00753,
    __Cr_source_location___impl_value_00d4c, __Cr_source_location___impl_value_01562,
    __Cr_source_location___impl_value_03238, __Cr_source_location___impl_value_03f24,
    __Cr_source_location___impl_value_04198, __Cr_source_location___impl_value_042f4,
    __Cr_source_location___impl_value_0461c, __Cr_source_location___impl_value_04888,
    __Cr_source_location___impl_value_04c17, __Cr_source_location___impl_value_04f7a,
    __Cr_source_location___impl_value_055b5, __Cr_source_location___impl_value_07898,
    __Cr_source_location___impl_value_07a0d, __Cr_source_location___impl_value_0959d,
    __Cr_source_location___impl_value_0a654, __Cr_source_location___impl_value_0a6e3,
    __Cr_source_location___impl_value_0c92a, __Cr_source_location___impl_value_0d55f,
    __Cr_source_location___impl_value_0d650, __Cr_source_location___impl_value_0d6e1,
    __Cr_source_location___impl_value_0e5f1, __Cr_source_location___impl_value_0f329,
    __Cr_source_location___impl_value_10b7a, __Cr_source_location___impl_value_10e8f,
    __Cr_source_location___impl_value_12e5b, __Cr_source_location___impl_value_13aad,
    __Cr_source_location___impl_value_13bf4, __Cr_source_location___impl_value_13bfb,
    __Cr_source_location___impl_value_13ca3, __Cr_source_location___impl_value_14042,
    __Cr_source_location___impl_value_144ac, __Cr_source_location___impl_value_14dda,
    __Cr_source_location___impl_value_1514d, __Cr_source_location___impl_value_1646d,
    __Cr_source_location___impl_value_1660c, __Cr_source_location___impl_value_16922,
    __Cr_source_location___impl_value_176f1, __Cr_source_location___impl_value_17dfb,
    __Cr_source_location___impl_value_1a4e7, __Cr_source_location___impl_value_1aa4a,
    __Cr_source_location___impl_value_1aa4f, __Cr_source_location___impl_value_1aa84,
    __Cr_source_location___impl_value_1ab90, __Cr_source_location___impl_value_1bbf4,
    __Cr_source_location___impl_value_1bf8b, __Cr_source_location___impl_value_1c152,
    __Cr_source_location___impl_value_1d5cf, __Cr_source_location___impl_value_1d8f9,
    __Cr_source_location___impl_value_1e439, __Cr_source_location___impl_value_1f6ab,
    __Cr_source_location___impl_value_1fb4c, __Cr_source_location___impl_value_1fd6b,
    __Cr_source_location___impl_value_20076, __Cr_source_location___impl_value_2010f,
    __Cr_source_location___impl_value_20a5f, __Cr_source_location___impl_value_20acb,
    __Cr_source_location___impl_value_21646, __Cr_source_location___impl_value_2208f,
    __Cr_source_location___impl_value_22175, __Cr_source_location___impl_value_22440,
    __Cr_source_location___impl_value_230e1, __Cr_source_location___impl_value_24812,
    __Cr_source_location___impl_value_24fa4, __Cr_source_location___impl_value_2572e,
    __Cr_source_location___impl_value_259b3, __Cr_source_location___impl_value_26740,
    __Cr_source_location___impl_value_27266, __Cr_source_location___impl_value_273b5,
    __Cr_source_location___impl_value_27f7e, __Cr_source_location___impl_value_285ab,
    __Cr_source_location___impl_value_28b70, __Cr_source_location___impl_value_29218,
    __Cr_source_location___impl_value_29cce, __Cr_source_location___impl_value_29ec6,
    __Cr_source_location___impl_value_2a405, __Cr_source_location___impl_value_2a75b,
    __Cr_source_location___impl_value_2ba8e, __Cr_source_location___impl_value_2cb49,
    __Cr_source_location___impl_value_2e6f4, __Cr_source_location___impl_value_2e8c8,
    __Cr_source_location___impl_value_2f60a, __Cr_source_location___impl_value_2fe8c,
    __Cr_source_location___impl_value_300d8, __Cr_source_location___impl_value_30293,
    __Cr_source_location___impl_value_303b9, __Cr_source_location___impl_value_30a35,
    __Cr_source_location___impl_value_30d6e, __Cr_source_location___impl_value_321b8,
    __Cr_source_location___impl_value_32639, __Cr_source_location___impl_value_32b2f,
    __Cr_source_location___impl_value_32fe7, __Cr_source_location___impl_value_332b1,
    __Cr_source_location___impl_value_33608, __Cr_source_location___impl_value_339df,
    __Cr_source_location___impl_value_34592, __Cr_source_location___impl_value_359ef,
    __Cr_source_location___impl_value_35dc5, __Cr_source_location___impl_value_37c3b,
    __Cr_source_location___impl_value_381de, __Cr_source_location___impl_value_398b8,
    __Cr_source_location___impl_value_3a7c1, __Cr_source_location___impl_value_3b4bd,
    __Cr_source_location___impl_value_3b5f6, __Cr_source_location___impl_value_3cdeb,
    __Cr_source_location___impl_value_3d064, __Cr_source_location___impl_value_3d28b,
    __Cr_source_location___impl_value_3d357, __Cr_source_location___impl_value_3dccc,
    __Cr_source_location___impl_value_3dd98, __Cr_source_location___impl_value_3def9,
    __Cr_source_location___impl_value_3e380, __Cr_source_location___impl_value_3e98b,
    __Cr_source_location___impl_value_3eac3, __Cr_source_location___impl_value_40749,
    __Cr_source_location___impl_value_408ca, __Cr_source_location___impl_value_40f3c,
    __Cr_source_location___impl_value_41229, __Cr_source_location___impl_value_419a0,
    __Cr_source_location___impl_value_41bee, __Cr_source_location___impl_value_42377,
    __Cr_source_location___impl_value_42403, __Cr_source_location___impl_value_42b40,
    __Cr_source_location___impl_value_438d2, __Cr_source_location___impl_value_446dd,
    __Cr_source_location___impl_value_44dc1, __Cr_source_location___impl_value_4529f,
    __Cr_source_location___impl_value_45873, __Cr_source_location___impl_value_4605e,
    __Cr_source_location___impl_value_46663, __Cr_source_location___impl_value_47350,
    __Cr_source_location___impl_value_47412, __Cr_source_location___impl_value_489c8,
    __Cr_source_location___impl_value_489ea, __Cr_source_location___impl_value_48ca7,
    __Cr_source_location___impl_value_49c16, __Cr_source_location___impl_value_4aee3,
    __Cr_source_location___impl_value_4bd86, __Cr_source_location___impl_value_4d1c6,
    __Cr_source_location___impl_value_4e514, __Cr_source_location___impl_value_4ea86,
    __Cr_source_location___impl_value_4efa8, __Cr_source_location___impl_value_4f897,
    __Cr_source_location___impl_value_50368, __Cr_source_location___impl_value_50782,
    __Cr_source_location___impl_value_5119c, __Cr_source_location___impl_value_51353,
    __Cr_source_location___impl_value_522a1, __Cr_source_location___impl_value_525d6,
    __Cr_source_location___impl_value_52a29, __Cr_source_location___impl_value_54d60,
    __Cr_source_location___impl_value_55055, __Cr_source_location___impl_value_5648b,
    __Cr_source_location___impl_value_58383, __Cr_source_location___impl_value_58e65,
    __Cr_source_location___impl_value_594d0, __Cr_source_location___impl_value_59ba7,
    __Cr_source_location___impl_value_5a1be, __Cr_source_location___impl_value_5b481,
    __Cr_source_location___impl_value_5c681, __Cr_source_location___impl_value_5d2d9,
    __Cr_source_location___impl_value_5d4a3, __Cr_source_location___impl_value_5da46,
    __Cr_source_location___impl_value_5e12c, __Cr_source_location___impl_value_5e501,
    __Cr_source_location___impl_value_5e9c7, __Cr_source_location___impl_value_5f6f8,
    __Cr_source_location___impl_value_60ab5, __Cr_source_location___impl_value_61052,
    __Cr_source_location___impl_value_61272, __Cr_source_location___impl_value_628fb,
    __Cr_source_location___impl_value_62da7, __Cr_source_location___impl_value_62dc4,
    __Cr_source_location___impl_value_6367b, __Cr_source_location___impl_value_63cfb,
    __Cr_source_location___impl_value_646b0, __Cr_source_location___impl_value_65286,
    __Cr_source_location___impl_value_654c1, __Cr_source_location___impl_value_6559f,
    __Cr_source_location___impl_value_67239, __Cr_source_location___impl_value_67502,
    __Cr_source_location___impl_value_67add, __Cr_source_location___impl_value_68c02,
    __Cr_source_location___impl_value_690b6, __Cr_source_location___impl_value_6a6f5,
    __Cr_source_location___impl_value_6ac25, __Cr_source_location___impl_value_6b3d3,
    __Cr_source_location___impl_value_6c2c3, __Cr_source_location___impl_value_6dc6a,
    __Cr_source_location___impl_value_6ea88, __Cr_source_location___impl_value_6f157,
    __Cr_source_location___impl_value_6f866, __Cr_source_location___impl_value_705c4,
    __Cr_source_location___impl_value_70a31, __Cr_source_location___impl_value_70bd5,
    __Cr_source_location___impl_value_70c60, __Cr_source_location___impl_value_7192f,
    __Cr_source_location___impl_value_71a5e, __Cr_source_location___impl_value_71d8d,
    __Cr_source_location___impl_value_72437, __Cr_source_location___impl_value_72910,
    __Cr_source_location___impl_value_732fb, __Cr_source_location___impl_value_736ee,
    __Cr_source_location___impl_value_74a6d, __Cr_source_location___impl_value_75444,
    __Cr_source_location___impl_value_76253, __Cr_source_location___impl_value_76275,
    __Cr_source_location___impl_value_767df, __Cr_source_location___impl_value_779d5,
    __Cr_source_location___impl_value_77fd8, __Cr_source_location___impl_value_7825a,
    __Cr_source_location___impl_value_78a5b, __Cr_source_location___impl_value_7993d,
    __Cr_source_location___impl_value_79f5b, __Cr_source_location___impl_value_7aab9,
    __Cr_source_location___impl_value_7b7ce, __Cr_source_location___impl_value_7c095,
    __Cr_source_location___impl_value_7c3e3, __Cr_source_location___impl_value_7c401,
    __Cr_source_location___impl_value_7d433, __Cr_source_location___impl_value_7d9a9,
    __Cr_source_location___impl_value_7dc0d, __Cr_source_location___impl_value_7e5ae,
    __Cr_source_location___impl_value_80010, __Cr_source_location___impl_value_80716,
    __Cr_source_location___impl_value_809b4, __Cr_source_location___impl_value_80b04,
    __Cr_source_location___impl_value_811a3, __Cr_source_location___impl_value_8120e,
    __Cr_source_location___impl_value_8328c, __Cr_source_location___impl_value_8450c,
    __Cr_source_location___impl_value_84f2d, __Cr_source_location___impl_value_8637c,
    __Cr_source_location___impl_value_86630, __Cr_source_location___impl_value_87148,
    __Cr_source_location___impl_value_8751e, __Cr_source_location___impl_value_89f07,
    __Cr_source_location___impl_value_8a70b, __Cr_source_location___impl_value_8b832,
    __Cr_source_location___impl_value_8da46, __Cr_source_location___impl_value_8f7a5,
    __Cr_source_location___impl_value_8fb68, __Cr_source_location___impl_value_903c2,
    __Cr_source_location___impl_value_921c4, __Cr_source_location___impl_value_938a4,
    __Cr_source_location___impl_value_944a9, __Cr_source_location___impl_value_9490e,
    __Cr_source_location___impl_value_94e74, __Cr_source_location___impl_value_9576f,
    __Cr_source_location___impl_value_95fa4, __Cr_source_location___impl_value_960b0,
    __Cr_source_location___impl_value_964d2, __Cr_source_location___impl_value_966b5,
    __Cr_source_location___impl_value_96e43, __Cr_source_location___impl_value_98984,
    __Cr_source_location___impl_value_998a4, __Cr_source_location___impl_value_9a1f3,
    __Cr_source_location___impl_value_9ab4e, __Cr_source_location___impl_value_9b251,
    __Cr_source_location___impl_value_9b9e7, __Cr_source_location___impl_value_9ce30,
    __Cr_source_location___impl_value_9d9b1, __Cr_source_location___impl_value_9e61c,
    __Cr_source_location___impl_value_9e9ae, __Cr_source_location___impl_value_9efd8,
    __Cr_source_location___impl_value_9f4b9, __Cr_source_location___impl_value_9fe60,
    __Cr_source_location___impl_value_a0aa7, __Cr_source_location___impl_value_a1061,
    __Cr_source_location___impl_value_a10bd, __Cr_source_location___impl_value_a16bb,
    __Cr_source_location___impl_value_a2371, __Cr_source_location___impl_value_a4689,
    __Cr_source_location___impl_value_a71e3, __Cr_source_location___impl_value_a787b,
    __Cr_source_location___impl_value_a8003, __Cr_source_location___impl_value_a8e24,
    __Cr_source_location___impl_value_a90ed, __Cr_source_location___impl_value_a93d2,
    __Cr_source_location___impl_value_a9e34, __Cr_source_location___impl_value_aa0e1,
    __Cr_source_location___impl_value_aa5c7, __Cr_source_location___impl_value_aaadc,
    __Cr_source_location___impl_value_abb41, __Cr_source_location___impl_value_aef4b,
    __Cr_source_location___impl_value_af1b7, __Cr_source_location___impl_value_af6b0,
    __Cr_source_location___impl_value_b01d2, __Cr_source_location___impl_value_b0aaa,
    __Cr_source_location___impl_value_b0f5a, __Cr_source_location___impl_value_b16da,
    __Cr_source_location___impl_value_b1ab5, __Cr_source_location___impl_value_b1c50,
    __Cr_source_location___impl_value_b1eb3, __Cr_source_location___impl_value_b2c1f,
    __Cr_source_location___impl_value_b3e99, __Cr_source_location___impl_value_b5202,
    __Cr_source_location___impl_value_b5279, __Cr_source_location___impl_value_b52fa,
    __Cr_source_location___impl_value_b62e9, __Cr_source_location___impl_value_b63cd,
    __Cr_source_location___impl_value_b66df, __Cr_source_location___impl_value_b6dfb,
    __Cr_source_location___impl_value_b6f34, __Cr_source_location___impl_value_b73e5,
    __Cr_source_location___impl_value_b771c, __Cr_source_location___impl_value_b913d,
    __Cr_source_location___impl_value_b9149, __Cr_source_location___impl_value_b92d7,
    __Cr_source_location___impl_value_b97b0, __Cr_source_location___impl_value_b9992,
    __Cr_source_location___impl_value_b9d58, __Cr_source_location___impl_value_ba8ea,
    __Cr_source_location___impl_value_ba94b, __Cr_source_location___impl_value_bb91a,
    __Cr_source_location___impl_value_bd925, __Cr_source_location___impl_value_bf594,
    __Cr_source_location___impl_value_bfcd5, __Cr_source_location___impl_value_c1afd,
    __Cr_source_location___impl_value_c1d53, __Cr_source_location___impl_value_c210b,
    __Cr_source_location___impl_value_c2a7b, __Cr_source_location___impl_value_c2ed1,
    __Cr_source_location___impl_value_c3d11, __Cr_source_location___impl_value_c5453,
    __Cr_source_location___impl_value_c5466, __Cr_source_location___impl_value_c5bdc,
    __Cr_source_location___impl_value_c5c3a, __Cr_source_location___impl_value_c6292,
    __Cr_source_location___impl_value_c63ec, __Cr_source_location___impl_value_c6784,
    __Cr_source_location___impl_value_c680c, __Cr_source_location___impl_value_c6906,
    __Cr_source_location___impl_value_c6f3f, __Cr_source_location___impl_value_c78fa,
    __Cr_source_location___impl_value_c7de1, __Cr_source_location___impl_value_c80a7,
    __Cr_source_location___impl_value_c8845, __Cr_source_location___impl_value_c88e3,
    __Cr_source_location___impl_value_c9722, __Cr_source_location___impl_value_ca047,
    __Cr_source_location___impl_value_ca0f0, __Cr_source_location___impl_value_ca434,
    __Cr_source_location___impl_value_cadf6, __Cr_source_location___impl_value_cb63f,
    __Cr_source_location___impl_value_cbcea, __Cr_source_location___impl_value_cbf75,
    __Cr_source_location___impl_value_cc200, __Cr_source_location___impl_value_cc43a,
    __Cr_source_location___impl_value_cc7c6, __Cr_source_location___impl_value_cc9ed,
    __Cr_source_location___impl_value_ccdc1, __Cr_source_location___impl_value_cd1dc,
    __Cr_source_location___impl_value_cd795, __Cr_source_location___impl_value_cd96b,
    __Cr_source_location___impl_value_cdd98, __Cr_source_location___impl_value_cdfb8,
    __Cr_source_location___impl_value_ce421, __Cr_source_location___impl_value_ce86b,
    __Cr_source_location___impl_value_cec60, __Cr_source_location___impl_value_cf14e,
    __Cr_source_location___impl_value_cf2c6, __Cr_source_location___impl_value_d01b2,
    __Cr_source_location___impl_value_d0c34, __Cr_source_location___impl_value_d0e07,
    __Cr_source_location___impl_value_d1258, __Cr_source_location___impl_value_d1c0d,
    __Cr_source_location___impl_value_d21b3, __Cr_source_location___impl_value_d2ef9,
    __Cr_source_location___impl_value_d358f, __Cr_source_location___impl_value_d43eb,
    __Cr_source_location___impl_value_d650a, __Cr_source_location___impl_value_d6550,
    __Cr_source_location___impl_value_d68f2, __Cr_source_location___impl_value_d6ee5,
    __Cr_source_location___impl_value_d7457, __Cr_source_location___impl_value_d8e8c,
    __Cr_source_location___impl_value_d94e4, __Cr_source_location___impl_value_daf5a,
    __Cr_source_location___impl_value_dbe14, __Cr_source_location___impl_value_dcb71,
    __Cr_source_location___impl_value_dd5f4, __Cr_source_location___impl_value_dd723,
    __Cr_source_location___impl_value_dda27, __Cr_source_location___impl_value_de28f,
    __Cr_source_location___impl_value_de6b2, __Cr_source_location___impl_value_deb12,
    __Cr_source_location___impl_value_df664, __Cr_source_location___impl_value_dfd50,
    __Cr_source_location___impl_value_e0ed4, __Cr_source_location___impl_value_e156c,
    __Cr_source_location___impl_value_e1742, __Cr_source_location___impl_value_e1fa3,
    __Cr_source_location___impl_value_e28b2, __Cr_source_location___impl_value_e29d0,
    __Cr_source_location___impl_value_e338f, __Cr_source_location___impl_value_e36eb,
    __Cr_source_location___impl_value_e57aa, __Cr_source_location___impl_value_e697a,
    __Cr_source_location___impl_value_e728d, __Cr_source_location___impl_value_e756f,
    __Cr_source_location___impl_value_e947a, __Cr_source_location___impl_value_eaf2e,
    __Cr_source_location___impl_value_ebfba, __Cr_source_location___impl_value_ec28b,
    __Cr_source_location___impl_value_eca4b, __Cr_source_location___impl_value_ed208,
    __Cr_source_location___impl_value_eda1d, __Cr_source_location___impl_value_ee812,
    __Cr_source_location___impl_value_eefec, __Cr_source_location___impl_value_efee6,
    __Cr_source_location___impl_value_efeee, __Cr_source_location___impl_value_f0709,
    __Cr_source_location___impl_value_f0c7c, __Cr_source_location___impl_value_f2d0c,
    __Cr_source_location___impl_value_f311e, __Cr_source_location___impl_value_f4110,
    __Cr_source_location___impl_value_f43c7, __Cr_source_location___impl_value_f47d7,
    __Cr_source_location___impl_value_f4ca2, __Cr_source_location___impl_value_f4e40,
    __Cr_source_location___impl_value_f58cb, __Cr_source_location___impl_value_f6d32,
    __Cr_source_location___impl_value_f7ed6, __Cr_source_location___impl_value_f82f4,
    __Cr_source_location___impl_value_f84ef, __Cr_source_location___impl_value_f8b9e,
    __Cr_source_location___impl_value_f94b2, __Cr_source_location___impl_value_f9eb3,
    __Cr_source_location___impl_value_fa0ae, __Cr_source_location___impl_value_fa469,
    __Cr_source_location___impl_value_fb49e, __Cr_source_location___impl_value_fb7ba,
    __Cr_source_location___impl_value_fc141, __Cr_source_location___impl_value_fc179,
    __Cr_source_location___impl_value_fc254, __Cr_source_location___impl_value_fd49f,
    __Cr_source_location___impl_value_fe9b8, __Cr_source_location___impl_value_feab3,
    __Cr_source_location___impl_value_fed22, __Cr_source_location___impl_value_ff08b,
    __Cr_source_location___impl_value_ff3ac, __Cr_source_location___impl_value_ff6e1,
    __Cr_source_location___impl_value_ffbd4,
};
use crate::src::builtins::copies::lib::tuple::{
    tie_TNode_JSAny_TNode_Map, tuple_TNode_JSAny_TNode_Map, tuple_TNode_JSAny_ref_TNode_Map_ref,
};
use crate::src::builtins::copies::src::base::flags::Flags_AllocationFlag_u8;
use crate::src::builtins::copies::src::base::strong_alias::StrongAlias_DestroySourceTag_bool;
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_AccessorInfo, TNode_DataHandler, TNode_DescriptorArray, TNode_FeedbackVector, TNode_FunctionTemplateInfo,
    TNode_HeapObjectReference, TNode_InterceptorInfo, TNode_JSAnyNotSmi, TNode_JSProxy, TNode_JSReceiver,
    TNode_MegaDomHandler, TNode_Name, TNode_NameDictionary, TNode_NativeContext, TNode_NumberDictionary,
    TNode_PropertyArray, TNode_PropertyCell, TNode_StoreHandler, TNode_WeakFixedArray,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_FixedArrayBase_1, CodeAssembler_CheckedNode_HeapObject_1,
    CodeAssembler_CheckedNode_JSAnyNotSmi_1, CodeAssembler_CheckedNode_JSAny_1, CodeAssembler_CheckedNode_JSObject_1,
    CodeAssembler_CheckedNode_MaybeObject_1, CodeAssembler_CheckedNode_Name_1, CodeAssembler_CheckedNode_Object_1,
    TypedCodeAssemblerVariable_Float64T, TypedCodeAssemblerVariable_HeapObject, TypedCodeAssemblerVariable_Int32T,
    TypedCodeAssemblerVariable_IntPtrT, TypedCodeAssemblerVariable_JSAny, TypedCodeAssemblerVariable_Map,
    TypedCodeAssemblerVariable_MaybeObject, TypedCodeAssemblerVariable_Name, TypedCodeAssemblerVariable_Uint32T,
};
use crate::src::codegen::code_stub_assembler::{
    CodeStubAssembler, CodeStubAssembler_ExpectedReceiverMode, code_stub_assembler_allocation_flag,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CallInterfaceDescriptor, CloneObjectBaselineDescriptor, CloneObjectWithVectorDescriptor,
    DefineKeyedOwnBaselineDescriptor, DefineKeyedOwnDescriptor, DefineKeyedOwnWithVectorDescriptor,
    EnumeratedKeyedLoadBaselineDescriptor, EnumeratedKeyedLoadDescriptor, KeyedHasICBaselineDescriptor,
    KeyedHasICWithVectorDescriptor, KeyedLoadBaselineDescriptor, KeyedLoadDescriptor, KeyedLoadWithVectorDescriptor,
    LoadBaselineDescriptor, LoadDescriptor, LoadGlobalBaselineDescriptor, LoadGlobalDescriptor,
    LoadGlobalNoFeedbackDescriptor, LoadGlobalWithVectorDescriptor, LoadNoFeedbackDescriptor,
    LoadWithReceiverAndVectorDescriptor, LoadWithReceiverBaselineDescriptor, LoadWithVectorDescriptor,
    LookupBaselineDescriptor, LookupTrampolineDescriptor, LookupWithVectorDescriptor, StoreBaselineDescriptor,
    StoreDescriptor, StoreGlobalBaselineDescriptor, StoreGlobalDescriptor, StoreGlobalWithVectorDescriptor,
    StoreTransitionDescriptor, StoreWithVectorDescriptor,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_BoolT, TNode_Code, TNode_Context, TNode_FixedArray, TNode_FixedArrayBase, TNode_Float64T,
    TNode_HeapObject, TNode_Int32T, TNode_IntPtrT, TNode_IntegralT, TNode_JSAny, TNode_JSArrayBufferView,
    TNode_JSObject, TNode_Map, TNode_MaybeObject, TNode_Object, TNode_Smi, TNode_TaggedIndex, TNode_Uint32T,
    TNode_Word32T, TNode_Word64T, TNode_WordT,
};
use crate::src::common::globals::{
    ContextMode, ConvertReceiverMode, TypeofMode, branch_hint, context_mode, convert_receiver_mode,
    define_keyed_own_property_flag, goto_hint, kPropertyAdditionOrder, kTaggedSize, kTaggedSizeLog2,
    typed_array_access_mode, typeof_mode,
};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable,
    CodeAssembler_MessageWithSourceLocation, TypedCodeAssemblerVariable_Object, TypedCodeAssemblerVariable_RawPtrT,
    check_bounds,
};
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::copies::lib::__functional::function::{__Cr_function_fn_64ad2, __Cr_function_fn_b4b16};
use crate::src::copies::lib::__optional::optional::{optional_MachineType, optional_TNode_Object};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::ic::handler_configuration::{LoadHandler, StoreHandler, load_handler_kind, store_handler_kind};
use crate::src::ic::stub_cache::{StubCache, StubCache_Entry, StubCache_Table};
use crate::src::logging::counters::Counters;
use crate::src::objects::contexts::{Context, ScriptContextTable};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, DICTIONARY_ELEMENTS, FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
    FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS,
    HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, HOLEY_FROZEN_ELEMENTS, HOLEY_NONEXTENSIBLE_ELEMENTS, HOLEY_SEALED_ELEMENTS,
    HOLEY_SMI_ELEMENTS, INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS, LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND,
    LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND, PACKED_DOUBLE_ELEMENTS,
    PACKED_ELEMENTS, PACKED_FROZEN_ELEMENTS, PACKED_NONEXTENSIBLE_ELEMENTS, PACKED_SEALED_ELEMENTS,
    PACKED_SMI_ELEMENTS, RAB_GSAB_BIGINT64_ELEMENTS, RAB_GSAB_BIGUINT64_ELEMENTS, RAB_GSAB_FLOAT16_ELEMENTS,
    RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS, RAB_GSAB_INT16_ELEMENTS, RAB_GSAB_INT32_ELEMENTS,
    RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS, RAB_GSAB_UINT32_ELEMENTS, RAB_GSAB_UINT8_CLAMPED_ELEMENTS,
    RAB_GSAB_UINT8_ELEMENTS, UINT16_ELEMENTS, UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS,
};
use crate::src::objects::feedback_vector::{FeedbackVector, feedback_slot_kind};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::instance_type::{JS_PRIMITIVE_WRAPPER_TYPE, JS_PROXY_TYPE};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::module::{JSModuleNamespace, Module};
use crate::src::objects::objects::{OnNonExistent, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, on_non_existent};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{
    PropertyDetails, Representation, property_cell_type, property_constness, property_kind, property_location,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::utils::utils::FeedbackSlot;
use std::mem::offset_of;

impl AccessorAssembler {
    // Loads dataX field from the DataHandler object.
    pub unsafe fn LoadHandlerDataField(
        this: *mut Self,
        handler: TNode_DataHandler,
        mut data_index: i32,
    ) -> TNode_MaybeObject {
        // data_index is 1-indexed, so subtract one to make it 0-indexed.
        data_index = data_index.wrapping_sub(1);
        let _cmp = CmpGEImpl_i32_i32(data_index, 0);
        rt::check!(_cmp, V8_Fatal, c"data_index >= 0");
        let _cmp = CmpLTImpl_i32_i32(data_index, 5);
        rt::check!(_cmp, V8_Fatal, c"data_index < 5");
        let offset = DataHandler::OffsetOf(data_index);
        CodeStubAssembler::LoadMaybeWeakObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_DataHandler(handler),
            offset,
        )
    }

    pub unsafe fn TryMonomorphicCase(
        this: *mut Self,
        slot: TNode_TaggedIndex,
        vector: TNode_FeedbackVector,
        weak_lookup_start_object_map: TNode_HeapObjectReference,
        if_handler: *mut CodeAssemblerLabel,
        var_handler: *mut TypedCodeAssemblerVariable_MaybeObject,
        if_miss: *mut CodeAssemblerLabel,
    ) -> TNode_HeapObjectReference {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"TryMonomorphicCase".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9b9e7.p() }),
            ),
        );
        // TODO(ishell): add helper class that hides offset computations for a series
        // of loads.
        let header_size: i32 = FeedbackVector::kRawFeedbackSlotsOffset - kHeapObjectTag;
        // Adding |header_size| with a separate IntPtrAdd rather than passing it
        // into ElementOffsetFromIndex() allows it to be folded into a single
        // [base, index, offset] indirect memory access on x64.
        let offset = CodeStubAssembler::ElementOffsetFromIndex_TaggedIndex(
            this as *mut CodeStubAssembler,
            slot,
            HOLEY_ELEMENTS,
            0,
        );
        let feedback = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_HeapObjectReference_HeapObjectReference(
            &mut CodeAssembler::Cast_MaybeObject(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Load_MaybeObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    vector.to_Node_ptr(),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        offset,
                        CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, header_size as isize),
                    )),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_HeapObjectReference(feedback),
                TNode_0ae0::new_HeapObjectReference(weak_lookup_start_object_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ca0f0.p() }),
            )),
            if_miss,
            goto_hint::kNone,
        );
        let handler = CodeAssembler::UncheckedCast_MaybeObject(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Load_Node_ptr(
                &raw mut (*this).base.base_CodeAssembler,
                MachineType::AnyTagged(),
                vector.to_Node_ptr(),
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    offset,
                    CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        header_size.wrapping_add(kTaggedSize) as isize,
                    ),
                )
                .to_Node_ptr(),
            ),
        );
        TypedCodeAssemblerVariable_MaybeObject::op_assign(var_handler, handler);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_handler);
        feedback
    }

    pub unsafe fn HandlePolymorphicCase(
        this: *mut Self,
        weak_lookup_start_object_map: TNode_HeapObjectReference,
        feedback: TNode_WeakFixedArray,
        if_handler: *mut CodeAssemblerLabel,
        var_handler: *mut TypedCodeAssemblerVariable_MaybeObject,
        if_miss: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"HandlePolymorphicCase".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_944a9.p() }),
            ),
        );
        // Iterate {feedback} array.
        let kEntrySize: i32 = 2;
        // Load the {feedback} array length.
        let length = CodeAssembler::Signed_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Uint32T(CodeStubAssembler::LoadWeakFixedArrayLengthAsUint32(
                this as *mut CodeStubAssembler,
                feedback,
            )),
        );
        let mut var_index = rt::room!(TypedCodeAssemblerVariable_Int32T);
        TypedCodeAssemblerVariable_Int32T::ctor_TNode_Int32T(
            &raw mut var_index,
            CodeAssembler::Int32Sub(
                &raw mut (*this).base.base_CodeAssembler,
                length,
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, kEntrySize),
            ),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_index = rt::guard(&raw mut var_index);
        let mut loop_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut loop_,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(&raw mut loop_);
        let mut loop_next = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut loop_next,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop_next = rt::guard(&raw mut loop_next);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loop_);
        let index = CodeStubAssembler::ChangePositiveInt32ToIntPtr(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Int32T::value(&raw const var_index),
        );
        let maybe_cached_map =
            CodeStubAssembler::LoadWeakFixedArrayElement(this as *mut CodeStubAssembler, feedback, index, 0);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_MaybeObject(maybe_cached_map),
                TNode_0ae0::new_HeapObjectReference(weak_lookup_start_object_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bd925.p() }),
            )),
            &raw mut loop_next,
            goto_hint::kNone,
        );
        // Found, now call handler.
        let handler =
            CodeStubAssembler::LoadWeakFixedArrayElement(this as *mut CodeStubAssembler, feedback, index, kTaggedSize);
        TypedCodeAssemblerVariable_MaybeObject::op_assign(var_handler, handler);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_handler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loop_next);
        TypedCodeAssemblerVariable_Int32T::op_assign(
            &raw mut var_index,
            CodeAssembler::Int32Sub(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable_Int32T::value(&raw const var_index),
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, kEntrySize),
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Int32GreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(TypedCodeAssemblerVariable_Int32T::value(&raw const var_index)),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            &raw mut loop_,
            if_miss,
            branch_hint::kNone,
        );
    }

    pub unsafe fn TryHomomorphicCase(
        this: *mut Self,
        lookup_start_object: TNode_Object,
        lookup_start_object_map: TNode_Map,
        name: TNode_Name,
        vector: TNode_Object,
        slot: TNode_TaggedIndex,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
    ) {
        // Check if feedback is WeakHomomorphicFixedArray.
        let feedback = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_FeedbackVector_FeedbackVector(
                &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, vector, rt::EMPTY.as_ptr()),
            ),
            slot,
            0,
        );
        // We assume the caller (LoadIC_Noninlined) has checked that feedback is a
        // WeakHomomorphicFixedArray.
        let array =
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_WeakHomomorphicFixedArray_WeakHomomorphicFixedArray(
                &mut CodeAssembler::Cast_MaybeObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    feedback,
                    rt::EMPTY.as_ptr(),
                ),
            );
        let handler = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_MaybeObject(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_FeedbackVector_FeedbackVector(
                    &mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        vector,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                slot,
                kTaggedSize,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let mut execute_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut execute_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _execute_handler = rt::guard(&raw mut execute_handler);
        // Look up in map cache.
        // TODO(leszeks): Could avoid this lookup by fixing the length at build time.
        let length = CodeStubAssembler::LoadWeakFixedArrayLengthAsUint32(
            this as *mut CodeStubAssembler,
            CodeAssembler::ReinterpretCast_WeakFixedArray(
                &raw mut (*this).base.base_CodeAssembler,
                array.to_Node_ptr(),
            ),
        );
        // Hash: (map_ptr >> kTaggedSizeLog2) % length
        // We assume length is power of 2.
        let map_intptr = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_Map(lookup_start_object_map),
        );
        let hash = CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateIntPtrToInt32(
                this as *mut CodeStubAssembler,
                CodeAssembler::WordSar_TNode_IntPtrT_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    map_intptr,
                    TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kTaggedSizeLog2 as isize,
                    )),
                ),
            )),
        );
        // TODO(leszeks): Could avoid this subtraction by fixing the length at build
        // time.
        let cache_index = CodeAssembler::Word32And_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Uint32T(hash),
            CodeAssembler::Int32Sub_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(length),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 1)),
            ),
        );
        let cache_index_intptr = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                &raw mut (*this).base.base_CodeAssembler,
                cache_index,
            )),
        );
        // Check if the cached map matches, and if it does, go immediately to handler
        // execution.
        let element = CodeStubAssembler::LoadWeakFixedArrayElement(
            this as *mut CodeStubAssembler,
            CodeAssembler::ReinterpretCast_WeakFixedArray(
                &raw mut (*this).base.base_CodeAssembler,
                array.to_Node_ptr(),
            ),
            cache_index_intptr,
            0,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_MaybeObject(element),
                TNode_0ae0::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_Map(lookup_start_object_map),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8da46.p() }),
            )),
            &raw mut execute_handler,
            goto_hint::kNone,
        );
        let handler_value = CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, handler);
        // Decode handler info needed for execution/checks.
        let descriptor_index = CodeStubAssembler::DecodeWord32_BitField_u32_19_11(
            this as *mut CodeStubAssembler,
            TNode_Word32T::new_Int32T(handler_value),
        );
        // Special handling for special descriptor index values.
        // TODO(leszeks): Make this a single check or a different IC type.
        let mut if_array_len = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_array_len,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_array_len = rt::guard(&raw mut if_array_len);
        let mut if_string_len = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_string_len,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_string_len = rt::guard(&raw mut if_string_len);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEqualInWord32_BitField_u32_19_11(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Int32T(handler_value),
                LoadHandler::kArrayLengthFieldDescriptorIndex,
            )),
            &raw mut if_array_len,
            goto_hint::kNone,
        );
        // Check that the descriptor index is in-bounds. This will also miss for
        // dictionary maps.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Uint32LessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(descriptor_index),
                TNode_Word32T::new_Int32T(CodeStubAssembler::LoadNumberOfOwnDescriptors(
                    this as *mut CodeStubAssembler,
                    lookup_start_object_map,
                )),
            )),
            miss,
            goto_hint::kNone,
        );
        // Reject special receivers. Access checks and named interceptors imply
        // special receiver.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSpecialReceiverMap(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            goto_hint::kNone,
        );
        // Load the descriptor at the index and verify that the key matches the
        // loaded name.
        let descriptors =
            CodeStubAssembler::LoadMapDescriptors(this as *mut CodeStubAssembler, lookup_start_object_map);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Name(CodeStubAssembler::LoadKeyByDescriptorEntry_TNode_IntPtrT(
                    this as *mut CodeStubAssembler,
                    descriptors,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode_Word32T::new_Uint32T(descriptor_index),
                        )),
                    ),
                )),
                TNode_0ae0::new_Name(name),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_00753.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        // Load the descriptor details and verify it against the handler.
        let entry = CodeStubAssembler::LoadDetailsByDescriptorEntry_TNode_IntPtrT(
            this as *mut CodeStubAssembler,
            descriptors,
            CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(descriptor_index),
                )),
            ),
        );
        // Check that this is indeed a data field.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::AreEqualInWord32_77e7(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Uint32T(entry),
                property_kind::kData,
                property_location::kField,
            )),
            miss,
            goto_hint::kNone,
        );
        // Check is_double flag.
        let is_double = CodeStubAssembler::IsSetWord32_BitField_bool_18_1(
            this as *mut CodeStubAssembler,
            TNode_Word32T::new_Int32T(handler_value),
        );
        let repr_is_double = CodeStubAssembler::IsEqualInWord32_BitField_u32_6_3(
            this as *mut CodeStubAssembler,
            TNode_Word32T::new_Uint32T(entry),
            Representation::kDouble,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_BoolT(repr_is_double),
                TNode_Word32T::new_BoolT(is_double),
            )),
            miss,
            goto_hint::kNone,
        );
        // Check is_inbobject flag and field offset. These are carefully structured
        // so that they have the same (shifted) mask in both the handler and
        // property details, so that we can compare them both with a single compare.
        let kLoadHandlerMask = (BitField_bool_17_1::kMask | BitField_u32_6_11::kMask) as i32;
        let kDetailsMask = (BitField_bool_30_1::kMask | BitField_u16_19_11::kMask) as i32;
        // We only need to shift one of the values, whichever has the higher shift.
        let kLoadHandlerShift: i32 = 0;
        let kDetailsShift: i32 = 13;
        // Make sure that the masks are actually the same after shifting, in both
        // shift directions.
        let inobject_and_offset = TNode_Word32T::new_Uint32T(CodeStubAssembler::DecodeWord32(
            this as *mut CodeStubAssembler,
            TNode_Word32T::new_Int32T(handler_value),
            kLoadHandlerShift as u32,
            kLoadHandlerMask as u32,
        ));
        let details_inobject_and_offset = TNode_Word32T::new_Uint32T(CodeStubAssembler::DecodeWord32(
            this as *mut CodeStubAssembler,
            TNode_Word32T::new_Uint32T(entry),
            kDetailsShift as u32,
            kDetailsMask as u32,
        ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                &raw mut (*this).base.base_CodeAssembler,
                details_inobject_and_offset,
                inobject_and_offset,
            )),
            miss,
            goto_hint::kNone,
        );
        // Update Cache: Overwrite at hash.
        CodeStubAssembler::StoreWeakFixedArrayElement(
            this as *mut CodeStubAssembler,
            CodeAssembler::ReinterpretCast_WeakFixedArray(
                &raw mut (*this).base.base_CodeAssembler,
                array.to_Node_ptr(),
            ),
            cache_index_intptr,
            TNode_MaybeObject::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Map(lookup_start_object_map),
            )),
            UPDATE_WRITE_BARRIER,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut execute_handler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut execute_handler);
        {
            let mut var_double_value = rt::room!(TypedCodeAssemblerVariable_Float64T);
            TypedCodeAssemblerVariable_Float64T::ctor(
                &raw mut var_double_value,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_double_value = rt::guard(&raw mut var_double_value);
            let mut rebox_double = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut rebox_double,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _rebox_double = rt::guard(&raw mut rebox_double);
            Self::HandleLoadField(
                this,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
                TNode_Word32T::new_Int32T(handler_value),
                &raw mut var_double_value,
                &raw mut rebox_double,
                miss,
                exit_point,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut rebox_double);
            ExitPoint::Return(
                exit_point,
                TNode_Object::new_HeapNumber(CodeStubAssembler::AllocateHeapNumberWithValue(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_Float64T::value(&raw const var_double_value),
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_array_len);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSArrayMap(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            goto_hint::kNone,
        );
        ExitPoint::Return(
            exit_point,
            TNode_Object::new_Number(TorqueGeneratedExportedMacrosAssembler::LoadJSArrayLength(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
            )),
        );
    }

    pub unsafe fn TryMegaDOMCase(
        this: *mut Self,
        caller_context: TNode_Context,
        lookup_start_object: TNode_Object,
        lookup_start_object_map: TNode_Map,
        var_handler: *mut TypedCodeAssemblerVariable_MaybeObject,
        vector: TNode_Object,
        slot: TNode_TaggedIndex,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
    ) {
        // Check if the receiver is a JS_API_OBJECT
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSApiObjectMap(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            goto_hint::kNone,
        );
        // Check if receiver requires access check
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_3_1_u8(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Int32T(CodeStubAssembler::LoadMapBitField(
                    this as *mut CodeStubAssembler,
                    lookup_start_object_map,
                )),
            )),
            miss,
            goto_hint::kNone,
        );
        // In some cases, we load the
        let mut handler = TNode_MegaDomHandler::new();
        if CodeAssemblerVariable::IsBound(var_handler as *const CodeAssemblerVariable) {
            handler = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_MegaDomHandler_MegaDomHandler(
                &mut CodeAssembler::Cast_MaybeObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_MaybeObject::value(var_handler),
                    rt::EMPTY.as_ptr(),
                ),
            );
        } else {
            let maybe_handler = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_FeedbackVector_FeedbackVector(
                    &mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        vector,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                slot,
                kTaggedSize,
            );
            handler = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_MegaDomHandler_MegaDomHandler(
                &mut CodeAssembler::Cast_MaybeObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    maybe_handler,
                    rt::EMPTY.as_ptr(),
                ),
            );
        }
        // Check if dom protector cell is still valid
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsMegaDOMProtectorCellInvalid(
                this as *mut CodeStubAssembler,
            )),
            miss,
            goto_hint::kNone,
        );
        // Load the getter
        let maybe_getter =
            TNode_MaybeObject::new_d3f1(TorqueGeneratedExportedMacrosAssembler::LoadMegaDomHandlerAccessor(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                handler,
            ));
        let getter = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FunctionTemplateInfo_FunctionTemplateInfo(
            &mut CodeAssembler::Cast_HeapObject(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                    this as *mut CodeStubAssembler,
                    maybe_getter,
                    miss,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        // Load the accessor context
        let maybe_context =
            TNode_MaybeObject::new_d3f1(TorqueGeneratedExportedMacrosAssembler::LoadMegaDomHandlerContext(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                handler,
            ));
        let context =
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_HeapObject(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                    this as *mut CodeStubAssembler,
                    maybe_context,
                    miss,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // TODO(gsathya): This builtin throws an exception on interface check fail but
        // we should miss to the runtime.
        ExitPoint::Return(
            exit_point,
            CodeAssembler::CallBuiltin_Object_9300(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::CallFunctionTemplate_Generic,
                TNode_Object::new_Context(context),
                getter,
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                caller_context,
                lookup_start_object,
            ),
        );
    }

    pub unsafe fn TryEnumeratedKeyedLoad(
        this: *mut Self,
        p: *const AccessorAssembler_LoadICParameters,
        lookup_start_object_map: TNode_Map,
        exit_point: *mut ExitPoint,
    ) {
        if !AccessorAssembler_LoadICParameters::IsEnumeratedKeyedLoad(p) {
            return;
        }
        let mut no_enum_cache = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut no_enum_cache,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _no_enum_cache = rt::guard(&raw mut no_enum_cache);
        // |p->cache_type()| comes from the outer loop's ForIn state.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(AccessorAssembler_LoadICParameters::cache_type(p)),
                TNode_0ae0::new_Map(lookup_start_object_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fe9b8.p() }),
            )),
            &raw mut no_enum_cache,
            goto_hint::kNone,
        );
        // Use field index in EnumCache.
        let descriptors =
            CodeStubAssembler::LoadMapDescriptors(this as *mut CodeStubAssembler, lookup_start_object_map);
        let enum_cache = CodeStubAssembler::LoadObjectField_EnumCache(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_DescriptorArray(descriptors),
            offset_of!(DescriptorArray, enum_cache_) as i32,
        );
        let enum_keys = CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_EnumCache(enum_cache),
            offset_of!(EnumCache, keys_) as i32,
        );
        // |p->enum_index()| comes from the outer loop's ForIn state.
        let key = CodeStubAssembler::LoadFixedArrayElement_Smi(
            this as *mut CodeStubAssembler,
            enum_keys,
            AccessorAssembler_LoadICParameters::enum_index(p),
            0,
            check_bounds::kAlways,
        );
        // Check if |p->name()| matches the key in enum cache. |p->name()| is the
        // "each" variable of a for-in loop, but it can be modified by debugger or
        // other bytecodes.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(key),
                TNode_0ae0::new_Object(AccessorAssembler_LoadICParameters::name(p)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_41bee.p() }),
            )),
            &raw mut no_enum_cache,
            goto_hint::kNone,
        );
        let enum_indices = CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_EnumCache(enum_cache),
            offset_of!(EnumCache, indices_) as i32,
        );
        // Check if we have enum indices available.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEmptyFixedArray(
                this as *mut CodeStubAssembler,
                TNode_Object::new_FixedArray(enum_indices),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2a75b.p() }),
            )),
            &raw mut no_enum_cache,
            goto_hint::kNone,
        );
        let mut field_index = CodeStubAssembler::SmiToInt32(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadFixedArrayElement_Smi(
                    this as *mut CodeStubAssembler,
                    enum_indices,
                    AccessorAssembler_LoadICParameters::enum_index(p),
                    0,
                    check_bounds::kAlways,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        let mut result = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut result, &raw mut (*this).base.base_CodeAssembler);
        let _result = rt::guard(&raw mut result);
        let mut if_double = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_double,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_double = rt::guard(&raw mut if_double);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut result as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        // Check if field is a mutable double field.
        let kIsMutableDoubleFieldMask: u32 = 1;
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Int32T(field_index),
                kIsMutableDoubleFieldMask,
            )),
            &raw mut if_double,
            goto_hint::kNone,
        );
        let zero = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0);
        {
            let mut if_outofobject = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_outofobject,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_outofobject = rt::guard(&raw mut if_outofobject);
            // Check if field is in-object or out-of-object.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Int32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(field_index),
                    TNode_Word32T::new_Int32T(zero),
                )),
                &raw mut if_outofobject,
                goto_hint::kNone,
            );
            // The field is located in the {object} itself.
            let offset = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::Word32Shl_TNode_Int32T(
                            &raw mut (*this).base.base_CodeAssembler,
                            field_index,
                            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, kTaggedSizeLog2 - 1),
                        ),
                        CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, JSObject::kHeaderSize),
                    )),
                )),
            );
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut result,
                CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p),
                        rt::EMPTY.as_ptr(),
                    )),
                    offset,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_outofobject);
            let properties = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_PropertyArray_PropertyArray(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadFastProperties(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSReceiver_JSReceiver(
                            &mut CodeAssembler::Cast_JSAny(
                                &raw mut (*this).base.base_CodeAssembler,
                                AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p),
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        true,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            let offset = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::Word32Shl_TNode_Int32T(
                            &raw mut (*this).base.base_CodeAssembler,
                            CodeAssembler::Int32Sub(&raw mut (*this).base.base_CodeAssembler, zero, field_index),
                            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, kTaggedSizeLog2 - 1),
                        ),
                        CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            FixedArray::OffsetOfDataStart_FixedArray().wrapping_sub(kTaggedSize),
                        ),
                    )),
                )),
            );
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut result,
                CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_PropertyArray(properties),
                    offset,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_double);
        {
            let mut field = rt::room!(TypedCodeAssemblerVariable_Object);
            TypedCodeAssemblerVariable_Object::ctor(&raw mut field, &raw mut (*this).base.base_CodeAssembler);
            let _field = rt::guard(&raw mut field);
            let mut loaded_field = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut loaded_field,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut field as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loaded_field = rt::guard(&raw mut loaded_field);
            let mut if_outofobject = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_outofobject,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_outofobject_2 = rt::guard(&raw mut if_outofobject);
            field_index = CodeAssembler::Word32Sar_TNode_Int32T(
                &raw mut (*this).base.base_CodeAssembler,
                field_index,
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
            );
            // Check if field is in-object or out-of-object.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Int32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(field_index),
                    TNode_Word32T::new_Int32T(zero),
                )),
                &raw mut if_outofobject,
                goto_hint::kNone,
            );
            // The field is located in the {object} itself.
            let offset = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::Word32Shl_TNode_Int32T(
                            &raw mut (*this).base.base_CodeAssembler,
                            field_index,
                            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, kTaggedSizeLog2),
                        ),
                        CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, JSObject::kHeaderSize),
                    )),
                )),
            );
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut field,
                CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p),
                        rt::EMPTY.as_ptr(),
                    )),
                    offset,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loaded_field);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_outofobject);
            let properties = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_PropertyArray_PropertyArray(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadFastProperties(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSReceiver_JSReceiver(
                            &mut CodeAssembler::Cast_JSAny(
                                &raw mut (*this).base.base_CodeAssembler,
                                AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p),
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        true,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            let offset = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::Word32Shl_TNode_Int32T(
                            &raw mut (*this).base.base_CodeAssembler,
                            CodeAssembler::Int32Sub(&raw mut (*this).base.base_CodeAssembler, zero, field_index),
                            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, kTaggedSizeLog2),
                        ),
                        CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            FixedArray::OffsetOfDataStart_FixedArray().wrapping_sub(kTaggedSize),
                        ),
                    )),
                )),
            );
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut field,
                CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_PropertyArray(properties),
                    offset,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loaded_field);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loaded_field);
            {
                // We may have transitioned in-place away from double, so check that
                // this is a HeapNumber -- otherwise the load is fine and we don't need
                // to copy anything anyway.
                let mut if_not_double = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_not_double,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_not_double = rt::guard(&raw mut if_not_double);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(&raw const field)),
                    )),
                    &raw mut if_not_double,
                    goto_hint::kNone,
                );
                let double_field = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                    &mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Object::value(&raw const field),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let field_map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, double_field);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                        this as *mut CodeStubAssembler,
                        TNode_0ae0::new_Map(field_map),
                        TNode_0ae0::new_ReadOnly_Map(CodeStubAssembler::HeapNumberMapConstant(
                            this as *mut CodeStubAssembler,
                        )),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_0c92a.p(),
                        }),
                    )),
                    &raw mut if_not_double,
                    goto_hint::kNone,
                );
                let value = CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, double_field);
                TypedCodeAssemblerVariable_Object::op_assign(
                    &raw mut result,
                    TNode_Object::new_HeapNumber(CodeStubAssembler::AllocateHeapNumberWithValue(
                        this as *mut CodeStubAssembler,
                        value,
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_not_double);
                TypedCodeAssemblerVariable_Object::op_assign(
                    &raw mut result,
                    TypedCodeAssemblerVariable_Object::value(&raw const field),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        ExitPoint::Return(exit_point, TypedCodeAssemblerVariable_Object::value(&raw const result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut no_enum_cache);
    }

    pub unsafe fn HandleLoadICHandlerCase(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        handler: TNode_MaybeObject,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        ic_mode: AccessorAssembler_ICMode,
        on_nonexistent: OnNonExistent,
        support_elements: AccessorAssembler_ElementSupport,
        access_mode: AccessorAssembler_LoadAccessMode,
    ) {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"have_handler".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aaadc.p() }),
            ),
        );
        let mut var_holder = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
            &raw mut var_holder,
            TNode_Object::new_JSAny(AccessorAssembler_LazyLoadICParameters::lookup_start_object(p)),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_holder = rt::guard(&raw mut var_holder);
        let mut var_smi_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
        TypedCodeAssemblerVariable_MaybeObject::ctor_TNode_MaybeObject(
            &raw mut var_smi_handler,
            handler,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_smi_handler = rt::guard(&raw mut var_smi_handler);
        let mut if_smi_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            &raw mut if_smi_handler,
            &raw mut (*this).base.base_CodeAssembler,
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[
                    &raw mut var_holder as *mut CodeAssemblerVariable,
                    &raw mut var_smi_handler as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_smi_handler = rt::guard(&raw mut if_smi_handler);
        let mut try_proto_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_proto_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_proto_handler = rt::guard(&raw mut try_proto_handler);
        let mut call_code_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_code_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _call_code_handler = rt::guard(&raw mut call_code_handler);
        let mut call_getter = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_getter,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _call_getter = rt::guard(&raw mut call_getter);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(this as *mut CodeStubAssembler, handler)),
            &raw mut if_smi_handler,
            &raw mut try_proto_handler,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_proto_handler);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsWeakOrCleared(this as *mut CodeStubAssembler, handler)),
            &raw mut call_getter,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCode(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_HeapObject_HeapObject(
                    &mut CodeAssembler::Cast_MaybeObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        handler,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            )),
            &raw mut call_code_handler,
            goto_hint::kNone,
        );
        Self::HandleLoadICProtoHandler(
            this,
            p,
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_DataHandler_DataHandler(
                &mut CodeAssembler::Cast_MaybeObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    handler,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            &raw mut var_holder,
            &raw mut var_smi_handler,
            &raw mut if_smi_handler,
            miss,
            exit_point,
            ic_mode,
            access_mode,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_smi_handler);
        Self::HandleLoadICSmiHandlerCase(
            this,
            p,
            TypedCodeAssemblerVariable_Object::value(&raw const var_holder),
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_MaybeObject(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_smi_handler),
                rt::EMPTY.as_ptr(),
            )),
            handler,
            miss,
            exit_point,
            ic_mode,
            on_nonexistent,
            support_elements,
            access_mode,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut call_getter);
        if access_mode == accessor_assembler_load_access_mode::kHas {
            ExitPoint::Return(
                exit_point,
                TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
            );
        } else {
            let strong_handler = CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                this as *mut CodeStubAssembler,
                handler,
                miss,
            );
            let getter =
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadAccessorPairGetter(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_HeapObject_1::to_TNode_AccessorPair_AccessorPair(
                            &mut CodeAssembler::Cast_HeapObject(
                                &raw mut (*this).base.base_CodeAssembler,
                                strong_handler,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            let mode: ConvertReceiverMode = if AccessorAssembler_LazyLoadICParameters::lookup_start_object(p)
                .to_Node_ptr()
                == AccessorAssembler_LazyLoadICParameters::receiver(p).to_Node_ptr()
            {
                convert_receiver_mode::kNotNullOrUndefined
            } else {
                convert_receiver_mode::kAny
            };
            ExitPoint::Return(
                exit_point,
                TNode_Object::new_JSAny(CodeStubAssembler::CallFunction(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_LazyLoadICParameters::context(p),
                    getter,
                    mode,
                    AccessorAssembler_LazyLoadICParameters::receiver(p),
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut call_code_handler);
        let code_handler = Self::CastToCode(this, handler);
        ExitPoint::ReturnCallStub_TNode_JSAny_08c3(
            exit_point,
            &LoadWithVectorDescriptor::new().base.base,
            code_handler,
            AccessorAssembler_LazyLoadICParameters::context(p),
            AccessorAssembler_LazyLoadICParameters::lookup_start_object(p),
            AccessorAssembler_LazyLoadICParameters::name(p),
            AccessorAssembler_LazyLoadICParameters::slot(p),
            AccessorAssembler_LazyLoadICParameters::vector(p),
        );
    }

    pub unsafe fn CastToCode(this: *mut Self, code_candidate: TNode_MaybeObject) -> TNode_Code {
        let mut code = CodeAssembler::TrustedCast_Code_MaybeObject(
            &raw mut (*this).base.base_CodeAssembler,
            code_candidate,
            c"Type check below".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        // The `code_candidate` is a Code object retrieved from untrusted sandbox
        // memory, e.g. a StoreHandler. For sandbox builds we must validate that we
        // are indeed holding a valid code object. This can be done via retrieving the
        // code object via self-indirect reference.
        //
        // Ideally, the Code pointer would be a proper trusted pointer, which is hard
        // to consolidate with a union of a Smi. The use of
        // TaggedMember<UnionOf<Smi,Code>> requires manual validation of the Code
        // object here.
        code = CodeStubAssembler::LoadCodePointerFromObject(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Code(code),
            offset_of!(ExposedTrustedObject, self_trusted_pointer_) as i32,
        );
        code
    }

    pub unsafe fn HandleLoadCallbackProperty(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        holder: TNode_JSObject,
        handler_word: TNode_Word32T,
        exit_point: *mut ExitPoint,
    ) {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"native_data_property_load".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_16922.p() }),
            ),
        );
        let descriptor = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeStubAssembler::DecodeWordFromWord32_BitField_u32_6_10(
                this as *mut CodeStubAssembler,
                handler_word,
            )),
        );
        let accessor_info =
            CodeAssembler_CheckedNode_Object_1::to_TNode_AccessorInfo_AccessorInfo(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                Self::LoadDescriptorValue(
                    this,
                    CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode_HeapObject::new_JSObject(holder)),
                    descriptor,
                ),
                rt::EMPTY.as_ptr(),
            ));
        ExitPoint::ReturnCallBuiltin_TNode_Object_243f(
            exit_point,
            builtin::CallApiGetter,
            AccessorAssembler_LazyLoadICParameters::context(p),
            AccessorAssembler_LazyLoadICParameters::name(p),
            accessor_info,
            holder,
        );
    }

    pub unsafe fn HandleLoadAccessor(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        function_template_info: TNode_FunctionTemplateInfo,
        handler_word: TNode_Word32T,
        handler: TNode_DataHandler,
        handler_kind: TNode_Uint32T,
        exit_point: *mut ExitPoint,
    ) {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"api_getter".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7c095.p() }),
            ),
        );
        let maybe_context = Self::LoadHandlerDataField(this, handler, 2);
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::IsNotCleared(this as *mut CodeStubAssembler, maybe_context),
        );
        let context = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NativeContext_NativeContext(
            &mut CodeAssembler::Cast_HeapObject(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::GetHeapObjectAssumeWeak(this as *mut CodeStubAssembler, maybe_context),
                rt::EMPTY.as_ptr(),
            ),
        );
        let argc = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0);
        let caller_context = AccessorAssembler_LazyLoadICParameters::context(p);
        ExitPoint::Return(
            exit_point,
            CodeAssembler::CallBuiltin_Object_ab55(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::CallApiCallbackGeneric,
                TNode_Object::new_NativeContext(context),
                argc,
                caller_context,
                function_template_info,
                AccessorAssembler_LazyLoadICParameters::receiver(p),
            ),
        );
    }

    pub unsafe fn HandleLoadField(
        this: *mut Self,
        mut holder: TNode_JSObject,
        handler_word: TNode_Word32T,
        var_double_value: *mut TypedCodeAssemblerVariable_Float64T,
        rebox_double: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
    ) {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"LoadField".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_04198.p() }),
            ),
        );
        let offset_in_words = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeStubAssembler::DecodeWordFromWord32_BitField_u32_6_11(
                this as *mut CodeStubAssembler,
                handler_word,
            )),
        );
        let offset = CodeAssembler::IntPtrMul_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            offset_in_words,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kTaggedSize as isize),
        );
        let is_inobject =
            CodeStubAssembler::IsSetWord32_BitField_bool_17_1(this as *mut CodeStubAssembler, handler_word);
        let property_storage: TNode_HeapObject = {
            rt::large_temp!(t_1, __Cr_function_fn_73995);
            rt::large_temp!(t_2, __Cr_function_fn_73995);
            __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_6a637(
                t_1.p(),
                AccessorAssembler_HandleLoadField_Lambda_617 { holder: &raw mut holder },
            );
            CodeStubAssembler::Select_HeapObject(
                this as *mut CodeStubAssembler,
                is_inobject,
                t_1.live(),
                {
                    __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_80a7a(
                        t_2.p(),
                        AccessorAssembler_HandleLoadField_Lambda_618 { this_: this, holder: &raw mut holder },
                    );
                    t_2.live()
                },
                branch_hint::kNone,
            )
        };
        let mut is_double = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_double,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_double = rt::guard(&raw mut is_double);
        let value =
            CodeStubAssembler::LoadObjectField_TNode_IntPtrT(this as *mut CodeStubAssembler, property_storage, offset);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_18_1(
                this as *mut CodeStubAssembler,
                handler_word,
            )),
            &raw mut is_double,
            goto_hint::kNone,
        );
        ExitPoint::Return(exit_point, value);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_double);
        // This is not an "old" Smi value from before a Smi->Double transition.
        // Rather, it's possible that since the last update of this IC, the Double
        // field transitioned to a Tagged field, and was then assigned a Smi.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(value),
            )),
            miss,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            miss,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_Float64T::op_assign(
            var_double_value,
            CodeStubAssembler::LoadHeapNumberValue(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, rebox_double);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_HandleLoadField_Lambda_617 {
    pub holder: *mut TNode_JSObject,
}

impl AccessorAssembler_HandleLoadField_Lambda_617 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_JSObject { *(*this).holder }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_HandleLoadField_Lambda_618 {
    pub this_: *mut AccessorAssembler,
    pub holder: *mut TNode_JSObject,
}

impl AccessorAssembler_HandleLoadField_Lambda_618 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_HeapObject {
        CodeStubAssembler::LoadFastProperties(
            (*this).this_ as *mut CodeStubAssembler,
            TNode_JSReceiver::new_JSObject(*(*this).holder),
            true,
        )
    }
}

impl AccessorAssembler {
    pub unsafe fn LoadDescriptorValue(
        this: *mut Self,
        map: TNode_Map,
        descriptor_entry: TNode_IntPtrT,
    ) -> TNode_Object {
        CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
            &raw mut (*this).base.base_CodeAssembler,
            Self::LoadDescriptorValueOrFieldType(this, map, descriptor_entry),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn LoadDescriptorValueOrFieldType(
        this: *mut Self,
        map: TNode_Map,
        descriptor_entry: TNode_IntPtrT,
    ) -> TNode_MaybeObject {
        let descriptors = CodeStubAssembler::LoadMapDescriptors(this as *mut CodeStubAssembler, map);
        CodeStubAssembler::LoadFieldTypeByDescriptorEntry(this as *mut CodeStubAssembler, descriptors, descriptor_entry)
    }

    pub unsafe fn HandleLoadICSmiHandlerCase(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        holder: TNode_Object,
        smi_handler: TNode_Smi,
        handler: TNode_MaybeObject,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        ic_mode: AccessorAssembler_ICMode,
        on_nonexistent: OnNonExistent,
        support_elements: AccessorAssembler_ElementSupport,
        access_mode: AccessorAssembler_LoadAccessMode,
    ) {
        let mut var_double_value = rt::room!(TypedCodeAssemblerVariable_Float64T);
        TypedCodeAssemblerVariable_Float64T::ctor(&raw mut var_double_value, &raw mut (*this).base.base_CodeAssembler);
        let _var_double_value = rt::guard(&raw mut var_double_value);
        let mut rebox_double = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut rebox_double,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_double_value as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _rebox_double = rt::guard(&raw mut rebox_double);
        let handler_word = CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, smi_handler);
        let handler_kind = CodeStubAssembler::internal_DecodeWord32_BitField_Kind_0_4_TNode_Word32T_3321_36494(
            this as *mut CodeStubAssembler,
            TNode_Word32T::new_Int32T(handler_word),
        );
        if support_elements as i32 == Self::kSupportElements as i32 {
            let mut if_element = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_element,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_element = rt::guard(&raw mut if_element);
            let mut if_transition = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_transition,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_transition = rt::guard(&raw mut if_transition);
            let mut if_indexed_string = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_indexed_string,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_indexed_string = rt::guard(&raw mut if_indexed_string);
            let mut if_property = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_property,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_property = rt::guard(&raw mut if_property);
            let mut if_hole = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_hole,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_hole = rt::guard(&raw mut if_hole);
            let mut unimplemented_elements_kind = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut unimplemented_elements_kind,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _unimplemented_elements_kind = rt::guard(&raw mut unimplemented_elements_kind);
            let mut if_oob = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_oob,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_oob = rt::guard(&raw mut if_oob);
            let mut try_string_to_array_index = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_string_to_array_index,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_string_to_array_index = rt::guard(&raw mut try_string_to_array_index);
            let mut emit_element_load = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut emit_element_load,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _emit_element_load = rt::guard(&raw mut emit_element_load);
            let mut var_intptr_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(
                &raw mut var_intptr_index,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_intptr_index = rt::guard(&raw mut var_intptr_index);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(handler_kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        load_handler_kind::kElement,
                    )),
                )),
                &raw mut if_element,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(handler_kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        load_handler_kind::kElementWithTransition,
                    )),
                )),
                &raw mut if_transition,
                goto_hint::kNone,
            );
            if access_mode == accessor_assembler_load_access_mode::kHas {
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_property);
            } else {
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Uint32T(handler_kind),
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            load_handler_kind::kIndexedString,
                        )),
                    )),
                    &raw mut if_indexed_string,
                    &raw mut if_property,
                    branch_hint::kNone,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_element);
            {
                CodeAssembler::Comment(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler_MessageWithSourceLocation::new(
                        c"element_load".as_ptr(),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_b1eb3.p(),
                        }),
                    ),
                );
                let mut var_instance_type = rt::room!(TypedCodeAssemblerVariable_Int32T);
                TypedCodeAssemblerVariable_Int32T::ctor(
                    &raw mut var_instance_type,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_instance_type = rt::guard(&raw mut var_instance_type);
                let intptr_index = CodeStubAssembler::TryToIntptr(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_LazyLoadICParameters::name(p),
                    &raw mut try_string_to_array_index,
                    &raw mut var_instance_type,
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(&raw mut var_intptr_index, intptr_index);
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut emit_element_load);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_string_to_array_index);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsStringInstanceType(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable_Int32T::value(&raw const var_instance_type),
                    )),
                    miss,
                    goto_hint::kNone,
                );
                let function = CodeAssembler::ExternalConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    ExternalReference::string_to_array_index_function(),
                );
                let result = CodeAssembler::UncheckedCast_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallCFunction_pair_MachineType_TNode_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        function.to_Node_ptr(),
                        optional_MachineType::new_MachineType_0(MachineType::Int32()),
                        make_pair_MachineType_TNode_Object(
                            MachineType::AnyTagged(),
                            AccessorAssembler_LazyLoadICParameters::name(p),
                        ),
                    ),
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            -1,
                        )),
                        TNode_Word32T::new_Int32T(result),
                    )),
                    miss,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_intptr_index,
                    CodeAssembler::ChangeInt32ToIntPtr(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Int32T(result),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut emit_element_load);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut emit_element_load);
                let is_jsarray_condition = CodeStubAssembler::IsSetWord32_BitField_bool_7_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(handler_word),
                );
                let elements_kind = CodeStubAssembler::DecodeWord32_BitField_ElementsKind_9_8(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(handler_word),
                );
                Self::EmitElementLoad(
                    this,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            holder,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TNode_Word32T::new_Uint32T(elements_kind),
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_intptr_index),
                    is_jsarray_condition,
                    &raw mut if_hole,
                    &raw mut rebox_double,
                    &raw mut var_double_value,
                    &raw mut unimplemented_elements_kind,
                    &raw mut if_oob,
                    miss,
                    exit_point,
                    access_mode,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_transition);
            let elements_kind = CodeStubAssembler::DecodeWord32_BitField_ElementsKind_9_8(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Int32T(handler_word),
            );
            CodeAssembler::CallRuntime_Object_TNode_JSAny_TNode_Smi(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kTransitionElementsKindWithKind,
                TNode_Object::new_Context(AccessorAssembler_LazyLoadICParameters::context(p)),
                AccessorAssembler_LazyLoadICParameters::receiver(p),
                CodeStubAssembler::SmiFromUint32(this as *mut CodeStubAssembler, elements_kind),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_element);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut unimplemented_elements_kind);
            // Smi handlers should only be installed for supported elements kinds.
            // Crash if we get here.
            CodeAssembler::DebugBreak(&raw mut (*this).base.base_CodeAssembler);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, miss);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_oob);
            {
                CodeAssembler::Comment(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler_MessageWithSourceLocation::new(
                        c"out of bounds elements access".as_ptr(),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_c680c.p(),
                        }),
                    ),
                );
                let mut return_undefined = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut return_undefined,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _return_undefined = rt::guard(&raw mut return_undefined);
                // Check if we're allowed to handle OOB accesses.
                let allow_out_of_bounds = CodeStubAssembler::IsSetWord32_BitField_bool_6_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(handler_word),
                );
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(allow_out_of_bounds),
                    miss,
                    goto_hint::kNone,
                );
                // Negative indices aren't valid array indices (according to
                // the ECMAScript specification), and are stored as properties
                // in V8, not elements. So we cannot handle them here, except
                // in case of typed arrays, where integer indexed properties
                // aren't looked up in the prototype chain.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSTypedArray(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                            &mut CodeAssembler::Cast_Object(
                                &raw mut (*this).base.base_CodeAssembler,
                                holder,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    )),
                    &raw mut return_undefined,
                    goto_hint::kNone,
                );
                if CodeAssembler::Is64(&raw const (*this).base.base_CodeAssembler) {
                    CodeAssembler::GotoIfNot(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThanOrEqual(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(
                                &raw const var_intptr_index,
                            )),
                            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSObject::kMaxElementIndex as isize,
                            )),
                        )),
                        miss,
                        goto_hint::kNone,
                    );
                } else {
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(
                                &raw const var_intptr_index,
                            )),
                            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                0,
                            )),
                        )),
                        miss,
                        goto_hint::kNone,
                    );
                }
                // For all other receivers we need to check that the prototype chain
                // doesn't contain any elements.
                Self::BranchIfPrototypesHaveNoElements(
                    this,
                    CodeStubAssembler::LoadMap(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                            &mut CodeAssembler::Cast_Object(
                                &raw mut (*this).base.base_CodeAssembler,
                                holder,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                    &raw mut return_undefined,
                    miss,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_undefined);
                ExitPoint::Return(
                    exit_point,
                    if access_mode == accessor_assembler_load_access_mode::kHas {
                        TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(
                            this as *mut CodeStubAssembler,
                        ))
                    } else {
                        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                            this as *mut CodeStubAssembler,
                        ))
                    },
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_hole);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"read hole and convert to undefined".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_24812.p() }),
                ),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_8_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(handler_word),
                )),
                miss,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNoElementsProtectorCellInvalid(
                    this as *mut CodeStubAssembler,
                )),
                miss,
                goto_hint::kNone,
            );
            ExitPoint::Return(
                exit_point,
                if access_mode == accessor_assembler_load_access_mode::kHas {
                    TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler))
                } else {
                    TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                        this as *mut CodeStubAssembler,
                    ))
                },
            );
            if access_mode != accessor_assembler_load_access_mode::kHas {
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_indexed_string);
                {
                    let mut if_oob_string = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut if_oob_string,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kDeferred,
                    );
                    let _if_oob_string = rt::guard(&raw mut if_oob_string);
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"indexed string".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_e57aa.p(),
                            }),
                        ),
                    );
                    let string_holder =
                        CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            holder,
                            rt::EMPTY.as_ptr(),
                        ));
                    let index = CodeStubAssembler::TryToIntptr(
                        this as *mut CodeStubAssembler,
                        AccessorAssembler_LazyLoadICParameters::name(p),
                        miss,
                        std::ptr::null_mut::<TypedCodeAssemblerVariable_Int32T>(),
                    );
                    let length = CodeAssembler::Unsigned(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(CodeStubAssembler::LoadStringLengthAsWord(
                            this as *mut CodeStubAssembler,
                            string_holder,
                        )),
                    );
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrGreaterThanOrEqual(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode_WordT::new_IntPtrT(index),
                            TNode_WordT::new_UintPtrT(length),
                        )),
                        &raw mut if_oob_string,
                        goto_hint::kNone,
                    );
                    let code = CodeStubAssembler::StringCharCodeAt(
                        this as *mut CodeStubAssembler,
                        string_holder,
                        CodeAssembler::Unsigned(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode_WordT::new_IntPtrT(index),
                        ),
                    );
                    let result =
                        CodeStubAssembler::StringFromSingleCharCode_TNode_Uint16T(this as *mut CodeStubAssembler, code);
                    CodeAssembler::Return_TNode_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Object::new_String_(result),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_oob_string);
                    if CodeAssembler::Is64(&raw const (*this).base.base_CodeAssembler) {
                        // Indices >= 4294967295 are stored as named properties; handle them
                        // in the runtime.
                        CodeAssembler::GotoIfNot(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThanOrEqual(
                                &raw mut (*this).base.base_CodeAssembler,
                                TNode_WordT::new_IntPtrT(index),
                                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    JSObject::kMaxElementIndex as isize,
                                )),
                            )),
                            miss,
                            goto_hint::kNone,
                        );
                    } else {
                        CodeAssembler::GotoIf(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                                &raw mut (*this).base.base_CodeAssembler,
                                TNode_WordT::new_IntPtrT(index),
                                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    0,
                                )),
                            )),
                            miss,
                            goto_hint::kNone,
                        );
                    }
                    let allow_out_of_bounds = CodeStubAssembler::IsSetWord32_BitField_bool_6_1(
                        this as *mut CodeStubAssembler,
                        TNode_Word32T::new_Int32T(handler_word),
                    );
                    CodeAssembler::GotoIfNot(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(allow_out_of_bounds),
                        miss,
                        goto_hint::kNone,
                    );
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNoElementsProtectorCellInvalid(
                            this as *mut CodeStubAssembler,
                        )),
                        miss,
                        goto_hint::kNone,
                    );
                    CodeAssembler::Return_TNode_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                            this as *mut CodeStubAssembler,
                        )),
                    );
                }
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_property);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"property_load".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_89f07.p() }),
                ),
            );
        }
        if access_mode == accessor_assembler_load_access_mode::kHas {
            Self::HandleLoadICSmiHandlerHasNamedCase(this, p, holder, handler_kind, miss, exit_point, ic_mode);
        } else {
            Self::HandleLoadICSmiHandlerLoadNamedCase(
                this,
                p,
                holder,
                handler_kind,
                TNode_Word32T::new_Int32T(handler_word),
                &raw mut rebox_double,
                &raw mut var_double_value,
                handler,
                miss,
                exit_point,
                ic_mode,
                on_nonexistent,
                support_elements,
            );
        }
    }

    pub unsafe fn HandleLoadICSmiHandlerLoadNamedCase(
        this: *mut Self,
        mut p: *const AccessorAssembler_LazyLoadICParameters,
        mut holder: TNode_Object,
        handler_kind: TNode_Uint32T,
        handler_word: TNode_Word32T,
        rebox_double: *mut CodeAssemblerLabel,
        var_double_value: *mut TypedCodeAssemblerVariable_Float64T,
        handler: TNode_MaybeObject,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        mut ic_mode: AccessorAssembler_ICMode,
        on_nonexistent: OnNonExistent,
        support_elements: AccessorAssembler_ElementSupport,
    ) {
        let mut constant = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut constant,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _constant = rt::guard(&raw mut constant);
        let mut field = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut field,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _field = rt::guard(&raw mut field);
        let mut normal = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut normal,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _normal = rt::guard(&raw mut normal);
        let mut slow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut slow,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _slow = rt::guard(&raw mut slow);
        let mut interceptor = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut interceptor,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _interceptor = rt::guard(&raw mut interceptor);
        let mut nonexistent = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut nonexistent,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _nonexistent = rt::guard(&raw mut nonexistent);
        let mut accessor = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut accessor,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _accessor = rt::guard(&raw mut accessor);
        let mut global = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut global,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _global = rt::guard(&raw mut global);
        let mut module_export = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut module_export,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _module_export = rt::guard(&raw mut module_export);
        let mut proxy = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut proxy,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _proxy = rt::guard(&raw mut proxy);
        let mut native_data_property = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut native_data_property,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _native_data_property = rt::guard(&raw mut native_data_property);
        let mut api_getter = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut api_getter,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _api_getter = rt::guard(&raw mut api_getter);
        let mut generic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut generic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _generic = rt::guard(&raw mut generic);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kField,
                )),
            )),
            &raw mut field,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kConstantFromPrototype,
                )),
            )),
            &raw mut constant,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kNonExistent,
                )),
            )),
            &raw mut nonexistent,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kNormal,
                )),
            )),
            &raw mut normal,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kAccessorFromPrototype,
                )),
            )),
            &raw mut accessor,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kNativeDataProperty,
                )),
            )),
            &raw mut native_data_property,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kApiGetter,
                )),
            )),
            &raw mut api_getter,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kGlobal,
                )),
            )),
            &raw mut global,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kSlow,
                )),
            )),
            &raw mut slow,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kProxy,
                )),
            )),
            &raw mut proxy,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kModuleExport,
                )),
            )),
            &raw mut module_export,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kInterceptor,
                )),
            )),
            &raw mut interceptor,
            &raw mut generic,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut field);
        Self::HandleLoadField(
            this,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                holder,
                rt::EMPTY.as_ptr(),
            )),
            handler_word,
            var_double_value,
            rebox_double,
            miss,
            exit_point,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut nonexistent);
        // This is a handler for a load of a non-existent value.
        if on_nonexistent == on_non_existent::kThrowReferenceError {
            ExitPoint::ReturnCallRuntime_TNode_Object(
                exit_point,
                Runtime::kThrowReferenceError,
                AccessorAssembler_LazyLoadICParameters::context(p),
                AccessorAssembler_LazyLoadICParameters::name(p),
            );
        } else {
            ExitPoint::Return(
                exit_point,
                TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                    this as *mut CodeStubAssembler,
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut constant);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"constant_load".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9ab4e.p() }),
            ),
        );
        ExitPoint::Return(exit_point, holder);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut normal);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"load_normal".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e947a.p() }),
                ),
            );
            let properties = CodeStubAssembler::LoadSlowProperties(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                )),
            );
            let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_name_index, &raw mut (*this).base.base_CodeAssembler);
            let _var_name_index = rt::guard(&raw mut var_name_index);
            let mut found = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut found,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _found = rt::guard(&raw mut found);
            let mut lookup = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut lookup,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _lookup = rt::guard(&raw mut lookup);
            let mut encoding = base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kNormal);
            encoding = BitField_u32_7_23::update(encoding, BitField_u32_7_23::kMax);
            let max_normal_handler = CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, encoding);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    handler_word,
                    TNode_Word32T::new_Uint32T(max_normal_handler),
                )),
                &raw mut lookup,
                goto_hint::kNone,
            );
            let index = CodeStubAssembler::DecodeWord32_BitField_u32_7_23(this as *mut CodeStubAssembler, handler_word);
            let index_ptr = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(index),
                )),
            );
            let element_index =
                CodeStubAssembler::EntryToIndex_NameDictionary(this as *mut CodeStubAssembler, index_ptr);
            let properties_length = CodeStubAssembler::LoadFixedArrayBaseLength(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FixedArrayBase_FixedArrayBase(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        properties,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrGreaterThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(element_index),
                    TNode_WordT::new_IntPtrT(properties_length),
                )),
                &raw mut lookup,
                goto_hint::kNone,
            );
            let key = CodeStubAssembler::LoadFixedArrayElement_IntPtrT(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FixedArray_FixedArray(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        properties,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                element_index,
                0,
                check_bounds::kAlways,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Object(key),
                    TNode_0ae0::new_Object(AccessorAssembler_LazyLoadICParameters::name(p)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5a1be.p() }),
                )),
                &raw mut lookup,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_IntPtrT::op_assign(&raw mut var_name_index, element_index);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut found);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut lookup);
            CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        properties,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LazyLoadICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                )),
                &raw mut found,
                &raw mut var_name_index,
                miss,
                CodeStubAssembler::kFindExisting,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut found);
            {
                let mut var_details = rt::room!(TypedCodeAssemblerVariable_Uint32T);
                TypedCodeAssemblerVariable_Uint32T::ctor(
                    &raw mut var_details,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_details = rt::guard(&raw mut var_details);
                let mut var_value = rt::room!(TypedCodeAssemblerVariable_Object);
                TypedCodeAssemblerVariable_Object::ctor(&raw mut var_value, &raw mut (*this).base.base_CodeAssembler);
                let _var_value = rt::guard(&raw mut var_value);
                CodeStubAssembler::LoadPropertyFromDictionary_NameDictionary(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                        &mut CodeAssembler::Cast_HeapObject(
                            &raw mut (*this).base.base_CodeAssembler,
                            properties,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index),
                    &raw mut var_details,
                    &raw mut var_value,
                );
                let expected_receiver_mode: CodeStubAssembler_ExpectedReceiverMode =
                    if AccessorAssembler_LazyLoadICParameters::IsLoadSuperIC(p) {
                        CodeStubAssembler::kExpectingAnyReceiver
                    } else {
                        CodeStubAssembler::kExpectingJSReceiver
                    };
                let value = CodeStubAssembler::CallGetterIfAccessorAndBailoutOnLazyClosures(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_Object::value(&raw const var_value),
                    optional_TNode_JSReceiver::new_CheckedNode_Object_1_0(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        holder,
                        rt::EMPTY.as_ptr(),
                    )),
                    TypedCodeAssemblerVariable_Uint32T::value(&raw const var_details),
                    AccessorAssembler_LazyLoadICParameters::context(p),
                    AccessorAssembler_LazyLoadICParameters::receiver(p),
                    expected_receiver_mode,
                    AccessorAssembler_LazyLoadICParameters::name(p),
                    miss,
                    CodeStubAssembler::kCallJSGetterDontUseCachedName,
                );
                ExitPoint::Return(exit_point, value);
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut accessor);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"accessor_load".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ccdc1.p() }),
            ),
        );
        // The "holder" slot (data1) in the from-prototype LoadHandler is instead
        // directly the getter function.
        let getter = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
            &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, holder, rt::EMPTY.as_ptr()),
        );
        ExitPoint::Return(
            exit_point,
            TNode_Object::new_JSAny(CodeStubAssembler::Call_HeapObject(
                this as *mut CodeStubAssembler,
                AccessorAssembler_LazyLoadICParameters::context(p),
                getter,
                AccessorAssembler_LazyLoadICParameters::receiver(p),
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut native_data_property);
        Self::HandleLoadCallbackProperty(
            this,
            p,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                holder,
                rt::EMPTY.as_ptr(),
            )),
            handler_word,
            exit_point,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut api_getter);
        if AccessorAssembler_LazyLoadICParameters::receiver(p).to_Node_ptr()
            != AccessorAssembler_LazyLoadICParameters::lookup_start_object(p).to_Node_ptr()
        {
            // Force super ICs using API getters into the slow path, so that we get
            // the correct receiver checks.
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut slow);
        } else {
            Self::HandleLoadAccessor(
                this,
                p,
                CodeAssembler_CheckedNode_Object_1::to_TNode_FunctionTemplateInfo_FunctionTemplateInfo(
                    &mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        holder,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                handler_word,
                CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_DataHandler_DataHandler(
                    &mut CodeAssembler::Cast_MaybeObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        handler,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                handler_kind,
                exit_point,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut proxy);
        {
            // TODO(mythria): LoadGlobals don't use this path. LoadGlobals need special
            // handling with proxies which is currently not supported by builtins. So
            // for such cases, we should install a slow path and never reach here. Fix
            // it to not generate this for LoadGlobals.
            let mut slow_proxy = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut slow_proxy,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _slow_proxy = rt::guard(&raw mut slow_proxy);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(this as *mut CodeStubAssembler, handler)),
                &raw mut slow_proxy,
                goto_hint::kNone,
            );
            let handler_object = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_HeapObject_HeapObject(
                &mut CodeAssembler::Cast_MaybeObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    handler,
                    rt::EMPTY.as_ptr(),
                ),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Map(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, handler_object)),
                    TNode_0ae0::new_ReadOnly_Map(CodeStubAssembler::LoadHandler5MapConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0d650.p() }),
                )),
                &raw mut slow_proxy,
                goto_hint::kNone,
            );
            let data_handler = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_DataHandler_DataHandler(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    handler_object,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let proxy_obj =
                CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSProxy_JSProxy(&mut CodeAssembler::Cast_JSAny(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LazyLoadICParameters::lookup_start_object(p),
                    rt::EMPTY.as_ptr(),
                ));
            let result = CodeAssembler::CallBuiltin_Object_2561(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ProxyGetPropertyFastPath,
                TNode_Object::new_Context(AccessorAssembler_LazyLoadICParameters::context(p)),
                proxy_obj,
                AccessorAssembler_LazyLoadICParameters::name(p),
                AccessorAssembler_LazyLoadICParameters::receiver(p),
                data_handler,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Object(result),
                    TNode_0ae0::new_ReadOnly_TheHole(CodeStubAssembler::TheHoleConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d01b2.p() }),
                )),
                miss,
                goto_hint::kNone,
            );
            ExitPoint::Return(exit_point, result);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut slow_proxy);
            let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_index, &raw mut (*this).base.base_CodeAssembler);
            let _var_index = rt::guard(&raw mut var_index);
            let mut var_unique = rt::room!(TypedCodeAssemblerVariable_Name);
            TypedCodeAssemblerVariable_Name::ctor(&raw mut var_unique, &raw mut (*this).base.base_CodeAssembler);
            let _var_unique = rt::guard(&raw mut var_unique);
            let mut if_index = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_index,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_index = rt::guard(&raw mut if_index);
            let mut if_unique_name = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_unique_name,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_unique_name = rt::guard(&raw mut if_unique_name);
            let mut to_name_failed = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut to_name_failed,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _to_name_failed = rt::guard(&raw mut to_name_failed);
            if support_elements as i32 == Self::kSupportElements as i32 {
                CodeStubAssembler::TryToName(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_LazyLoadICParameters::name(p),
                    &raw mut if_index,
                    &raw mut var_index,
                    &raw mut if_unique_name,
                    &raw mut var_unique,
                    &raw mut to_name_failed,
                    std::ptr::null_mut::<CodeAssemblerLabel>(),
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_unique_name);
                ExitPoint::ReturnCallBuiltin_TNode_Object_5011(
                    exit_point,
                    builtin::ProxyGetProperty,
                    AccessorAssembler_LazyLoadICParameters::context(p),
                    holder,
                    TypedCodeAssemblerVariable_Name::value(&raw const var_unique),
                    AccessorAssembler_LazyLoadICParameters::receiver(p),
                    CodeAssembler::SmiConstant_OnNonExistent(&raw mut (*this).base.base_CodeAssembler, on_nonexistent),
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_index);
                // TODO(mslekova): introduce TryToName that doesn't try to compute
                // the intptr index value
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut to_name_failed);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut to_name_failed);
                // TODO(duongn): use GetPropertyWithReceiver builtin once
                // |lookup_element_in_holder| supports elements.
                ExitPoint::ReturnCallRuntime_TNode_Object_05c6(
                    exit_point,
                    Runtime::kGetPropertyWithReceiver,
                    AccessorAssembler_LazyLoadICParameters::context(p),
                    holder,
                    AccessorAssembler_LazyLoadICParameters::name(p),
                    AccessorAssembler_LazyLoadICParameters::receiver(p),
                    CodeAssembler::SmiConstant_OnNonExistent(&raw mut (*this).base.base_CodeAssembler, on_nonexistent),
                );
            } else {
                ExitPoint::ReturnCallBuiltin_TNode_Object_28b4(
                    exit_point,
                    builtin::ProxyGetProperty,
                    AccessorAssembler_LazyLoadICParameters::context(p),
                    holder,
                    AccessorAssembler_LazyLoadICParameters::name(p),
                    AccessorAssembler_LazyLoadICParameters::receiver(p),
                    CodeAssembler::SmiConstant_OnNonExistent(&raw mut (*this).base.base_CodeAssembler, on_nonexistent),
                );
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut global);
        // Ensure the property cell doesn't contain the hole.
        let value = TorqueGeneratedExportedMacrosAssembler::LoadPropertyCellValue(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_PropertyCell_PropertyCell(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                holder,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsPropertyCellHole(
                this as *mut CodeStubAssembler,
                value,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b3e99.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        let details = CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(CodeStubAssembler::LoadAndUntagToWord32ObjectField(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                )),
                offset_of!(PropertyCell, property_details_raw_) as i32,
            )),
        );
        let expected_receiver_mode: CodeStubAssembler_ExpectedReceiverMode =
            if AccessorAssembler_LazyLoadICParameters::IsLoadSuperIC(p) {
                CodeStubAssembler::kExpectingAnyReceiver
            } else {
                CodeStubAssembler::kExpectingJSReceiver
            };
        ExitPoint::Return(
            exit_point,
            CodeStubAssembler::CallGetterIfAccessorAndBailoutOnLazyClosures(
                this as *mut CodeStubAssembler,
                value,
                optional_TNode_JSReceiver::new(nullopt),
                details,
                AccessorAssembler_LazyLoadICParameters::context(p),
                AccessorAssembler_LazyLoadICParameters::receiver(p),
                expected_receiver_mode,
                AccessorAssembler_LazyLoadICParameters::name(p),
                miss,
                CodeStubAssembler::kCallJSGetterDontUseCachedName,
            ),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut interceptor);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"load_interceptor".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_80716.p() }),
                ),
            );
            let mut if_not_intercepted = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_not_intercepted,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_not_intercepted = rt::guard(&raw mut if_not_intercepted);
            let interceptor_info = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_InterceptorInfo_InterceptorInfo(
                &mut CodeAssembler::Cast_MaybeObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    Self::LoadHandlerDataField(
                        this,
                        CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_DataHandler_DataHandler(
                            &mut CodeAssembler::Cast_MaybeObject(
                                &raw mut (*this).base.base_CodeAssembler,
                                handler,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        2,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            // Handlers for interceptors are always complex even when holder is a
            // lookup start object because we are interested in caching interceptor
            // info in the data handler.
            let the_holder: TNode_Object = {
                rt::large_temp!(t_1, __Cr_function_fn_64ad2);
                rt::large_temp!(t_2, __Cr_function_fn_64ad2);
                CodeStubAssembler::Select_Object(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::IsNull(
                        this as *mut CodeStubAssembler,
                        holder,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_74a6d.p(),
                        }),
                    ),
                    {
                        __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_a8e44(
                            t_1.p(),
                            AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1074 {
                                ic_mode: &raw mut ic_mode,
                                p: &raw mut p,
                            },
                        );
                        t_1.live()
                    },
                    {
                        __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_57e74(
                            t_2.p(),
                            AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1085 {
                                holder: &raw mut holder,
                            },
                        );
                        t_2.live()
                    },
                    branch_hint::kNone,
                )
            };
            let result = CodeAssembler::CallBuiltin_Object_e4a7(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::CallNamedInterceptorGetter,
                TNode_Object::new_Context(AccessorAssembler_LazyLoadICParameters::context(p)),
                AccessorAssembler_LazyLoadICParameters::name(p),
                interceptor_info,
                the_holder,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsNotInterceptedSentinel(
                    this as *mut CodeStubAssembler,
                    result,
                )),
                &raw mut if_not_intercepted,
                goto_hint::kNone,
            );
            ExitPoint::Return(exit_point, result);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_not_intercepted);
            {
                let mut if_masking = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_masking,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_masking = rt::guard(&raw mut if_masking);
                let mut if_non_masking = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_non_masking,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_non_masking = rt::guard(&raw mut if_non_masking);
                let non_masking =
                    CodeStubAssembler::IsSetWord32_BitField_bool_6_1(this as *mut CodeStubAssembler, handler_word);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(non_masking),
                    &raw mut if_non_masking,
                    &raw mut if_masking,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_non_masking);
                // The lookup is over, property was not found.
                if on_nonexistent == on_non_existent::kThrowReferenceError {
                    ExitPoint::ReturnCallRuntime_TNode_Object(
                        exit_point,
                        Runtime::kThrowReferenceError,
                        AccessorAssembler_LazyLoadICParameters::context(p),
                        AccessorAssembler_LazyLoadICParameters::name(p),
                    );
                } else {
                    ExitPoint::Return(
                        exit_point,
                        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                            this as *mut CodeStubAssembler,
                        )),
                    );
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_masking);
                // Proceed lookup past interceptor.
                ExitPoint::ReturnCallRuntime_TNode_Object_f67d(
                    exit_point,
                    Runtime::kLoadPropertyPastInterceptor,
                    AccessorAssembler_LazyLoadICParameters::context(p),
                    AccessorAssembler_LazyLoadICParameters::name(p),
                    AccessorAssembler_LazyLoadICParameters::receiver(p),
                    the_holder,
                    interceptor_info,
                    AccessorAssembler_LazyLoadICParameters::slot(p),
                    AccessorAssembler_LazyLoadICParameters::vector(p),
                );
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut slow);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"load_slow".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_13bfb.p() }),
            ),
        );
        if ic_mode == accessor_assembler_ic_mode::kGlobalIC {
            ExitPoint::ReturnCallRuntime_TNode_Object_d7ac(
                exit_point,
                Runtime::kLoadGlobalIC_Slow,
                AccessorAssembler_LazyLoadICParameters::context(p),
                AccessorAssembler_LazyLoadICParameters::name(p),
                AccessorAssembler_LazyLoadICParameters::slot(p),
                AccessorAssembler_LazyLoadICParameters::vector(p),
            );
        } else {
            ExitPoint::ReturnCallRuntime_TNode_JSAny_437b(
                exit_point,
                Runtime::kGetProperty,
                AccessorAssembler_LazyLoadICParameters::context(p),
                AccessorAssembler_LazyLoadICParameters::lookup_start_object(p),
                AccessorAssembler_LazyLoadICParameters::name(p),
                AccessorAssembler_LazyLoadICParameters::receiver(p),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut generic);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"load_generic".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a93d2.p() }),
            ),
        );
        ExitPoint::ReturnCallBuiltin_TNode_JSAny_57c6(
            exit_point,
            builtin::KeyedLoadIC_Megamorphic,
            AccessorAssembler_LazyLoadICParameters::context(p),
            AccessorAssembler_LazyLoadICParameters::receiver(p),
            AccessorAssembler_LazyLoadICParameters::name(p),
            AccessorAssembler_LazyLoadICParameters::slot(p),
            AccessorAssembler_LazyLoadICParameters::vector(p),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut module_export);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"module export".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_12e5b.p() }),
                ),
            );
            let index =
                CodeStubAssembler::DecodeWordFromWord32_BitField_u32_6_25(this as *mut CodeStubAssembler, handler_word);
            let module = CodeStubAssembler::LoadObjectField_Module(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                )),
                offset_of!(JSModuleNamespace, module_) as i32,
            );
            let exports = CodeStubAssembler::LoadObjectField_ObjectHashTable(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Module(module),
                offset_of!(Module, exports_) as i32,
            );
            let cell = CodeAssembler_CheckedNode_Object_1::to_TNode_Cell_Cell(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadFixedArrayElement_UintPtrT(
                    this as *mut CodeStubAssembler,
                    TNode_FixedArray::new_ObjectHashTable(exports),
                    index,
                    0,
                    check_bounds::kAlways,
                ),
                rt::EMPTY.as_ptr(),
            ));
            // The handler is only installed for exports that exist.
            let value = CodeStubAssembler::LoadCellValue(this as *mut CodeStubAssembler, cell);
            let mut is_the_hole = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut is_the_hole,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _is_the_hole = rt::guard(&raw mut is_the_hole);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsTdzHole(
                    this as *mut CodeStubAssembler,
                    value,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5d4a3.p() }),
                )),
                &raw mut is_the_hole,
                goto_hint::kNone,
            );
            ExitPoint::Return(exit_point, value);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_the_hole);
            ExitPoint::ReturnCallRuntime_TNode_Object(
                exit_point,
                Runtime::kThrowReferenceError,
                AccessorAssembler_LazyLoadICParameters::context(p),
                AccessorAssembler_LazyLoadICParameters::name(p),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, rebox_double);
        ExitPoint::Return(
            exit_point,
            TNode_Object::new_HeapNumber(CodeStubAssembler::AllocateHeapNumberWithValue(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_Float64T::value(var_double_value),
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1074 {
    pub ic_mode: *mut AccessorAssembler_ICMode,
    pub p: *mut *const AccessorAssembler_LazyLoadICParameters,
}

impl AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1074 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Object {
        if *(*this).ic_mode == accessor_assembler_ic_mode::kGlobalIC {
            TNode_Object::new_JSAny(AccessorAssembler_LazyLoadICParameters::receiver(*(*this).p))
        } else {
            TNode_Object::new_JSAny(AccessorAssembler_LazyLoadICParameters::lookup_start_object(*(*this).p))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1085 {
    pub holder: *mut TNode_Object,
}

impl AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1085 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Object { *(*this).holder }
}

impl AccessorAssembler {
    pub unsafe fn HandleLoadICSmiHandlerHasNamedCase(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        holder: TNode_Object,
        handler_kind: TNode_Uint32T,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        ic_mode: AccessorAssembler_ICMode,
    ) {
        let mut return_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_true,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_true = rt::guard(&raw mut return_true);
        let mut return_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_false,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_false = rt::guard(&raw mut return_false);
        let mut return_lookup = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_lookup,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_lookup = rt::guard(&raw mut return_lookup);
        let mut normal = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut normal,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _normal = rt::guard(&raw mut normal);
        let mut global = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut global,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _global = rt::guard(&raw mut global);
        let mut slow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut slow,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _slow = rt::guard(&raw mut slow);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kField,
                )),
            )),
            &raw mut return_true,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kConstantFromPrototype,
                )),
            )),
            &raw mut return_true,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kNonExistent,
                )),
            )),
            &raw mut return_false,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kNormal,
                )),
            )),
            &raw mut normal,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kAccessorFromPrototype,
                )),
            )),
            &raw mut return_true,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kNativeDataProperty,
                )),
            )),
            &raw mut return_true,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kApiGetter,
                )),
            )),
            &raw mut return_true,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kSlow,
                )),
            )),
            &raw mut slow,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(handler_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kGlobal,
                )),
            )),
            &raw mut global,
            &raw mut return_lookup,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_true);
        ExitPoint::Return(
            exit_point,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_false);
        ExitPoint::Return(
            exit_point,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_lookup);
        ExitPoint::ReturnCallBuiltin_TNode_JSAny_TNode_Object(
            exit_point,
            builtin::HasProperty,
            AccessorAssembler_LazyLoadICParameters::context(p),
            AccessorAssembler_LazyLoadICParameters::receiver(p),
            AccessorAssembler_LazyLoadICParameters::name(p),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut normal);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"has_normal".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d7457.p() }),
                ),
            );
            let properties = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadSlowProperties(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(
                            &mut CodeAssembler::Cast_Object(
                                &raw mut (*this).base.base_CodeAssembler,
                                holder,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_name_index, &raw mut (*this).base.base_CodeAssembler);
            let _var_name_index = rt::guard(&raw mut var_name_index);
            let mut found = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut found,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _found = rt::guard(&raw mut found);
            CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                this as *mut CodeStubAssembler,
                properties,
                CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LazyLoadICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                )),
                &raw mut found,
                &raw mut var_name_index,
                miss,
                CodeStubAssembler::kFindExisting,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut found);
            ExitPoint::Return(
                exit_point,
                TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut global);
        // Ensure the property cell doesn't contain the hole.
        let value = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                holder,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(PropertyCell, value_) as i32,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsPropertyCellHole(
                this as *mut CodeStubAssembler,
                value,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_40f3c.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        ExitPoint::Return(
            exit_point,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut slow);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"load_slow".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_52a29.p() }),
            ),
        );
        if ic_mode == accessor_assembler_ic_mode::kGlobalIC {
            ExitPoint::ReturnCallRuntime_TNode_Object_d7ac(
                exit_point,
                Runtime::kLoadGlobalIC_Slow,
                AccessorAssembler_LazyLoadICParameters::context(p),
                AccessorAssembler_LazyLoadICParameters::name(p),
                AccessorAssembler_LazyLoadICParameters::slot(p),
                AccessorAssembler_LazyLoadICParameters::vector(p),
            );
        } else {
            ExitPoint::ReturnCallRuntime_TNode_JSAny_TNode_Object(
                exit_point,
                Runtime::kHasProperty,
                AccessorAssembler_LazyLoadICParameters::context(p),
                AccessorAssembler_LazyLoadICParameters::receiver(p),
                AccessorAssembler_LazyLoadICParameters::name(p),
            );
        }
    }

    // Performs actions common to both load and store handlers:
    // 1. Checks prototype validity cell.
    // 2. If |on_code_handler| is provided, then it checks if the sub handler is
    //    a smi or code and if it's a code then it calls |on_code_handler| to
    //    generate a code that handles Code handlers.
    //    If |on_code_handler| is not provided, then only smi sub handler are
    //    expected.
    // 3. Does access check on lookup start object if
    //    ICHandler::DoAccessCheckOnLookupStartObjectBits bit is set in the smi
    //    handler.
    // 4. Does dictionary lookup on receiver if
    //    ICHandler::LookupOnLookupStartObjectBits bit is set in the smi handler. If
    //    |on_found_on_lookup_start_object| is provided then it calls it to
    //    generate a code that handles the "found on receiver case" or just misses
    //    if the |on_found_on_lookup_start_object| is not provided.
    // 5. Falls through in a case of a smi handler which is returned from this
    //    function (tagged!).
    // TODO(ishell): Remove templatezation once we move common bits from
    // Load/StoreHandler to the base class.
    pub unsafe fn HandleProtoHandler_LoadHandler_LazyLoadICParameters(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        handler: TNode_DataHandler,
        on_code_handler: *const __Cr_function_fn_963e8,
        on_found_on_lookup_start_object: *const __Cr_function_fn_98549,
        miss: *mut CodeAssemblerLabel,
        ic_mode: AccessorAssembler_ICMode,
    ) -> TNode_Object {
        //
        // Check prototype validity cell.
        //
        let mut validity_cell_value = TNode_MaybeObject::new();
        let maybe_validity_cell = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_DataHandler(handler),
            offset_of!(LoadHandler, base.validity_cell_) as i32,
        );
        validity_cell_value = Self::CheckPrototypeValidityCell(this, maybe_validity_cell, miss);
        //
        // Check smi handler bits.
        //
        let smi_or_code_handler = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_DataHandler(handler),
            offset_of!(LoadHandler, base.smi_handler_) as i32,
        );
        if __Cr_function_fn_963e8::to_bool(on_code_handler) {
            let mut if_smi_handler = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_smi_handler,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_smi_handler = rt::guard(&raw mut if_smi_handler);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(smi_or_code_handler),
                )),
                &raw mut if_smi_handler,
                goto_hint::kNone,
            );
            let code = Self::CastToCode(this, TNode_MaybeObject::new_Object(smi_or_code_handler));
            __Cr_function_fn_963e8::call(on_code_handler, code);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_smi_handler);
        }
        let handler_flags = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                smi_or_code_handler,
                rt::EMPTY.as_ptr(),
            )),
        );
        // Lookup on receiver and access checks are not necessary for global ICs
        // because in the former case the validity cell check guards modifications
        // of the global object and the latter is not applicable to the global
        // object.
        let mask = (BitField_bool_5_1::kMask | BitField_bool_4_1::kMask) as i32;
        if ic_mode != accessor_assembler_ic_mode::kGlobalIC {
            let mut done = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut done,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _done = rt::guard(&raw mut done);
            let mut if_do_access_check = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_do_access_check,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_do_access_check = rt::guard(&raw mut if_do_access_check);
            let mut if_lookup_on_lookup_start_object = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_lookup_on_lookup_start_object,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_lookup_on_lookup_start_object = rt::guard(&raw mut if_lookup_on_lookup_start_object);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsClearWord(
                    this as *mut CodeStubAssembler,
                    TNode_WordT::new_IntPtrT(handler_flags),
                    mask as u32,
                )),
                &raw mut done,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord_BitField_bool_4_1(
                    this as *mut CodeStubAssembler,
                    TNode_WordT::new_IntPtrT(handler_flags),
                )),
                &raw mut if_do_access_check,
                &raw mut if_lookup_on_lookup_start_object,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_do_access_check);
            // The expected native context is stored as a weak reference in
            // the validity cell and validity cell check guarantees that it's not
            // cleared.
            let expected_native_context = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NativeContext_NativeContext(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::GetHeapObjectAssumeWeak(this as *mut CodeStubAssembler, validity_cell_value),
                    rt::EMPTY.as_ptr(),
                ),
            );
            Self::EmitAccessCheck(
                this,
                expected_native_context,
                AccessorAssembler_LazyLoadICParameters::context(p),
                TNode_Object::new_JSAny(AccessorAssembler_LazyLoadICParameters::lookup_start_object(p)),
                &raw mut done,
                miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_lookup_on_lookup_start_object);
            {
                let properties = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::LoadSlowProperties(
                            this as *mut CodeStubAssembler,
                            CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSReceiver_JSReceiver(
                                &mut CodeAssembler::Cast_JSAny(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    AccessorAssembler_LazyLoadICParameters::lookup_start_object(p),
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
                TypedCodeAssemblerVariable_IntPtrT::ctor(
                    &raw mut var_name_index,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_name_index = rt::guard(&raw mut var_name_index);
                let mut found = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                    &raw mut found,
                    &raw mut (*this).base.base_CodeAssembler,
                    &raw mut var_name_index as *mut CodeAssemblerVariable,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _found = rt::guard(&raw mut found);
                CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                    this as *mut CodeStubAssembler,
                    properties,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_LazyLoadICParameters::name(p),
                        rt::EMPTY.as_ptr(),
                    )),
                    &raw mut found,
                    &raw mut var_name_index,
                    &raw mut done,
                    CodeStubAssembler::kFindExisting,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut found);
                if __Cr_function_fn_98549::to_bool(on_found_on_lookup_start_object) {
                    __Cr_function_fn_98549::call(
                        on_found_on_lookup_start_object,
                        properties,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index),
                    );
                } else {
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, miss);
                }
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        }
        smi_or_code_handler
    }

    pub unsafe fn HandleProtoHandler_StoreHandler_StoreICParameters(
        this: *mut Self,
        p: *const AccessorAssembler_StoreICParameters,
        handler: TNode_DataHandler,
        on_code_handler: *const __Cr_function_fn_963e8,
        on_found_on_lookup_start_object: *const __Cr_function_fn_98549,
        miss: *mut CodeAssemblerLabel,
        ic_mode: AccessorAssembler_ICMode,
    ) -> TNode_Object {
        //
        // Check prototype validity cell.
        //
        let mut validity_cell_value = TNode_MaybeObject::new();
        let maybe_validity_cell = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_DataHandler(handler),
            offset_of!(StoreHandler, base.validity_cell_) as i32,
        );
        validity_cell_value = Self::CheckPrototypeValidityCell(this, maybe_validity_cell, miss);
        //
        // Check smi handler bits.
        //
        let smi_or_code_handler = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_DataHandler(handler),
            offset_of!(StoreHandler, base.smi_handler_) as i32,
        );
        if __Cr_function_fn_963e8::to_bool(on_code_handler) {
            let mut if_smi_handler = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_smi_handler,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_smi_handler = rt::guard(&raw mut if_smi_handler);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(smi_or_code_handler),
                )),
                &raw mut if_smi_handler,
                goto_hint::kNone,
            );
            let code = Self::CastToCode(this, TNode_MaybeObject::new_Object(smi_or_code_handler));
            __Cr_function_fn_963e8::call(on_code_handler, code);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_smi_handler);
        }
        let handler_flags = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                smi_or_code_handler,
                rt::EMPTY.as_ptr(),
            )),
        );
        // Lookup on receiver and access checks are not necessary for global ICs
        // because in the former case the validity cell check guards modifications
        // of the global object and the latter is not applicable to the global
        // object.
        let mask = (BitField_bool_5_1::kMask | BitField_bool_4_1::kMask) as i32;
        if ic_mode != accessor_assembler_ic_mode::kGlobalIC {
            let mut done = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut done,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _done = rt::guard(&raw mut done);
            let mut if_do_access_check = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_do_access_check,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_do_access_check = rt::guard(&raw mut if_do_access_check);
            let mut if_lookup_on_lookup_start_object = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_lookup_on_lookup_start_object,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_lookup_on_lookup_start_object = rt::guard(&raw mut if_lookup_on_lookup_start_object);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsClearWord(
                    this as *mut CodeStubAssembler,
                    TNode_WordT::new_IntPtrT(handler_flags),
                    mask as u32,
                )),
                &raw mut done,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord_BitField_bool_4_1(
                    this as *mut CodeStubAssembler,
                    TNode_WordT::new_IntPtrT(handler_flags),
                )),
                &raw mut if_do_access_check,
                &raw mut if_lookup_on_lookup_start_object,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_do_access_check);
            // The expected native context is stored as a weak reference in
            // the validity cell and validity cell check guarantees that it's not
            // cleared.
            let expected_native_context = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NativeContext_NativeContext(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::GetHeapObjectAssumeWeak(this as *mut CodeStubAssembler, validity_cell_value),
                    rt::EMPTY.as_ptr(),
                ),
            );
            Self::EmitAccessCheck(
                this,
                expected_native_context,
                AccessorAssembler_StoreICParameters::context(p),
                AccessorAssembler_StoreICParameters::lookup_start_object(p),
                &raw mut done,
                miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_lookup_on_lookup_start_object);
            {
                let properties = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::LoadSlowProperties(
                            this as *mut CodeStubAssembler,
                            CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(
                                &mut CodeAssembler::Cast_Object(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    AccessorAssembler_StoreICParameters::lookup_start_object(p),
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
                TypedCodeAssemblerVariable_IntPtrT::ctor(
                    &raw mut var_name_index,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_name_index = rt::guard(&raw mut var_name_index);
                let mut found = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                    &raw mut found,
                    &raw mut (*this).base.base_CodeAssembler,
                    &raw mut var_name_index as *mut CodeAssemblerVariable,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _found = rt::guard(&raw mut found);
                CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                    this as *mut CodeStubAssembler,
                    properties,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::name(p),
                        rt::EMPTY.as_ptr(),
                    )),
                    &raw mut found,
                    &raw mut var_name_index,
                    &raw mut done,
                    CodeStubAssembler::kFindExisting,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut found);
                if __Cr_function_fn_98549::to_bool(on_found_on_lookup_start_object) {
                    __Cr_function_fn_98549::call(
                        on_found_on_lookup_start_object,
                        properties,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index),
                    );
                } else {
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, miss);
                }
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        }
        smi_or_code_handler
    }

    pub unsafe fn HandleLoadICProtoHandler(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        handler: TNode_DataHandler,
        var_holder: *mut TypedCodeAssemblerVariable_Object,
        var_smi_handler: *mut TypedCodeAssemblerVariable_MaybeObject,
        if_smi_handler: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        ic_mode: AccessorAssembler_ICMode,
        access_mode: AccessorAssembler_LoadAccessMode,
    ) {
        let smi_handler: TNode_Smi = {
            rt::temp!(t_2, __Cr_function_fn_963e8);
            rt::large_temp!(t_1, __Cr_function_fn_98549);
            *t_2.p() = __Cr_function_fn_963e8::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                Self::HandleProtoHandler_LoadHandler_LazyLoadICParameters(
                    this,
                    p,
                    handler,
                    t_2.live(),
                    {
                        __Cr_function_fn_98549::__Cr_ctor_Lambda_void_Lambda_647_6c94e(
                            t_1.p(),
                            AccessorAssembler_HandleLoadICProtoHandler_Lambda {
                                this_: this,
                                access_mode,
                                exit_point,
                                p,
                                var_holder,
                                miss,
                            },
                        );
                        t_1.live()
                    },
                    miss,
                    ic_mode,
                ),
                rt::EMPTY.as_ptr(),
            ))
        };
        let maybe_holder_or_constant = Self::LoadHandlerDataField(this, handler, 1);
        let mut load_from_cached_holder = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut load_from_cached_holder,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _load_from_cached_holder = rt::guard(&raw mut load_from_cached_holder);
        let mut is_smi = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_smi,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_smi = rt::guard(&raw mut is_smi);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                maybe_holder_or_constant,
            )),
            &raw mut is_smi,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_MaybeObject(maybe_holder_or_constant),
                TNode_0ae0::new_ReadOnly_Null(CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_20a5f.p() }),
            )),
            &raw mut done,
            &raw mut load_from_cached_holder,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_smi);
        if access_mode == accessor_assembler_load_access_mode::kHas {
            ExitPoint::Return(
                exit_point,
                TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
            );
        } else {
            ExitPoint::Return(
                exit_point,
                CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    maybe_holder_or_constant,
                    rt::EMPTY.as_ptr(),
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut load_from_cached_holder);
        let holder = CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
            this as *mut CodeStubAssembler,
            maybe_holder_or_constant,
            miss,
        );
        TypedCodeAssemblerVariable_Object::op_assign(var_holder, TNode_Object::new_HeapObject(holder));
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        TypedCodeAssemblerVariable_MaybeObject::op_assign(var_smi_handler, TNode_MaybeObject::new_Smi(smi_handler));
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_smi_handler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_HandleLoadICProtoHandler_Lambda {
    pub this_: *mut AccessorAssembler,
    pub access_mode: AccessorAssembler_LoadAccessMode,
    pub exit_point: *mut ExitPoint,
    pub p: *const AccessorAssembler_LazyLoadICParameters,
    pub var_holder: *mut TypedCodeAssemblerVariable_Object,
    pub miss: *mut CodeAssemblerLabel,
}

impl AccessorAssembler_HandleLoadICProtoHandler_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, properties: TNode_NameDictionary, name_index: TNode_IntPtrT) {
        if (*this).access_mode == accessor_assembler_load_access_mode::kHas {
            ExitPoint::Return(
                (*this).exit_point,
                TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(
                    (*this).this_ as *mut CodeStubAssembler,
                )),
            );
        } else {
            let mut var_details = rt::room!(TypedCodeAssemblerVariable_Uint32T);
            TypedCodeAssemblerVariable_Uint32T::ctor(
                &raw mut var_details,
                &raw mut (*(*this).this_).base.base_CodeAssembler,
            );
            let _var_details = rt::guard(&raw mut var_details);
            let mut var_value = rt::room!(TypedCodeAssemblerVariable_Object);
            TypedCodeAssemblerVariable_Object::ctor(
                &raw mut var_value,
                &raw mut (*(*this).this_).base.base_CodeAssembler,
            );
            let _var_value = rt::guard(&raw mut var_value);
            CodeStubAssembler::LoadPropertyFromDictionary_NameDictionary(
                (*this).this_ as *mut CodeStubAssembler,
                properties,
                name_index,
                &raw mut var_details,
                &raw mut var_value,
            );
            let expected_receiver_mode: CodeStubAssembler_ExpectedReceiverMode =
                if AccessorAssembler_LazyLoadICParameters::IsLoadSuperIC((*this).p) {
                    CodeStubAssembler::kExpectingAnyReceiver
                } else {
                    CodeStubAssembler::kExpectingJSReceiver
                };
            let value = CodeStubAssembler::CallGetterIfAccessorAndBailoutOnLazyClosures(
                (*this).this_ as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_Object::value(&raw const var_value),
                optional_TNode_JSReceiver::new_CheckedNode_Object_1_0(&mut CodeAssembler::Cast_Object(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_Object::value((*this).var_holder),
                    rt::EMPTY.as_ptr(),
                )),
                TypedCodeAssemblerVariable_Uint32T::value(&raw const var_details),
                AccessorAssembler_LazyLoadICParameters::context((*this).p),
                AccessorAssembler_LazyLoadICParameters::receiver((*this).p),
                expected_receiver_mode,
                AccessorAssembler_LazyLoadICParameters::name((*this).p),
                (*this).miss,
                CodeStubAssembler::kCallJSGetterDontUseCachedName,
            );
            ExitPoint::Return((*this).exit_point, value);
        }
    }
}

impl AccessorAssembler {
    pub unsafe fn EmitAccessCheck(
        this: *mut Self,
        expected_native_context: TNode_NativeContext,
        context: TNode_Context,
        lookup_start_object: TNode_Object,
        can_access: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
    ) {
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_NativeContext(expected_native_context),
                TNode_0ae0::new_NativeContext(native_context),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_48ca7.p() }),
            )),
            can_access,
            goto_hint::kNone,
        );
        // If the |lookup_start_object| is primitive then we have to take a slow
        // path because primitive maps are context-independent and thus the data
        // handler can encode the prototype chain state only for one native context
        // (namely for the |expected_native_context|) while the data handler can
        // be used in another native context via megamorphic stub cache.
        // TODO(ishell): consider jumping to |slow| case instead of |miss|.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(lookup_start_object),
            )),
            miss,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::JSAnyIsPrimitive(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            miss,
            goto_hint::kNone,
        );
        // For |lookup_start_object|s bound to a native context we can proceed
        // with comparing security tokens of current and expected native contexts.
        let expected_token = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode_Context::new_NativeContext(expected_native_context),
            Context::SECURITY_TOKEN_INDEX as i32,
        );
        let current_token = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode_Context::new_NativeContext(native_context),
            Context::SECURITY_TOKEN_INDEX as i32,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(expected_token),
                TNode_0ae0::new_Object(current_token),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6dc6a.p() }),
            )),
            can_access,
            miss,
            branch_hint::kNone,
        );
    }

    pub unsafe fn JumpIfDataProperty(
        this: *mut Self,
        details: TNode_Uint32T,
        writable: *mut CodeAssemblerLabel,
        readonly: *mut CodeAssemblerLabel,
    ) {
        if !readonly.is_null() {
            // Accessor properties never have the READ_ONLY attribute set.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Uint32T(details),
                    PropertyDetails::kAttributesReadOnlyMask as u32,
                )),
                readonly,
                goto_hint::kNone,
            );
        }
        let kind = CodeStubAssembler::DecodeWord32_BitField_PropertyKind_0_1(
            this as *mut CodeStubAssembler,
            TNode_Word32T::new_Uint32T(details),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    property_kind::kData,
                )),
            )),
            writable,
            goto_hint::kNone,
        );
    }

    pub unsafe fn HandleStoreICNativeDataProperty(
        this: *mut Self,
        p: *const AccessorAssembler_StoreICParameters,
        holder: TNode_HeapObject,
        handler_word: TNode_Word32T,
    ) {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"native_data_property_store".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_70a31.p() }),
            ),
        );
        let descriptor = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeStubAssembler::DecodeWordFromWord32_BitField_u32_6_10(
                this as *mut CodeStubAssembler,
                handler_word,
            )),
        );
        let accessor_info =
            CodeAssembler_CheckedNode_Object_1::to_TNode_AccessorInfo_AccessorInfo(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                Self::LoadDescriptorValue(
                    this,
                    CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, holder),
                    descriptor,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::TailCallRuntime_TNode_JSAny_620a(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kStoreCallbackProperty,
            TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
            AccessorAssembler_StoreICParameters::receiver(p),
            holder,
            accessor_info,
            AccessorAssembler_StoreICParameters::name(p),
            AccessorAssembler_StoreICParameters::value(p),
        );
    }

    pub unsafe fn HandleStoreICHandlerCase(
        this: *mut Self,
        p: *const AccessorAssembler_StoreICParameters,
        handler: TNode_MaybeObject,
        miss: *mut CodeAssemblerLabel,
        ic_mode: AccessorAssembler_ICMode,
        support_elements: AccessorAssembler_ElementSupport,
    ) {
        let mut if_smi_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_smi_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_smi_handler = rt::guard(&raw mut if_smi_handler);
        let mut if_nonsmi_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_nonsmi_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_nonsmi_handler = rt::guard(&raw mut if_nonsmi_handler);
        let mut if_proto_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_proto_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_proto_handler = rt::guard(&raw mut if_proto_handler);
        let mut call_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_handler = rt::guard(&raw mut call_handler);
        let mut store_transition_or_accessor = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut store_transition_or_accessor,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _store_transition_or_accessor = rt::guard(&raw mut store_transition_or_accessor);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(this as *mut CodeStubAssembler, handler)),
            &raw mut if_smi_handler,
            &raw mut if_nonsmi_handler,
            branch_hint::kNone,
        );
        let mut if_slow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_slow,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_slow = rt::guard(&raw mut if_slow);
        let mut if_generic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_generic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_generic = rt::guard(&raw mut if_generic);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_smi_handler);
        {
            let holder = TNode_Object::new_JSAny(AccessorAssembler_StoreICParameters::receiver(p));
            let handler_word = CodeStubAssembler::SmiToInt32(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_MaybeObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    handler,
                    rt::EMPTY.as_ptr(),
                )),
            );
            let mut if_fast_smi = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_fast_smi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_fast_smi = rt::guard(&raw mut if_fast_smi);
            let mut if_proxy = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_proxy,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_proxy = rt::guard(&raw mut if_proxy);
            let handler_kind = CodeStubAssembler::internal_DecodeWord32_BitField_Kind_0_4_TNode_Word32T_3321_f857b(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Int32T(handler_word),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Int32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(handler_kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kGlobalProxy,
                    )),
                )),
                &raw mut if_fast_smi,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(handler_kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kProxy,
                    )),
                )),
                &raw mut if_proxy,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(handler_kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kSlow,
                    )),
                )),
                &raw mut if_slow,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(handler_kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kGeneric,
                    )),
                )),
                &raw mut if_generic,
                goto_hint::kNone,
            );
            let properties = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadSlowProperties(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(
                            &mut CodeAssembler::Cast_Object(
                                &raw mut (*this).base.base_CodeAssembler,
                                holder,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_name_index, &raw mut (*this).base.base_CodeAssembler);
            let _var_name_index = rt::guard(&raw mut var_name_index);
            let mut dictionary_found = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut dictionary_found,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_name_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _dictionary_found = rt::guard(&raw mut dictionary_found);
            if AccessorAssembler_StoreICParameters::IsAnyDefineOwn(p) {
                CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                    this as *mut CodeStubAssembler,
                    properties,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::name(p),
                        rt::EMPTY.as_ptr(),
                    )),
                    &raw mut if_slow,
                    std::ptr::null_mut::<TypedCodeAssemblerVariable_IntPtrT>(),
                    miss,
                    CodeStubAssembler::kFindExisting,
                );
            } else {
                CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                    this as *mut CodeStubAssembler,
                    properties,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::name(p),
                        rt::EMPTY.as_ptr(),
                    )),
                    &raw mut dictionary_found,
                    &raw mut var_name_index,
                    miss,
                    CodeStubAssembler::kFindExisting,
                );
            }
            // When dealing with class fields defined with DefineKeyedOwnIC or
            // DefineNamedOwnIC, use the slow path to check the existing property.
            if !AccessorAssembler_StoreICParameters::IsAnyDefineOwn(p) {
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut dictionary_found);
                {
                    let mut if_constant = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut if_constant,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_constant = rt::guard(&raw mut if_constant);
                    let mut done = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut done,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _done = rt::guard(&raw mut done);
                    let details = CodeStubAssembler::LoadDetailsByKeyIndex_NameDictionary(
                        this as *mut CodeStubAssembler,
                        properties,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index),
                    );
                    // Check that the property is a writable data property (no accessor).
                    let kTypeAndReadOnlyMask =
                        (BitField_PropertyKind_0_1::kMask | PropertyDetails::kAttributesReadOnlyMask as u32) as i32;
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32(
                            this as *mut CodeStubAssembler,
                            TNode_Word32T::new_Uint32T(details),
                            kTypeAndReadOnlyMask as u32,
                        )),
                        miss,
                        goto_hint::kNone,
                    );
                    CodeStubAssembler::StoreValueByKeyIndex_NameDictionary(
                        this as *mut CodeStubAssembler,
                        properties,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index),
                        AccessorAssembler_StoreICParameters::value(p),
                        UPDATE_WRITE_BARRIER,
                    );
                    CodeAssembler::Return_TNode_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::value(p),
                    );
                }
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fast_smi);
            {
                let mut data = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut data,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _data = rt::guard(&raw mut data);
                let mut native_data_property = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut native_data_property,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _native_data_property = rt::guard(&raw mut native_data_property);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Uint32T(handler_kind),
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            store_handler_kind::kNativeDataProperty,
                        )),
                    )),
                    &raw mut native_data_property,
                    &raw mut data,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut native_data_property);
                Self::HandleStoreICNativeDataProperty(
                    this,
                    p,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            holder,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TNode_Word32T::new_Int32T(handler_word),
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut data);
                // Handle non-transitioning field stores.
                Self::HandleStoreICSmiHandlerCase(
                    this,
                    TNode_Word32T::new_Int32T(handler_word),
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        holder,
                        rt::EMPTY.as_ptr(),
                    )),
                    AccessorAssembler_StoreICParameters::value(p),
                    AccessorAssembler_StoreICParameters::mode(p),
                    miss,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_proxy);
            Self::HandleStoreToProxy(
                this,
                p,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSProxy_JSProxy(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                )),
                miss,
                support_elements,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_slow);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"store_slow".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_32fe7.p() }),
                ),
            );
            // The slow case calls into the runtime to complete the store without
            // causing an IC miss that would otherwise cause a transition to the
            // generic stub.
            if ic_mode == accessor_assembler_ic_mode::kGlobalIC {
                CodeAssembler::TailCallRuntime_TNode_Object_c8c4(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStoreGlobalIC_Slow,
                    TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::value(p),
                    AccessorAssembler_StoreICParameters::slot(p),
                    AccessorAssembler_StoreICParameters::vector(p),
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::name(p),
                );
            } else {
                let mut id: Runtime_FunctionId = 0;
                if AccessorAssembler_StoreICParameters::IsAnyDefineNamedOwn(p) {
                    id = Runtime::kDefineNamedOwnIC_Slow;
                } else if AccessorAssembler_StoreICParameters::IsDefineKeyedOwn(p) {
                    id = Runtime::kDefineKeyedOwnIC_Slow;
                } else {
                    id = Runtime::kKeyedStoreIC_Slow;
                }
                CodeAssembler::TailCallRuntime_TNode_Object_0f5e(
                    &raw mut (*this).base.base_CodeAssembler,
                    id,
                    TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::value(p),
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::name(p),
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_generic);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"store_generic".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_de28f.p() }),
                ),
            );
            CodeAssembler::TailCallBuiltin_TNode_JSAny_d15f(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::KeyedStoreIC_Megamorphic,
                TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                AccessorAssembler_StoreICParameters::receiver(p),
                AccessorAssembler_StoreICParameters::name(p),
                AccessorAssembler_StoreICParameters::value(p),
                AccessorAssembler_StoreICParameters::slot(p),
                AccessorAssembler_StoreICParameters::vector(p),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_nonsmi_handler);
        let ref_handler = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_HeapObjectReference_HeapObjectReference(
            &mut CodeAssembler::Cast_MaybeObject(&raw mut (*this).base.base_CodeAssembler, handler, rt::EMPTY.as_ptr()),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsWeakOrCleared_TNode_HeapObjectReference(
                this as *mut CodeStubAssembler,
                ref_handler,
            )),
            &raw mut store_transition_or_accessor,
            goto_hint::kNone,
        );
        let strong_handler = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_HeapObject_HeapObject(
            &mut CodeAssembler::Cast_MaybeObject(&raw mut (*this).base.base_CodeAssembler, handler, rt::EMPTY.as_ptr()),
        );
        let handler_map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, strong_handler);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCodeMap(
                this as *mut CodeStubAssembler,
                TNode_Object::new_Map(handler_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ca047.p() }),
            )),
            &raw mut call_handler,
            &raw mut if_proto_handler,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_proto_handler);
        // Note, although DefineOwnICs don't reqiure checking for prototype
        // chain modifications the proto handlers shape is still used for
        // StoreHandler::StoreElementTransition in order to store both Code
        // handler and transition target map.
        Self::HandleStoreICProtoHandler(
            this,
            p,
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_StoreHandler_StoreHandler(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    strong_handler,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            &raw mut if_slow,
            miss,
            ic_mode,
            support_elements,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut call_handler);
        let code_handler = Self::CastToCode(this, TNode_MaybeObject::new_HeapObject(strong_handler));
        CodeAssembler::TailCallStub_TNode_JSAny_fffa(
            &raw mut (*this).base.base_CodeAssembler,
            &StoreWithVectorDescriptor::new().base.base,
            code_handler,
            TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
            AccessorAssembler_StoreICParameters::receiver(p),
            AccessorAssembler_StoreICParameters::name(p),
            AccessorAssembler_StoreICParameters::value(p),
            AccessorAssembler_StoreICParameters::slot(p),
            AccessorAssembler_StoreICParameters::vector(p),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut store_transition_or_accessor);
        {
            let strong_handler = CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                this as *mut CodeStubAssembler,
                handler,
                miss,
            );
            let mut store_transition = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut store_transition,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _store_transition = rt::guard(&raw mut store_transition);
            let mut store_accessor = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut store_accessor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _store_accessor = rt::guard(&raw mut store_accessor);
            let strong_handler_map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, strong_handler);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsAccessorPairMap(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_Map(strong_handler_map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cb63f.p() }),
                )),
                &raw mut store_accessor,
                &raw mut store_transition,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut store_accessor);
            let pair = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_AccessorPair_AccessorPair(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    strong_handler,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let setter =
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadAccessorPairSetter(this as *mut CodeStubAssembler, pair),
                    rt::EMPTY.as_ptr(),
                ));
            // As long as this code path is not used for StoreSuperIC the receiver
            // is known to be neither undefined nor null.
            let mode: ConvertReceiverMode = convert_receiver_mode::kNotNullOrUndefined;
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_JSAny(CodeStubAssembler::CallFunction_TNode_Object(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_StoreICParameters::context(p),
                    setter,
                    mode,
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::value(p),
                )),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut store_transition);
            let map = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_HeapObject(
                &raw mut (*this).base.base_CodeAssembler,
                strong_handler,
                rt::EMPTY.as_ptr(),
            ));
            Self::HandleStoreICTransitionMapHandlerCase(
                this,
                p,
                map,
                miss,
                if AccessorAssembler_StoreICParameters::IsAnyDefineOwn(p) {
                    Self::kDontCheckPrototypeValidity
                } else {
                    Self::kCheckPrototypeValidity
                },
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_StoreICParameters::value(p),
            );
        }
    }

    pub unsafe fn HandleStoreICTransitionMapHandlerCase(
        this: *mut Self,
        p: *const AccessorAssembler_StoreICParameters,
        transition_map: TNode_Map,
        miss: *mut CodeAssemblerLabel,
        flags: AccessorAssembler_StoreTransitionMapFlags,
    ) {
        if (flags as i32 & Self::kCheckPrototypeValidity as i32) != 0 {
            let maybe_validity_cell = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Map(transition_map),
                offset_of!(Map, prototype_validity_cell_) as i32,
            );
            Self::CheckPrototypeValidityCell(this, maybe_validity_cell, miss);
        }
        let bitfield3 = CodeStubAssembler::LoadMapBitField3(this as *mut CodeStubAssembler, transition_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_24_1(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Uint32T(bitfield3),
            )),
            miss,
            goto_hint::kNone,
        );
        // Load last descriptor details.
        let nof = CodeStubAssembler::DecodeWordFromWord32_BitField_i32_10_10(
            this as *mut CodeStubAssembler,
            TNode_Word32T::new_Uint32T(bitfield3),
        );
        let descriptors = CodeStubAssembler::LoadMapDescriptors(this as *mut CodeStubAssembler, transition_map);
        let factor = CodeAssembler::IntPtrConstant(
            &raw mut (*this).base.base_CodeAssembler,
            DescriptorArray::kEntrySize as isize,
        );
        let last_key_index = CodeAssembler::UncheckedCast_IntPtrT_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::IntPtrAdd(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    DescriptorArray::ToKeyIndex(-1) as isize,
                )),
                CodeAssembler::IntPtrMul(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_UintPtrT(nof),
                    TNode_WordT::new_IntPtrT(factor),
                ),
            ),
        );
        if (flags as i32 & Self::kValidateTransitionHandler as i32) != 0 {
            let key = CodeStubAssembler::LoadKeyByKeyIndex(this as *mut CodeStubAssembler, descriptors, last_key_index);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Name(key),
                    TNode_0ae0::new_Object(AccessorAssembler_StoreICParameters::name(p)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c63ec.p() }),
                )),
                miss,
                goto_hint::kNone,
            );
        }
        let details =
            CodeStubAssembler::LoadDetailsByKeyIndex(this as *mut CodeStubAssembler, descriptors, last_key_index);
        if (flags as i32 & Self::kValidateTransitionHandler as i32) != 0 {
            // Follow transitions only in the following cases:
            // 1) name is a non-private symbol and attributes equal to NONE,
            // 2) name is a private symbol and attributes equal to DONT_ENUM.
            let mut attributes_ok = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut attributes_ok,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _attributes_ok = rt::guard(&raw mut attributes_ok);
            let kKindAndAttributesDontDeleteReadOnlyMask = (BitField_PropertyKind_0_1::kMask
                | PropertyDetails::kAttributesDontDeleteMask as u32
                | PropertyDetails::kAttributesReadOnlyMask as u32)
                as i32;
            // Both DontDelete and ReadOnly attributes must not be set and it has to be
            // a kData property.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Uint32T(details),
                    kKindAndAttributesDontDeleteReadOnlyMask as u32,
                )),
                miss,
                goto_hint::kNone,
            );
            // DontEnum attribute is allowed only for private symbols and vice versa.
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_BoolT(CodeStubAssembler::IsSetWord32(
                        this as *mut CodeStubAssembler,
                        TNode_Word32T::new_Uint32T(details),
                        PropertyDetails::kAttributesDontEnumMask as u32,
                    )),
                    TNode_Word32T::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                            &mut CodeAssembler::Cast_Object(
                                &raw mut (*this).base.base_CodeAssembler,
                                AccessorAssembler_StoreICParameters::name(p),
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    )),
                )),
                &raw mut attributes_ok,
                miss,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut attributes_ok);
        }
        Self::OverwriteExistingFastDataProperty(
            this,
            CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_StoreICParameters::receiver(p),
                rt::EMPTY.as_ptr(),
            )),
            transition_map,
            descriptors,
            last_key_index,
            details,
            AccessorAssembler_StoreICParameters::value(p),
            miss,
            true,
        );
    }

    pub unsafe fn UpdateMayHaveInterestingProperty(this: *mut Self, dict: TNode_NameDictionary, name: TNode_Name) {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"UpdateMayHaveInterestingProperty".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7d433.p() }),
            ),
        );
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsInterestingProperty(this as *mut CodeStubAssembler, name)),
            &raw mut done,
            goto_hint::kNone,
        );
        let mut flags = CodeStubAssembler::GetNameDictionaryFlags_NameDictionary(this as *mut CodeStubAssembler, dict);
        flags = CodeStubAssembler::SmiOr(
            this as *mut CodeStubAssembler,
            flags,
            CodeAssembler::SmiConstant(
                &raw mut (*this).base.base_CodeAssembler,
                BitField_bool_0_1::encode(true) as i32,
            ),
        );
        CodeStubAssembler::SetNameDictionaryFlags_NameDictionary(this as *mut CodeStubAssembler, dict, flags);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
    }

    pub unsafe fn CheckFieldType(
        this: *mut Self,
        descriptors: TNode_DescriptorArray,
        name_index: TNode_IntPtrT,
        representation: TNode_Word32T,
        value: TNode_Object,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let mut r_smi = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut r_smi,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _r_smi = rt::guard(&raw mut r_smi);
        let mut r_double = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut r_double,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _r_double = rt::guard(&raw mut r_double);
        let mut r_heapobject = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut r_heapobject,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _r_heapobject = rt::guard(&raw mut r_heapobject);
        let mut all_fine = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut all_fine,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _all_fine = rt::guard(&raw mut all_fine);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                representation,
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    Representation::kSmi as i32,
                )),
            )),
            &raw mut r_smi,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                representation,
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    Representation::kDouble as i32,
                )),
            )),
            &raw mut r_double,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                representation,
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    Representation::kHeapObject as i32,
                )),
            )),
            &raw mut r_heapobject,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                representation,
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    Representation::kNone as i32,
                )),
            )),
            bailout,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut all_fine);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut r_smi);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(value),
            )),
            &raw mut all_fine,
            bailout,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut r_double);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(value),
            )),
            &raw mut all_fine,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut all_fine,
            bailout,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut r_heapobject);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(value),
            )),
            bailout,
            goto_hint::kNone,
        );
        let field_type =
            CodeStubAssembler::LoadFieldTypeByKeyIndex(this as *mut CodeStubAssembler, descriptors, name_index);
        let kAnyType: usize = FieldType::Any().base.base.ptr();
        // FieldType::Any can hold any value.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_MaybeObject(field_type),
                TNode_0ae0::new_Object(CodeAssembler::BitcastWordToTagged(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kAnyType as isize,
                    )),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a16bb.p() }),
            )),
            &raw mut all_fine,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_Map(CodeStubAssembler::LoadMap(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                            &mut CodeAssembler::Cast_Object(
                                &raw mut (*this).base.base_CodeAssembler,
                                value,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    )),
                )),
                TNode_0ae0::new_MaybeObject(field_type),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_03238.p() }),
            )),
            &raw mut all_fine,
            bailout,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut all_fine);
    }

    pub unsafe fn IsPropertyDetailsConst(this: *mut Self, details: TNode_Uint32T) -> TNode_BoolT {
        CodeAssembler::Word32Equal_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Uint32T(CodeStubAssembler::DecodeWord32_BitField_PropertyConstness_1_1(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Uint32T(details),
            )),
            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                property_constness::kConst,
            )),
        )
    }

    pub unsafe fn OverwriteExistingFastDataProperty(
        this: *mut Self,
        object: TNode_HeapObject,
        object_map: TNode_Map,
        descriptors: TNode_DescriptorArray,
        descriptor_name_index: TNode_IntPtrT,
        details: TNode_Uint32T,
        value: TNode_Object,
        slow: *mut CodeAssemblerLabel,
        do_transitioning_store: bool,
    ) {
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let mut if_field = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_field,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_field = rt::guard(&raw mut if_field);
        let mut if_descriptor = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_descriptor,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_descriptor = rt::guard(&raw mut if_descriptor);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(CodeStubAssembler::DecodeWord32_BitField_PropertyLocation_5_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Uint32T(details),
                )),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    property_location::kField,
                )),
            )),
            &raw mut if_field,
            &raw mut if_descriptor,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_field);
        {
            let representation = CodeStubAssembler::DecodeWord32_BitField_u32_6_3(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Uint32T(details),
            );
            Self::CheckFieldType(
                this,
                descriptors,
                descriptor_name_index,
                TNode_Word32T::new_Uint32T(representation),
                value,
                slow,
            );
            let field_word_offset = CodeStubAssembler::DecodeWordFromWord32_BitField_u16_19_11(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Uint32T(details),
            );
            let is_in_object = CodeStubAssembler::IsSetWord32_BitField_bool_30_1(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Uint32T(details),
            );
            let mut inobject = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut inobject,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _inobject = rt::guard(&raw mut inobject);
            let mut backing_store = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut backing_store,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _backing_store = rt::guard(&raw mut backing_store);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(is_in_object),
                &raw mut inobject,
                &raw mut backing_store,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut inobject);
            {
                let field_offset = CodeAssembler::Signed(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_UintPtrT(CodeStubAssembler::TimesTaggedSize_TNode_UintPtrT(
                        this as *mut CodeStubAssembler,
                        field_word_offset,
                    )),
                );
                let mut tagged_rep = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut tagged_rep,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _tagged_rep = rt::guard(&raw mut tagged_rep);
                let mut double_rep = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut double_rep,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _double_rep = rt::guard(&raw mut double_rep);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Uint32T(representation),
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            Representation::kDouble as i32,
                        )),
                    )),
                    &raw mut double_rep,
                    &raw mut tagged_rep,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut double_rep);
                let double_value = CodeStubAssembler::ChangeNumberToFloat64(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_Number_Number(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        value,
                        rt::EMPTY.as_ptr(),
                    )),
                );
                if do_transitioning_store {
                    let heap_number =
                        CodeStubAssembler::AllocateHeapNumberWithValue(this as *mut CodeStubAssembler, double_value);
                    CodeStubAssembler::StoreMap(this as *mut CodeStubAssembler, object, object_map);
                    CodeStubAssembler::StoreObjectField_TNode_HeapObject_TNode_IntPtrT_TNode_Object(
                        this as *mut CodeStubAssembler,
                        object,
                        field_offset,
                        TNode_Object::new_HeapNumber(heap_number),
                    );
                } else {
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(Self::IsPropertyDetailsConst(this, details)),
                        slow,
                        goto_hint::kNone,
                    );
                    let heap_number =
                        CodeAssembler_CheckedNode_Object_1::to_TNode_7ba5_7cb7(&mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
                                this as *mut CodeStubAssembler,
                                object,
                                field_offset,
                            ),
                            rt::EMPTY.as_ptr(),
                        ));
                    CodeStubAssembler::StoreHeapNumberValue(this as *mut CodeStubAssembler, heap_number, double_value);
                    // Migrate UninitializedHeapNumber to mutable HeapNumber.
                    CodeStubAssembler::StoreMapNoWriteBarrier(
                        this as *mut CodeStubAssembler,
                        TNode_HeapObject::new_2fe5(heap_number),
                        root_index::kHeapNumberMap,
                    );
                }
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut tagged_rep);
                if do_transitioning_store {
                    CodeStubAssembler::StoreMap(this as *mut CodeStubAssembler, object, object_map);
                } else {
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(Self::IsPropertyDetailsConst(this, details)),
                        slow,
                        goto_hint::kNone,
                    );
                }
                CodeStubAssembler::StoreObjectField_TNode_HeapObject_TNode_IntPtrT_TNode_Object(
                    this as *mut CodeStubAssembler,
                    object,
                    field_offset,
                    value,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut backing_store);
            // TODO(leszeks): The field_word_offset already represents the offset
            // inside the property array, we could do a direct (scaled) access to the
            // property array.
            let backing_store_index = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::IntPtrSub(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_UintPtrT(field_word_offset),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        (PropertyArray::OffsetOfDataStart_PropertyArray() / kTaggedSize) as isize,
                    )),
                ),
            );
            if do_transitioning_store {
                let mut var_value = rt::room!(TypedCodeAssemblerVariable_Object);
                TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
                    &raw mut var_value,
                    value,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_value = rt::guard(&raw mut var_value);
                {
                    let mut cont = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut cont,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _cont = rt::guard(&raw mut cont);
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode_Word32T::new_Uint32T(representation),
                            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                                &raw mut (*this).base.base_CodeAssembler,
                                Representation::kDouble as i32,
                            )),
                        )),
                        &raw mut cont,
                        goto_hint::kNone,
                    );
                    let double_value = CodeStubAssembler::ChangeNumberToFloat64(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_Number_Number(&mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        )),
                    );
                    TypedCodeAssemblerVariable_Object::op_assign(
                        &raw mut var_value,
                        TNode_Object::new_HeapNumber(CodeStubAssembler::AllocateHeapNumberWithValue(
                            this as *mut CodeStubAssembler,
                            double_value,
                        )),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut cont);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut cont);
                }
                let properties = Self::ExtendPropertiesBackingStore(this, object, backing_store_index);
                CodeStubAssembler::StorePropertyArrayElement(
                    this as *mut CodeStubAssembler,
                    properties,
                    backing_store_index,
                    TypedCodeAssemblerVariable_Object::value(&raw const var_value),
                );
                CodeStubAssembler::StoreMap(this as *mut CodeStubAssembler, object, object_map);
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            } else {
                let mut tagged_rep = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut tagged_rep,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _tagged_rep_2 = rt::guard(&raw mut tagged_rep);
                let mut double_rep = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut double_rep,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _double_rep_2 = rt::guard(&raw mut double_rep);
                let properties = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_PropertyArray_PropertyArray(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::LoadFastProperties(
                            this as *mut CodeStubAssembler,
                            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSReceiver_JSReceiver(
                                &mut CodeAssembler::Cast_HeapObject(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    object,
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                            true,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Uint32T(representation),
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            Representation::kDouble as i32,
                        )),
                    )),
                    &raw mut double_rep,
                    &raw mut tagged_rep,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut double_rep);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(Self::IsPropertyDetailsConst(this, details)),
                    slow,
                    goto_hint::kNone,
                );
                let heap_number =
                    CodeAssembler_CheckedNode_Object_1::to_TNode_7ba5_7cb7(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::LoadPropertyArrayElement(
                            this as *mut CodeStubAssembler,
                            properties,
                            backing_store_index,
                        ),
                        rt::EMPTY.as_ptr(),
                    ));
                let double_value = CodeStubAssembler::ChangeNumberToFloat64(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_Number_Number(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        value,
                        rt::EMPTY.as_ptr(),
                    )),
                );
                CodeStubAssembler::StoreHeapNumberValue(this as *mut CodeStubAssembler, heap_number, double_value);
                // Migrate UninitializedHeapNumber to mutable HeapNumber.
                CodeStubAssembler::StoreMapNoWriteBarrier(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_2fe5(heap_number),
                    root_index::kHeapNumberMap,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut tagged_rep);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(Self::IsPropertyDetailsConst(this, details)),
                    slow,
                    goto_hint::kNone,
                );
                CodeStubAssembler::StorePropertyArrayElement(
                    this as *mut CodeStubAssembler,
                    properties,
                    backing_store_index,
                    value,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_descriptor);
        // Check that constant matches value.
        let constant =
            CodeStubAssembler::LoadValueByKeyIndex(this as *mut CodeStubAssembler, descriptors, descriptor_name_index);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(value),
                TNode_0ae0::new_Object(constant),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f82f4.p() }),
            )),
            slow,
            goto_hint::kNone,
        );
        if do_transitioning_store {
            CodeStubAssembler::StoreMap(this as *mut CodeStubAssembler, object, object_map);
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
    }

    pub unsafe fn CheckPrototypeValidityCell(
        this: *mut Self,
        maybe_validity_cell: TNode_Object,
        miss: *mut CodeAssemblerLabel,
    ) -> TNode_MaybeObject {
        let mut var_cell_value = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
        TypedCodeAssemblerVariable_MaybeObject::ctor_TNode_MaybeObject(
            &raw mut var_cell_value,
            TNode_MaybeObject::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                &raw mut (*this).base.base_CodeAssembler,
                Map::kNoValidityCellSentinel,
            )),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_cell_value = rt::guard(&raw mut var_cell_value);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(maybe_validity_cell),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut (*this).base.base_CodeAssembler,
                    Map::kNoValidityCellSentinel,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_489ea.p() }),
            )),
            &raw mut done,
            goto_hint::kNone,
        );
        let cell_value = TNode_MaybeObject::new_d3f1(TorqueGeneratedExportedMacrosAssembler::LoadCellMaybeValue(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Cell_Cell(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_validity_cell,
                rt::EMPTY.as_ptr(),
            )),
        ));
        TypedCodeAssemblerVariable_MaybeObject::op_assign(&raw mut var_cell_value, cell_value);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_MaybeObject(cell_value),
                TNode_0ae0::new_MaybeObject(CodeStubAssembler::PrototypeChainInvalidConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_779d5.p() }),
            )),
            miss,
            &raw mut done,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_cell_value)
    }

    pub unsafe fn HandleStoreICProtoHandler(
        this: *mut Self,
        p: *const AccessorAssembler_StoreICParameters,
        handler: TNode_StoreHandler,
        slow: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
        ic_mode: AccessorAssembler_ICMode,
        support_elements: AccessorAssembler_ElementSupport,
    ) {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"HandleStoreICProtoHandler".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a2371.p() }),
            ),
        );
        let mut on_code_handler = __Cr_function_fn_963e8::new();
        let _on_code_handler = rt::guard(&raw mut on_code_handler);
        if support_elements as i32 == Self::kSupportElements as i32 {
            // Code sub-handlers are expected only in KeyedStoreICs.
            __Cr_function_fn_963e8::op_assign_Lambda_void(
                &raw mut on_code_handler,
                &mut AccessorAssembler_HandleStoreICProtoHandler_Lambda_2033 { this_: this, handler, p, miss },
            );
        }
        let smi_handler: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_98549);
            Self::HandleProtoHandler_StoreHandler_StoreICParameters(
                this,
                p,
                TNode_DataHandler::new_StoreHandler(handler),
                &raw const on_code_handler,
                {
                    __Cr_function_fn_98549::__Cr_ctor_Lambda_void_Lambda_647_04035(
                        t_1.p(),
                        AccessorAssembler_HandleStoreICProtoHandler_Lambda_2064 { this_: this, miss, p },
                    );
                    t_1.live()
                },
                miss,
                ic_mode,
            )
        };
        {
            let mut if_add_normal = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_add_normal,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_add_normal = rt::guard(&raw mut if_add_normal);
            let mut if_store_global_proxy = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_store_global_proxy,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_store_global_proxy = rt::guard(&raw mut if_store_global_proxy);
            let mut if_api_setter = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_api_setter,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_api_setter = rt::guard(&raw mut if_api_setter);
            let mut if_accessor = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_accessor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_accessor = rt::guard(&raw mut if_accessor);
            let mut if_native_data_property = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_native_data_property,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_native_data_property = rt::guard(&raw mut if_native_data_property);
            let mut if_interceptor = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_interceptor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_interceptor = rt::guard(&raw mut if_interceptor);
            let handler_word = CodeStubAssembler::SmiToInt32(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    smi_handler,
                    rt::EMPTY.as_ptr(),
                )),
            );
            let handler_kind = CodeStubAssembler::internal_DecodeWord32_BitField_Kind_0_4_TNode_Word32T_3321_f857b(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Int32T(handler_word),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(handler_kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kNormal,
                    )),
                )),
                &raw mut if_add_normal,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(handler_kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kSlow,
                    )),
                )),
                slow,
                goto_hint::kNone,
            );
            let maybe_holder = Self::LoadHandlerDataField(this, TNode_DataHandler::new_StoreHandler(handler), 1);
            let holder = CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                this as *mut CodeStubAssembler,
                maybe_holder,
                miss,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(handler_kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kGlobalProxy,
                    )),
                )),
                &raw mut if_store_global_proxy,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(handler_kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kAccessorFromPrototype,
                    )),
                )),
                &raw mut if_accessor,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(handler_kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kNativeDataProperty,
                    )),
                )),
                &raw mut if_native_data_property,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(handler_kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kApiSetter,
                    )),
                )),
                &raw mut if_api_setter,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(handler_kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kInterceptor,
                    )),
                )),
                &raw mut if_interceptor,
                goto_hint::kNone,
            );
            Self::HandleStoreToProxy(
                this,
                p,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSProxy_JSProxy(&mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                )),
                miss,
                support_elements,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_interceptor);
            {
                CodeAssembler::Comment(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler_MessageWithSourceLocation::new(
                        c"store_interceptor".as_ptr(),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_bfcd5.p(),
                        }),
                    ),
                );
                let mut if_not_intercepted = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_not_intercepted,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_not_intercepted = rt::guard(&raw mut if_not_intercepted);
                let receiver =
                    CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_JSAny(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::receiver(p),
                        rt::EMPTY.as_ptr(),
                    ));
                if ic_mode == accessor_assembler_ic_mode::kGlobalIC {}
                // Handlers for interceptors are always complex even when holder is a
                // lookup start object because we are interested in caching interceptor
                // info in the data handler.
                let interceptor_info =
                    CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_InterceptorInfo_InterceptorInfo(
                        &mut CodeAssembler::Cast_MaybeObject(
                            &raw mut (*this).base.base_CodeAssembler,
                            Self::LoadHandlerDataField(this, TNode_DataHandler::new_StoreHandler(handler), 2),
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                let result = CodeAssembler::CallBuiltin_Object_fa3c(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::CallNamedInterceptorSetter,
                    TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::name(p),
                    interceptor_info,
                    receiver,
                    CodeAssembler::SmiConstant_Tagged_Smi(
                        &raw mut (*this).base.base_CodeAssembler,
                        Smi::FromInt(Internals::kInferShouldThrowMode),
                    ),
                    AccessorAssembler_StoreICParameters::value(p),
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsNotInterceptedSentinel(
                        this as *mut CodeStubAssembler,
                        result,
                    )),
                    &raw mut if_not_intercepted,
                    goto_hint::kNone,
                );
                CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_not_intercepted);
                CodeAssembler::TailCallRuntime_TNode_Object_dbb0(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStorePropertyPastInterceptor,
                    TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::value(p),
                    receiver,
                    AccessorAssembler_StoreICParameters::name(p),
                    interceptor_info,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_add_normal);
            {
                // This is a case of "transitioning store" to a dictionary mode object
                // when the property does not exist. The "existing property" case is
                // covered above by LookupOnLookupStartObject bit handling of the smi
                // handler.
                let mut slow_runtime_call = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut slow_runtime_call,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _slow_runtime_call = rt::guard(&raw mut slow_runtime_call);
                let receiver_map = CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::receiver(p),
                        rt::EMPTY.as_ptr(),
                    )),
                );
                Self::InvalidateValidityCellIfPrototype(this, receiver_map, optional_TNode_Uint32T::new(nullopt));
                let properties = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::LoadSlowProperties(
                            this as *mut CodeStubAssembler,
                            CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSReceiver_JSReceiver(
                                &mut CodeAssembler::Cast_JSAny(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    AccessorAssembler_StoreICParameters::receiver(p),
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let name = CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_StoreICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                ));
                CodeStubAssembler::AddToDictionary_NameDictionary(
                    this as *mut CodeStubAssembler,
                    properties,
                    name,
                    AccessorAssembler_StoreICParameters::value(p),
                    &raw mut slow_runtime_call,
                    optional_TNode_IntPtrT::new(nullopt),
                );
                Self::UpdateMayHaveInterestingProperty(this, properties, name);
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_StoreICParameters::value(p),
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut slow_runtime_call);
                CodeAssembler::TailCallRuntime_TNode_JSAny_ad66(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kAddDictionaryProperty,
                    TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::name(p),
                    AccessorAssembler_StoreICParameters::value(p),
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_accessor);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"accessor_store".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f0709.p() }),
                ),
            );
            // The "holder" slot (data1) in the from-prototype StoreHandler is
            // instead directly the setter function.
            let setter = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSFunction_JSFunction(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                ),
            );
            // As long as this code path is not used for StoreSuperIC the receiver
            // is known to be neither undefined nor null.
            let mode: ConvertReceiverMode = convert_receiver_mode::kNotNullOrUndefined;
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_JSAny(CodeStubAssembler::CallFunction_TNode_Object(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_StoreICParameters::context(p),
                    setter,
                    mode,
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::value(p),
                )),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_native_data_property);
            Self::HandleStoreICNativeDataProperty(this, p, holder, TNode_Word32T::new_Int32T(handler_word));
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_api_setter);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"api_setter".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6367b.p() }),
                ),
            );
            let function_template_info =
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FunctionTemplateInfo_FunctionTemplateInfo(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        holder,
                        rt::EMPTY.as_ptr(),
                    ),
                );
            let maybe_context = Self::LoadHandlerDataField(this, TNode_DataHandler::new_StoreHandler(handler), 2);
            CodeStubAssembler::FastCheck(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::IsNotCleared(this as *mut CodeStubAssembler, maybe_context),
            );
            let context = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NativeContext_NativeContext(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::GetHeapObjectAssumeWeak(this as *mut CodeStubAssembler, maybe_context),
                    rt::EMPTY.as_ptr(),
                ),
            );
            let argc = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 1);
            let caller_context = AccessorAssembler_StoreICParameters::context(p);
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallBuiltin_Object_e668(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::CallApiCallbackGeneric,
                    TNode_Object::new_NativeContext(context),
                    argc,
                    caller_context,
                    function_template_info,
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::value(p),
                ),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_store_global_proxy);
            {
                let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
                let _direct_exit = rt::guard(&raw mut direct_exit);
                Self::StoreGlobalIC_PropertyCellCase(
                    this,
                    CodeAssembler_CheckedNode_HeapObject_1::to_TNode_PropertyCell_PropertyCell(
                        &mut CodeAssembler::Cast_HeapObject(
                            &raw mut (*this).base.base_CodeAssembler,
                            holder,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    AccessorAssembler_StoreICParameters::value(p),
                    &raw mut direct_exit,
                    miss,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_HandleStoreICProtoHandler_Lambda_2033 {
    pub this_: *mut AccessorAssembler,
    pub handler: TNode_StoreHandler,
    pub p: *const AccessorAssembler_StoreICParameters,
    pub miss: *mut CodeAssemblerLabel,
}

impl AccessorAssembler_HandleStoreICProtoHandler_Lambda_2033 {
    #[inline]
    pub unsafe fn call(this: *const Self, code_handler: TNode_Code) {
        // This is either element store or transitioning element store.
        let mut if_element_store = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_element_store,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_element_store = rt::guard(&raw mut if_element_store);
        let mut if_transitioning_element_store = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_transitioning_element_store,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_transitioning_element_store = rt::guard(&raw mut if_transitioning_element_store);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsStoreHandler0Map(
                (*this).this_ as *mut CodeStubAssembler,
                TNode_Object::new_Map(CodeStubAssembler::LoadMap(
                    (*this).this_ as *mut CodeStubAssembler,
                    TNode_HeapObject::new_StoreHandler((*this).handler),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f58cb.p() }),
            )),
            &raw mut if_element_store,
            &raw mut if_transitioning_element_store,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut if_element_store);
        CodeAssembler::TailCallStub_TNode_JSAny_fffa(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            &StoreWithVectorDescriptor::new().base.base,
            code_handler,
            TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context((*this).p)),
            AccessorAssembler_StoreICParameters::receiver((*this).p),
            AccessorAssembler_StoreICParameters::name((*this).p),
            AccessorAssembler_StoreICParameters::value((*this).p),
            AccessorAssembler_StoreICParameters::slot((*this).p),
            AccessorAssembler_StoreICParameters::vector((*this).p),
        );
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut if_transitioning_element_store);
        let maybe_transition_map = AccessorAssembler::LoadHandlerDataField(
            (*this).this_,
            TNode_DataHandler::new_StoreHandler((*this).handler),
            1,
        );
        let transition_map =
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_HeapObject(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                    (*this).this_ as *mut CodeStubAssembler,
                    maybe_transition_map,
                    (*this).miss,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDeprecatedMap(
                (*this).this_ as *mut CodeStubAssembler,
                transition_map,
            )),
            (*this).miss,
            goto_hint::kNone,
        );
        CodeAssembler::TailCallStub_TNode_JSAny_20cd(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            &StoreTransitionDescriptor::new().base.base,
            code_handler,
            TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context((*this).p)),
            AccessorAssembler_StoreICParameters::receiver((*this).p),
            AccessorAssembler_StoreICParameters::name((*this).p),
            transition_map,
            AccessorAssembler_StoreICParameters::value((*this).p),
            AccessorAssembler_StoreICParameters::slot((*this).p),
            AccessorAssembler_StoreICParameters::vector((*this).p),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_HandleStoreICProtoHandler_Lambda_2064 {
    pub this_: *mut AccessorAssembler,
    pub miss: *mut CodeAssemblerLabel,
    pub p: *const AccessorAssembler_StoreICParameters,
}

impl AccessorAssembler_HandleStoreICProtoHandler_Lambda_2064 {
    #[inline]
    pub unsafe fn call(this: *const Self, properties: TNode_NameDictionary, name_index: TNode_IntPtrT) {
        let details = CodeStubAssembler::LoadDetailsByKeyIndex_NameDictionary(
            (*this).this_ as *mut CodeStubAssembler,
            properties,
            name_index,
        );
        // Check that the property is a writable data property (no accessor).
        let kTypeAndReadOnlyMask =
            (BitField_PropertyKind_0_1::kMask | PropertyDetails::kAttributesReadOnlyMask as u32) as i32;
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32(
                (*this).this_ as *mut CodeStubAssembler,
                TNode_Word32T::new_Uint32T(details),
                kTypeAndReadOnlyMask as u32,
            )),
            (*this).miss,
            goto_hint::kNone,
        );
        CodeStubAssembler::StoreValueByKeyIndex_NameDictionary(
            (*this).this_ as *mut CodeStubAssembler,
            properties,
            name_index,
            AccessorAssembler_StoreICParameters::value((*this).p),
            UPDATE_WRITE_BARRIER,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            AccessorAssembler_StoreICParameters::value((*this).p),
        );
    }
}

impl AccessorAssembler {
    pub unsafe fn HandleStoreToProxy(
        this: *mut Self,
        p: *const AccessorAssembler_StoreICParameters,
        proxy: TNode_JSProxy,
        miss: *mut CodeAssemblerLabel,
        support_elements: AccessorAssembler_ElementSupport,
    ) {
        let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_index, &raw mut (*this).base.base_CodeAssembler);
        let _var_index = rt::guard(&raw mut var_index);
        let mut var_unique = rt::room!(TypedCodeAssemblerVariable_Name);
        TypedCodeAssemblerVariable_Name::ctor(&raw mut var_unique, &raw mut (*this).base.base_CodeAssembler);
        let _var_unique = rt::guard(&raw mut var_unique);
        let mut if_index = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_index,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_index = rt::guard(&raw mut if_index);
        let mut if_unique_name = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_unique_name,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_unique_name = rt::guard(&raw mut if_unique_name);
        let mut to_name_failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut to_name_failed,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _to_name_failed = rt::guard(&raw mut to_name_failed);
        if support_elements as i32 == Self::kSupportElements as i32 {
            CodeStubAssembler::TryToName(
                this as *mut CodeStubAssembler,
                AccessorAssembler_StoreICParameters::name(p),
                &raw mut if_index,
                &raw mut var_index,
                &raw mut if_unique_name,
                &raw mut var_unique,
                &raw mut to_name_failed,
                std::ptr::null_mut::<CodeAssemblerLabel>(),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_unique_name);
            CodeAssembler::CallBuiltin_Object_049c(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ProxySetProperty,
                TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                proxy,
                TypedCodeAssemblerVariable_Name::value(&raw const var_unique),
                AccessorAssembler_StoreICParameters::value(p),
                AccessorAssembler_StoreICParameters::receiver(p),
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_StoreICParameters::value(p),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_index);
            // TODO(mslekova): introduce TryToName that doesn't try to compute
            // the intptr index value
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut to_name_failed);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut to_name_failed);
            CodeAssembler::TailCallRuntime_TNode_JSProxy_732c(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kSetPropertyWithReceiver,
                TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                proxy,
                AccessorAssembler_StoreICParameters::name(p),
                AccessorAssembler_StoreICParameters::value(p),
                AccessorAssembler_StoreICParameters::receiver(p),
            );
        } else {
            let name = CodeAssembler::CallBuiltin_Object_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ToName,
                TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                AccessorAssembler_StoreICParameters::name(p),
            );
            CodeAssembler::TailCallBuiltin_TNode_JSProxy_700a(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ProxySetProperty,
                TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                proxy,
                name,
                AccessorAssembler_StoreICParameters::value(p),
                AccessorAssembler_StoreICParameters::receiver(p),
            );
        }
    }

    pub unsafe fn HandleStoreICSmiHandlerCase(
        this: *mut Self,
        handler_word: TNode_Word32T,
        holder: TNode_JSObject,
        value: TNode_Object,
        mode: AccessorAssembler_StoreICMode,
        miss: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"field store".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e156c.p() }),
            ),
        );
        let field_representation =
            CodeStubAssembler::DecodeWord32_BitField_Kind_17_3(this as *mut CodeStubAssembler, handler_word);
        let mut if_smi_field = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_smi_field,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_smi_field = rt::guard(&raw mut if_smi_field);
        let mut if_double_field = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_double_field,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_double_field = rt::guard(&raw mut if_double_field);
        let mut if_heap_object_field = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_heap_object_field,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_heap_object_field = rt::guard(&raw mut if_heap_object_field);
        let mut if_tagged_field = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_tagged_field,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_tagged_field = rt::guard(&raw mut if_tagged_field);
        let mut case_values: [i32; 3] =
            [Representation::kTagged as i32, Representation::kHeapObject as i32, Representation::kSmi as i32];
        let mut case_labels: [*mut CodeAssemblerLabel; 3] =
            [&raw mut if_tagged_field, &raw mut if_heap_object_field, &raw mut if_smi_field];
        CodeAssembler::Switch(
            &raw mut (*this).base.base_CodeAssembler,
            field_representation.to_Node_ptr(),
            &raw mut if_double_field,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            3,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_tagged_field);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"store tagged field".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5da46.p() }),
            ),
        );
        Self::HandleStoreFieldAndReturn(
            this,
            handler_word,
            holder,
            value,
            optional_TNode_Float64T::new_nullopt_t(nullopt),
            Representation::Tagged(),
            mode,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_heap_object_field);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"heap object field checks".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7c3e3.p() }),
            ),
        );
        Self::CheckHeapObjectTypeMatchesDescriptor(this, handler_word, holder, value, mode, miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"store heap object field".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c1d53.p() }),
            ),
        );
        Self::HandleStoreFieldAndReturn(
            this,
            handler_word,
            holder,
            value,
            optional_TNode_Float64T::new_nullopt_t(nullopt),
            Representation::HeapObject(),
            mode,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_smi_field);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"smi field checks".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_04c17.p() }),
            ),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(value),
            )),
            miss,
            goto_hint::kNone,
        );
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"store smi field".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_33608.p() }),
            ),
        );
        Self::HandleStoreFieldAndReturn(
            this,
            handler_word,
            holder,
            value,
            optional_TNode_Float64T::new_nullopt_t(nullopt),
            Representation::Smi(),
            mode,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_double_field);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"double field checks".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aef4b.p() }),
            ),
        );
        let double_value = CodeStubAssembler::TryTaggedToFloat64(
            this as *mut CodeStubAssembler,
            value,
            std::ptr::null_mut::<CodeAssemblerLabel>(),
            miss,
        );
        Self::CheckDescriptorConsidersNumbersMutable(this, handler_word, holder, miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"store double field".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_30293.p() }),
            ),
        );
        Self::HandleStoreFieldAndReturn(
            this,
            handler_word,
            holder,
            value,
            optional_TNode_Float64T::new_TNode_Float64T_ref_0(double_value),
            Representation::Double(),
            mode,
            miss,
        );
    }

    pub unsafe fn CheckHeapObjectTypeMatchesDescriptor(
        this: *mut Self,
        handler_word: TNode_Word32T,
        holder: TNode_JSObject,
        value: TNode_Object,
        mode: AccessorAssembler_StoreICMode,
        bailout: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(value),
            )),
            bailout,
            goto_hint::kNone,
        );
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        match mode {
            accessor_assembler_store_ic_mode::kDefault => {
                // Skip field type check in favor of constant value check when storing
                // to constant field.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Uint32T(
                            CodeStubAssembler::internal_DecodeWord32_BitField_Kind_0_4_TNode_Word32T_3321_f857b(
                                this as *mut CodeStubAssembler,
                                handler_word,
                            ),
                        ),
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            store_handler_kind::kConstField,
                        )),
                    )),
                    &raw mut done,
                    goto_hint::kNone,
                );
            }
            accessor_assembler_store_ic_mode::kDefineNamedOwn
            | accessor_assembler_store_ic_mode::kDefineNamedOwnInLiteral
            | accessor_assembler_store_ic_mode::kDefineKeyedOwn => {}
            _ => {}
        }
        let descriptor = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeStubAssembler::DecodeWordFromWord32_BitField_u32_6_10(
                this as *mut CodeStubAssembler,
                handler_word,
            )),
        );
        let field_type = Self::LoadDescriptorValueOrFieldType(
            this,
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode_HeapObject::new_JSObject(holder)),
            descriptor,
        );
        let kAnyType: usize = FieldType::Any().base.base.ptr();
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_MaybeObject(field_type),
                TNode_0ae0::new_Object(CodeAssembler::BitcastWordToTagged(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kAnyType as isize,
                    )),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6f866.p() }),
            )),
            &raw mut done,
            goto_hint::kNone,
        );
        // Check that value type matches the field type.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_Map(CodeStubAssembler::LoadMap(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                            &mut CodeAssembler::Cast_Object(
                                &raw mut (*this).base.base_CodeAssembler,
                                value,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    )),
                )),
                TNode_0ae0::new_MaybeObject(field_type),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_47350.p() }),
            )),
            &raw mut done,
            bailout,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
    }

    pub unsafe fn CheckDescriptorConsidersNumbersMutable(
        this: *mut Self,
        handler_word: TNode_Word32T,
        holder: TNode_JSObject,
        bailout: *mut CodeAssemblerLabel,
    ) {
        // TODO(leszeks): We could skip the representation check in favor of a
        // constant value check in HandleStoreFieldAndReturn here, but then
        // HandleStoreFieldAndReturn would need an IsHeapNumber check in case both the
        // representation changed and the value is no longer a HeapNumber.
        let descriptor_entry = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeStubAssembler::DecodeWordFromWord32_BitField_u32_6_10(
                this as *mut CodeStubAssembler,
                handler_word,
            )),
        );
        let descriptors = CodeStubAssembler::LoadMapDescriptors(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode_HeapObject::new_JSObject(holder)),
        );
        let details = CodeStubAssembler::LoadDetailsByDescriptorEntry_TNode_IntPtrT(
            this as *mut CodeStubAssembler,
            descriptors,
            descriptor_entry,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEqualInWord32_BitField_u32_6_3(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Uint32T(details),
                Representation::kDouble,
            )),
            bailout,
            goto_hint::kNone,
        );
    }

    pub unsafe fn GotoIfNotSameNumberBitPattern(
        this: *mut Self,
        left: TNode_Float64T,
        right: TNode_Float64T,
        miss: *mut CodeAssemblerLabel,
    ) {
        if CodeAssembler::Is64(&raw const (*this).base.base_CodeAssembler) {
            // Single 64-bit compare on 64-bit archs (x64, arm64): bit-cast both
            // values to a 64-bit integer and compare. Replaces the previous two
            // 32-bit Word32Equal checks (with two sequential branches) by one
            // Word64Equal + one branch on the StoreField kConstField fast path
            // (every redundant constant double store hits this).
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word64Equal(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word64T::new_Int64T(CodeAssembler::BitcastFloat64ToInt64(
                        &raw mut (*this).base.base_CodeAssembler,
                        left,
                    )),
                    TNode_Word64T::new_Int64T(CodeAssembler::BitcastFloat64ToInt64(
                        &raw mut (*this).base.base_CodeAssembler,
                        right,
                    )),
                )),
                miss,
                goto_hint::kNone,
            );
        } else {
            let lhs_hi = CodeAssembler::Float64ExtractHighWord32(&raw mut (*this).base.base_CodeAssembler, left);
            let rhs_hi = CodeAssembler::Float64ExtractHighWord32(&raw mut (*this).base.base_CodeAssembler, right);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(lhs_hi),
                    TNode_Word32T::new_Uint32T(rhs_hi),
                )),
                miss,
                goto_hint::kNone,
            );
            let lhs_lo = CodeAssembler::Float64ExtractLowWord32(&raw mut (*this).base.base_CodeAssembler, left);
            let rhs_lo = CodeAssembler::Float64ExtractLowWord32(&raw mut (*this).base.base_CodeAssembler, right);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(lhs_lo),
                    TNode_Word32T::new_Uint32T(rhs_lo),
                )),
                miss,
                goto_hint::kNone,
            );
        }
    }

    pub unsafe fn HandleStoreFieldAndReturn(
        this: *mut Self,
        handler_word: TNode_Word32T,
        mut holder: TNode_JSObject,
        value: TNode_Object,
        mut double_value: optional_TNode_Float64T,
        representation: Representation,
        mode: AccessorAssembler_StoreICMode,
        miss: *mut CodeAssemblerLabel,
    ) {
        let store_value_as_double: bool = representation.IsDouble();
        let mut maybe_initializing_store = false;
        match mode {
            accessor_assembler_store_ic_mode::kDefineNamedOwn
            | accessor_assembler_store_ic_mode::kDefineNamedOwnInLiteral
            | accessor_assembler_store_ic_mode::kDefineKeyedOwn => {
                maybe_initializing_store = true;
            }
            accessor_assembler_store_ic_mode::kDefault => {
                maybe_initializing_store = false;
            }
            _ => {}
        }
        let is_inobject =
            CodeStubAssembler::IsSetWord32_BitField_bool_16_1(this as *mut CodeStubAssembler, handler_word);
        let mut property_storage: TNode_HeapObject = {
            rt::large_temp!(t_1, __Cr_function_fn_73995);
            rt::large_temp!(t_2, __Cr_function_fn_73995);
            __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_5eddc(
                t_1.p(),
                AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2444 { holder: &raw mut holder },
            );
            CodeStubAssembler::Select_HeapObject(
                this as *mut CodeStubAssembler,
                is_inobject,
                t_1.live(),
                {
                    __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_31c43(
                        t_2.p(),
                        AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2445 {
                            this_: this,
                            holder: &raw mut holder,
                        },
                    );
                    t_2.live()
                },
                branch_hint::kNone,
            )
        };
        let offset_in_words =
            CodeStubAssembler::DecodeWordFromWord32_BitField_u32_20_11(this as *mut CodeStubAssembler, handler_word);
        let mut offset = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeStubAssembler::TimesTaggedSize_TNode_UintPtrT(
                this as *mut CodeStubAssembler,
                offset_in_words,
            )),
        );
        // For Double fields, we want to mutate the current double-value
        // field rather than changing it to point at a new HeapNumber.
        if store_value_as_double {
            let mut actual_property_storage = rt::room!(TypedCodeAssemblerVariable_HeapObject);
            TypedCodeAssemblerVariable_HeapObject::ctor_TNode_HeapObject(
                &raw mut actual_property_storage,
                property_storage,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _actual_property_storage = rt::guard(&raw mut actual_property_storage);
            let mut actual_offset = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
                &raw mut actual_offset,
                offset,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _actual_offset = rt::guard(&raw mut actual_offset);
            let mut property_and_offset_ready = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut property_and_offset_ready,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _property_and_offset_ready = rt::guard(&raw mut property_and_offset_ready);
            // Store the double value directly into the mutable HeapNumber.
            let field = CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
                this as *mut CodeStubAssembler,
                property_storage,
                offset,
            );
            if maybe_initializing_store {}
            TypedCodeAssemblerVariable_HeapObject::op_assign(
                &raw mut actual_property_storage,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    field,
                    rt::EMPTY.as_ptr(),
                )),
            );
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut actual_offset,
                CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    offset_of!(HeapNumber, value_) as isize,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut property_and_offset_ready);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut property_and_offset_ready);
            property_storage = TypedCodeAssemblerVariable_HeapObject::value(&raw const actual_property_storage);
            offset = TypedCodeAssemblerVariable_IntPtrT::value(&raw const actual_offset);
        }
        // Do constant value check if necessary. In
        // StoreICMode::kDefineNamedOwnInLiteral, we can store to const fields without
        // invalidating the constness because the freshly created literal object is
        // not yet observable.
        let mut do_store = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut do_store,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _do_store = rt::guard(&raw mut do_store);
        match mode {
            accessor_assembler_store_ic_mode::kDefineNamedOwnInLiteral => {
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut do_store);
            }
            accessor_assembler_store_ic_mode::kDefault
            | accessor_assembler_store_ic_mode::kDefineNamedOwn
            | accessor_assembler_store_ic_mode::kDefineKeyedOwn => {
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Uint32T(
                            CodeStubAssembler::internal_DecodeWord32_BitField_Kind_0_4_TNode_Word32T_3321_f857b(
                                this as *mut CodeStubAssembler,
                                handler_word,
                            ),
                        ),
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            store_handler_kind::kConstField,
                        )),
                    )),
                    &raw mut do_store,
                    goto_hint::kNone,
                );
                if store_value_as_double {
                    let current_value = CodeStubAssembler::LoadObjectField_Float64T_TNode_IntPtrT(
                        this as *mut CodeStubAssembler,
                        property_storage,
                        offset,
                    );
                    Self::GotoIfNotSameNumberBitPattern(
                        this,
                        current_value,
                        *optional_TNode_Float64T::op_deref(&raw mut double_value),
                        miss,
                    );
                    CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, value);
                } else {
                    let current_value = CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
                        this as *mut CodeStubAssembler,
                        property_storage,
                        offset,
                    );
                    CodeAssembler::GotoIfNot(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                            this as *mut CodeStubAssembler,
                            TNode_0ae0::new_Object(current_value),
                            TNode_0ae0::new_Object(value),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_30a35.p(),
                            }),
                        )),
                        miss,
                        goto_hint::kNone,
                    );
                    CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, value);
                }
            }
            _ => {}
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut do_store);
        // Do the store.
        if store_value_as_double {
            CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Float64T_TNode_IntPtrT(
                this as *mut CodeStubAssembler,
                property_storage,
                offset,
                *optional_TNode_Float64T::op_deref(&raw mut double_value),
            );
            if maybe_initializing_store {
                // Migrate UninitializedHeapNumber to mutable HeapNumber.
                CodeStubAssembler::StoreMapNoWriteBarrier(
                    this as *mut CodeStubAssembler,
                    property_storage,
                    root_index::kHeapNumberMap,
                );
            }
        } else if representation.IsSmi() {
            let value_smi = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                value,
                rt::EMPTY.as_ptr(),
            ));
            CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi_TNode_IntPtrT(
                this as *mut CodeStubAssembler,
                property_storage,
                offset,
                value_smi,
            );
        } else {
            CodeStubAssembler::StoreObjectField_TNode_HeapObject_TNode_IntPtrT_TNode_Object(
                this as *mut CodeStubAssembler,
                property_storage,
                offset,
                value,
            );
        }
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2444 {
    pub holder: *mut TNode_JSObject,
}

impl AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2444 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_JSObject { *(*this).holder }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2445 {
    pub this_: *mut AccessorAssembler,
    pub holder: *mut TNode_JSObject,
}

impl AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2445 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_HeapObject {
        CodeStubAssembler::LoadFastProperties(
            (*this).this_ as *mut CodeStubAssembler,
            TNode_JSReceiver::new_JSObject(*(*this).holder),
            true,
        )
    }
}

impl AccessorAssembler {
    pub unsafe fn ExtendPropertiesBackingStore(
        this: *mut Self,
        object: TNode_HeapObject,
        index: TNode_IntPtrT,
    ) -> TNode_PropertyArray {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"[ Extend storage".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0e5f1.p() }),
            ),
        );
        let mut var_properties = rt::room!(TypedCodeAssemblerVariable_HeapObject);
        TypedCodeAssemblerVariable_HeapObject::ctor(&raw mut var_properties, &raw mut (*this).base.base_CodeAssembler);
        let _var_properties = rt::guard(&raw mut var_properties);
        let mut var_encoded_hash = rt::room!(TypedCodeAssemblerVariable_Int32T);
        TypedCodeAssemblerVariable_Int32T::ctor(&raw mut var_encoded_hash, &raw mut (*this).base.base_CodeAssembler);
        let _var_encoded_hash = rt::guard(&raw mut var_encoded_hash);
        let mut var_length = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_length, &raw mut (*this).base.base_CodeAssembler);
        let _var_length = rt::guard(&raw mut var_length);
        let properties = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            object,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
        );
        let mut if_smi_hash = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_smi_hash,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_smi_hash = rt::guard(&raw mut if_smi_hash);
        let mut if_property_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_property_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_property_array = rt::guard(&raw mut if_property_array);
        let mut extend_store = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut extend_store,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _extend_store = rt::guard(&raw mut extend_store);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(properties),
            )),
            &raw mut if_smi_hash,
            &raw mut if_property_array,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_smi_hash);
        let hash = CodeStubAssembler::SmiToInt32(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                properties,
                rt::EMPTY.as_ptr(),
            )),
        );
        let encoded_hash = CodeAssembler::Word32Shl_TNode_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            hash,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, BitField_i32_10_20::kShift),
        );
        TypedCodeAssemblerVariable_Int32T::op_assign(&raw mut var_encoded_hash, encoded_hash);
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut var_length,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
        TypedCodeAssemblerVariable_HeapObject::op_assign(
            &raw mut var_properties,
            TNode_HeapObject::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut extend_store);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_property_array);
        TypedCodeAssemblerVariable_HeapObject::op_assign(
            &raw mut var_properties,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                properties,
                rt::EMPTY.as_ptr(),
            )),
        );
        let length_and_hash_int32 = CodeStubAssembler::LoadAndUntagToWord32ObjectField(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_HeapObject::value(&raw const var_properties),
            offset_of!(PropertyArray, length_and_hash_) as i32,
        );
        TypedCodeAssemblerVariable_Int32T::op_assign(
            &raw mut var_encoded_hash,
            CodeAssembler::Word32And_TNode_Int32T(
                &raw mut (*this).base.base_CodeAssembler,
                length_and_hash_int32,
                CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    BitField_i32_10_20::kMask as i32,
                ),
            ),
        );
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut var_length,
            CodeAssembler::ChangeInt32ToIntPtr(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeAssembler::Word32And_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    length_and_hash_int32,
                    CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        BitField_i32_0_10::kMask as i32,
                    ),
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut extend_store);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut extend_store);
        {
            let mut var_new_properties = rt::room!(TypedCodeAssemblerVariable_HeapObject);
            TypedCodeAssemblerVariable_HeapObject::ctor_TNode_HeapObject(
                &raw mut var_new_properties,
                TypedCodeAssemblerVariable_HeapObject::value(&raw const var_properties),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_new_properties = rt::guard(&raw mut var_new_properties);
            let mut done = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut done,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _done = rt::guard(&raw mut done);
            // Previous property deletion could have left behind unused backing store
            // capacity even for a map that think it doesn't have any unused fields.
            // Perform a bounds check to see if we actually have to grow the array.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(index),
                    TNode_WordT::new_IntPtrT(CodeStubAssembler::ParameterToIntPtr_TNode_IntPtrT(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_length),
                    )),
                )),
                &raw mut done,
                goto_hint::kNone,
            );
            let delta = CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                JSObject::kFieldsAdded as isize,
            );
            let new_capacity = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_length),
                delta,
            );
            let new_properties = CodeStubAssembler::AllocatePropertyArray(this as *mut CodeStubAssembler, new_capacity);
            TypedCodeAssemblerVariable_HeapObject::op_assign(
                &raw mut var_new_properties,
                TNode_HeapObject::new_PropertyArray(new_properties),
            );
            CodeStubAssembler::FillPropertyArrayWithUndefined(
                this as *mut CodeStubAssembler,
                new_properties,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_length),
                new_capacity,
            );
            // |new_properties| is guaranteed to be in new space, so we can skip
            // the write barrier.
            CodeStubAssembler::CopyPropertyArrayValues(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_HeapObject::value(&raw const var_properties),
                new_properties,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_length),
                SKIP_WRITE_BARRIER,
                StrongAlias_DestroySourceTag_bool::new(true),
            );
            let new_capacity_int32 =
                CodeStubAssembler::TruncateIntPtrToInt32(this as *mut CodeStubAssembler, new_capacity);
            let new_length_and_hash_int32 = CodeAssembler::Word32Or_TNode_Int32T(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable_Int32T::value(&raw const var_encoded_hash),
                new_capacity_int32,
            );
            CodeStubAssembler::StoreObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_PropertyArray(new_properties),
                offset_of!(PropertyArray, length_and_hash_) as i32,
                CodeStubAssembler::SmiFromInt32(this as *mut CodeStubAssembler, new_length_and_hash_int32),
            );
            CodeStubAssembler::StoreObjectField_TNode_Object(
                this as *mut CodeStubAssembler,
                object,
                offset_of!(JSObject, base.properties_or_hash_) as i32,
                TNode_Object::new_PropertyArray(new_properties),
            );
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"] Extend storage".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_705c4.p() }),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_PropertyArray_PropertyArray(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_HeapObject::value(&raw const var_new_properties),
                    rt::EMPTY.as_ptr(),
                ),
            )
        }
    }

    pub unsafe fn EmitFastElementsBoundsCheck(
        this: *mut Self,
        object: TNode_JSObject,
        elements: TNode_FixedArrayBase,
        intptr_index: TNode_IntPtrT,
        is_jsarray_condition: TNode_BoolT,
        miss: *mut CodeAssemblerLabel,
    ) {
        let mut var_length = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_length, &raw mut (*this).base.base_CodeAssembler);
        let _var_length = rt::guard(&raw mut var_length);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Fast elements bounds check".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7aab9.p() }),
            ),
        );
        let mut if_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_array = rt::guard(&raw mut if_array);
        let mut length_loaded = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut length_loaded,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_length as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _length_loaded = rt::guard(&raw mut length_loaded);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(is_jsarray_condition),
            &raw mut if_array,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut var_length,
            CodeStubAssembler::LoadFixedArrayBaseLength(this as *mut CodeStubAssembler, elements),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut length_loaded);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_array);
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut var_length,
            CodeStubAssembler::PositiveSmiUntag(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadFastJSArrayLength(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_JSObject_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_JSObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        object,
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut length_loaded);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut length_loaded);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(intptr_index),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_length)),
            )),
            miss,
            goto_hint::kNone,
        );
    }

    pub unsafe fn EmitElementLoad(
        this: *mut Self,
        object: TNode_HeapObject,
        elements_kind: TNode_Word32T,
        intptr_index: TNode_IntPtrT,
        is_jsarray_condition: TNode_BoolT,
        if_hole: *mut CodeAssemblerLabel,
        rebox_double: *mut CodeAssemblerLabel,
        var_double_value: *mut TypedCodeAssemblerVariable_Float64T,
        unimplemented_elements_kind: *mut CodeAssemblerLabel,
        out_of_bounds: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        access_mode: AccessorAssembler_LoadAccessMode,
    ) {
        let mut if_rab_gsab_typed_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_rab_gsab_typed_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_typed_array = rt::guard(&raw mut if_rab_gsab_typed_array);
        let mut if_typed_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_typed_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_typed_array = rt::guard(&raw mut if_typed_array);
        let mut if_fast = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_fast,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast = rt::guard(&raw mut if_fast);
        let mut if_fast_packed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_fast_packed,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast_packed = rt::guard(&raw mut if_fast_packed);
        let mut if_fast_holey = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_fast_holey,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast_holey = rt::guard(&raw mut if_fast_holey);
        let mut if_fast_double = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_fast_double,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast_double = rt::guard(&raw mut if_fast_double);
        let mut if_fast_holey_double = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_fast_holey_double,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast_holey_double = rt::guard(&raw mut if_fast_holey_double);
        let mut if_nonfast = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_nonfast,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_nonfast = rt::guard(&raw mut if_nonfast);
        let mut if_dictionary = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_dictionary,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_dictionary = rt::guard(&raw mut if_dictionary);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Int32GreaterThan(
                &raw mut (*this).base.base_CodeAssembler,
                elements_kind,
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND as i32,
                )),
            )),
            &raw mut if_nonfast,
            &raw mut if_fast,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fast);
        {
            let elements = TorqueGeneratedExportedMacrosAssembler::LoadJSObjectElements(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSObject_JSObject(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        object,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            Self::EmitFastElementsBoundsCheck(
                this,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSObject_JSObject(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        object,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                elements,
                intptr_index,
                is_jsarray_condition,
                out_of_bounds,
            );
            let mut kinds: [i32; 12] = [
                PACKED_SMI_ELEMENTS as i32,
                PACKED_ELEMENTS as i32,
                PACKED_NONEXTENSIBLE_ELEMENTS as i32,
                PACKED_SEALED_ELEMENTS as i32,
                PACKED_FROZEN_ELEMENTS as i32,
                HOLEY_SMI_ELEMENTS as i32,
                HOLEY_ELEMENTS as i32,
                HOLEY_NONEXTENSIBLE_ELEMENTS as i32,
                HOLEY_FROZEN_ELEMENTS as i32,
                HOLEY_SEALED_ELEMENTS as i32,
                PACKED_DOUBLE_ELEMENTS as i32,
                HOLEY_DOUBLE_ELEMENTS as i32,
            ];
            let mut labels: [*mut CodeAssemblerLabel; 12] = [
                &raw mut if_fast_packed,
                &raw mut if_fast_packed,
                &raw mut if_fast_packed,
                &raw mut if_fast_packed,
                &raw mut if_fast_packed,
                &raw mut if_fast_holey,
                &raw mut if_fast_holey,
                &raw mut if_fast_holey,
                &raw mut if_fast_holey,
                &raw mut if_fast_holey,
                &raw mut if_fast_double,
                &raw mut if_fast_holey_double,
            ];
            CodeAssembler::Switch(
                &raw mut (*this).base.base_CodeAssembler,
                elements_kind.to_Node_ptr(),
                unimplemented_elements_kind,
                &raw mut kinds as *const i32,
                &raw mut labels as *mut *mut CodeAssemblerLabel,
                size_of::<[i8; 12]>(),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fast_packed);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"fast packed elements".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_30d6e.p() }),
                ),
            );
            {
                let mut t_1 = rt::room!(CodeAssembler_CheckedNode_FixedArrayBase_1);
                ExitPoint::Return(
                    exit_point,
                    if access_mode == accessor_assembler_load_access_mode::kHas {
                        TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler))
                    } else {
                        t_1 = CodeAssembler::Cast_FixedArrayBase(
                            &raw mut (*this).base.base_CodeAssembler,
                            elements,
                            rt::EMPTY.as_ptr(),
                        );
                        CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
                            this as *mut CodeStubAssembler,
                            CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(&raw mut t_1),
                            intptr_index,
                            0,
                        )
                    },
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fast_holey);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"fast holey elements".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e1742.p() }),
                ),
            );
            let element = CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
                    &mut CodeAssembler::Cast_FixedArrayBase(
                        &raw mut (*this).base.base_CodeAssembler,
                        elements,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                intptr_index,
                0,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Object(element),
                    TNode_0ae0::new_ReadOnly_TheHole(CodeStubAssembler::TheHoleConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_28b70.p() }),
                )),
                if_hole,
                goto_hint::kNone,
            );
            ExitPoint::Return(
                exit_point,
                if access_mode == accessor_assembler_load_access_mode::kHas {
                    TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler))
                } else {
                    element
                },
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fast_double);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"packed double elements".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1fb4c.p() }),
                ),
            );
            if access_mode == accessor_assembler_load_access_mode::kHas {
                ExitPoint::Return(
                    exit_point,
                    TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
                );
            } else {
                TypedCodeAssemblerVariable_Float64T::op_assign(
                    var_double_value,
                    CodeStubAssembler::LoadFixedDoubleArrayElement(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedDoubleArray_FixedDoubleArray(
                            &mut CodeAssembler::Cast_FixedArrayBase(
                                &raw mut (*this).base.base_CodeAssembler,
                                elements,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        intptr_index,
                        std::ptr::null_mut::<CodeAssemblerLabel>(),
                        std::ptr::null_mut::<CodeAssemblerLabel>(),
                        MachineType::Float64(),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, rebox_double);
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fast_holey_double);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"holey double elements".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a0aa7.p() }),
                ),
            );
            if access_mode == accessor_assembler_load_access_mode::kHas {
                CodeStubAssembler::LoadFixedDoubleArrayElement(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedDoubleArray_FixedDoubleArray(
                        &mut CodeAssembler::Cast_FixedArrayBase(
                            &raw mut (*this).base.base_CodeAssembler,
                            elements,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    intptr_index,
                    std::ptr::null_mut::<CodeAssemblerLabel>(),
                    if_hole,
                    MachineType::None_(),
                );
                ExitPoint::Return(
                    exit_point,
                    TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
                );
            } else {
                TypedCodeAssemblerVariable_Float64T::op_assign(
                    var_double_value,
                    CodeStubAssembler::LoadFixedDoubleArrayElement(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedDoubleArray_FixedDoubleArray(
                            &mut CodeAssembler::Cast_FixedArrayBase(
                                &raw mut (*this).base.base_CodeAssembler,
                                elements,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        intptr_index,
                        if_hole,
                        if_hole,
                        MachineType::Float64(),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, rebox_double);
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_nonfast);
        {
            let mut uint8_elements = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut uint8_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _uint8_elements = rt::guard(&raw mut uint8_elements);
            let mut int8_elements = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut int8_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _int8_elements = rt::guard(&raw mut int8_elements);
            let mut uint16_elements = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut uint16_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _uint16_elements = rt::guard(&raw mut uint16_elements);
            let mut int16_elements = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut int16_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _int16_elements = rt::guard(&raw mut int16_elements);
            let mut uint32_elements = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut uint32_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _uint32_elements = rt::guard(&raw mut uint32_elements);
            let mut int32_elements = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut int32_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _int32_elements = rt::guard(&raw mut int32_elements);
            let mut float32_elements = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut float32_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _float32_elements = rt::guard(&raw mut float32_elements);
            let mut float64_elements = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut float64_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _float64_elements = rt::guard(&raw mut float64_elements);
            let mut bigint64_elements = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut bigint64_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _bigint64_elements = rt::guard(&raw mut bigint64_elements);
            let mut biguint64_elements = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut biguint64_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _biguint64_elements = rt::guard(&raw mut biguint64_elements);
            let mut float16_elements = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut float16_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _float16_elements = rt::guard(&raw mut float16_elements);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Int32GreaterThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    elements_kind,
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
                    )),
                )),
                &raw mut if_rab_gsab_typed_array,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Int32GreaterThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    elements_kind,
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
                    )),
                )),
                &raw mut if_typed_array,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    elements_kind,
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        DICTIONARY_ELEMENTS as i32,
                    )),
                )),
                &raw mut if_dictionary,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, unimplemented_elements_kind);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_dictionary);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"dictionary elements".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_767df.p() }),
                ),
            );
            if CodeAssembler::Is64(&raw const (*this).base.base_CodeAssembler) {
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            JSObject::kMaxElementIndex as isize,
                        )),
                        TNode_WordT::new_IntPtrT(intptr_index),
                    )),
                    out_of_bounds,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(intptr_index),
                        TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            0,
                        )),
                    )),
                    out_of_bounds,
                    goto_hint::kNone,
                );
            }
            let elements = TorqueGeneratedExportedMacrosAssembler::LoadJSObjectElements(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSObject_JSObject(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        object,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            let value = TNode_Object::new_JSAny(CodeStubAssembler::BasicLoadNumberDictionaryElement(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_NumberDictionary_NumberDictionary(
                    &mut CodeAssembler::Cast_FixedArrayBase(
                        &raw mut (*this).base.base_CodeAssembler,
                        elements,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                intptr_index,
                miss,
                if_hole,
            ));
            ExitPoint::Return(
                exit_point,
                if access_mode == accessor_assembler_load_access_mode::kHas {
                    TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler))
                } else {
                    value
                },
            );
            {
                let mut data_ptr = rt::room!(TypedCodeAssemblerVariable_RawPtrT);
                TypedCodeAssemblerVariable_RawPtrT::ctor(&raw mut data_ptr, &raw mut (*this).base.base_CodeAssembler);
                let _data_ptr = rt::guard(&raw mut data_ptr);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_rab_gsab_typed_array);
                {
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"rab gsab typed elements".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_a8e24.p(),
                            }),
                        ),
                    );
                    let mut variable_length = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut variable_length,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _variable_length = rt::guard(&raw mut variable_length);
                    let mut normal = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut normal,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _normal = rt::guard(&raw mut normal);
                    let mut length_check_ok = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut length_check_ok,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _length_check_ok = rt::guard(&raw mut length_check_ok);
                    let array = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSTypedArray_JSTypedArray(
                        &mut CodeAssembler::Cast_HeapObject(
                            &raw mut (*this).base.base_CodeAssembler,
                            object,
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    let buffer = CodeStubAssembler::LoadJSArrayBufferViewBuffer(
                        this as *mut CodeStubAssembler,
                        TNode_JSArrayBufferView::new_JSTypedArray(array),
                    );
                    // Bounds check (incl. detachedness check).
                    let length = CodeStubAssembler::LoadVariableLengthJSTypedArrayLength(
                        this as *mut CodeStubAssembler,
                        array,
                        buffer,
                        typed_array_access_mode::kRead,
                        miss,
                        optional_TNode_Int32T::new(nullopt),
                    );
                    CodeAssembler::Branch_TNode_IntegralT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode_WordT::new_IntPtrT(intptr_index),
                            TNode_WordT::new_UintPtrT(length),
                        )),
                        &raw mut length_check_ok,
                        out_of_bounds,
                        branch_hint::kNone,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut length_check_ok);
                    if access_mode == accessor_assembler_load_access_mode::kHas {
                        ExitPoint::Return(
                            exit_point,
                            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(
                                this as *mut CodeStubAssembler,
                            )),
                        );
                    } else {
                        TypedCodeAssemblerVariable_RawPtrT::op_assign(
                            &raw mut data_ptr,
                            CodeStubAssembler::LoadJSTypedArrayDataPtr(this as *mut CodeStubAssembler, array),
                        );
                        let mut elements_kind_labels: [*mut CodeAssemblerLabel; 12] = [
                            &raw mut uint8_elements,
                            &raw mut uint8_elements,
                            &raw mut int8_elements,
                            &raw mut uint16_elements,
                            &raw mut int16_elements,
                            &raw mut uint32_elements,
                            &raw mut int32_elements,
                            &raw mut float32_elements,
                            &raw mut float64_elements,
                            &raw mut bigint64_elements,
                            &raw mut biguint64_elements,
                            &raw mut float16_elements,
                        ];
                        let mut elements_kinds: [i32; 12] = [
                            RAB_GSAB_UINT8_ELEMENTS as i32,
                            RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32,
                            RAB_GSAB_INT8_ELEMENTS as i32,
                            RAB_GSAB_UINT16_ELEMENTS as i32,
                            RAB_GSAB_INT16_ELEMENTS as i32,
                            RAB_GSAB_UINT32_ELEMENTS as i32,
                            RAB_GSAB_INT32_ELEMENTS as i32,
                            RAB_GSAB_FLOAT32_ELEMENTS as i32,
                            RAB_GSAB_FLOAT64_ELEMENTS as i32,
                            RAB_GSAB_BIGINT64_ELEMENTS as i32,
                            RAB_GSAB_BIGUINT64_ELEMENTS as i32,
                            RAB_GSAB_FLOAT16_ELEMENTS as i32,
                        ];
                        let kTypedElementsKindCount = (LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
                            - FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
                            + 1) as usize;
                        CodeAssembler::Switch(
                            &raw mut (*this).base.base_CodeAssembler,
                            elements_kind.to_Node_ptr(),
                            miss,
                            &raw mut elements_kinds as *const i32,
                            &raw mut elements_kind_labels as *mut *mut CodeAssemblerLabel,
                            kTypedElementsKindCount,
                        );
                    }
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_typed_array);
                CodeAssembler::Comment(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler_MessageWithSourceLocation::new(
                        c"typed elements".as_ptr(),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_d0e07.p(),
                        }),
                    ),
                );
                // Check if buffer has been detached.
                let buffer = CodeStubAssembler::LoadJSArrayBufferViewBuffer(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSArrayBufferView_JSArrayBufferView(
                        &mut CodeAssembler::Cast_HeapObject(
                            &raw mut (*this).base.base_CodeAssembler,
                            object,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsDetachedBuffer(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        buffer,
                    )),
                    miss,
                    goto_hint::kNone,
                );
                // Bounds check.
                let length = CodeStubAssembler::LoadJSTypedArrayLength(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSTypedArray_JSTypedArray(
                        &mut CodeAssembler::Cast_HeapObject(
                            &raw mut (*this).base.base_CodeAssembler,
                            object,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    optional_TNode_Int32T::new(nullopt),
                );
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(intptr_index),
                        TNode_WordT::new_UintPtrT(length),
                    )),
                    out_of_bounds,
                    goto_hint::kNone,
                );
                if access_mode == accessor_assembler_load_access_mode::kHas {
                    ExitPoint::Return(
                        exit_point,
                        TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(
                            this as *mut CodeStubAssembler,
                        )),
                    );
                } else {
                    TypedCodeAssemblerVariable_RawPtrT::op_assign(
                        &raw mut data_ptr,
                        CodeStubAssembler::LoadJSTypedArrayDataPtr(
                            this as *mut CodeStubAssembler,
                            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSTypedArray_JSTypedArray(
                                &mut CodeAssembler::Cast_HeapObject(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    object,
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                    );
                    let mut elements_kind_labels: [*mut CodeAssemblerLabel; 12] = [
                        &raw mut uint8_elements,
                        &raw mut uint8_elements,
                        &raw mut int8_elements,
                        &raw mut uint16_elements,
                        &raw mut int16_elements,
                        &raw mut uint32_elements,
                        &raw mut int32_elements,
                        &raw mut float32_elements,
                        &raw mut float64_elements,
                        &raw mut bigint64_elements,
                        &raw mut biguint64_elements,
                        &raw mut float16_elements,
                    ];
                    let mut elements_kinds: [i32; 12] = [
                        UINT8_ELEMENTS as i32,
                        UINT8_CLAMPED_ELEMENTS as i32,
                        INT8_ELEMENTS as i32,
                        UINT16_ELEMENTS as i32,
                        INT16_ELEMENTS as i32,
                        UINT32_ELEMENTS as i32,
                        INT32_ELEMENTS as i32,
                        FLOAT32_ELEMENTS as i32,
                        FLOAT64_ELEMENTS as i32,
                        BIGINT64_ELEMENTS as i32,
                        BIGUINT64_ELEMENTS as i32,
                        FLOAT16_ELEMENTS as i32,
                    ];
                    let kTypedElementsKindCount = (LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
                        - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
                        + 1) as usize;
                    CodeAssembler::Switch(
                        &raw mut (*this).base.base_CodeAssembler,
                        elements_kind.to_Node_ptr(),
                        miss,
                        &raw mut elements_kinds as *const i32,
                        &raw mut elements_kind_labels as *mut *mut CodeAssemblerLabel,
                        kTypedElementsKindCount,
                    );
                }
                if access_mode != accessor_assembler_load_access_mode::kHas {
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut uint8_elements);
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"UINT8_ELEMENTS".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_4bd86.p(),
                            }),
                        ),
                    );
                    let element = TNode_Int32T::new_Uint8T(CodeAssembler::Load_Uint8T_TNode_WordT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_RawPtrT::value(&raw const data_ptr).to_Node_ptr(),
                        TNode_WordT::new_IntPtrT(intptr_index),
                    ));
                    ExitPoint::Return(
                        exit_point,
                        TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(this as *mut CodeStubAssembler, element)),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut int8_elements);
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"INT8_ELEMENTS".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_98984.p(),
                            }),
                        ),
                    );
                    let element = TNode_Int32T::new_Int8T(CodeAssembler::Load_Int8T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_RawPtrT::value(&raw const data_ptr).to_Node_ptr(),
                        TNode_WordT::new_IntPtrT(intptr_index),
                    ));
                    ExitPoint::Return(
                        exit_point,
                        TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(this as *mut CodeStubAssembler, element)),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut uint16_elements);
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"UINT16_ELEMENTS".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_af6b0.p(),
                            }),
                        ),
                    );
                    let index = CodeAssembler::WordShl_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        intptr_index,
                        TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            1,
                        )),
                    );
                    let element = TNode_Int32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_RawPtrT::value(&raw const data_ptr).to_Node_ptr(),
                        TNode_WordT::new_IntPtrT(index),
                    ));
                    ExitPoint::Return(
                        exit_point,
                        TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(this as *mut CodeStubAssembler, element)),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut int16_elements);
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"INT16_ELEMENTS".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_13bf4.p(),
                            }),
                        ),
                    );
                    let index = CodeAssembler::WordShl_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        intptr_index,
                        TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            1,
                        )),
                    );
                    let element = TNode_Int32T::new_Int16T(CodeAssembler::Load_Int16T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_RawPtrT::value(&raw const data_ptr).to_Node_ptr(),
                        TNode_WordT::new_IntPtrT(index),
                    ));
                    ExitPoint::Return(
                        exit_point,
                        TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(this as *mut CodeStubAssembler, element)),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut uint32_elements);
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"UINT32_ELEMENTS".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_af1b7.p(),
                            }),
                        ),
                    );
                    let index = CodeAssembler::WordShl_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        intptr_index,
                        TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            2,
                        )),
                    );
                    let element = CodeAssembler::Load_Uint32T_TNode_WordT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_RawPtrT::value(&raw const data_ptr).to_Node_ptr(),
                        TNode_WordT::new_IntPtrT(index),
                    );
                    ExitPoint::Return(
                        exit_point,
                        TNode_Object::new_Number(CodeStubAssembler::ChangeUint32ToTagged(
                            this as *mut CodeStubAssembler,
                            element,
                        )),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut int32_elements);
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"INT32_ELEMENTS".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_d0c34.p(),
                            }),
                        ),
                    );
                    let index = CodeAssembler::WordShl_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        intptr_index,
                        TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            2,
                        )),
                    );
                    let element = CodeAssembler::Load_Int32T_TNode_WordT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_RawPtrT::value(&raw const data_ptr).to_Node_ptr(),
                        TNode_WordT::new_IntPtrT(index),
                    );
                    ExitPoint::Return(
                        exit_point,
                        TNode_Object::new_Number(CodeStubAssembler::ChangeInt32ToTagged(
                            this as *mut CodeStubAssembler,
                            element,
                        )),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut float16_elements);
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"FLOAT16_ELEMENTS".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_41229.p(),
                            }),
                        ),
                    );
                    let index = CodeAssembler::WordShl_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        intptr_index,
                        TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            1,
                        )),
                    );
                    let raw_element = CodeAssembler::Load_Float16RawBitsT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_RawPtrT::value(&raw const data_ptr).to_Node_ptr(),
                        TNode_WordT::new_IntPtrT(index),
                    );
                    TypedCodeAssemblerVariable_Float64T::op_assign(
                        var_double_value,
                        CodeStubAssembler::ChangeFloat16ToFloat64(this as *mut CodeStubAssembler, raw_element),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, rebox_double);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut float32_elements);
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"FLOAT32_ELEMENTS".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_398b8.p(),
                            }),
                        ),
                    );
                    let index = CodeAssembler::WordShl_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        intptr_index,
                        TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            2,
                        )),
                    );
                    let element = CodeAssembler::Load_Float32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_RawPtrT::value(&raw const data_ptr).to_Node_ptr(),
                        TNode_WordT::new_IntPtrT(index),
                    );
                    TypedCodeAssemblerVariable_Float64T::op_assign(
                        var_double_value,
                        CodeAssembler::ChangeFloat32ToFloat64(&raw mut (*this).base.base_CodeAssembler, element),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, rebox_double);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut float64_elements);
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"FLOAT64_ELEMENTS".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_321b8.p(),
                            }),
                        ),
                    );
                    let index = CodeAssembler::WordShl_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        intptr_index,
                        TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            3,
                        )),
                    );
                    let element = CodeAssembler::Load_Float64T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_RawPtrT::value(&raw const data_ptr).to_Node_ptr(),
                        TNode_WordT::new_IntPtrT(index),
                    );
                    TypedCodeAssemblerVariable_Float64T::op_assign(var_double_value, element);
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, rebox_double);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut bigint64_elements);
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"BIGINT64_ELEMENTS".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_9fe60.p(),
                            }),
                        ),
                    );
                    ExitPoint::Return(
                        exit_point,
                        TNode_Object::new_Numeric(CodeStubAssembler::LoadFixedTypedArrayElementAsTagged(
                            this as *mut CodeStubAssembler,
                            TypedCodeAssemblerVariable_RawPtrT::value(&raw const data_ptr),
                            CodeAssembler::Unsigned(
                                &raw mut (*this).base.base_CodeAssembler,
                                TNode_WordT::new_IntPtrT(intptr_index),
                            ),
                            BIGINT64_ELEMENTS,
                        )),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut biguint64_elements);
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"BIGUINT64_ELEMENTS".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_72910.p(),
                            }),
                        ),
                    );
                    ExitPoint::Return(
                        exit_point,
                        TNode_Object::new_Numeric(CodeStubAssembler::LoadFixedTypedArrayElementAsTagged(
                            this as *mut CodeStubAssembler,
                            TypedCodeAssemblerVariable_RawPtrT::value(&raw const data_ptr),
                            CodeAssembler::Unsigned(
                                &raw mut (*this).base.base_CodeAssembler,
                                TNode_WordT::new_IntPtrT(intptr_index),
                            ),
                            BIGUINT64_ELEMENTS,
                        )),
                    );
                }
            }
        }
    }

    pub unsafe fn InvalidateValidityCellIfPrototype(
        this: *mut Self,
        map: TNode_Map,
        mut maybe_bitfield3: optional_TNode_Uint32T,
    ) {
        let mut is_prototype = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_prototype,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_prototype = rt::guard(&raw mut is_prototype);
        let mut cont = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut cont,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _cont = rt::guard(&raw mut cont);
        let mut bitfield3 = TNode_Uint32T::new();
        if maybe_bitfield3.to_bool() {
            bitfield3 = *optional_TNode_Uint32T::value(&raw mut maybe_bitfield3);
        } else {
            bitfield3 = CodeStubAssembler::LoadMapBitField3(this as *mut CodeStubAssembler, map);
        }
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Uint32T(bitfield3),
                BitField_bool_20_1::kMask,
            )),
            &raw mut is_prototype,
            &raw mut cont,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_prototype);
        let maybe_prototype_info = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Map(map),
            offset_of!(Map, transitions_or_prototype_info_) as i32,
        );
        // If there's no prototype info then there's nothing to invalidate.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(maybe_prototype_info),
            )),
            &raw mut cont,
            goto_hint::kNone,
        );
        let function = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::invalidate_prototype_chains_function(),
        );
        CodeAssembler::CallCFunction_pair_MachineType_TNode_Map(
            &raw mut (*this).base.base_CodeAssembler,
            function.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_TNode_Map_ref(MachineType::AnyTagged(), map),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut cont);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut cont);
    }

    pub unsafe fn GenericElementLoad(
        this: *mut Self,
        lookup_start_object: TNode_JSAnyNotSmi,
        lookup_start_object_map: TNode_Map,
        lookup_start_object_instance_type: TNode_Int32T,
        index: TNode_IntPtrT,
        slow: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"integer index".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1c152.p() }),
            ),
        );
        let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
        let _direct_exit = rt::guard(&raw mut direct_exit);
        let mut if_custom = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_custom,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_custom = rt::guard(&raw mut if_custom);
        let mut if_element_hole = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_element_hole,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_element_hole = rt::guard(&raw mut if_element_hole);
        let mut if_oob = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_oob,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_oob = rt::guard(&raw mut if_oob);
        let mut return_undefined = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_undefined,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_undefined = rt::guard(&raw mut return_undefined);
        // Receivers requiring non-standard element accesses (interceptors, access
        // checks, strings and string wrappers, proxies) are handled in the runtime.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCustomElementsReceiverInstanceType(
                this as *mut CodeStubAssembler,
                lookup_start_object_instance_type,
            )),
            &raw mut if_custom,
            goto_hint::kNone,
        );
        let elements_kind =
            CodeStubAssembler::LoadMapElementsKind(this as *mut CodeStubAssembler, lookup_start_object_map);
        let is_jsarray_condition =
            CodeStubAssembler::IsJSArrayInstanceType(this as *mut CodeStubAssembler, lookup_start_object_instance_type);
        let mut var_double_value = rt::room!(TypedCodeAssemblerVariable_Float64T);
        TypedCodeAssemblerVariable_Float64T::ctor(&raw mut var_double_value, &raw mut (*this).base.base_CodeAssembler);
        let _var_double_value = rt::guard(&raw mut var_double_value);
        let mut rebox_double = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut rebox_double,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_double_value as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _rebox_double = rt::guard(&raw mut rebox_double);
        // Unimplemented elements kinds fall back to a runtime call.
        let unimplemented_elements_kind = slow;
        Self::EmitElementLoad(
            this,
            TNode_HeapObject::new_JSAnyNotSmi(lookup_start_object),
            TNode_Word32T::new_Int32T(elements_kind),
            index,
            is_jsarray_condition,
            &raw mut if_element_hole,
            &raw mut rebox_double,
            &raw mut var_double_value,
            unimplemented_elements_kind,
            &raw mut if_oob,
            slow,
            &raw mut direct_exit,
            accessor_assembler_load_access_mode::kLoad,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut rebox_double);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_HeapNumber(CodeStubAssembler::AllocateHeapNumberWithValue(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_Float64T::value(&raw const var_double_value),
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_oob);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"out of bounds".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_13ca3.p() }),
            ),
        );
        // On TypedArrays, all OOB loads (positive and negative) return undefined
        // without ever checking the prototype chain.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSTypedArrayInstanceType(
                this as *mut CodeStubAssembler,
                lookup_start_object_instance_type,
            )),
            &raw mut return_undefined,
            goto_hint::kNone,
        );
        // Positive OOB indices within elements index range are effectively the same
        // as hole loads. Larger keys and negative keys are named loads.
        if CodeAssembler::Is64(&raw const (*this).base.base_CodeAssembler) {
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(index),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        JSObject::kMaxElementIndex as isize,
                    )),
                )),
                &raw mut if_element_hole,
                slow,
                branch_hint::kNone,
            );
        } else {
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(index),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                slow,
                &raw mut if_element_hole,
                branch_hint::kNone,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_element_hole);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"found the hole".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f311e.p() }),
            ),
        );
        Self::BranchIfPrototypesHaveNoElements(this, lookup_start_object_map, &raw mut return_undefined, slow);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_custom);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"check if string".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a4689.p() }),
            ),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsStringInstanceType(
                this as *mut CodeStubAssembler,
                lookup_start_object_instance_type,
            )),
            slow,
            goto_hint::kNone,
        );
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"load string character".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6c2c3.p() }),
            ),
        );
        let length = CodeStubAssembler::LoadStringLengthAsWord(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_JSAnyNotSmi_1::to_TNode_String__String_(&mut CodeAssembler::Cast_JSAnyNotSmi(
                &raw mut (*this).base.base_CodeAssembler,
                lookup_start_object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(index),
                TNode_WordT::new_IntPtrT(length),
            )),
            slow,
            goto_hint::kNone,
        );
        CodeAssembler::TailCallBuiltin_TNode_JSAnyNotSmi_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StringCharAt,
            TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
            lookup_start_object,
            index,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_undefined);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler)),
        );
    }

    pub unsafe fn GenericPropertyLoad(
        this: *mut Self,
        lookup_start_object: TNode_JSAnyNotSmi,
        lookup_start_object_map: TNode_Map,
        lookup_start_object_instance_type: TNode_Int32T,
        p: *const AccessorAssembler_LoadICParameters,
        slow: *mut CodeAssemblerLabel,
        use_stub_cache: AccessorAssembler_UseStubCache,
    ) {
        let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
        let _direct_exit = rt::guard(&raw mut direct_exit);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"key is unique name".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bb91a.p() }),
            ),
        );
        let mut if_found_on_lookup_start_object = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_found_on_lookup_start_object,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_found_on_lookup_start_object = rt::guard(&raw mut if_found_on_lookup_start_object);
        let mut if_property_dictionary = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_property_dictionary,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_property_dictionary = rt::guard(&raw mut if_property_dictionary);
        let mut lookup_prototype_chain = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut lookup_prototype_chain,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _lookup_prototype_chain = rt::guard(&raw mut lookup_prototype_chain);
        let mut special_receiver = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut special_receiver,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _special_receiver = rt::guard(&raw mut special_receiver);
        let mut var_details = rt::room!(TypedCodeAssemblerVariable_Uint32T);
        TypedCodeAssemblerVariable_Uint32T::ctor(&raw mut var_details, &raw mut (*this).base.base_CodeAssembler);
        let _var_details = rt::guard(&raw mut var_details);
        let mut var_value = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_value, &raw mut (*this).base.base_CodeAssembler);
        let _var_value = rt::guard(&raw mut var_value);
        let name = CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            AccessorAssembler_LoadICParameters::name(p),
            rt::EMPTY.as_ptr(),
        ));
        // Receivers requiring non-standard accesses (interceptors, access
        // checks, strings and string wrappers) are handled in the runtime.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSpecialReceiverInstanceType(
                this as *mut CodeStubAssembler,
                lookup_start_object_instance_type,
            )),
            &raw mut special_receiver,
            goto_hint::kNone,
        );
        // Check if the lookup_start_object has fast or slow properties.
        let bitfield3 = CodeStubAssembler::LoadMapBitField3(this as *mut CodeStubAssembler, lookup_start_object_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_21_1(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Uint32T(bitfield3),
            )),
            &raw mut if_property_dictionary,
            goto_hint::kNone,
        );
        {
            // Try looking up the property on the lookup_start_object; if unsuccessful,
            // look for a handler in the stub cache.
            let descriptors =
                CodeStubAssembler::LoadMapDescriptors(this as *mut CodeStubAssembler, lookup_start_object_map);
            let mut if_descriptor_found = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_descriptor_found,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_descriptor_found = rt::guard(&raw mut if_descriptor_found);
            let mut try_stub_cache = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_stub_cache,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_stub_cache = rt::guard(&raw mut try_stub_cache);
            let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_name_index, &raw mut (*this).base.base_CodeAssembler);
            let _var_name_index = rt::guard(&raw mut var_name_index);
            let notfound: *mut CodeAssemblerLabel = if use_stub_cache as i32 == Self::kUseStubCache as i32 {
                &raw mut try_stub_cache
            } else {
                &raw mut lookup_prototype_chain
            };
            CodeStubAssembler::DescriptorLookup(
                this as *mut CodeStubAssembler,
                name,
                descriptors,
                bitfield3,
                &raw mut if_descriptor_found,
                &raw mut var_name_index,
                notfound,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_descriptor_found);
            CodeStubAssembler::LoadPropertyFromFastObject_TypedCodeAssemblerVariable_Uint32T_ptr(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSAnyNotSmi(lookup_start_object),
                lookup_start_object_map,
                descriptors,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index),
                &raw mut var_details,
                &raw mut var_value,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_found_on_lookup_start_object);
            if use_stub_cache as i32 == Self::kUseStubCache as i32 {
                let mut stub_cache = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut stub_cache,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _stub_cache = rt::guard(&raw mut stub_cache);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_stub_cache);
                // When there is no feedback vector don't use stub cache.
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                        this as *mut CodeStubAssembler,
                        TNode_Object::new_HeapObject(AccessorAssembler_LoadICParameters::vector(p)),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_f4ca2.p(),
                        }),
                    )),
                    &raw mut stub_cache,
                    goto_hint::kNone,
                );
                // Fall back to the slow path for private symbols.
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        TNode_HeapObject::new_Name(name),
                    )),
                    slow,
                    &raw mut lookup_prototype_chain,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut stub_cache);
                CodeAssembler::Comment(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler_MessageWithSourceLocation::new(
                        c"stub cache probe for fast property load".as_ptr(),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_c6784.p(),
                        }),
                    ),
                );
                let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
                TypedCodeAssemblerVariable_MaybeObject::ctor(
                    &raw mut var_handler,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_handler = rt::guard(&raw mut var_handler);
                let mut found_handler = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                    &raw mut found_handler,
                    &raw mut (*this).base.base_CodeAssembler,
                    &raw mut var_handler as *mut CodeAssemblerVariable,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _found_handler = rt::guard(&raw mut found_handler);
                let mut stub_cache_miss = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut stub_cache_miss,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _stub_cache_miss = rt::guard(&raw mut stub_cache_miss);
                Self::TryProbeStubCache(
                    this,
                    Isolate::load_stub_cache(CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler)),
                    TNode_JSAny::new_JSAnyNotSmi(lookup_start_object),
                    lookup_start_object_map,
                    name,
                    &raw mut found_handler,
                    &raw mut var_handler,
                    &raw mut stub_cache_miss,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut found_handler);
                {
                    rt::large!(lazy_p, AccessorAssembler_LazyLoadICParameters);
                    AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, p);
                    let _lazy_p = rt::guard(lazy_p);
                    Self::HandleLoadICHandlerCase(
                        this,
                        lazy_p,
                        TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                        &raw mut stub_cache_miss,
                        &raw mut direct_exit,
                        accessor_assembler_ic_mode::kNonGlobalIC,
                        on_non_existent::kReturnUndefined,
                        Self::kOnlyProperties,
                        accessor_assembler_load_access_mode::kLoad,
                    );
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut stub_cache_miss);
                // TODO(jkummerow): Check if the property exists on the prototype
                // chain. If it doesn't, then there's no point in missing.
                CodeAssembler::Comment(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler_MessageWithSourceLocation::new(
                        c"KeyedLoadGeneric_miss".as_ptr(),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_b6dfb.p(),
                        }),
                    ),
                );
                CodeAssembler::TailCallRuntime_TNode_JSAny_e179(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kKeyedLoadIC_Miss,
                    TNode_Object::new_Context(AccessorAssembler_LoadICParameters::context(p)),
                    AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p),
                    name,
                    AccessorAssembler_LoadICParameters::slot(p),
                    AccessorAssembler_LoadICParameters::vector(p),
                );
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_property_dictionary);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"dictionary property load".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6f157.p() }),
                ),
            );
            let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_name_index, &raw mut (*this).base.base_CodeAssembler);
            let _var_name_index_2 = rt::guard(&raw mut var_name_index);
            let mut dictionary_found = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut dictionary_found,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_name_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _dictionary_found = rt::guard(&raw mut dictionary_found);
            let properties = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadSlowProperties(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_JSAnyNotSmi_1::to_TNode_JSReceiver_JSReceiver(
                            &mut CodeAssembler::Cast_JSAnyNotSmi(
                                &raw mut (*this).base.base_CodeAssembler,
                                lookup_start_object,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                this as *mut CodeStubAssembler,
                properties,
                name,
                &raw mut dictionary_found,
                &raw mut var_name_index,
                &raw mut lookup_prototype_chain,
                CodeStubAssembler::kFindExisting,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut dictionary_found);
            CodeStubAssembler::LoadPropertyFromDictionary_NameDictionary(
                this as *mut CodeStubAssembler,
                properties,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index),
                &raw mut var_details,
                &raw mut var_value,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_found_on_lookup_start_object);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_found_on_lookup_start_object);
        let expected_receiver_mode: CodeStubAssembler_ExpectedReceiverMode =
            if AccessorAssembler_LoadICParameters::IsLoadSuperIC(p) {
                CodeStubAssembler::kExpectingAnyReceiver
            } else {
                CodeStubAssembler::kExpectingJSReceiver
            };
        let value = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAnyOrSharedFunctionInfo_JSAnyOrSharedFunctionInfo(
            &mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::CallGetterIfAccessorAndBailoutOnLazyClosures(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_Object::value(&raw const var_value),
                    optional_TNode_JSReceiver::new_CheckedNode_JSAnyNotSmi_1_0(&mut CodeAssembler::Cast_JSAnyNotSmi(
                        &raw mut (*this).base.base_CodeAssembler,
                        lookup_start_object,
                        rt::EMPTY.as_ptr(),
                    )),
                    TypedCodeAssemblerVariable_Uint32T::value(&raw const var_details),
                    AccessorAssembler_LoadICParameters::context(p),
                    AccessorAssembler_LoadICParameters::receiver(p),
                    expected_receiver_mode,
                    AccessorAssembler_LoadICParameters::name(p),
                    slow,
                    CodeStubAssembler::kCallJSGetterDontUseCachedName,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeStubAssembler::GotoIfLazyClosure(this as *mut CodeStubAssembler, value, slow);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_JSAnyOrSharedFunctionInfo(value),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut lookup_prototype_chain);
        {
            let mut var_holder_map = rt::room!(TypedCodeAssemblerVariable_Map);
            TypedCodeAssemblerVariable_Map::ctor(&raw mut var_holder_map, &raw mut (*this).base.base_CodeAssembler);
            let _var_holder_map = rt::guard(&raw mut var_holder_map);
            let mut var_holder_instance_type = rt::room!(TypedCodeAssemblerVariable_Int32T);
            TypedCodeAssemblerVariable_Int32T::ctor(
                &raw mut var_holder_instance_type,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_holder_instance_type = rt::guard(&raw mut var_holder_instance_type);
            let mut return_undefined = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut return_undefined,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _return_undefined = rt::guard(&raw mut return_undefined);
            let mut is_private_symbol = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut is_private_symbol,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_private_symbol = rt::guard(&raw mut is_private_symbol);
            let mut loop_ = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
                &raw mut loop_,
                &raw mut (*this).base.base_CodeAssembler,
                initializer_list_CodeAssemblerVariable_ptr {
                    __begin_: &[
                        &raw mut var_holder_map as *mut CodeAssemblerVariable,
                        &raw mut var_holder_instance_type as *mut CodeAssemblerVariable,
                    ] as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 2,
                },
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loop = rt::guard(&raw mut loop_);
            TypedCodeAssemblerVariable_Map::op_assign(&raw mut var_holder_map, lookup_start_object_map);
            TypedCodeAssemblerVariable_Int32T::op_assign(
                &raw mut var_holder_instance_type,
                lookup_start_object_instance_type,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_HeapObject::new_Name(name),
                )),
                &raw mut is_private_symbol,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loop_);
            {
                // Bailout if it can be an integer indexed exotic case.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSTypedArrayInstanceType(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable_Int32T::value(&raw const var_holder_instance_type),
                    )),
                    slow,
                    goto_hint::kNone,
                );
                let proto = TNode_HeapObject::new_JSPrototype(CodeStubAssembler::LoadMapPrototype(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_Map::value(&raw const var_holder_map),
                ));
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                        this as *mut CodeStubAssembler,
                        TNode_0ae0::new_HeapObject(proto),
                        TNode_0ae0::new_ReadOnly_Null(CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler)),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_4d1c6.p(),
                        }),
                    )),
                    &raw mut return_undefined,
                    goto_hint::kNone,
                );
                let proto_map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, proto);
                let proto_instance_type =
                    CodeStubAssembler::LoadMapInstanceType(this as *mut CodeStubAssembler, proto_map);
                TypedCodeAssemblerVariable_Map::op_assign(&raw mut var_holder_map, proto_map);
                TypedCodeAssemblerVariable_Int32T::op_assign(
                    &raw mut var_holder_instance_type,
                    TNode_Int32T::new_Uint16T(proto_instance_type),
                );
                let mut next_proto = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next_proto,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_proto = rt::guard(&raw mut next_proto);
                let mut return_value = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                    &raw mut return_value,
                    &raw mut (*this).base.base_CodeAssembler,
                    &raw mut var_value as *mut CodeAssemblerVariable,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _return_value = rt::guard(&raw mut return_value);
                let mut goto_slow = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut goto_slow,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _goto_slow = rt::guard(&raw mut goto_slow);
                CodeStubAssembler::TryGetOwnProperty(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_LoadICParameters::context(p),
                    AccessorAssembler_LoadICParameters::receiver(p),
                    CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSReceiver_JSReceiver(
                        &mut CodeAssembler::Cast_HeapObject(
                            &raw mut (*this).base.base_CodeAssembler,
                            proto,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    proto_map,
                    TNode_Int32T::new_Uint16T(proto_instance_type),
                    name,
                    &raw mut return_value,
                    &raw mut var_value,
                    &raw mut next_proto,
                    &raw mut goto_slow,
                    CodeStubAssembler::kExpectingAnyReceiver,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next_proto);
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut goto_slow);
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, slow);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_value);
                CodeStubAssembler::GotoIfLazyClosure(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSAnyOrSharedFunctionInfo_JSAnyOrSharedFunctionInfo(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable_Object::value(&raw const var_value),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    slow,
                );
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_Object::value(&raw const var_value),
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_private_symbol);
            // For private names that don't exist on the receiver, we bail
            // to the runtime to throw. For private symbols, we just return
            // undefined.
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsAnyPrivateName(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Name_1::to_TNode_Symbol_Symbol(&mut CodeAssembler::Cast_Name(
                        &raw mut (*this).base.base_CodeAssembler,
                        name,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                slow,
                &raw mut return_undefined,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_undefined);
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                    this as *mut CodeStubAssembler,
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut special_receiver);
        // TODO(ishell): Consider supporting WasmObjects.
        // TODO(jkummerow): Consider supporting JSModuleNamespace.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::InstanceTypeEqual(
                this as *mut CodeStubAssembler,
                lookup_start_object_instance_type,
                JS_PROXY_TYPE as i32,
            )),
            slow,
            goto_hint::kNone,
        );
        // Private field/symbol lookup is not supported.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_HeapObject::new_Name(name),
            )),
            slow,
            goto_hint::kNone,
        );
        ExitPoint::ReturnCallBuiltin_477a(
            &raw mut direct_exit,
            builtin::ProxyGetProperty,
            AccessorAssembler_LoadICParameters::context(p),
            lookup_start_object,
            name,
            AccessorAssembler_LoadICParameters::receiver(p),
            CodeAssembler::SmiConstant_OnNonExistent(
                &raw mut (*this).base.base_CodeAssembler,
                on_non_existent::kReturnUndefined,
            ),
        );
    }
}

pub type AccessorAssembler_StubCacheTable = i32;
impl AccessorAssembler {
    pub const kPrimary: AccessorAssembler_StubCacheTable = StubCache::kPrimary as i32;
    pub const kSecondary: AccessorAssembler_StubCacheTable = StubCache::kSecondary as i32;

    pub unsafe fn StubCachePrimaryOffset(this: *mut Self, name: TNode_Name, map: TNode_Map) -> TNode_IntPtrT {
        // Compute the hash of the name (use entire hash field).
        let raw_hash_field = TorqueGeneratedExportedMacrosAssembler::LoadNameRawHashField(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            name,
        );
        // Using only the low bits in 64-bit mode is unlikely to increase the
        // risk of collision even if the heap is spread over an area larger than
        // 4Gb (and not at all if it isn't).
        let map_word =
            CodeAssembler::BitcastTaggedToWord(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Map(map));
        let map32 = CodeStubAssembler::TruncateIntPtrToInt32(
            this as *mut CodeStubAssembler,
            CodeAssembler::UncheckedCast_IntPtrT_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::WordXor(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(map_word),
                    TNode_WordT::new_IntPtrT(CodeAssembler::WordShr_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        map_word,
                        StubCache::kPrimaryTableBits,
                    )),
                ),
            ),
        );
        // Base the offset on a simple combination of name and map.
        let hash = CodeAssembler::Int32Add_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Uint32T(raw_hash_field),
            TNode_Word32T::new_Int32T(map32),
        );
        let mask = ((StubCache::kPrimaryTableSize - 1) << StubCache::kCacheIndexShift) as u32;
        let result = CodeAssembler::ChangeUint32ToWord(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Word32And_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                hash,
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    mask as i32,
                )),
            ),
        );
        CodeAssembler::Signed(&raw mut (*this).base.base_CodeAssembler, TNode_WordT::new_UintPtrT(result))
    }

    pub unsafe fn StubCacheSecondaryOffset(this: *mut Self, name: TNode_Name, map: TNode_Map) -> TNode_IntPtrT {
        // Use the seed from the primary cache in the secondary cache.
        let name32 = CodeStubAssembler::TruncateIntPtrToInt32(
            this as *mut CodeStubAssembler,
            CodeAssembler::BitcastTaggedToWord(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Name(name)),
        );
        let map32 = CodeStubAssembler::TruncateIntPtrToInt32(
            this as *mut CodeStubAssembler,
            CodeAssembler::BitcastTaggedToWord(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Map(map)),
        );
        // Base the offset on a simple combination of name and map.
        let hash_a =
            TNode_Word32T::new_Int32T(CodeAssembler::Int32Add(&raw mut (*this).base.base_CodeAssembler, map32, name32));
        let hash_b =
            CodeAssembler::Word32Shr(&raw mut (*this).base.base_CodeAssembler, hash_a, StubCache::kSecondaryTableBits);
        let hash = CodeAssembler::Int32Add_TNode_Word32T(&raw mut (*this).base.base_CodeAssembler, hash_a, hash_b);
        let mask: i32 = (StubCache::kSecondaryTableSize - 1) << StubCache::kCacheIndexShift;
        let result = CodeAssembler::ChangeUint32ToWord(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Word32And_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                hash,
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, mask)),
            ),
        );
        CodeAssembler::Signed(&raw mut (*this).base.base_CodeAssembler, TNode_WordT::new_UintPtrT(result))
    }

    pub unsafe fn TryProbeStubCacheTable(
        this: *mut Self,
        stub_cache: *mut StubCache,
        table_id: AccessorAssembler_StubCacheTable,
        mut entry_offset: TNode_IntPtrT,
        name: TNode_Object,
        map: TNode_Map,
        if_handler: *mut CodeAssemblerLabel,
        var_handler: *mut TypedCodeAssemblerVariable_MaybeObject,
        if_miss: *mut CodeAssemblerLabel,
    ) {
        let table = table_id as StubCache_Table;
        // The {table_offset} holds the entry offset times four (due to masking
        // and shifting optimizations).
        let kMultiplier = (size_of::<StubCache_Entry>() >> StubCache::kCacheIndexShift) as i32;
        entry_offset = CodeAssembler::IntPtrMul_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            entry_offset,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kMultiplier as isize),
        );
        let key_base = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::Create_SCTableReference_ref(&StubCache::key_reference(stub_cache, table)),
        );
        // Check that the key in the entry matches the name. The key of an empty
        // entry is Smi zero, which never equals a name.
        let cached_key = CodeAssembler::Load_Object_TNode_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            key_base.to_Node_ptr(),
            TNode_WordT::new_IntPtrT(entry_offset),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(name),
                TNode_0ae0::new_Object(cached_key),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_966b5.p() }),
            )),
            if_miss,
            goto_hint::kNone,
        );
        // Check that the map in the entry matches.
        let cached_map = CodeAssembler::Load_Object_TNode_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            key_base.to_Node_ptr(),
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                entry_offset,
                CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    offset_of!(StubCache_Entry, map) as isize,
                ),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Map(map),
                TNode_0ae0::new_Object(cached_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2e8c8.p() }),
            )),
            if_miss,
            goto_hint::kNone,
        );
        let handler = CodeAssembler::ReinterpretCast_MaybeObject(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Load_Node_ptr(
                &raw mut (*this).base.base_CodeAssembler,
                MachineType::AnyTagged(),
                key_base.to_Node_ptr(),
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    entry_offset,
                    CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        offset_of!(StubCache_Entry, value) as isize,
                    ),
                )
                .to_Node_ptr(),
            ),
        );
        // We found the handler.
        TypedCodeAssemblerVariable_MaybeObject::op_assign(var_handler, handler);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_handler);
    }

    pub unsafe fn TryProbeStubCache(
        this: *mut Self,
        stub_cache: *mut StubCache,
        lookup_start_object: TNode_JSAny,
        lookup_start_object_map: TNode_Map,
        name: TNode_Name,
        if_handler: *mut CodeAssemblerLabel,
        var_handler: *mut TypedCodeAssemblerVariable_MaybeObject,
        if_miss: *mut CodeAssemblerLabel,
    ) {
        let mut try_secondary = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_secondary,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _try_secondary = rt::guard(&raw mut try_secondary);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let counters = Isolate::counters(CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler));
        CodeStubAssembler::IncrementCounter(
            this as *mut CodeStubAssembler,
            Counters::megamorphic_stub_cache_probes(counters),
            1,
        );
        // Probe the primary table.
        let primary_offset = Self::StubCachePrimaryOffset(this, name, lookup_start_object_map);
        Self::TryProbeStubCacheTable(
            this,
            stub_cache,
            Self::kPrimary,
            primary_offset,
            TNode_Object::new_Name(name),
            lookup_start_object_map,
            if_handler,
            var_handler,
            &raw mut try_secondary,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_secondary);
        // Probe the secondary table.
        let secondary_offset = Self::StubCacheSecondaryOffset(this, name, lookup_start_object_map);
        Self::TryProbeStubCacheTable(
            this,
            stub_cache,
            Self::kSecondary,
            secondary_offset,
            TNode_Object::new_Name(name),
            lookup_start_object_map,
            if_handler,
            var_handler,
            &raw mut miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        CodeStubAssembler::IncrementCounter(
            this as *mut CodeStubAssembler,
            Counters::megamorphic_stub_cache_misses(counters),
            1,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_miss);
    }

    pub unsafe fn LoadIC_BytecodeHandler(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        exit_point: *mut ExitPoint,
    ) {
        // This function is hand-tuned to omit frame construction for common cases,
        // e.g.: monomorphic field and constant loads through smi handlers.
        // Polymorphic ICs with a hit in the first two entries also omit frames.
        // TODO(jgruber): Frame omission is fragile and can be affected by minor
        // changes in control flow and logic. We currently have no way of ensuring
        // that no frame is constructed, so it's easy to break this optimization by
        // accident.
        let mut stub_call = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut stub_call,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _stub_call = rt::guard(&raw mut stub_call);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let mut no_feedback = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut no_feedback,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _no_feedback = rt::guard(&raw mut no_feedback);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(AccessorAssembler_LazyLoadICParameters::vector(p)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f47d7.p() }),
            )),
            &raw mut no_feedback,
            goto_hint::kNone,
        );
        let lookup_start_object_map = AccessorAssembler_LazyLoadICParameters::receiver_and_lookup_start_object_map(p);
        // Inlined fast path.
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"LoadIC_BytecodeHandler_fast".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dd5f4.p() }),
                ),
            );
            let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
            TypedCodeAssemblerVariable_MaybeObject::ctor(
                &raw mut var_handler,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_handler = rt::guard(&raw mut var_handler);
            let mut try_polymorphic = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_polymorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_polymorphic = rt::guard(&raw mut try_polymorphic);
            let mut if_handler = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut if_handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_handler = rt::guard(&raw mut if_handler);
            let weak_lookup_start_object_map =
                TNode_HeapObjectReference::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_Map(lookup_start_object_map),
                ));
            let feedback = Self::TryMonomorphicCase(
                this,
                AccessorAssembler_LazyLoadICParameters::slot(p),
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_LazyLoadICParameters::vector(p),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                weak_lookup_start_object_map,
                &raw mut if_handler,
                &raw mut var_handler,
                &raw mut try_polymorphic,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
            Self::HandleLoadICHandlerCase(
                this,
                p,
                TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                &raw mut miss,
                exit_point,
                accessor_assembler_ic_mode::kNonGlobalIC,
                on_non_existent::kReturnUndefined,
                Self::kOnlyProperties,
                accessor_assembler_load_access_mode::kLoad,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_polymorphic);
            let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
                this as *mut CodeStubAssembler,
                feedback,
                &raw mut miss,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsWeakFixedArrayMap(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_Map(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, strong_feedback)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_95fa4.p() }),
                )),
                &raw mut stub_call,
                goto_hint::kNone,
            );
            Self::HandlePolymorphicCase(
                this,
                weak_lookup_start_object_map,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_WeakFixedArray_WeakFixedArray(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        strong_feedback,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                &raw mut if_handler,
                &raw mut var_handler,
                &raw mut miss,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut stub_call);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"LoadIC_BytecodeHandler_noninlined".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_feab3.p() }),
            ),
        );
        // Call into the stub that implements the non-inlined parts of LoadIC.
        ExitPoint::ReturnCallBuiltin_TNode_JSAny_57c6(
            exit_point,
            builtin::LoadIC_Noninlined,
            AccessorAssembler_LazyLoadICParameters::context(p),
            AccessorAssembler_LazyLoadICParameters::receiver_and_lookup_start_object(p),
            AccessorAssembler_LazyLoadICParameters::name(p),
            AccessorAssembler_LazyLoadICParameters::slot(p),
            AccessorAssembler_LazyLoadICParameters::vector(p),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut no_feedback);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"LoadIC_BytecodeHandler_nofeedback".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1aa84.p() }),
            ),
        );
        // Call into the stub that implements the non-inlined parts of LoadIC.
        ExitPoint::ReturnCallBuiltin_TNode_JSAny_aa2e(
            exit_point,
            builtin::LoadIC_NoFeedback,
            AccessorAssembler_LazyLoadICParameters::context(p),
            AccessorAssembler_LazyLoadICParameters::receiver(p),
            AccessorAssembler_LazyLoadICParameters::name(p),
            CodeAssembler::SmiConstant_FeedbackSlotKind(
                &raw mut (*this).base.base_CodeAssembler,
                feedback_slot_kind::kLoadProperty,
            ),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"LoadIC_BytecodeHandler_miss".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d8e8c.p() }),
            ),
        );
        ExitPoint::ReturnCallRuntime_TNode_JSAny_9259(
            exit_point,
            Runtime::kLoadIC_Miss,
            AccessorAssembler_LazyLoadICParameters::context(p),
            AccessorAssembler_LazyLoadICParameters::receiver(p),
            AccessorAssembler_LazyLoadICParameters::name(p),
            AccessorAssembler_LazyLoadICParameters::slot(p),
            AccessorAssembler_LazyLoadICParameters::vector(p),
        );
    }

    pub unsafe fn LoadIC(this: *mut Self, p: *const AccessorAssembler_LoadICParameters) {
        let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
        let _direct_exit = rt::guard(&raw mut direct_exit);
        let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
        TypedCodeAssemblerVariable_MaybeObject::ctor(&raw mut var_handler, &raw mut (*this).base.base_CodeAssembler);
        let _var_handler = rt::guard(&raw mut var_handler);
        let mut if_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(&raw mut if_handler);
        let mut non_inlined = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut non_inlined,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _non_inlined = rt::guard(&raw mut non_inlined);
        let mut try_polymorphic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_polymorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _try_polymorphic = rt::guard(&raw mut try_polymorphic);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let lookup_start_object_map = AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object_map(p);
        // Check monomorphic case.
        let weak_lookup_start_object_map = TNode_HeapObjectReference::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Map(lookup_start_object_map),
        ));
        let feedback = Self::TryMonomorphicCase(
            this,
            AccessorAssembler_LoadICParameters::slot(p),
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LoadICParameters::vector(p),
                    rt::EMPTY.as_ptr(),
                ),
            ),
            weak_lookup_start_object_map,
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut try_polymorphic,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
        {
            rt::large!(lazy_p, AccessorAssembler_LazyLoadICParameters);
            AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, p);
            let _lazy_p = rt::guard(lazy_p);
            Self::HandleLoadICHandlerCase(
                this,
                lazy_p,
                TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                &raw mut miss,
                &raw mut direct_exit,
                accessor_assembler_ic_mode::kNonGlobalIC,
                on_non_existent::kReturnUndefined,
                Self::kOnlyProperties,
                accessor_assembler_load_access_mode::kLoad,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_polymorphic);
        let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
            this as *mut CodeStubAssembler,
            feedback,
            &raw mut miss,
        );
        // Check polymorphic case.
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"LoadIC_try_polymorphic".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4ea86.p() }),
            ),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsWeakFixedArrayMap(
                this as *mut CodeStubAssembler,
                TNode_Object::new_Map(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, strong_feedback)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e338f.p() }),
            )),
            &raw mut non_inlined,
            goto_hint::kNone,
        );
        Self::HandlePolymorphicCase(
            this,
            weak_lookup_start_object_map,
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_WeakFixedArray_WeakFixedArray(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    strong_feedback,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut non_inlined);
        Self::LoadIC_Noninlined(
            this,
            p,
            lookup_start_object_map,
            strong_feedback,
            &raw mut var_handler,
            &raw mut if_handler,
            &raw mut miss,
            &raw mut direct_exit,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        ExitPoint::ReturnCallRuntime_TNode_JSAny_9259(
            &raw mut direct_exit,
            Runtime::kLoadIC_Miss,
            AccessorAssembler_LoadICParameters::context(p),
            AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p),
            AccessorAssembler_LoadICParameters::name(p),
            AccessorAssembler_LoadICParameters::slot(p),
            AccessorAssembler_LoadICParameters::vector(p),
        );
    }

    pub unsafe fn LoadSuperIC(this: *mut Self, p: *const AccessorAssembler_LoadICParameters) {
        let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
        let _direct_exit = rt::guard(&raw mut direct_exit);
        let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
        TypedCodeAssemblerVariable_MaybeObject::ctor(&raw mut var_handler, &raw mut (*this).base.base_CodeAssembler);
        let _var_handler = rt::guard(&raw mut var_handler);
        let mut if_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(&raw mut if_handler);
        let mut no_feedback = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut no_feedback,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _no_feedback = rt::guard(&raw mut no_feedback);
        let mut non_inlined = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut non_inlined,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _non_inlined = rt::guard(&raw mut non_inlined);
        let mut try_polymorphic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_polymorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _try_polymorphic = rt::guard(&raw mut try_polymorphic);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(AccessorAssembler_LoadICParameters::vector(p)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d1c0d.p() }),
            )),
            &raw mut no_feedback,
            goto_hint::kNone,
        );
        // The lookup start object cannot be a SMI, since it's the home object's
        // prototype, and it's not possible to set SMIs as prototypes.
        let lookup_start_object_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_LoadICParameters::lookup_start_object(p),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDeprecatedMap(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            &raw mut miss,
            goto_hint::kNone,
        );
        let weak_lookup_start_object_map = TNode_HeapObjectReference::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Map(lookup_start_object_map),
        ));
        let feedback = Self::TryMonomorphicCase(
            this,
            AccessorAssembler_LoadICParameters::slot(p),
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LoadICParameters::vector(p),
                    rt::EMPTY.as_ptr(),
                ),
            ),
            weak_lookup_start_object_map,
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut try_polymorphic,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
        {
            rt::large!(lazy_p, AccessorAssembler_LazyLoadICParameters);
            AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, p);
            let _lazy_p = rt::guard(lazy_p);
            Self::HandleLoadICHandlerCase(
                this,
                lazy_p,
                TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                &raw mut miss,
                &raw mut direct_exit,
                accessor_assembler_ic_mode::kNonGlobalIC,
                on_non_existent::kReturnUndefined,
                Self::kOnlyProperties,
                accessor_assembler_load_access_mode::kLoad,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut no_feedback);
        Self::LoadSuperIC_NoFeedback(this, p);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_polymorphic);
        let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
            this as *mut CodeStubAssembler,
            feedback,
            &raw mut miss,
        );
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"LoadSuperIC_try_polymorphic".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_381de.p() }),
            ),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsWeakFixedArrayMap(
                this as *mut CodeStubAssembler,
                TNode_Object::new_Map(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, strong_feedback)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ed208.p() }),
            )),
            &raw mut non_inlined,
            goto_hint::kNone,
        );
        Self::HandlePolymorphicCase(
            this,
            weak_lookup_start_object_map,
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_WeakFixedArray_WeakFixedArray(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    strong_feedback,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut non_inlined);
        // LoadIC_Noninlined can be used here, since it handles the
        // lookup_start_object != receiver case gracefully.
        Self::LoadIC_Noninlined(
            this,
            p,
            lookup_start_object_map,
            strong_feedback,
            &raw mut var_handler,
            &raw mut if_handler,
            &raw mut miss,
            &raw mut direct_exit,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        ExitPoint::ReturnCallRuntime_TNode_JSAny_8d39(
            &raw mut direct_exit,
            Runtime::kLoadWithReceiverIC_Miss,
            AccessorAssembler_LoadICParameters::context(p),
            AccessorAssembler_LoadICParameters::receiver(p),
            AccessorAssembler_LoadICParameters::lookup_start_object(p),
            AccessorAssembler_LoadICParameters::name(p),
            AccessorAssembler_LoadICParameters::slot(p),
            AccessorAssembler_LoadICParameters::vector(p),
        );
    }

    pub unsafe fn LoadIC_Field(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        field_location: AccessorAssembler_FieldLocation,
        field_kind: AccessorAssembler_FieldKind,
        field_index: i32,
    ) {
        let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
        let _direct_exit = rt::guard(&raw mut direct_exit);
        let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
        TypedCodeAssemblerVariable_MaybeObject::ctor(&raw mut var_handler, &raw mut (*this).base.base_CodeAssembler);
        let _var_handler = rt::guard(&raw mut var_handler);
        let mut if_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(&raw mut if_handler);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let mut receiver = TNode_Object::new_JSAny(AccessorAssembler_LazyLoadICParameters::receiver(p));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(receiver),
            )),
            &raw mut miss,
            goto_hint::kNone,
        );
        let map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler::UncheckedCast_HeapObject_Object(&raw mut (*this).base.base_CodeAssembler, receiver),
        );
        let weak_map = TNode_HeapObjectReference::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Map(map),
        ));
        Self::TryMonomorphicCase(
            this,
            AccessorAssembler_LazyLoadICParameters::slot(p),
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LazyLoadICParameters::vector(p),
                    rt::EMPTY.as_ptr(),
                ),
            ),
            weak_map,
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
        let mut offset = TNode_IntPtrT::new();
        let mut holder = TNode_HeapObject::new();
        if field_index != Self::kNotSpecifiedFieldIndex {
            let mut field_offset: i32 = 0;
            if field_location == accessor_assembler_field_location::kInObject {
                field_offset = JSObject::kHeaderSize.wrapping_add(field_index.wrapping_mul(kTaggedSize));
            } else {
                field_offset = PropertyArray::OffsetOfElementAt(field_index);
            }
            let target_handler = LoadHandler::LoadField_i32_bool_bool_InternalIndex(
                field_offset / kTaggedSize,
                field_location == accessor_assembler_field_location::kInObject,
                false,
                InternalIndex::NotFound(),
            );
            let mut mask: usize = Smi::From31BitPattern(
                (base_BitField_Kind_0_4_7db43::kMask
                    | BitField_bool_17_1::kMask
                    | BitField_bool_18_1::kMask
                    | BitField_u32_6_11::kMask) as i32,
            )
            .base
            .ptr()
                | kSmiTagMask as usize;
            if SmiValuesAre31Bits() {
                let _cmp = CmpEQImpl_i32_i32(kSmiShiftSize + kSmiTagSize, 1);
                rt::check!(_cmp, V8_Fatal, c"kSmiShiftSize + kSmiTagSize == 1");
                let handler_word = TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateIntPtrToInt32(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::BitcastTaggedToWordForTagAndSmiBits(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_0ae0::new_MaybeObject(TypedCodeAssemblerVariable_MaybeObject::value(
                            &raw const var_handler,
                        )),
                    ),
                ));
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::Word32And_TNode_Word32T(
                            &raw mut (*this).base.base_CodeAssembler,
                            handler_word,
                            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                                &raw mut (*this).base.base_CodeAssembler,
                                mask as i32,
                            )),
                        ),
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            (target_handler.base.ptr() & mask) as i32,
                        )),
                    )),
                    &raw mut miss,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(CodeAssembler::WordAnd_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            CodeAssembler::BitcastTaggedToWordForTagAndSmiBits(
                                &raw mut (*this).base.base_CodeAssembler,
                                TNode_0ae0::new_MaybeObject(TypedCodeAssemblerVariable_MaybeObject::value(
                                    &raw const var_handler,
                                )),
                            ),
                            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, mask as isize),
                        )),
                        TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            (target_handler.base.ptr() & mask) as isize,
                        )),
                    )),
                    &raw mut miss,
                    goto_hint::kNone,
                );
            }
            offset = CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, field_offset as isize);
            {
                let mut t_1 = rt::room!(CodeAssembler_CheckedNode_Object_1);
                let mut t_2 = rt::room!(CodeAssembler_CheckedNode_Object_1);
                holder = if field_location == accessor_assembler_field_location::kInObject {
                    t_1 = CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        receiver,
                        rt::EMPTY.as_ptr(),
                    );
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&raw mut t_1)
                } else {
                    t_2 = CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        receiver,
                        rt::EMPTY.as_ptr(),
                    );
                    CodeStubAssembler::LoadFastProperties(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(&raw mut t_2),
                        true,
                    )
                };
            }
        } else {
            // Not specified field index.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                )),
                &raw mut miss,
                goto_hint::kNone,
            );
            let smi_handler =
                CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_MaybeObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                    rt::EMPTY.as_ptr(),
                ));
            let handler_word = CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, smi_handler);
            let mut mask = (base_BitField_Kind_0_4_7db43::kMask | BitField_bool_18_1::kMask) as i32;
            // Only check field location if it is not kNotSpecified.
            if field_location != accessor_assembler_field_location::kNotSpecified {
                mask |= BitField_bool_17_1::kMask as i32;
            }
            // Compute target_handler.
            let target_handler = LoadHandler::LoadField_i32_bool_bool_InternalIndex(
                0,
                field_location == accessor_assembler_field_location::kInObject,
                field_kind == accessor_assembler_field_kind::kDouble,
                InternalIndex::NotFound(),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(CodeAssembler::Word32And_TNode_Int32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        handler_word,
                        CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, mask),
                    )),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        target_handler.value(),
                    )),
                )),
                &raw mut miss,
                goto_hint::kNone,
            );
            let offset_in_words = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(CodeStubAssembler::DecodeWordFromWord32_BitField_u32_6_11(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(handler_word),
                )),
            );
            offset = CodeStubAssembler::TimesTaggedSize_TNode_IntPtrT(this as *mut CodeStubAssembler, offset_in_words);
            if field_location == accessor_assembler_field_location::kInObject {
                holder = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                    &mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        receiver,
                        rt::EMPTY.as_ptr(),
                    ),
                );
            } else if field_location == accessor_assembler_field_location::kOutOfObject {
                holder = CodeStubAssembler::LoadFastProperties(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            receiver,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    true,
                );
            } else {
                let is_inobject = CodeStubAssembler::IsSetWord32_BitField_bool_17_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(handler_word),
                );
                {
                    rt::large_temp!(t_3, __Cr_function_fn_73995);
                    rt::large_temp!(t_4, __Cr_function_fn_73995);
                    __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_1719c(
                        t_3.p(),
                        AccessorAssembler_LoadIC_Field_Lambda_3606 { this_: this, receiver: &raw mut receiver },
                    );
                    holder = CodeStubAssembler::Select_HeapObject(
                        this as *mut CodeStubAssembler,
                        is_inobject,
                        t_3.live(),
                        {
                            __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_c0586(
                                t_4.p(),
                                AccessorAssembler_LoadIC_Field_Lambda_3607 { this_: this, receiver: &raw mut receiver },
                            );
                            t_4.live()
                        },
                        branch_hint::kNone,
                    );
                }
            }
        }
        // Load field by offset.
        let value = CodeStubAssembler::LoadObjectField_TNode_IntPtrT(this as *mut CodeStubAssembler, holder, offset);
        if field_kind == accessor_assembler_field_kind::kNonDouble {
            ExitPoint::Return(&raw mut direct_exit, value);
        } else {
            // This is not an "old" Smi value from before a Smi->Double transition.
            // Rather, it's possible that since the last update of this IC, the Double
            // field transitioned to a Tagged field, and was then assigned a Smi.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(value),
                )),
                &raw mut miss,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                &raw mut miss,
                goto_hint::kNone,
            );
            // Rebox double.
            ExitPoint::Return(
                &raw mut direct_exit,
                TNode_Object::new_HeapNumber(CodeStubAssembler::AllocateHeapNumberWithValue(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::LoadHeapNumberValue(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                            &mut CodeAssembler::Cast_Object(
                                &raw mut (*this).base.base_CodeAssembler,
                                value,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        ExitPoint::ReturnCallRuntime_TNode_JSAny_9259(
            &raw mut direct_exit,
            Runtime::kLoadIC_Miss_FromBaseline,
            AccessorAssembler_LazyLoadICParameters::context(p),
            AccessorAssembler_LazyLoadICParameters::receiver(p),
            AccessorAssembler_LazyLoadICParameters::name(p),
            AccessorAssembler_LazyLoadICParameters::slot(p),
            AccessorAssembler_LazyLoadICParameters::vector(p),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_LoadIC_Field_Lambda_3606 {
    pub this_: *mut AccessorAssembler,
    pub receiver: *mut TNode_Object,
}

impl AccessorAssembler_LoadIC_Field_Lambda_3606 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> CodeAssembler_CheckedNode_Object_1 {
        CodeAssembler::Cast_Object(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            *(*this).receiver,
            rt::EMPTY.as_ptr(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_LoadIC_Field_Lambda_3607 {
    pub this_: *mut AccessorAssembler,
    pub receiver: *mut TNode_Object,
}

impl AccessorAssembler_LoadIC_Field_Lambda_3607 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_HeapObject {
        CodeStubAssembler::LoadFastProperties(
            (*this).this_ as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(&mut CodeAssembler::Cast_Object(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                *(*this).receiver,
                rt::EMPTY.as_ptr(),
            )),
            true,
        )
    }
}

impl AccessorAssembler {
    pub unsafe fn LoadIC_Noninlined(
        this: *mut Self,
        p: *const AccessorAssembler_LoadICParameters,
        lookup_start_object_map: TNode_Map,
        feedback: TNode_HeapObject,
        var_handler: *mut TypedCodeAssemblerVariable_MaybeObject,
        if_handler: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
    ) {
        {
            let mut try_megamorphic = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_megamorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_megamorphic = rt::guard(&raw mut try_megamorphic);
            let mut try_homomorphic = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_homomorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_homomorphic = rt::guard(&raw mut try_homomorphic);
            let mut try_megadom = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_megadom,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_megadom = rt::guard(&raw mut try_megadom);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_HeapObject(feedback),
                    TNode_0ae0::new_ReadOnly_Symbol(CodeStubAssembler::MegamorphicSymbolConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fb49e.p() }),
                )),
                &raw mut try_megamorphic,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsWeakHomomorphicFixedArrayMap(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_Map(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, feedback)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d1258.p() }),
                )),
                &raw mut try_homomorphic,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_HeapObject(feedback),
                    TNode_0ae0::new_ReadOnly_Symbol(CodeStubAssembler::MegaDOMSymbolConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a1061.p() }),
                )),
                &raw mut try_megadom,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, miss);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_megamorphic);
            Self::TryProbeStubCache(
                this,
                Isolate::load_stub_cache(CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler)),
                AccessorAssembler_LoadICParameters::lookup_start_object(p),
                lookup_start_object_map,
                CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LoadICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                )),
                if_handler,
                var_handler,
                miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_homomorphic);
            Self::TryHomomorphicCase(
                this,
                TNode_Object::new_JSAny(AccessorAssembler_LoadICParameters::lookup_start_object(p)),
                lookup_start_object_map,
                CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LoadICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                )),
                TNode_Object::new_HeapObject(AccessorAssembler_LoadICParameters::vector(p)),
                AccessorAssembler_LoadICParameters::slot(p),
                miss,
                exit_point,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_megadom);
            Self::TryMegaDOMCase(
                this,
                AccessorAssembler_LoadICParameters::context(p),
                TNode_Object::new_JSAny(AccessorAssembler_LoadICParameters::lookup_start_object(p)),
                lookup_start_object_map,
                var_handler,
                TNode_Object::new_HeapObject(AccessorAssembler_LoadICParameters::vector(p)),
                AccessorAssembler_LoadICParameters::slot(p),
                miss,
                exit_point,
            );
        }
    }

    pub unsafe fn LoadIC_NoFeedback(this: *mut Self, p: *const AccessorAssembler_LoadICParameters, ic_kind: TNode_Smi) {
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let lookup_start_object =
            TNode_Object::new_JSAny(AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(lookup_start_object),
            )),
            &raw mut miss,
            goto_hint::kNone,
        );
        let lookup_start_object_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                lookup_start_object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDeprecatedMap(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            &raw mut miss,
            goto_hint::kNone,
        );
        {
            // Special case for Function.prototype load, because it's very common
            // for ICs that are only executed once (MyFunc.prototype.foo = ...).
            let mut not_function_prototype = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut not_function_prototype,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _not_function_prototype = rt::guard(&raw mut not_function_prototype);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsPrototypeString(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_LoadICParameters::name(p),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2ba8e.p() }),
                )),
                &raw mut not_function_prototype,
                goto_hint::kNone,
            );
            CodeStubAssembler::GotoIfPrototypeRequiresRuntimeLookup(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
                lookup_start_object_map,
                &raw mut not_function_prototype,
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_JSAny(CodeStubAssembler::LoadJSFunctionPrototype(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            lookup_start_object,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    &raw mut miss,
                    std::ptr::null_mut::<CodeAssemblerLabel>(),
                    std::ptr::null_mut::<TypedCodeAssemblerVariable_JSAny>(),
                )),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut not_function_prototype);
        }
        let instance_type =
            CodeStubAssembler::LoadMapInstanceType(this as *mut CodeStubAssembler, lookup_start_object_map);
        Self::GenericPropertyLoad(
            this,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSAnyNotSmi_JSAnyNotSmi(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                lookup_start_object,
                rt::EMPTY.as_ptr(),
            )),
            lookup_start_object_map,
            TNode_Int32T::new_Uint16T(instance_type),
            p,
            &raw mut miss,
            Self::kDontUseStubCache,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        CodeAssembler::TailCallRuntime_TNode_JSAny_a719(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kLoadNoFeedbackIC_Miss,
            TNode_Object::new_Context(AccessorAssembler_LoadICParameters::context(p)),
            AccessorAssembler_LoadICParameters::receiver(p),
            AccessorAssembler_LoadICParameters::name(p),
            ic_kind,
        );
    }

    pub unsafe fn LoadSuperIC_NoFeedback(this: *mut Self, p: *const AccessorAssembler_LoadICParameters) {
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let lookup_start_object = TNode_Object::new_JSAny(AccessorAssembler_LoadICParameters::lookup_start_object(p));
        // The lookup start object cannot be a SMI, since it's the home object's
        // prototype, and it's not possible to set SMIs as prototypes.
        let lookup_start_object_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                lookup_start_object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDeprecatedMap(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            &raw mut miss,
            goto_hint::kNone,
        );
        let instance_type =
            CodeStubAssembler::LoadMapInstanceType(this as *mut CodeStubAssembler, lookup_start_object_map);
        Self::GenericPropertyLoad(
            this,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSAnyNotSmi_JSAnyNotSmi(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                lookup_start_object,
                rt::EMPTY.as_ptr(),
            )),
            lookup_start_object_map,
            TNode_Int32T::new_Uint16T(instance_type),
            p,
            &raw mut miss,
            Self::kDontUseStubCache,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        CodeAssembler::TailCallRuntime_TNode_JSAny_a8bb(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kLoadWithReceiverNoFeedbackIC_Miss,
            TNode_Object::new_Context(AccessorAssembler_LoadICParameters::context(p)),
            AccessorAssembler_LoadICParameters::receiver(p),
            AccessorAssembler_LoadICParameters::lookup_start_object(p),
            AccessorAssembler_LoadICParameters::name(p),
        );
    }

    pub unsafe fn LoadGlobalIC(
        this: *mut Self,
        maybe_feedback_vector: TNode_HeapObject,
        lazy_slot: *const __Cr_function_fn_049ba,
        lazy_context: *const __Cr_function_fn_baa93,
        lazy_name: *const __Cr_function_fn_07a3a,
        typeof_mode: TypeofMode,
        exit_point: *mut ExitPoint,
    ) {
        let mut try_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_handler = rt::guard(&raw mut try_handler);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let mut no_feedback = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut no_feedback,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _no_feedback = rt::guard(&raw mut no_feedback);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(maybe_feedback_vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dcb71.p() }),
            )),
            &raw mut no_feedback,
            goto_hint::kNone,
        );
        let slot = __Cr_function_fn_049ba::call(lazy_slot);
        let vector = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
            &mut CodeAssembler::Cast_HeapObject(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_feedback_vector,
                rt::EMPTY.as_ptr(),
            ),
        );
        Self::LoadGlobalIC_TryPropertyCellCase(
            this,
            vector,
            slot,
            lazy_context,
            exit_point,
            &raw mut try_handler,
            &raw mut miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_handler);
        Self::LoadGlobalIC_TryHandlerCase(
            this,
            vector,
            slot,
            lazy_context,
            lazy_name,
            typeof_mode,
            exit_point,
            &raw mut miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"LoadGlobalIC_MissCase".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b1ab5.p() }),
            ),
        );
        let context = __Cr_function_fn_baa93::call(lazy_context);
        let name = __Cr_function_fn_07a3a::call(lazy_name);
        ExitPoint::ReturnCallRuntime_TNode_Name_184c(
            exit_point,
            Runtime::kLoadGlobalIC_Miss,
            context,
            name,
            slot,
            maybe_feedback_vector,
            CodeAssembler::SmiConstant_TypeofMode(&raw mut (*this).base.base_CodeAssembler, typeof_mode),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut no_feedback);
        let ic_kind = if typeof_mode == typeof_mode::kInside {
            feedback_slot_kind::kLoadGlobalInsideTypeof
        } else {
            feedback_slot_kind::kLoadGlobalNotInsideTypeof
        } as i32;
        ExitPoint::ReturnCallBuiltin_TNode_Name_TNode_Smi(
            exit_point,
            builtin::LoadGlobalIC_NoFeedback,
            __Cr_function_fn_baa93::call(lazy_context),
            __Cr_function_fn_07a3a::call(lazy_name),
            CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, ic_kind),
        );
    }

    pub unsafe fn LoadGlobalIC_TryPropertyCellCase(
        this: *mut Self,
        vector: TNode_FeedbackVector,
        slot: TNode_TaggedIndex,
        lazy_context: *const __Cr_function_fn_baa93,
        exit_point: *mut ExitPoint,
        try_handler: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"LoadGlobalIC_TryPropertyCellCase".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_22440.p() }),
            ),
        );
        let mut if_lexical_var = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_lexical_var,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_lexical_var = rt::guard(&raw mut if_lexical_var);
        let mut if_property_cell = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_property_cell,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_property_cell = rt::guard(&raw mut if_property_cell);
        let maybe_weak_ref =
            CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(this as *mut CodeStubAssembler, vector, slot, 0);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(this as *mut CodeStubAssembler, maybe_weak_ref)),
            &raw mut if_lexical_var,
            &raw mut if_property_cell,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_property_cell);
        let property_cell = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_PropertyCell_PropertyCell(
            &mut CodeAssembler::Cast_HeapObject(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                    this as *mut CodeStubAssembler,
                    maybe_weak_ref,
                    try_handler,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let value = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_PropertyCell(property_cell),
            offset_of!(PropertyCell, value_) as i32,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(value),
                TNode_0ae0::new_ReadOnly_PropertyCellHole(CodeStubAssembler::PropertyCellHoleConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e1fa3.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        ExitPoint::Return(exit_point, value);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_lexical_var);
        // This branch handles the "lexical variable mode": the feedback is a SMI
        // encoding the variable location. (See
        // FeedbackNexus::ConfigureLexicalVarMode.)
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Load lexical variable".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_80b04.p() }),
            ),
        );
        let lexical_handler = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_MaybeObject(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_weak_ref,
                rt::EMPTY.as_ptr(),
            )),
        );
        let context_index = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeStubAssembler::DecodeWord_BitField_u32_0_12(
                this as *mut CodeStubAssembler,
                TNode_WordT::new_IntPtrT(lexical_handler),
            )),
        );
        let slot_index = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeStubAssembler::DecodeWord_BitField_u32_12_18(
                this as *mut CodeStubAssembler,
                TNode_WordT::new_IntPtrT(lexical_handler),
            )),
        );
        let context = __Cr_function_fn_baa93::call(lazy_context);
        let script_context =
            CodeStubAssembler::LoadScriptContext(this as *mut CodeStubAssembler, context, context_index);
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElement_TNode_IntPtrT(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            script_context,
            slot_index,
        );
        ExitPoint::Return(exit_point, result);
    }

    pub unsafe fn LoadGlobalIC_TryHandlerCase(
        this: *mut Self,
        vector: TNode_FeedbackVector,
        slot: TNode_TaggedIndex,
        lazy_context: *const __Cr_function_fn_baa93,
        lazy_name: *const __Cr_function_fn_07a3a,
        typeof_mode: TypeofMode,
        exit_point: *mut ExitPoint,
        miss: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"LoadGlobalIC_TryHandlerCase".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_67502.p() }),
            ),
        );
        let mut call_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_handler = rt::guard(&raw mut call_handler);
        let mut non_smi = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut non_smi,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _non_smi = rt::guard(&raw mut non_smi);
        let feedback_element = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
            this as *mut CodeStubAssembler,
            vector,
            slot,
            kTaggedSize,
        );
        let handler =
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
                &raw mut (*this).base.base_CodeAssembler,
                feedback_element,
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(handler),
                TNode_0ae0::new_ReadOnly_Symbol(CodeStubAssembler::UninitializedSymbolConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cc7c6.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        let on_nonexistent: OnNonExistent = if typeof_mode == typeof_mode::kNotInside {
            on_non_existent::kThrowReferenceError
        } else {
            on_non_existent::kReturnUndefined
        };
        let context = __Cr_function_fn_baa93::call(lazy_context);
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let receiver =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSGlobalProxy_JSGlobalProxy(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::GLOBAL_PROXY_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let global = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(native_context),
                Context::EXTENSION_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        rt::large!(lazy_p, AccessorAssembler_LazyLoadICParameters);
        {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::temp!(t_4, __Cr_function_fn_07a3a);
            rt::large_temp!(t_2, __Cr_function_fn_64ad2);
            rt::large_temp!(t_3, __Cr_function_fn_049ba);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_6ac14(
                t_1.p(),
                AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3843 { context },
            );
            Self::MakeLazyLoadICParameters(
                lazy_p,
                this,
                t_1.live(),
                TNode_JSAny::new_JSGlobalProxy(receiver),
                {
                    __Cr_function_fn_64ad2::ctor_function_fn_void(t_2.p(), {
                        *t_4.p() = __Cr_function_fn_07a3a::__Cr_new_function_fn_ref_44b63(lazy_name);
                        t_4.live()
                    });
                    t_2.live()
                },
                {
                    __Cr_function_fn_049ba::__Cr_ctor_Lambda_void_Lambda_647_cb9d4(
                        t_3.p(),
                        AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3844 { slot },
                    );
                    t_3.live()
                },
                TNode_HeapObject::new_FeedbackVector(vector),
                optional_TNode_JSAny::new_TNode_JSAny_ref_0(global),
            );
        }
        let _lazy_p = rt::guard(lazy_p);
        Self::HandleLoadICHandlerCase(
            this,
            lazy_p,
            TNode_MaybeObject::new_Object(handler),
            miss,
            exit_point,
            accessor_assembler_ic_mode::kGlobalIC,
            on_nonexistent,
            Self::kOnlyProperties,
            accessor_assembler_load_access_mode::kLoad,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3843 {
    pub context: TNode_Context,
}

impl AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3843 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { (*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3844 {
    pub slot: TNode_TaggedIndex,
}

impl AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3844 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_TaggedIndex { (*this).slot }
}

impl AccessorAssembler {
    pub unsafe fn ScriptContextTableLookup(
        this: *mut Self,
        name: TNode_Name,
        native_context: TNode_NativeContext,
        found_hole: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) {
        let script_context_table = CodeAssembler_CheckedNode_Object_1::to_TNode_ScriptContextTable_ScriptContextTable(
            &mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::SCRIPT_CONTEXT_TABLE_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let mut context_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut context_index,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, -1),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _context_index = rt::guard(&raw mut context_index);
        let mut loop_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut loop_,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut context_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(&raw mut loop_);
        let num_script_contexts = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(CodeStubAssembler::LoadObjectField_Uint32T(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_ScriptContextTable(script_context_table),
                    offset_of!(ScriptContextTable, length_) as i32,
                )),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loop_);
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut context_index,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const context_index),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
            ),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const context_index)),
                TNode_WordT::new_IntPtrT(num_script_contexts),
            )),
            not_found,
            goto_hint::kNone,
        );
        let script_context = CodeStubAssembler::LoadArrayElement_ScriptContextTable_IntPtrT(
            this as *mut CodeStubAssembler,
            script_context_table,
            TypedCodeAssemblerVariable_IntPtrT::value(&raw const context_index),
            0,
        );
        let scope_info =
            CodeAssembler_CheckedNode_Object_1::to_TNode_ScopeInfo_ScopeInfo(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    script_context,
                    Context::SCOPE_INFO_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let context_local_index =
            CodeStubAssembler::IndexOfLocalName(this as *mut CodeStubAssembler, scope_info, name, &raw mut loop_);
        let var_index = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                Context::MIN_CONTEXT_SLOTS as isize,
            ),
            context_local_index,
        );
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElement_TNode_IntPtrT(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            script_context,
            var_index,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsTdzHole(
                this as *mut CodeStubAssembler,
                result,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_285ab.p() }),
            )),
            found_hole,
            goto_hint::kNone,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }

    pub unsafe fn LoadGlobalIC_NoFeedback(
        this: *mut Self,
        context: TNode_Context,
        name: TNode_Object,
        smi_typeof_mode: TNode_Smi,
    ) {
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let mut regular_load = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut regular_load,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _regular_load = rt::guard(&raw mut regular_load);
        let mut throw_reference_error = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut throw_reference_error,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _throw_reference_error = rt::guard(&raw mut throw_reference_error);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsString(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    name,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut regular_load,
            goto_hint::kNone,
        );
        Self::ScriptContextTableLookup(
            this,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                name,
                rt::EMPTY.as_ptr(),
            )),
            native_context,
            &raw mut throw_reference_error,
            &raw mut regular_load,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut throw_reference_error);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallRuntime_Object_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kThrowReferenceError,
                TNode_Object::new_Context(context),
                name,
            ),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut regular_load);
        let global_object = CodeAssembler_CheckedNode_Object_1::to_TNode_JSGlobalObject_JSGlobalObject(
            &mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeAssembler::TailCallBuiltin_6539(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::LoadIC_NoFeedback,
            TNode_Object::new_Context(context),
            global_object,
            name,
            smi_typeof_mode,
        );
    }

    pub unsafe fn KeyedLoadIC(
        this: *mut Self,
        p: *const AccessorAssembler_LoadICParameters,
        access_mode: AccessorAssembler_LoadAccessMode,
    ) {
        let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
        let _direct_exit = rt::guard(&raw mut direct_exit);
        let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
        TypedCodeAssemblerVariable_MaybeObject::ctor(&raw mut var_handler, &raw mut (*this).base.base_CodeAssembler);
        let _var_handler = rt::guard(&raw mut var_handler);
        let mut if_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(&raw mut if_handler);
        let mut try_polymorphic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_polymorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_polymorphic = rt::guard(&raw mut try_polymorphic);
        let mut try_megamorphic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_megamorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_megamorphic = rt::guard(&raw mut try_megamorphic);
        let mut try_uninitialized = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_uninitialized,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_uninitialized = rt::guard(&raw mut try_uninitialized);
        let mut try_polymorphic_name = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_polymorphic_name,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_polymorphic_name = rt::guard(&raw mut try_polymorphic_name);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let mut generic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut generic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _generic = rt::guard(&raw mut generic);
        let lookup_start_object_map = AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object_map(p);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDeprecatedMap(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            &raw mut miss,
            goto_hint::kNone,
        );
        Self::TryEnumeratedKeyedLoad(this, p, lookup_start_object_map, &raw mut direct_exit);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(AccessorAssembler_LoadICParameters::vector(p)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7825a.p() }),
            )),
            &raw mut generic,
            goto_hint::kNone,
        );
        // Check monomorphic case.
        let weak_lookup_start_object_map = TNode_HeapObjectReference::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Map(lookup_start_object_map),
        ));
        let feedback = Self::TryMonomorphicCase(
            this,
            AccessorAssembler_LoadICParameters::slot(p),
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LoadICParameters::vector(p),
                    rt::EMPTY.as_ptr(),
                ),
            ),
            weak_lookup_start_object_map,
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut try_polymorphic,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
        {
            rt::large!(lazy_p, AccessorAssembler_LazyLoadICParameters);
            AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, p);
            let _lazy_p = rt::guard(lazy_p);
            Self::HandleLoadICHandlerCase(
                this,
                lazy_p,
                TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                &raw mut miss,
                &raw mut direct_exit,
                accessor_assembler_ic_mode::kNonGlobalIC,
                on_non_existent::kReturnUndefined,
                Self::kSupportElements,
                access_mode,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_polymorphic);
        let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
            this as *mut CodeStubAssembler,
            feedback,
            &raw mut miss,
        );
        // Check polymorphic case.
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"KeyedLoadIC_try_polymorphic".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cdd98.p() }),
            ),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsWeakFixedArrayMap(
                this as *mut CodeStubAssembler,
                TNode_Object::new_Map(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, strong_feedback)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6559f.p() }),
            )),
            &raw mut try_megamorphic,
            goto_hint::kNone,
        );
        Self::HandlePolymorphicCase(
            this,
            weak_lookup_start_object_map,
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_WeakFixedArray_WeakFixedArray(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    strong_feedback,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_megamorphic);
        // Check megamorphic case.
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"KeyedLoadIC_try_megamorphic".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_21646.p() }),
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_HeapObject(strong_feedback),
                TNode_0ae0::new_ReadOnly_Symbol(CodeStubAssembler::MegamorphicSymbolConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3a7c1.p() }),
            )),
            &raw mut generic,
            &raw mut try_uninitialized,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut generic);
        // TODO(jkummerow): Inline this? Or some of it?
        CodeAssembler::TailCallBuiltin_TNode_JSAny_fa85(
            &raw mut (*this).base.base_CodeAssembler,
            if access_mode == accessor_assembler_load_access_mode::kLoad {
                builtin::KeyedLoadIC_Megamorphic
            } else {
                builtin::KeyedHasIC_Megamorphic
            },
            TNode_Object::new_Context(AccessorAssembler_LoadICParameters::context(p)),
            AccessorAssembler_LoadICParameters::receiver(p),
            AccessorAssembler_LoadICParameters::name(p),
            AccessorAssembler_LoadICParameters::slot(p),
            AccessorAssembler_LoadICParameters::vector(p),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_uninitialized);
        // Check uninitialized case.
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"KeyedLoadIC_try_uninitialized".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7b7ce.p() }),
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_HeapObject(strong_feedback),
                TNode_0ae0::new_ReadOnly_Symbol(CodeStubAssembler::UninitializedSymbolConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f7ed6.p() }),
            )),
            &raw mut miss,
            &raw mut try_polymorphic_name,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_polymorphic_name);
        {
            // We might have a name in feedback, and a weak fixed array in the next
            // slot.
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"KeyedLoadIC_try_polymorphic_name".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_65286.p() }),
                ),
            );
            let mut var_name = rt::room!(TypedCodeAssemblerVariable_Name);
            TypedCodeAssemblerVariable_Name::ctor(&raw mut var_name, &raw mut (*this).base.base_CodeAssembler);
            let _var_name = rt::guard(&raw mut var_name);
            let mut if_polymorphic_name = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_polymorphic_name,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_polymorphic_name = rt::guard(&raw mut if_polymorphic_name);
            let mut feedback_matches = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut feedback_matches,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _feedback_matches = rt::guard(&raw mut feedback_matches);
            let mut if_internalized = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_internalized,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_internalized = rt::guard(&raw mut if_internalized);
            let mut if_notinternalized = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_notinternalized,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_notinternalized = rt::guard(&raw mut if_notinternalized);
            // Fast-case: The recorded {feedback} matches the {name}.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_HeapObject(strong_feedback),
                    TNode_0ae0::new_Object(AccessorAssembler_LoadICParameters::name(p)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2e6f4.p() }),
                )),
                &raw mut feedback_matches,
                goto_hint::kNone,
            );
            {
                let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
                TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_index, &raw mut (*this).base.base_CodeAssembler);
                let _var_index = rt::guard(&raw mut var_index);
                CodeStubAssembler::TryToName(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_LoadICParameters::name(p),
                    &raw mut miss,
                    &raw mut var_index,
                    &raw mut if_internalized,
                    &raw mut var_name,
                    &raw mut miss,
                    &raw mut if_notinternalized,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_internalized);
            // The {var_name} now contains a unique name.
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_HeapObject(strong_feedback),
                    TNode_0ae0::new_Name(TypedCodeAssemblerVariable_Name::value(&raw const var_name)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c7de1.p() }),
                )),
                &raw mut if_polymorphic_name,
                &raw mut miss,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_notinternalized);
            {
                let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
                TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_index, &raw mut (*this).base.base_CodeAssembler);
                let _var_index_2 = rt::guard(&raw mut var_index);
                CodeStubAssembler::TryInternalizeString(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_LoadICParameters::name(p),
                        rt::EMPTY.as_ptr(),
                    )),
                    &raw mut miss,
                    &raw mut var_index,
                    &raw mut if_internalized,
                    &raw mut var_name,
                    &raw mut miss,
                    &raw mut miss,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut feedback_matches);
            TypedCodeAssemblerVariable_Name::op_assign(
                &raw mut var_name,
                CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LoadICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_polymorphic_name);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_polymorphic_name);
            // If the name comparison succeeded, we know we have a weak fixed array
            // with at least one map/handler pair.
            CodeAssembler::TailCallBuiltin_TNode_JSAny_5708(
                &raw mut (*this).base.base_CodeAssembler,
                if access_mode == accessor_assembler_load_access_mode::kLoad {
                    builtin::KeyedLoadIC_PolymorphicName
                } else {
                    builtin::KeyedHasIC_PolymorphicName
                },
                TNode_Object::new_Context(AccessorAssembler_LoadICParameters::context(p)),
                AccessorAssembler_LoadICParameters::receiver(p),
                TypedCodeAssemblerVariable_Name::value(&raw const var_name),
                AccessorAssembler_LoadICParameters::slot(p),
                AccessorAssembler_LoadICParameters::vector(p),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"KeyedLoadIC_miss".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2f60a.p() }),
            ),
        );
        CodeAssembler::TailCallRuntime_TNode_JSAny_3bf6(
            &raw mut (*this).base.base_CodeAssembler,
            if access_mode == accessor_assembler_load_access_mode::kLoad {
                Runtime::kKeyedLoadIC_Miss
            } else {
                Runtime::kKeyedHasIC_Miss
            },
            TNode_Object::new_Context(AccessorAssembler_LoadICParameters::context(p)),
            AccessorAssembler_LoadICParameters::receiver(p),
            AccessorAssembler_LoadICParameters::name(p),
            AccessorAssembler_LoadICParameters::slot(p),
            AccessorAssembler_LoadICParameters::vector(p),
        );
    }

    pub unsafe fn KeyedLoadICGeneric(this: *mut Self, p: *const AccessorAssembler_LoadICParameters) {
        let mut var_name = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
            &raw mut var_name,
            AccessorAssembler_LoadICParameters::name(p),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_name = rt::guard(&raw mut var_name);
        let mut if_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_runtime = rt::guard(&raw mut if_runtime);
        let lookup_start_object = TNode_Object::new_JSAny(AccessorAssembler_LoadICParameters::lookup_start_object(p));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(lookup_start_object),
            )),
            &raw mut if_runtime,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNullOrUndefined(
                this as *mut CodeStubAssembler,
                lookup_start_object,
            )),
            &raw mut if_runtime,
            goto_hint::kNone,
        );
        {
            let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_index, &raw mut (*this).base.base_CodeAssembler);
            let _var_index = rt::guard(&raw mut var_index);
            let mut var_unique = rt::room!(TypedCodeAssemblerVariable_Name);
            TypedCodeAssemblerVariable_Name::ctor(&raw mut var_unique, &raw mut (*this).base.base_CodeAssembler);
            let _var_unique = rt::guard(&raw mut var_unique);
            let mut if_index = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_index,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_index = rt::guard(&raw mut if_index);
            let mut if_unique_name = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut if_unique_name,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_name as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_unique_name = rt::guard(&raw mut if_unique_name);
            let mut if_notunique = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_notunique,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_notunique = rt::guard(&raw mut if_notunique);
            let mut if_other = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_other,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_other = rt::guard(&raw mut if_other);
            CodeStubAssembler::TryToName(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_Object::value(&raw const var_name),
                &raw mut if_index,
                &raw mut var_index,
                &raw mut if_unique_name,
                &raw mut var_unique,
                &raw mut if_other,
                &raw mut if_notunique,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_unique_name);
            let pp = AccessorAssembler_LoadICParameters::new(
                p,
                TNode_Object::new_Name(TypedCodeAssemblerVariable_Name::value(&raw const var_unique)),
            );
            let lookup_start_object_map = CodeStubAssembler::LoadMap(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
            );
            Self::GenericPropertyLoad(
                this,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSAnyNotSmi_JSAnyNotSmi(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
                lookup_start_object_map,
                TNode_Int32T::new_Uint16T(CodeStubAssembler::LoadMapInstanceType(
                    this as *mut CodeStubAssembler,
                    lookup_start_object_map,
                )),
                &raw const pp,
                &raw mut if_runtime,
                Self::kUseStubCache,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_other);
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut var_name,
                CodeAssembler::CallBuiltin_Object_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::ToName,
                    TNode_Object::new_Context(AccessorAssembler_LoadICParameters::context(p)),
                    TypedCodeAssemblerVariable_Object::value(&raw const var_name),
                ),
            );
            CodeStubAssembler::TryToName(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_Object::value(&raw const var_name),
                &raw mut if_index,
                &raw mut var_index,
                &raw mut if_unique_name,
                &raw mut var_unique,
                &raw mut if_runtime,
                &raw mut if_notunique,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_notunique);
            if FlagValues::internalize_on_the_fly.to_bool() {
                // Ideally we could return undefined directly here if the name is not
                // found in the string table, i.e. it was never internalized, but that
                // invariant doesn't hold with named property interceptors (at this
                // point), so we take the {if_runtime} path instead.
                let mut if_in_string_table = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_in_string_table,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_in_string_table = rt::guard(&raw mut if_in_string_table);
                CodeStubAssembler::TryInternalizeString(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Object::value(&raw const var_name),
                        rt::EMPTY.as_ptr(),
                    )),
                    &raw mut if_index,
                    &raw mut var_index,
                    &raw mut if_in_string_table,
                    &raw mut var_unique,
                    &raw mut if_runtime,
                    &raw mut if_runtime,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_in_string_table);
                // TODO(bmeurer): We currently use a version of GenericPropertyLoad
                // here, where we don't try to probe the megamorphic stub cache
                // after successfully internalizing the incoming string. Past
                // experiments with this have shown that it causes too much traffic
                // on the stub cache. We may want to re-evaluate that in the future.
                let pp = AccessorAssembler_LoadICParameters::new(
                    p,
                    TNode_Object::new_Name(TypedCodeAssemblerVariable_Name::value(&raw const var_unique)),
                );
                let lookup_start_object_map = CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            lookup_start_object,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                Self::GenericPropertyLoad(
                    this,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSAnyNotSmi_JSAnyNotSmi(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            lookup_start_object,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    lookup_start_object_map,
                    TNode_Int32T::new_Uint16T(CodeStubAssembler::LoadMapInstanceType(
                        this as *mut CodeStubAssembler,
                        lookup_start_object_map,
                    )),
                    &raw const pp,
                    &raw mut if_runtime,
                    Self::kDontUseStubCache,
                );
            } else {
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_runtime);
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_index);
            let lookup_start_object_map = CodeStubAssembler::LoadMap(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
            );
            Self::GenericElementLoad(
                this,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSAnyNotSmi_JSAnyNotSmi(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
                lookup_start_object_map,
                TNode_Int32T::new_Uint16T(CodeStubAssembler::LoadMapInstanceType(
                    this as *mut CodeStubAssembler,
                    lookup_start_object_map,
                )),
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_index),
                &raw mut if_runtime,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_runtime);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"KeyedLoadGeneric_slow".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9f4b9.p() }),
            ),
        );
        // TODO(jkummerow): Should we use the GetProperty TF stub instead?
        CodeAssembler::TailCallRuntime_TNode_JSAny_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kGetProperty,
            TNode_Object::new_Context(AccessorAssembler_LoadICParameters::context(p)),
            AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p),
            TypedCodeAssemblerVariable_Object::value(&raw const var_name),
        );
    }

    pub unsafe fn KeyedLoadICPolymorphicName(
        this: *mut Self,
        p: *const AccessorAssembler_LoadICParameters,
        access_mode: AccessorAssembler_LoadAccessMode,
    ) {
        let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
        TypedCodeAssemblerVariable_MaybeObject::ctor(&raw mut var_handler, &raw mut (*this).base.base_CodeAssembler);
        let _var_handler = rt::guard(&raw mut var_handler);
        let mut if_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(&raw mut if_handler);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let lookup_start_object_map = AccessorAssembler_LoadICParameters::lookup_start_object_map(p);
        let name = CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            AccessorAssembler_LoadICParameters::name(p),
            rt::EMPTY.as_ptr(),
        ));
        let vector = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
            &mut CodeAssembler::Cast_HeapObject(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_LoadICParameters::vector(p),
                rt::EMPTY.as_ptr(),
            ),
        );
        let slot = AccessorAssembler_LoadICParameters::slot(p);
        let context = AccessorAssembler_LoadICParameters::context(p);
        // Check if we have a matching handler for the {lookup_start_object_map}.
        let feedback_element = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
            this as *mut CodeStubAssembler,
            vector,
            slot,
            kTaggedSize,
        );
        let array = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_WeakFixedArray_WeakFixedArray(
            &mut CodeAssembler::Cast_MaybeObject(
                &raw mut (*this).base.base_CodeAssembler,
                feedback_element,
                rt::EMPTY.as_ptr(),
            ),
        );
        Self::HandlePolymorphicCase(
            this,
            TNode_HeapObjectReference::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Map(lookup_start_object_map),
            )),
            array,
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
        {
            let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
            let _direct_exit = rt::guard(&raw mut direct_exit);
            rt::large!(lazy_p, AccessorAssembler_LazyLoadICParameters);
            AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, p);
            let _lazy_p = rt::guard(lazy_p);
            Self::HandleLoadICHandlerCase(
                this,
                lazy_p,
                TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                &raw mut miss,
                &raw mut direct_exit,
                accessor_assembler_ic_mode::kNonGlobalIC,
                on_non_existent::kReturnUndefined,
                Self::kOnlyProperties,
                access_mode,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"KeyedLoadIC_miss".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d6ee5.p() }),
            ),
        );
        CodeAssembler::TailCallRuntime_TNode_JSAny_d4f8(
            &raw mut (*this).base.base_CodeAssembler,
            if access_mode == accessor_assembler_load_access_mode::kLoad {
                Runtime::kKeyedLoadIC_Miss
            } else {
                Runtime::kKeyedHasIC_Miss
            },
            TNode_Object::new_Context(context),
            AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p),
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn StoreIC(this: *mut Self, p: *const AccessorAssembler_StoreICParameters) {
        let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
        TypedCodeAssemblerVariable_MaybeObject::ctor_TNode_MaybeObject(
            &raw mut var_handler,
            CodeAssembler::ReinterpretCast_MaybeObject(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0).to_Node_ptr(),
            ),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_handler = rt::guard(&raw mut var_handler);
        let mut if_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(&raw mut if_handler);
        let mut if_handler_from_stub_cache = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut if_handler_from_stub_cache,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_handler_from_stub_cache = rt::guard(&raw mut if_handler_from_stub_cache);
        let mut try_polymorphic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_polymorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_polymorphic = rt::guard(&raw mut try_polymorphic);
        let mut try_megamorphic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_megamorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_megamorphic = rt::guard(&raw mut try_megamorphic);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let mut no_feedback = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut no_feedback,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _no_feedback = rt::guard(&raw mut no_feedback);
        let receiver_map = AccessorAssembler_StoreICParameters::receiver_map(p);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDeprecatedMap(
                this as *mut CodeStubAssembler,
                receiver_map,
            )),
            &raw mut miss,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(AccessorAssembler_StoreICParameters::vector(p)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_14042.p() }),
            )),
            &raw mut no_feedback,
            goto_hint::kNone,
        );
        // Check monomorphic case.
        let weak_receiver_map = TNode_HeapObjectReference::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Map(receiver_map),
        ));
        let feedback = Self::TryMonomorphicCase(
            this,
            AccessorAssembler_StoreICParameters::slot(p),
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_StoreICParameters::vector(p),
                    rt::EMPTY.as_ptr(),
                ),
            ),
            weak_receiver_map,
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut try_polymorphic,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"StoreIC_if_handler".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ec28b.p() }),
            ),
        );
        Self::HandleStoreICHandlerCase(
            this,
            p,
            TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
            &raw mut miss,
            accessor_assembler_ic_mode::kNonGlobalIC,
            Self::kOnlyProperties,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_polymorphic);
        let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
            this as *mut CodeStubAssembler,
            feedback,
            &raw mut miss,
        );
        // Check polymorphic case.
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"StoreIC_try_polymorphic".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cd1dc.p() }),
            ),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsWeakFixedArrayMap(
                this as *mut CodeStubAssembler,
                TNode_Object::new_Map(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, strong_feedback)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_62dc4.p() }),
            )),
            &raw mut try_megamorphic,
            goto_hint::kNone,
        );
        Self::HandlePolymorphicCase(
            this,
            weak_receiver_map,
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_WeakFixedArray_WeakFixedArray(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    strong_feedback,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_megamorphic);
        // Check megamorphic case.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_HeapObject(strong_feedback),
                TNode_0ae0::new_ReadOnly_Symbol(CodeStubAssembler::MegamorphicSymbolConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e697a.p() }),
            )),
            &raw mut miss,
            goto_hint::kNone,
        );
        Self::TryProbeStubCache(
            this,
            AccessorAssembler_StoreICParameters::stub_cache(
                p,
                CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler),
            ),
            AccessorAssembler_StoreICParameters::receiver(p),
            receiver_map,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_StoreICParameters::name(p),
                rt::EMPTY.as_ptr(),
            )),
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut no_feedback);
        // TODO(v8:12548): refactor SetNamedIC as a subclass of StoreIC, which can
        // be called here and below when !p->IsDefineNamedOwn().
        let builtin: Builtin = if AccessorAssembler_StoreICParameters::IsAnyDefineNamedOwn(p) {
            builtin::DefineNamedOwnIC_NoFeedback
        } else {
            builtin::StoreIC_NoFeedback
        };
        CodeAssembler::TailCallBuiltin_TNode_JSAny_9d8d(
            &raw mut (*this).base.base_CodeAssembler,
            builtin,
            TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
            AccessorAssembler_StoreICParameters::receiver(p),
            AccessorAssembler_StoreICParameters::name(p),
            AccessorAssembler_StoreICParameters::value(p),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        let runtime: Runtime_FunctionId = if AccessorAssembler_StoreICParameters::IsAnyDefineNamedOwn(p) {
            Runtime::kDefineNamedOwnIC_Miss
        } else {
            Runtime::kStoreIC_Miss
        };
        CodeAssembler::TailCallRuntime_TNode_Object_c8c4(
            &raw mut (*this).base.base_CodeAssembler,
            runtime,
            TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
            AccessorAssembler_StoreICParameters::value(p),
            AccessorAssembler_StoreICParameters::slot(p),
            AccessorAssembler_StoreICParameters::vector(p),
            AccessorAssembler_StoreICParameters::receiver(p),
            AccessorAssembler_StoreICParameters::name(p),
        );
    }

    pub unsafe fn StoreGlobalIC(this: *mut Self, pp: *const AccessorAssembler_StoreICParameters) {
        let mut no_feedback = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut no_feedback,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _no_feedback = rt::guard(&raw mut no_feedback);
        let mut if_lexical_var = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_lexical_var,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_lexical_var = rt::guard(&raw mut if_lexical_var);
        let mut if_heapobject = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_heapobject,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_heapobject = rt::guard(&raw mut if_heapobject);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(AccessorAssembler_StoreICParameters::vector(pp)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2208f.p() }),
            )),
            &raw mut no_feedback,
            goto_hint::kNone,
        );
        let maybe_weak_ref = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_StoreICParameters::vector(pp),
                    rt::EMPTY.as_ptr(),
                ),
            ),
            AccessorAssembler_StoreICParameters::slot(pp),
            0,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(this as *mut CodeStubAssembler, maybe_weak_ref)),
            &raw mut if_lexical_var,
            &raw mut if_heapobject,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_heapobject);
        {
            let mut try_handler = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_handler,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_handler = rt::guard(&raw mut try_handler);
            let mut miss = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut miss,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _miss = rt::guard(&raw mut miss);
            let property_cell = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_PropertyCell_PropertyCell(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                        this as *mut CodeStubAssembler,
                        maybe_weak_ref,
                        &raw mut try_handler,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
            let _direct_exit = rt::guard(&raw mut direct_exit);
            Self::StoreGlobalIC_PropertyCellCase(
                this,
                property_cell,
                AccessorAssembler_StoreICParameters::value(pp),
                &raw mut direct_exit,
                &raw mut miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_handler);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"StoreGlobalIC_try_handler".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2a405.p() }),
                ),
            );
            let handler = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::vector(pp),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                AccessorAssembler_StoreICParameters::slot(pp),
                kTaggedSize,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_MaybeObject(handler),
                    TNode_0ae0::new_ReadOnly_Symbol(CodeStubAssembler::UninitializedSymbolConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ff3ac.p() }),
                )),
                &raw mut miss,
                goto_hint::kNone,
            );
            let native_context = CodeStubAssembler::LoadNativeContext(
                this as *mut CodeStubAssembler,
                AccessorAssembler_StoreICParameters::context(pp),
            );
            let receiver =
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        TNode_Context::new_NativeContext(native_context),
                        Context::GLOBAL_PROXY_INDEX as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            let p = Self::MakeStoreICParameters(
                this,
                AccessorAssembler_StoreICParameters::context(pp),
                optional_TNode_JSAny::new_TNode_JSReceiver_ref_0(receiver),
                AccessorAssembler_StoreICParameters::name(pp),
                AccessorAssembler_StoreICParameters::value(pp),
                optional_TNode_Smi::new_nullopt_t(nullopt),
                AccessorAssembler_StoreICParameters::slot(pp),
                AccessorAssembler_StoreICParameters::vector(pp),
                accessor_assembler_store_ic_mode::kDefault,
            );
            Self::HandleStoreICHandlerCase(
                this,
                &raw const p,
                handler,
                &raw mut miss,
                accessor_assembler_ic_mode::kGlobalIC,
                Self::kOnlyProperties,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
            CodeAssembler::TailCallRuntime_TNode_Object_33ce(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kStoreGlobalIC_Miss,
                TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(pp)),
                AccessorAssembler_StoreICParameters::value(pp),
                AccessorAssembler_StoreICParameters::slot(pp),
                AccessorAssembler_StoreICParameters::vector(pp),
                AccessorAssembler_StoreICParameters::name(pp),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_lexical_var);
        // This branch handles the "lexical variable mode": the feedback is a SMI
        // encoding the variable location. (See
        // FeedbackNexus::ConfigureLexicalVarMode.)
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Store lexical variable".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b0aaa.p() }),
            ),
        );
        let lexical_handler = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_MaybeObject(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_weak_ref,
                rt::EMPTY.as_ptr(),
            )),
        );
        let context_index = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeStubAssembler::DecodeWord_BitField_u32_0_12(
                this as *mut CodeStubAssembler,
                TNode_WordT::new_IntPtrT(lexical_handler),
            )),
        );
        let slot_index = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeStubAssembler::DecodeWord_BitField_u32_12_18(
                this as *mut CodeStubAssembler,
                TNode_WordT::new_IntPtrT(lexical_handler),
            )),
        );
        let script_context = CodeStubAssembler::LoadScriptContext(
            this as *mut CodeStubAssembler,
            AccessorAssembler_StoreICParameters::context(pp),
            context_index,
        );
        TorqueGeneratedExportedMacrosAssembler::StoreContextElement_TNode_IntPtrT(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            script_context,
            slot_index,
            AccessorAssembler_StoreICParameters::value(pp),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            AccessorAssembler_StoreICParameters::value(pp),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut no_feedback);
        CodeAssembler::TailCallRuntime_TNode_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kStoreGlobalICNoFeedback_Miss,
            TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(pp)),
            AccessorAssembler_StoreICParameters::value(pp),
            AccessorAssembler_StoreICParameters::name(pp),
        );
    }

    pub unsafe fn StoreGlobalIC_PropertyCellCase(
        this: *mut Self,
        property_cell: TNode_PropertyCell,
        value: TNode_Object,
        exit_point: *mut ExitPoint,
        miss: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"StoreGlobalIC_TryPropertyCellCase".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_811a3.p() }),
            ),
        );
        // Load the payload of the global parameter cell. A hole indicates that
        // the cell has been invalidated and that the store must be handled by the
        // runtime.
        let cell_contents = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_PropertyCell(property_cell),
            offset_of!(PropertyCell, value_) as i32,
        );
        let details = CodeStubAssembler::LoadAndUntagToWord32ObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_PropertyCell(property_cell),
            offset_of!(PropertyCell, property_details_raw_) as i32,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Int32T(details),
                PropertyDetails::kAttributesReadOnlyMask as u32,
            )),
            miss,
            goto_hint::kNone,
        );
        let type_ = CodeStubAssembler::DecodeWord32_BitField_PropertyCellType_5_3(
            this as *mut CodeStubAssembler,
            TNode_Word32T::new_Int32T(details),
        );
        let mut constant = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut constant,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _constant = rt::guard(&raw mut constant);
        let mut store = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut store,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _store = rt::guard(&raw mut store);
        let mut not_smi = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut not_smi,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_smi = rt::guard(&raw mut not_smi);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(type_),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    property_cell_type::kConstant,
                )),
            )),
            &raw mut constant,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(type_),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    property_cell_type::kMutable,
                )),
            )),
            &raw mut store,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(cell_contents),
            )),
            &raw mut not_smi,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(value),
            )),
            miss,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut store);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut not_smi);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(value),
            )),
            miss,
            goto_hint::kNone,
        );
        let expected_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                cell_contents,
                rt::EMPTY.as_ptr(),
            )),
        );
        let map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                value,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Map(expected_map),
                TNode_0ae0::new_Map(map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d358f.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut store);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut store);
        CodeStubAssembler::StoreObjectField_TNode_Object(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_PropertyCell(property_cell),
            offset_of!(PropertyCell, value_) as i32,
            value,
        );
        ExitPoint::Return(exit_point, value);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut constant);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(cell_contents),
                TNode_0ae0::new_Object(value),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_29ec6.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        ExitPoint::Return(exit_point, value);
    }

    pub unsafe fn KeyedStoreIC(this: *mut Self, p: *const AccessorAssembler_StoreICParameters) {
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        {
            let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
            TypedCodeAssemblerVariable_MaybeObject::ctor(
                &raw mut var_handler,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_handler = rt::guard(&raw mut var_handler);
            let mut if_handler = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut if_handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_handler = rt::guard(&raw mut if_handler);
            let mut try_polymorphic = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_polymorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_polymorphic = rt::guard(&raw mut try_polymorphic);
            let mut try_megamorphic = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_megamorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_megamorphic = rt::guard(&raw mut try_megamorphic);
            let mut no_feedback = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut no_feedback,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _no_feedback = rt::guard(&raw mut no_feedback);
            let mut try_polymorphic_name = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_polymorphic_name,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_polymorphic_name = rt::guard(&raw mut try_polymorphic_name);
            let receiver_map = AccessorAssembler_StoreICParameters::receiver_map(p);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDeprecatedMap(
                    this as *mut CodeStubAssembler,
                    receiver_map,
                )),
                &raw mut miss,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_HeapObject(AccessorAssembler_StoreICParameters::vector(p)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3b4bd.p() }),
                )),
                &raw mut no_feedback,
                goto_hint::kNone,
            );
            // Check monomorphic case.
            let weak_receiver_map = TNode_HeapObjectReference::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Map(receiver_map),
            ));
            let feedback = Self::TryMonomorphicCase(
                this,
                AccessorAssembler_StoreICParameters::slot(p),
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::vector(p),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                weak_receiver_map,
                &raw mut if_handler,
                &raw mut var_handler,
                &raw mut try_polymorphic,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"KeyedStoreIC_if_handler".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_df664.p() }),
                ),
            );
            Self::HandleStoreICHandlerCase(
                this,
                p,
                TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                &raw mut miss,
                accessor_assembler_ic_mode::kNonGlobalIC,
                Self::kSupportElements,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_polymorphic);
            let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
                this as *mut CodeStubAssembler,
                feedback,
                &raw mut miss,
            );
            // CheckPolymorphic case.
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"KeyedStoreIC_try_polymorphic".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_10b7a.p() }),
                ),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsWeakFixedArrayMap(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_Map(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, strong_feedback)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_60ab5.p() }),
                )),
                &raw mut try_megamorphic,
                goto_hint::kNone,
            );
            Self::HandlePolymorphicCase(
                this,
                weak_receiver_map,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_WeakFixedArray_WeakFixedArray(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        strong_feedback,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                &raw mut if_handler,
                &raw mut var_handler,
                &raw mut miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_megamorphic);
            // Check megamorphic case.
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"KeyedStoreIC_try_megamorphic".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7dc0d.p() }),
                ),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_HeapObject(strong_feedback),
                    TNode_0ae0::new_ReadOnly_Symbol(CodeStubAssembler::MegamorphicSymbolConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_86630.p() }),
                )),
                &raw mut no_feedback,
                &raw mut try_polymorphic_name,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut no_feedback);
            CodeAssembler::TailCallBuiltin_TNode_JSAny_d15f(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::KeyedStoreIC_Megamorphic,
                TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                AccessorAssembler_StoreICParameters::receiver(p),
                AccessorAssembler_StoreICParameters::name(p),
                AccessorAssembler_StoreICParameters::value(p),
                AccessorAssembler_StoreICParameters::slot(p),
                AccessorAssembler_StoreICParameters::vector(p),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_polymorphic_name);
            {
                // We might have a name in feedback, and a fixed array in the next slot.
                CodeAssembler::Comment(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler_MessageWithSourceLocation::new(
                        c"KeyedStoreIC_try_polymorphic_name".as_ptr(),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_419a0.p(),
                        }),
                    ),
                );
                let mut var_name = rt::room!(TypedCodeAssemblerVariable_Name);
                TypedCodeAssemblerVariable_Name::ctor(&raw mut var_name, &raw mut (*this).base.base_CodeAssembler);
                let _var_name = rt::guard(&raw mut var_name);
                let mut if_polymorphic_name = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_polymorphic_name,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_polymorphic_name = rt::guard(&raw mut if_polymorphic_name);
                let mut feedback_matches = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut feedback_matches,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _feedback_matches = rt::guard(&raw mut feedback_matches);
                let mut if_internalized = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_internalized,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_internalized = rt::guard(&raw mut if_internalized);
                let mut if_notinternalized = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_notinternalized,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _if_notinternalized = rt::guard(&raw mut if_notinternalized);
                // Fast-case: The recorded {feedback} matches the {name}.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                        this as *mut CodeStubAssembler,
                        TNode_0ae0::new_HeapObject(strong_feedback),
                        TNode_0ae0::new_Object(AccessorAssembler_StoreICParameters::name(p)),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_cc43a.p(),
                        }),
                    )),
                    &raw mut feedback_matches,
                    goto_hint::kNone,
                );
                {
                    let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
                    TypedCodeAssemblerVariable_IntPtrT::ctor(
                        &raw mut var_index,
                        &raw mut (*this).base.base_CodeAssembler,
                    );
                    let _var_index = rt::guard(&raw mut var_index);
                    CodeStubAssembler::TryToName(
                        this as *mut CodeStubAssembler,
                        AccessorAssembler_StoreICParameters::name(p),
                        &raw mut miss,
                        &raw mut var_index,
                        &raw mut if_internalized,
                        &raw mut var_name,
                        &raw mut miss,
                        &raw mut if_notinternalized,
                    );
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_internalized);
                // The {var_name} now contains a unique name.
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                        this as *mut CodeStubAssembler,
                        TNode_0ae0::new_HeapObject(strong_feedback),
                        TNode_0ae0::new_Name(TypedCodeAssemblerVariable_Name::value(&raw const var_name)),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_ca434.p(),
                        }),
                    )),
                    &raw mut if_polymorphic_name,
                    &raw mut miss,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_notinternalized);
                {
                    let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
                    TypedCodeAssemblerVariable_IntPtrT::ctor(
                        &raw mut var_index,
                        &raw mut (*this).base.base_CodeAssembler,
                    );
                    let _var_index_2 = rt::guard(&raw mut var_index);
                    CodeStubAssembler::TryInternalizeString(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            AccessorAssembler_StoreICParameters::name(p),
                            rt::EMPTY.as_ptr(),
                        )),
                        &raw mut miss,
                        &raw mut var_index,
                        &raw mut if_internalized,
                        &raw mut var_name,
                        &raw mut miss,
                        &raw mut miss,
                    );
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut feedback_matches);
                TypedCodeAssemblerVariable_Name::op_assign(
                    &raw mut var_name,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::name(p),
                        rt::EMPTY.as_ptr(),
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_polymorphic_name);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_polymorphic_name);
                {
                    // If the name comparison succeeded, we know we have a feedback vector
                    // with at least one map/handler pair.
                    let feedback_element = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                            &mut CodeAssembler::Cast_HeapObject(
                                &raw mut (*this).base.base_CodeAssembler,
                                AccessorAssembler_StoreICParameters::vector(p),
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        AccessorAssembler_StoreICParameters::slot(p),
                        kTaggedSize,
                    );
                    let array = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_WeakFixedArray_WeakFixedArray(
                        &mut CodeAssembler::Cast_MaybeObject(
                            &raw mut (*this).base.base_CodeAssembler,
                            feedback_element,
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    let mut var_polymorphic_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
                    TypedCodeAssemblerVariable_MaybeObject::ctor(
                        &raw mut var_polymorphic_handler,
                        &raw mut (*this).base.base_CodeAssembler,
                    );
                    let _var_polymorphic_handler = rt::guard(&raw mut var_polymorphic_handler);
                    let mut if_polymorphic_handler = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                        &raw mut if_polymorphic_handler,
                        &raw mut (*this).base.base_CodeAssembler,
                        &raw mut var_polymorphic_handler as *mut CodeAssemblerVariable,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_polymorphic_handler = rt::guard(&raw mut if_polymorphic_handler);
                    Self::HandlePolymorphicCase(
                        this,
                        weak_receiver_map,
                        array,
                        &raw mut if_polymorphic_handler,
                        &raw mut var_polymorphic_handler,
                        &raw mut miss,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_polymorphic_handler);
                    let name_p = AccessorAssembler_StoreICParameters::WithName(
                        p,
                        TNode_Object::new_Name(TypedCodeAssemblerVariable_Name::value(&raw const var_name)),
                    );
                    Self::HandleStoreICHandlerCase(
                        this,
                        &raw const name_p,
                        TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_polymorphic_handler),
                        &raw mut miss,
                        accessor_assembler_ic_mode::kNonGlobalIC,
                        Self::kSupportElements,
                    );
                }
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"KeyedStoreIC_miss".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9490e.p() }),
            ),
        );
        CodeAssembler::TailCallRuntime_TNode_Object_c8c4(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kKeyedStoreIC_Miss,
            TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
            AccessorAssembler_StoreICParameters::value(p),
            AccessorAssembler_StoreICParameters::slot(p),
            AccessorAssembler_StoreICParameters::vector(p),
            AccessorAssembler_StoreICParameters::receiver(p),
            AccessorAssembler_StoreICParameters::name(p),
        );
    }

    pub unsafe fn DefineKeyedOwnIC(this: *mut Self, p: *const AccessorAssembler_StoreICParameters) {
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        {
            {
                // TODO(v8:13451): Port SetFunctionName to an ic so that we can remove
                // the runtime call here. Potentially we may also remove the
                // StoreICParameters flags and have builtins:kDefineKeyedOwnIC reusing
                // StoreWithVectorDescriptor again.
                let mut did_set_function_name_if_needed = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut did_set_function_name_if_needed,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _did_set_function_name_if_needed = rt::guard(&raw mut did_set_function_name_if_needed);
                let needs_set_function_name = CodeAssembler::Word32And_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::SmiToInt32(
                        this as *mut CodeStubAssembler,
                        AccessorAssembler_StoreICParameters::flags(p),
                    ),
                    CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        define_keyed_own_property_flag::kSetFunctionName,
                    ),
                );
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_Int32T(needs_set_function_name),
                    &raw mut did_set_function_name_if_needed,
                    goto_hint::kNone,
                );
                CodeAssembler::Comment(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler_MessageWithSourceLocation::new(
                        c"DefineKeyedOwnIC_set_function_name".as_ptr(),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_3def9.p(),
                        }),
                    ),
                );
                CodeAssembler::CallRuntime_Object_TNode_Object_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kSetFunctionName,
                    TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::value(p),
                    AccessorAssembler_StoreICParameters::name(p),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut did_set_function_name_if_needed);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut did_set_function_name_if_needed);
            }
            let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
            TypedCodeAssemblerVariable_MaybeObject::ctor(
                &raw mut var_handler,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_handler = rt::guard(&raw mut var_handler);
            let mut if_handler = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut if_handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_handler = rt::guard(&raw mut if_handler);
            let mut try_polymorphic = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_polymorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_polymorphic = rt::guard(&raw mut try_polymorphic);
            let mut try_megamorphic = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_megamorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_megamorphic = rt::guard(&raw mut try_megamorphic);
            let mut no_feedback = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut no_feedback,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _no_feedback = rt::guard(&raw mut no_feedback);
            let mut try_polymorphic_name = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_polymorphic_name,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_polymorphic_name = rt::guard(&raw mut try_polymorphic_name);
            let receiver_map = AccessorAssembler_StoreICParameters::receiver_map(p);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDeprecatedMap(
                    this as *mut CodeStubAssembler,
                    receiver_map,
                )),
                &raw mut miss,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_HeapObject(AccessorAssembler_StoreICParameters::vector(p)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b913d.p() }),
                )),
                &raw mut no_feedback,
                goto_hint::kNone,
            );
            // Check monomorphic case.
            let weak_receiver_map = TNode_HeapObjectReference::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Map(receiver_map),
            ));
            let feedback = Self::TryMonomorphicCase(
                this,
                AccessorAssembler_StoreICParameters::slot(p),
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::vector(p),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                weak_receiver_map,
                &raw mut if_handler,
                &raw mut var_handler,
                &raw mut try_polymorphic,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"DefineKeyedOwnIC_if_handler".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ba8ea.p() }),
                ),
            );
            Self::HandleStoreICHandlerCase(
                this,
                p,
                TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                &raw mut miss,
                accessor_assembler_ic_mode::kNonGlobalIC,
                Self::kSupportElements,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_polymorphic);
            let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
                this as *mut CodeStubAssembler,
                feedback,
                &raw mut miss,
            );
            // CheckPolymorphic case.
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"DefineKeyedOwnIC_try_polymorphic".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7c401.p() }),
                ),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsWeakFixedArrayMap(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_Map(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, strong_feedback)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f4e40.p() }),
                )),
                &raw mut try_megamorphic,
                goto_hint::kNone,
            );
            Self::HandlePolymorphicCase(
                this,
                weak_receiver_map,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_WeakFixedArray_WeakFixedArray(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        strong_feedback,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                &raw mut if_handler,
                &raw mut var_handler,
                &raw mut miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_megamorphic);
            // Check megamorphic case.
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"DefineKeyedOwnIC_try_megamorphic".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c2ed1.p() }),
                ),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_HeapObject(strong_feedback),
                    TNode_0ae0::new_ReadOnly_Symbol(CodeStubAssembler::MegamorphicSymbolConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_71a5e.p() }),
                )),
                &raw mut no_feedback,
                &raw mut try_polymorphic_name,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut no_feedback);
            CodeAssembler::TailCallBuiltin_TNode_JSAny_9d8d(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::DefineKeyedOwnIC_Megamorphic,
                TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                AccessorAssembler_StoreICParameters::receiver(p),
                AccessorAssembler_StoreICParameters::name(p),
                AccessorAssembler_StoreICParameters::value(p),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_polymorphic_name);
            {
                // We might have a name in feedback, and a fixed array in the next slot.
                CodeAssembler::Comment(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler_MessageWithSourceLocation::new(
                        c"DefineKeyedOwnIC_try_polymorphic_name".as_ptr(),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_5648b.p(),
                        }),
                    ),
                );
                let mut var_name = rt::room!(TypedCodeAssemblerVariable_Name);
                TypedCodeAssemblerVariable_Name::ctor(&raw mut var_name, &raw mut (*this).base.base_CodeAssembler);
                let _var_name = rt::guard(&raw mut var_name);
                let mut if_polymorphic_name = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_polymorphic_name,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_polymorphic_name = rt::guard(&raw mut if_polymorphic_name);
                let mut feedback_matches = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut feedback_matches,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _feedback_matches = rt::guard(&raw mut feedback_matches);
                let mut if_internalized = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_internalized,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_internalized = rt::guard(&raw mut if_internalized);
                let mut if_notinternalized = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_notinternalized,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _if_notinternalized = rt::guard(&raw mut if_notinternalized);
                // Fast-case: The recorded {feedback} matches the {name}.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                        this as *mut CodeStubAssembler,
                        TNode_0ae0::new_HeapObject(strong_feedback),
                        TNode_0ae0::new_Object(AccessorAssembler_StoreICParameters::name(p)),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_70bd5.p(),
                        }),
                    )),
                    &raw mut feedback_matches,
                    goto_hint::kNone,
                );
                {
                    let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
                    TypedCodeAssemblerVariable_IntPtrT::ctor(
                        &raw mut var_index,
                        &raw mut (*this).base.base_CodeAssembler,
                    );
                    let _var_index = rt::guard(&raw mut var_index);
                    CodeStubAssembler::TryToName(
                        this as *mut CodeStubAssembler,
                        AccessorAssembler_StoreICParameters::name(p),
                        &raw mut miss,
                        &raw mut var_index,
                        &raw mut if_internalized,
                        &raw mut var_name,
                        &raw mut miss,
                        &raw mut if_notinternalized,
                    );
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_internalized);
                // The {var_name} now contains a unique name.
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                        this as *mut CodeStubAssembler,
                        TNode_0ae0::new_HeapObject(strong_feedback),
                        TNode_0ae0::new_Name(TypedCodeAssemblerVariable_Name::value(&raw const var_name)),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_04888.p(),
                        }),
                    )),
                    &raw mut if_polymorphic_name,
                    &raw mut miss,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_notinternalized);
                {
                    let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
                    TypedCodeAssemblerVariable_IntPtrT::ctor(
                        &raw mut var_index,
                        &raw mut (*this).base.base_CodeAssembler,
                    );
                    let _var_index_2 = rt::guard(&raw mut var_index);
                    CodeStubAssembler::TryInternalizeString(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            AccessorAssembler_StoreICParameters::name(p),
                            rt::EMPTY.as_ptr(),
                        )),
                        &raw mut miss,
                        &raw mut var_index,
                        &raw mut if_internalized,
                        &raw mut var_name,
                        &raw mut miss,
                        &raw mut miss,
                    );
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut feedback_matches);
                TypedCodeAssemblerVariable_Name::op_assign(
                    &raw mut var_name,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::name(p),
                        rt::EMPTY.as_ptr(),
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_polymorphic_name);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_polymorphic_name);
                {
                    // If the name comparison succeeded, we know we have a feedback vector
                    // with at least one map/handler pair.
                    let feedback_element = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                            &mut CodeAssembler::Cast_HeapObject(
                                &raw mut (*this).base.base_CodeAssembler,
                                AccessorAssembler_StoreICParameters::vector(p),
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        AccessorAssembler_StoreICParameters::slot(p),
                        kTaggedSize,
                    );
                    let array = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_WeakFixedArray_WeakFixedArray(
                        &mut CodeAssembler::Cast_MaybeObject(
                            &raw mut (*this).base.base_CodeAssembler,
                            feedback_element,
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    let mut var_polymorphic_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
                    TypedCodeAssemblerVariable_MaybeObject::ctor(
                        &raw mut var_polymorphic_handler,
                        &raw mut (*this).base.base_CodeAssembler,
                    );
                    let _var_polymorphic_handler = rt::guard(&raw mut var_polymorphic_handler);
                    let mut if_polymorphic_handler = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                        &raw mut if_polymorphic_handler,
                        &raw mut (*this).base.base_CodeAssembler,
                        &raw mut var_polymorphic_handler as *mut CodeAssemblerVariable,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_polymorphic_handler = rt::guard(&raw mut if_polymorphic_handler);
                    Self::HandlePolymorphicCase(
                        this,
                        weak_receiver_map,
                        array,
                        &raw mut if_polymorphic_handler,
                        &raw mut var_polymorphic_handler,
                        &raw mut miss,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_polymorphic_handler);
                    let name_p = AccessorAssembler_StoreICParameters::WithName(
                        p,
                        TNode_Object::new_Name(TypedCodeAssemblerVariable_Name::value(&raw const var_name)),
                    );
                    Self::HandleStoreICHandlerCase(
                        this,
                        &raw const name_p,
                        TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_polymorphic_handler),
                        &raw mut miss,
                        accessor_assembler_ic_mode::kNonGlobalIC,
                        Self::kSupportElements,
                    );
                }
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"DefineKeyedOwnIC_miss".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_76253.p() }),
            ),
        );
        CodeAssembler::TailCallRuntime_TNode_Object_c8c4(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kDefineKeyedOwnIC_Miss,
            TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
            AccessorAssembler_StoreICParameters::value(p),
            AccessorAssembler_StoreICParameters::slot(p),
            AccessorAssembler_StoreICParameters::vector(p),
            AccessorAssembler_StoreICParameters::receiver(p),
            AccessorAssembler_StoreICParameters::name(p),
        );
    }

    pub unsafe fn StoreInArrayLiteralIC(this: *mut Self, p: *const AccessorAssembler_StoreICParameters) {
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let mut no_feedback = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut no_feedback,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _no_feedback = rt::guard(&raw mut no_feedback);
        {
            let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
            TypedCodeAssemblerVariable_MaybeObject::ctor(
                &raw mut var_handler,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_handler = rt::guard(&raw mut var_handler);
            let mut if_handler = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut if_handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_handler = rt::guard(&raw mut if_handler);
            let mut try_polymorphic = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_polymorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_polymorphic = rt::guard(&raw mut try_polymorphic);
            let mut try_megamorphic = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_megamorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_megamorphic = rt::guard(&raw mut try_megamorphic);
            let array_map = AccessorAssembler_StoreICParameters::receiver_map(p);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDeprecatedMap(
                    this as *mut CodeStubAssembler,
                    array_map,
                )),
                &raw mut miss,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_HeapObject(AccessorAssembler_StoreICParameters::vector(p)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_07a0d.p() }),
                )),
                &raw mut no_feedback,
                goto_hint::kNone,
            );
            let weak_array_map = TNode_HeapObjectReference::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Map(array_map),
            ));
            let feedback = Self::TryMonomorphicCase(
                this,
                AccessorAssembler_StoreICParameters::slot(p),
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::vector(p),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                weak_array_map,
                &raw mut if_handler,
                &raw mut var_handler,
                &raw mut try_polymorphic,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
            {
                CodeAssembler::Comment(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler_MessageWithSourceLocation::new(
                        c"StoreInArrayLiteralIC_if_handler".as_ptr(),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_4f897.p(),
                        }),
                    ),
                );
                // This is a stripped-down version of HandleStoreICHandlerCase.
                let mut if_transitioning_element_store = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_transitioning_element_store,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_transitioning_element_store = rt::guard(&raw mut if_transitioning_element_store);
                let mut if_smi_handler = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_smi_handler,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_smi_handler = rt::guard(&raw mut if_smi_handler);
                // Check used to identify the Slow case.
                // Currently only the Slow case uses a Smi handler.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                    )),
                    &raw mut if_smi_handler,
                    goto_hint::kNone,
                );
                let handler = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_HeapObject_HeapObject(
                    &mut CodeAssembler::Cast_MaybeObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCode(this as *mut CodeStubAssembler, handler)),
                    &raw mut if_transitioning_element_store,
                    goto_hint::kNone,
                );
                let code_handler = Self::CastToCode(this, TNode_MaybeObject::new_HeapObject(handler));
                CodeAssembler::TailCallStub_TNode_JSAny_fffa(
                    &raw mut (*this).base.base_CodeAssembler,
                    &StoreWithVectorDescriptor::new().base.base,
                    code_handler,
                    TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::name(p),
                    AccessorAssembler_StoreICParameters::value(p),
                    AccessorAssembler_StoreICParameters::slot(p),
                    AccessorAssembler_StoreICParameters::vector(p),
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_transitioning_element_store);
                let maybe_transition_map = Self::LoadHandlerDataField(
                    this,
                    CodeAssembler_CheckedNode_HeapObject_1::to_TNode_DataHandler_DataHandler(
                        &mut CodeAssembler::Cast_HeapObject(
                            &raw mut (*this).base.base_CodeAssembler,
                            handler,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    1,
                );
                let transition_map =
                    CodeAssembler_CheckedNode_HeapObject_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                            this as *mut CodeStubAssembler,
                            maybe_transition_map,
                            &raw mut miss,
                        ),
                        rt::EMPTY.as_ptr(),
                    ));
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDeprecatedMap(
                        this as *mut CodeStubAssembler,
                        transition_map,
                    )),
                    &raw mut miss,
                    goto_hint::kNone,
                );
                let code = Self::CastToCode(
                    this,
                    TNode_MaybeObject::new_Object(CodeStubAssembler::LoadObjectField(
                        this as *mut CodeStubAssembler,
                        handler,
                        offset_of!(StoreHandler, base.smi_handler_) as i32,
                    )),
                );
                CodeAssembler::TailCallStub_TNode_JSAny_20cd(
                    &raw mut (*this).base.base_CodeAssembler,
                    &StoreTransitionDescriptor::new().base.base,
                    code,
                    TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::name(p),
                    transition_map,
                    AccessorAssembler_StoreICParameters::value(p),
                    AccessorAssembler_StoreICParameters::slot(p),
                    AccessorAssembler_StoreICParameters::vector(p),
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_smi_handler);
                CodeAssembler::Comment(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler_MessageWithSourceLocation::new(
                        c"StoreInArrayLiteralIC_Slow".as_ptr(),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_b9992.p(),
                        }),
                    ),
                );
                CodeAssembler::TailCallRuntime_TNode_Object_0f5e(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStoreInArrayLiteralIC_Slow,
                    TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::value(p),
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::name(p),
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_polymorphic);
            let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
                this as *mut CodeStubAssembler,
                feedback,
                &raw mut miss,
            );
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"StoreInArrayLiteralIC_try_polymorphic".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_07898.p() }),
                ),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsWeakFixedArrayMap(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_Map(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, strong_feedback)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d43eb.p() }),
                )),
                &raw mut try_megamorphic,
                goto_hint::kNone,
            );
            Self::HandlePolymorphicCase(
                this,
                weak_array_map,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_WeakFixedArray_WeakFixedArray(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        strong_feedback,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                &raw mut if_handler,
                &raw mut var_handler,
                &raw mut miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_megamorphic);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"StoreInArrayLiteralIC_try_megamorphic".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0959d.p() }),
                ),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_HeapObject(strong_feedback),
                    TNode_0ae0::new_ReadOnly_Symbol(CodeStubAssembler::MegamorphicSymbolConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ee812.p() }),
                )),
                &raw mut miss,
                goto_hint::kNone,
            );
            CodeAssembler::TailCallRuntime_TNode_Object_0f5e(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kStoreInArrayLiteralIC_Slow,
                TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                AccessorAssembler_StoreICParameters::value(p),
                AccessorAssembler_StoreICParameters::receiver(p),
                AccessorAssembler_StoreICParameters::name(p),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut no_feedback);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"StoreInArrayLiteralIC_NoFeedback".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3d357.p() }),
            ),
        );
        CodeAssembler::TailCallBuiltin_TNode_JSAny_9d8d(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::CreateDataProperty,
            TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
            AccessorAssembler_StoreICParameters::receiver(p),
            AccessorAssembler_StoreICParameters::name(p),
            AccessorAssembler_StoreICParameters::value(p),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"StoreInArrayLiteralIC_miss".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b9d58.p() }),
            ),
        );
        CodeAssembler::TailCallRuntime_TNode_Object_c8c4(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kStoreInArrayLiteralIC_Miss,
            TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
            AccessorAssembler_StoreICParameters::value(p),
            AccessorAssembler_StoreICParameters::slot(p),
            AccessorAssembler_StoreICParameters::vector(p),
            AccessorAssembler_StoreICParameters::receiver(p),
            AccessorAssembler_StoreICParameters::name(p),
        );
    }

    pub unsafe fn GenerateLoadIC(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cf14e.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1e439.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c6292.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_300d8.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_94e74.p() }),
        );
        let p = Self::MakeLoadICParameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional_TNode_JSAny::new(nullopt),
            optional_TNode_Smi::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        Self::LoadIC(this, &raw const p);
    }

    pub unsafe fn GenerateLoadIC_Megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c210b.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_809b4.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3d28b.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cdfb8.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b01d2.p() }),
        );
        let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
        let _direct_exit = rt::guard(&raw mut direct_exit);
        let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
        TypedCodeAssemblerVariable_MaybeObject::ctor(&raw mut var_handler, &raw mut (*this).base.base_CodeAssembler);
        let _var_handler = rt::guard(&raw mut var_handler);
        let mut if_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(&raw mut if_handler);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let p = Self::MakeLoadICParameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional_TNode_JSAny::new(nullopt),
            optional_TNode_Smi::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        Self::TryProbeStubCache(
            this,
            Isolate::load_stub_cache(CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler)),
            AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(&raw const p),
            AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object_map(&raw const p),
            CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                name,
                rt::EMPTY.as_ptr(),
            )),
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
        rt::large!(lazy_p, AccessorAssembler_LazyLoadICParameters);
        AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, &raw const p);
        let _lazy_p = rt::guard(lazy_p);
        Self::HandleLoadICHandlerCase(
            this,
            lazy_p,
            TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
            &raw mut miss,
            &raw mut direct_exit,
            accessor_assembler_ic_mode::kNonGlobalIC,
            on_non_existent::kReturnUndefined,
            Self::kOnlyProperties,
            accessor_assembler_load_access_mode::kLoad,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        ExitPoint::ReturnCallRuntime_TNode_JSAny_9259(
            &raw mut direct_exit,
            Runtime::kLoadIC_Miss,
            context,
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateLoadIC_Noninlined(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_27f7e.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_75444.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f94b2.p() }),
        );
        let vector = CodeAssembler::Parameter_FeedbackVector(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f0c7c.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7192f.p() }),
        );
        let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
        let _direct_exit = rt::guard(&raw mut direct_exit);
        let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
        TypedCodeAssemblerVariable_MaybeObject::ctor(&raw mut var_handler, &raw mut (*this).base.base_CodeAssembler);
        let _var_handler = rt::guard(&raw mut var_handler);
        let mut if_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(&raw mut if_handler);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let feedback_element =
            CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(this as *mut CodeStubAssembler, vector, slot, 0);
        let feedback = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_HeapObject_HeapObject(
            &mut CodeAssembler::Cast_MaybeObject(
                &raw mut (*this).base.base_CodeAssembler,
                feedback_element,
                rt::EMPTY.as_ptr(),
            ),
        );
        let p = Self::MakeLoadICParameters(
            this,
            context,
            receiver,
            name,
            slot,
            TNode_HeapObject::new_FeedbackVector(vector),
            optional_TNode_JSAny::new(nullopt),
            optional_TNode_Smi::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        let lookup_start_object_map = AccessorAssembler_LoadICParameters::lookup_start_object_map(&raw const p);
        Self::LoadIC_Noninlined(
            this,
            &raw const p,
            lookup_start_object_map,
            feedback,
            &raw mut var_handler,
            &raw mut if_handler,
            &raw mut miss,
            &raw mut direct_exit,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
        {
            rt::large!(lazy_p, AccessorAssembler_LazyLoadICParameters);
            AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, &raw const p);
            let _lazy_p = rt::guard(lazy_p);
            Self::HandleLoadICHandlerCase(
                this,
                lazy_p,
                TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                &raw mut miss,
                &raw mut direct_exit,
                accessor_assembler_ic_mode::kNonGlobalIC,
                on_non_existent::kReturnUndefined,
                Self::kOnlyProperties,
                accessor_assembler_load_access_mode::kLoad,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        ExitPoint::ReturnCallRuntime_TNode_JSAny_d3db(
            &raw mut direct_exit,
            Runtime::kLoadIC_Miss,
            context,
            AccessorAssembler_LoadICParameters::receiver(&raw const p),
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateLoadIC_NoFeedback(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadNoFeedbackDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3cdeb.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadNoFeedbackDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_76275.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            LoadNoFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2fe8c.p() }),
        );
        let ic_kind = CodeAssembler::Parameter_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            LoadNoFeedbackDescriptor::kICKind,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_daf5a.p() }),
        );
        let p = Self::MakeLoadICParameters(
            this,
            context,
            receiver,
            name,
            CodeAssembler::TaggedIndexConstant(
                &raw mut (*this).base.base_CodeAssembler,
                FeedbackSlot::Invalid().ToInt() as isize,
            ),
            TNode_HeapObject::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                this as *mut CodeStubAssembler,
            )),
            optional_TNode_JSAny::new(nullopt),
            optional_TNode_Smi::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        Self::LoadIC_NoFeedback(this, &raw const p, ic_kind);
    }

    pub unsafe fn GenerateLoadICTrampoline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a8003.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_efeee.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_042f4.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            LoadDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_22175.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorForStub(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_1595(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::LoadIC,
            TNode_Object::new_Context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateLoadICUninitializedBaseline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadBaselineDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_40749.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1514d.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d2ef9.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        let mut uninitialized = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut uninitialized,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _uninitialized = rt::guard(&raw mut uninitialized);
        // Load feedback slot.
        let header_size: i32 = FeedbackVector::kRawFeedbackSlotsOffset - kHeapObjectTag;
        // Adding |header_size| with a separate IntPtrAdd rather than passing it
        // into ElementOffsetFromIndex() allows it to be folded into a single
        // [base, index, offset] indirect memory access on x64.
        let offset = CodeStubAssembler::ElementOffsetFromIndex_TaggedIndex(
            this as *mut CodeStubAssembler,
            slot,
            HOLEY_ELEMENTS,
            0,
        );
        let feedback = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_HeapObjectReference_HeapObjectReference(
            &mut CodeAssembler::Cast_MaybeObject(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Load_MaybeObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    vector.to_Node_ptr(),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        offset,
                        CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, header_size as isize),
                    )),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        // We always patch LoadICUninitializedBaseline to another handler. If the
        // feedback slot is set but the stub is still LoadICUninitializedBaseline,
        // this means that either the feedback slot is set before the Baseline code is
        // compiled, or there exists multiple LoadICUninitializedBaseline calls that
        // share a same feedback slot. In either case, we will patch the stub
        // according to the existing feedback.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_HeapObjectReference(feedback),
                TNode_0ae0::new_ReadOnly_Symbol(CodeStubAssembler::UninitializedSymbolConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_14dda.p() }),
            )),
            &raw mut uninitialized,
            goto_hint::kNone,
        );
        CodeAssembler::TailCallRuntime_TNode_JSAny_868b(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kPatchLoadICUninitializedBaseline,
            TNode_Object::new_Context(context),
            receiver,
            name,
            slot,
            vector,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut uninitialized);
        CodeAssembler::TailCallRuntime_TNode_JSAny_868b(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kLoadIC_Miss_FromBaseline,
            TNode_Object::new_Context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateLoadICGenericBaseline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadBaselineDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_10e8f.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cbf75.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f43c7.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        let p = Self::MakeLoadICParameters(
            this,
            context,
            receiver,
            name,
            slot,
            TNode_HeapObject::new_FeedbackVector(vector),
            optional_TNode_JSAny::new(nullopt),
            optional_TNode_Smi::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        Self::LoadIC(this, &raw const p);
    }

    pub unsafe fn GenerateLoadICFieldBaseline(
        this: *mut Self,
        field_location: AccessorAssembler_FieldLocation,
        field_kind: AccessorAssembler_FieldKind,
        field_index: i32,
    ) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadBaselineDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_628fb.p() }),
        );
        let mut name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fed22.p() }),
        );
        let mut slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3dccc.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        rt::large!(lazy_p, AccessorAssembler_LazyLoadICParameters);
        {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_64ad2);
            rt::large_temp!(t_3, __Cr_function_fn_049ba);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_9aea5(
                t_1.p(),
                AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4939 { this_: this },
            );
            AccessorAssembler_LazyLoadICParameters::ctor_function_fn(
                lazy_p,
                t_1.live(),
                receiver,
                {
                    __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_9073b(
                        t_2.p(),
                        AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4941 { name: &raw mut name },
                    );
                    t_2.live()
                },
                {
                    __Cr_function_fn_049ba::__Cr_ctor_Lambda_void_Lambda_647_d0cfc(
                        t_3.p(),
                        AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4943 { slot: &raw mut slot },
                    );
                    t_3.live()
                },
                TNode_HeapObject::new_FeedbackVector(vector),
                optional_TNode_JSAny::new(nullopt),
                optional_TNode_Map::new(nullopt),
            );
        }
        let _lazy_p = rt::guard(lazy_p);
        Self::LoadIC_Field(this, lazy_p, field_location, field_kind, field_index);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4939 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4939 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4941 {
    pub name: *mut TNode_Object,
}

impl AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4941 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Object { *(*this).name }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4943 {
    pub slot: *mut TNode_TaggedIndex,
}

impl AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4943 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_TaggedIndex { *(*this).slot }
}

impl AccessorAssembler {
    pub unsafe fn GenerateLoadICConstantFromPrototypeBaseline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadBaselineDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5f6f8.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a90ed.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eca4b.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
        let _direct_exit = rt::guard(&raw mut direct_exit);
        let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
        TypedCodeAssemblerVariable_MaybeObject::ctor(&raw mut var_handler, &raw mut (*this).base.base_CodeAssembler);
        let _var_handler = rt::guard(&raw mut var_handler);
        let mut if_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(&raw mut if_handler);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_JSAny(receiver),
            )),
            &raw mut miss,
            goto_hint::kNone,
        );
        let map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler::UncheckedCast_HeapObject_JSAny(&raw mut (*this).base.base_CodeAssembler, receiver),
        );
        let weak_map = TNode_HeapObjectReference::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Map(map),
        ));
        Self::TryMonomorphicCase(
            this,
            slot,
            vector,
            weak_map,
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
        {
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsStrong(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                )),
                &raw mut miss,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCode(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_MaybeObject(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                &raw mut miss,
                goto_hint::kNone,
            );
            let handler = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_DataHandler_DataHandler(
                &mut CodeAssembler::Cast_MaybeObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                    rt::EMPTY.as_ptr(),
                ),
            );
            // Check prototype validity cell.
            let mut validity_cell_value = TNode_MaybeObject::new();
            let maybe_validity_cell = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_DataHandler(handler),
                offset_of!(LoadHandler, base.validity_cell_) as i32,
            );
            validity_cell_value = Self::CheckPrototypeValidityCell(this, maybe_validity_cell, &raw mut miss);
            // Check handler's kind.
            let smi_handler = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_DataHandler(handler),
                    offset_of!(LoadHandler, base.smi_handler_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                    this as *mut CodeStubAssembler,
                    smi_handler,
                    CodeAssembler::SmiConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kConstantFromPrototype) as i32,
                    ),
                )),
                &raw mut miss,
                goto_hint::kNone,
            );
            // Load constant from the handler.
            let mut is_smi = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut is_smi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_smi = rt::guard(&raw mut is_smi);
            let mut is_not_smi = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut is_not_smi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_not_smi = rt::guard(&raw mut is_not_smi);
            let constant = Self::LoadHandlerDataField(this, handler, 1);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(this as *mut CodeStubAssembler, constant)),
                &raw mut is_smi,
                &raw mut is_not_smi,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_smi);
            let result =
                CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    constant,
                    rt::EMPTY.as_ptr(),
                ));
            ExitPoint::Return(&raw mut direct_exit, result);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_not_smi);
            let result =
                TNode_Object::new_HeapObject(CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                    this as *mut CodeStubAssembler,
                    constant,
                    &raw mut miss,
                ));
            ExitPoint::Return(&raw mut direct_exit, result);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        ExitPoint::ReturnCallRuntime_TNode_JSAny_d3db(
            &raw mut direct_exit,
            Runtime::kLoadIC_Miss_FromBaseline,
            context,
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateLoadICStringLengthBaseline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadBaselineDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fa469.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1bbf4.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_67239.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
        let _direct_exit = rt::guard(&raw mut direct_exit);
        let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
        TypedCodeAssemblerVariable_MaybeObject::ctor(&raw mut var_handler, &raw mut (*this).base.base_CodeAssembler);
        let _var_handler = rt::guard(&raw mut var_handler);
        let mut update_feedback = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut update_feedback,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _update_feedback = rt::guard(&raw mut update_feedback);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_JSAny(receiver),
            )),
            &raw mut miss,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsString(
                this as *mut CodeStubAssembler,
                CodeAssembler::UncheckedCast_HeapObject_JSAny(&raw mut (*this).base.base_CodeAssembler, receiver),
            )),
            &raw mut miss,
            goto_hint::kNone,
        );
        let result = CodeStubAssembler::LoadStringLengthAsSmi(
            this as *mut CodeStubAssembler,
            CodeAssembler::UncheckedCast_String__JSAny(&raw mut (*this).base.base_CodeAssembler, receiver),
        );
        // Check if feedback slot is uninitialized.
        // TODO(chromium:429351411): Consider removing this check when we have a
        // bytecode hint.
        let header_size: i32 = FeedbackVector::kRawFeedbackSlotsOffset - kHeapObjectTag;
        // Adding |header_size| with a separate IntPtrAdd rather than passing it
        // into ElementOffsetFromIndex() allows it to be folded into a single
        // [base, index, offset] indirect memory access on x64.
        let offset = CodeStubAssembler::ElementOffsetFromIndex_TaggedIndex(
            this as *mut CodeStubAssembler,
            slot,
            HOLEY_ELEMENTS,
            0,
        );
        let feedback = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_HeapObjectReference_HeapObjectReference(
            &mut CodeAssembler::Cast_MaybeObject(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Load_MaybeObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    vector.to_Node_ptr(),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        offset,
                        CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, header_size as isize),
                    )),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_HeapObjectReference(feedback),
                TNode_0ae0::new_ReadOnly_Symbol(CodeStubAssembler::UninitializedSymbolConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9efd8.p() }),
            )),
            &raw mut update_feedback,
            goto_hint::kNone,
        );
        ExitPoint::Return(&raw mut direct_exit, TNode_Object::new_Smi(result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut update_feedback);
        CodeAssembler::TailCallRuntime_TNode_JSAny_86c2(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kGetStringLengthAndUpdateFeedback,
            TNode_Object::new_Context(context),
            receiver,
            slot,
            vector,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        ExitPoint::ReturnCallRuntime_TNode_JSAny_d3db(
            &raw mut direct_exit,
            Runtime::kLoadIC_Miss_FromBaseline,
            context,
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateLoadICTrampoline_Megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_49c16.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3b5f6.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eefec.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            LoadDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_20acb.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorForStub(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_1595(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::LoadIC_Megamorphic,
            TNode_Object::new_Context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateLoadSuperIC(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithReceiverAndVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8450c.p() }),
        );
        let lookup_start_object = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithReceiverAndVectorDescriptor::kLookupStartObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0a654.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithReceiverAndVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4605e.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithReceiverAndVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e28b2.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithReceiverAndVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cd795.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithReceiverAndVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_59ba7.p() }),
        );
        let p = Self::MakeLoadICParameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional_TNode_JSAny::new_TNode_JSAny_ref_0(lookup_start_object),
            optional_TNode_Smi::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        Self::LoadSuperIC(this, &raw const p);
    }

    pub unsafe fn GenerateLoadSuperICBaseline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithReceiverBaselineDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_34592.p() }),
        );
        let lookup_start_object = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithReceiverBaselineDescriptor::kLookupStartObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b9149.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithReceiverBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5c681.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithReceiverBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_77fd8.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_6b9f(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::LoadSuperIC,
            TNode_Object::new_Context(context),
            receiver,
            lookup_start_object,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateLoadGlobalIC_NoFeedback(this: *mut Self) {
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadGlobalNoFeedbackDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_54d60.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            LoadGlobalNoFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_055b5.p() }),
        );
        let ic_kind = CodeAssembler::Parameter_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            LoadGlobalNoFeedbackDescriptor::kICKind,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_00d4c.p() }),
        );
        Self::LoadGlobalIC_NoFeedback(this, context, name, ic_kind);
    }

    pub unsafe fn GenerateLoadGlobalIC(this: *mut Self, typeof_mode: TypeofMode) {
        let name = CodeAssembler::Parameter_Name(
            &raw mut (*this).base.base_CodeAssembler,
            LoadGlobalWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3dd98.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadGlobalWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_79f5b.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            LoadGlobalWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fc141.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            LoadGlobalWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7993d.p() }),
        );
        let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
        let _direct_exit = rt::guard(&raw mut direct_exit);
        {
            rt::large_temp!(t_1, __Cr_function_fn_049ba);
            rt::large_temp!(t_2, __Cr_function_fn_baa93);
            rt::large_temp!(t_3, __Cr_function_fn_07a3a);
            __Cr_function_fn_049ba::__Cr_ctor_Lambda_void_Lambda_647_87a4c(
                t_1.p(),
                AccessorAssembler_GenerateLoadGlobalIC_Lambda_5119 { slot },
            );
            Self::LoadGlobalIC(
                this,
                vector,
                t_1.live(),
                {
                    __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_32a96(
                        t_2.p(),
                        AccessorAssembler_GenerateLoadGlobalIC_Lambda_5121 { context },
                    );
                    t_2.live()
                },
                {
                    __Cr_function_fn_07a3a::__Cr_ctor_Lambda_void_Lambda_647_880a7(
                        t_3.p(),
                        AccessorAssembler_GenerateLoadGlobalIC_Lambda_5123 { name },
                    );
                    t_3.live()
                },
                typeof_mode,
                &raw mut direct_exit,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLoadGlobalIC_Lambda_5119 {
    pub slot: TNode_TaggedIndex,
}

impl AccessorAssembler_GenerateLoadGlobalIC_Lambda_5119 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_TaggedIndex { (*this).slot }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLoadGlobalIC_Lambda_5121 {
    pub context: TNode_Context,
}

impl AccessorAssembler_GenerateLoadGlobalIC_Lambda_5121 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { (*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLoadGlobalIC_Lambda_5123 {
    pub name: TNode_Name,
}

impl AccessorAssembler_GenerateLoadGlobalIC_Lambda_5123 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Name { (*this).name }
}

impl AccessorAssembler {
    pub unsafe fn GenerateLoadGlobalICTrampoline(this: *mut Self, typeof_mode: TypeofMode) {
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadGlobalDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_339df.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadGlobalDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_359ef.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            LoadGlobalDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5119c.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorForStub(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_Object_86b9(
            &raw mut (*this).base.base_CodeAssembler,
            Builtins::LoadGlobalICInOptimizedCode(typeof_mode),
            TNode_Object::new_Context(context),
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateLoadGlobalICBaseline(this: *mut Self, typeof_mode: TypeofMode) {
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadGlobalBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2010f.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadGlobalBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1aa4f.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_Object_86b9(
            &raw mut (*this).base.base_CodeAssembler,
            Builtins::LoadGlobalICInOptimizedCode(typeof_mode),
            TNode_Object::new_Context(context),
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn LookupContext(
        this: *mut Self,
        lazy_name: *mut __Cr_function_fn_64ad2,
        depth: TNode_TaggedIndex,
        lazy_slot: *mut __Cr_function_fn_049ba,
        context: TNode_Context,
        typeof_mode: TypeofMode,
        context_mode: ContextMode,
    ) {
        let mut slowpath = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut slowpath,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _slowpath = rt::guard(&raw mut slowpath);
        // Check for context extensions to allow the fast path.
        let slot_context = CodeStubAssembler::GotoIfHasContextExtensionUpToDepth(
            this as *mut CodeStubAssembler,
            context,
            CodeAssembler::Unsigned_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateWordToInt32(
                    this as *mut CodeStubAssembler,
                    TNode_WordT::new_IntPtrT(CodeStubAssembler::TaggedIndexToIntPtr(
                        this as *mut CodeStubAssembler,
                        depth,
                    )),
                )),
            ),
            &raw mut slowpath,
        );
        // Fast path does a normal load context.
        let slot = __Cr_function_fn_049ba::call(lazy_slot);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            if context_mode == context_mode::kHasContextCells {
                TorqueGeneratedExportedMacrosAssembler::LoadContextElement_TNode_IntPtrT(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    slot_context,
                    CodeStubAssembler::TaggedIndexToIntPtr(this as *mut CodeStubAssembler, slot),
                )
            } else {
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_TNode_IntPtrT(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    slot_context,
                    CodeStubAssembler::TaggedIndexToIntPtr(this as *mut CodeStubAssembler, slot),
                )
            },
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut slowpath);
        let name = __Cr_function_fn_64ad2::call(lazy_name);
        let function_id: Runtime_FunctionId = if typeof_mode == typeof_mode::kInside {
            Runtime::kLoadLookupSlotInsideTypeof
        } else {
            Runtime::kLoadLookupSlot
        };
        CodeAssembler::TailCallRuntime_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            function_id,
            TNode_Object::new_Context(context),
            name,
        );
    }

    pub unsafe fn GenerateLookupContextTrampoline(this: *mut Self, typeof_mode: TypeofMode, context_mode: ContextMode) {
        {
            rt::large_temp!(t_1, __Cr_function_fn_64ad2);
            rt::large_temp!(t_2, __Cr_function_fn_049ba);
            __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_aa458(
                t_1.p(),
                AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5186 { this_: this },
            );
            Self::LookupContext(
                this,
                t_1.live(),
                CodeAssembler::Parameter_TaggedIndex(
                    &raw mut (*this).base.base_CodeAssembler,
                    LookupTrampolineDescriptor::kDepth,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ba94b.p() }),
                ),
                {
                    __Cr_function_fn_049ba::__Cr_ctor_Lambda_void_Lambda_647_4a7b4(
                        t_2.p(),
                        AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5188 { this_: this },
                    );
                    t_2.live()
                },
                CodeAssembler::Parameter_Context(
                    &raw mut (*this).base.base_CodeAssembler,
                    LookupTrampolineDescriptor::kContext,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_46663.p() }),
                ),
                typeof_mode,
                context_mode,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5186 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5186 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Object {
        CodeAssembler::Parameter_Object(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            LookupTrampolineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f84ef.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5188 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5188 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_TaggedIndex {
        CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            LookupTrampolineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aa5c7.p() }),
        )
    }
}

impl AccessorAssembler {
    pub unsafe fn GenerateLookupContextBaseline(this: *mut Self, typeof_mode: TypeofMode, context_mode: ContextMode) {
        {
            rt::large_temp!(t_1, __Cr_function_fn_64ad2);
            rt::large_temp!(t_2, __Cr_function_fn_049ba);
            __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_57626(
                t_1.p(),
                AccessorAssembler_GenerateLookupContextBaseline_Lambda_5196 { this_: this },
            );
            Self::LookupContext(
                this,
                t_1.live(),
                CodeAssembler::Parameter_TaggedIndex(
                    &raw mut (*this).base.base_CodeAssembler,
                    LookupBaselineDescriptor::kDepth,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5e9c7.p() }),
                ),
                {
                    __Cr_function_fn_049ba::__Cr_ctor_Lambda_void_Lambda_647_6005a(
                        t_2.p(),
                        AccessorAssembler_GenerateLookupContextBaseline_Lambda_5198 { this_: this },
                    );
                    t_2.live()
                },
                CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler),
                typeof_mode,
                context_mode,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLookupContextBaseline_Lambda_5196 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssembler_GenerateLookupContextBaseline_Lambda_5196 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Object {
        CodeAssembler::Parameter_Object(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            LookupBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9b251.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLookupContextBaseline_Lambda_5198 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssembler_GenerateLookupContextBaseline_Lambda_5198 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_TaggedIndex {
        CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            LookupBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8120e.p() }),
        )
    }
}

impl AccessorAssembler {
    pub unsafe fn LookupGlobalIC(
        this: *mut Self,
        lazy_name: *mut __Cr_function_fn_64ad2,
        depth: TNode_TaggedIndex,
        lazy_slot: *mut __Cr_function_fn_049ba,
        context: TNode_Context,
        lazy_feedback_vector: *mut __Cr_function_fn_301a1,
        typeof_mode: TypeofMode,
    ) {
        let mut slowpath = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut slowpath,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _slowpath = rt::guard(&raw mut slowpath);
        // Check for context extensions to allow the fast path
        CodeStubAssembler::GotoIfHasContextExtensionUpToDepth(
            this as *mut CodeStubAssembler,
            context,
            CodeAssembler::Unsigned_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateWordToInt32(
                    this as *mut CodeStubAssembler,
                    TNode_WordT::new_IntPtrT(CodeStubAssembler::TaggedIndexToIntPtr(
                        this as *mut CodeStubAssembler,
                        depth,
                    )),
                )),
            ),
            &raw mut slowpath,
        );
        // Fast path does a normal load global
        CodeAssembler::TailCallBuiltin_TNode_Object_86b9(
            &raw mut (*this).base.base_CodeAssembler,
            Builtins::LoadGlobalICInOptimizedCode(typeof_mode),
            TNode_Object::new_Context(context),
            __Cr_function_fn_64ad2::call(lazy_name),
            __Cr_function_fn_049ba::call(lazy_slot),
            __Cr_function_fn_301a1::call(lazy_feedback_vector),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut slowpath);
        let function_id: Runtime_FunctionId = if typeof_mode == typeof_mode::kInside {
            Runtime::kLoadLookupSlotInsideTypeof
        } else {
            Runtime::kLoadLookupSlot
        };
        CodeAssembler::TailCallRuntime_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            function_id,
            TNode_Object::new_Context(context),
            __Cr_function_fn_64ad2::call(lazy_name),
        );
    }

    pub unsafe fn GenerateLookupGlobalIC(this: *mut Self, typeof_mode: TypeofMode) {
        {
            rt::large_temp!(t_1, __Cr_function_fn_64ad2);
            rt::large_temp!(t_2, __Cr_function_fn_049ba);
            rt::large_temp!(t_3, __Cr_function_fn_301a1);
            __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_cfc4a(
                t_1.p(),
                AccessorAssembler_GenerateLookupGlobalIC_Lambda_5229 { this_: this },
            );
            Self::LookupGlobalIC(
                this,
                t_1.live(),
                CodeAssembler::Parameter_TaggedIndex(
                    &raw mut (*this).base.base_CodeAssembler,
                    LookupWithVectorDescriptor::kDepth,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_29cce.p() }),
                ),
                {
                    __Cr_function_fn_049ba::__Cr_ctor_Lambda_void_Lambda_647_b409c(
                        t_2.p(),
                        AccessorAssembler_GenerateLookupGlobalIC_Lambda_5231 { this_: this },
                    );
                    t_2.live()
                },
                CodeAssembler::Parameter_Context(
                    &raw mut (*this).base.base_CodeAssembler,
                    LookupWithVectorDescriptor::kContext,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_deb12.p() }),
                ),
                {
                    __Cr_function_fn_301a1::__Cr_ctor_Lambda_void_Lambda_647_48e20(
                        t_3.p(),
                        AccessorAssembler_GenerateLookupGlobalIC_Lambda_5233 { this_: this },
                    );
                    t_3.live()
                },
                typeof_mode,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLookupGlobalIC_Lambda_5229 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssembler_GenerateLookupGlobalIC_Lambda_5229 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Object {
        CodeAssembler::Parameter_Object(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            LookupWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8a70b.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLookupGlobalIC_Lambda_5231 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssembler_GenerateLookupGlobalIC_Lambda_5231 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_TaggedIndex {
        CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            LookupWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_26740.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLookupGlobalIC_Lambda_5233 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssembler_GenerateLookupGlobalIC_Lambda_5233 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_FeedbackVector {
        CodeAssembler::Parameter_FeedbackVector(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            LookupWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9e61c.p() }),
        )
    }
}

impl AccessorAssembler {
    pub unsafe fn GenerateLookupGlobalICTrampoline(this: *mut Self, typeof_mode: TypeofMode) {
        {
            rt::large_temp!(t_1, __Cr_function_fn_64ad2);
            rt::large_temp!(t_2, __Cr_function_fn_049ba);
            rt::large_temp!(t_3, __Cr_function_fn_301a1);
            __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_cb318(
                t_1.p(),
                AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5240 { this_: this },
            );
            Self::LookupGlobalIC(
                this,
                t_1.live(),
                CodeAssembler::Parameter_TaggedIndex(
                    &raw mut (*this).base.base_CodeAssembler,
                    LookupTrampolineDescriptor::kDepth,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cf2c6.p() }),
                ),
                {
                    __Cr_function_fn_049ba::__Cr_ctor_Lambda_void_Lambda_647_d74ad(
                        t_2.p(),
                        AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5242 { this_: this },
                    );
                    t_2.live()
                },
                CodeAssembler::Parameter_Context(
                    &raw mut (*this).base.base_CodeAssembler,
                    LookupTrampolineDescriptor::kContext,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3d064.p() }),
                ),
                {
                    __Cr_function_fn_301a1::__Cr_ctor_Lambda_void_Lambda_647_c76d7(
                        t_3.p(),
                        AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5244 { this_: this },
                    );
                    t_3.live()
                },
                typeof_mode,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5240 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5240 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Object {
        CodeAssembler::Parameter_Object(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            LookupTrampolineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1f6ab.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5242 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5242 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_TaggedIndex {
        CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            LookupTrampolineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_32639.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5244 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5244 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_FeedbackVector {
        CodeStubAssembler::LoadFeedbackVectorForStub((*this).this_ as *mut CodeStubAssembler)
    }
}

impl AccessorAssembler {
    pub unsafe fn GenerateLookupGlobalICBaseline(this: *mut Self, typeof_mode: TypeofMode) {
        {
            rt::large_temp!(t_1, __Cr_function_fn_64ad2);
            rt::large_temp!(t_2, __Cr_function_fn_049ba);
            rt::large_temp!(t_3, __Cr_function_fn_301a1);
            __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_27feb(
                t_1.p(),
                AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5249 { this_: this },
            );
            Self::LookupGlobalIC(
                this,
                t_1.live(),
                CodeAssembler::Parameter_TaggedIndex(
                    &raw mut (*this).base.base_CodeAssembler,
                    LookupBaselineDescriptor::kDepth,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1d5cf.p() }),
                ),
                {
                    __Cr_function_fn_049ba::__Cr_ctor_Lambda_void_Lambda_647_85b3a(
                        t_2.p(),
                        AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5251 { this_: this },
                    );
                    t_2.live()
                },
                CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler),
                {
                    __Cr_function_fn_301a1::__Cr_ctor_Lambda_void_Lambda_647_9b6e3(
                        t_3.p(),
                        AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5253 { this_: this },
                    );
                    t_3.live()
                },
                typeof_mode,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5249 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5249 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Object {
        CodeAssembler::Parameter_Object(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            LookupBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ce421.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5251 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5251 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_TaggedIndex {
        CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            LookupBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_489c8.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5253 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5253 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_FeedbackVector {
        CodeStubAssembler::LoadFeedbackVectorFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl AccessorAssembler {
    pub unsafe fn GenerateKeyedLoadIC(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b62e9.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_332b1.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ff08b.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8328c.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_47412.p() }),
        );
        let p = Self::MakeLoadICParameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional_TNode_JSAny::new(nullopt),
            optional_TNode_Smi::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        Self::KeyedLoadIC(this, &raw const p, accessor_assembler_load_access_mode::kLoad);
    }

    pub unsafe fn GenerateEnumeratedKeyedLoadIC(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            EnumeratedKeyedLoadDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ffbd4.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            EnumeratedKeyedLoadDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_42b40.p() }),
        );
        let enum_index = CodeAssembler::Parameter_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            EnumeratedKeyedLoadDescriptor::kEnumIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1ab90.p() }),
        );
        let cache_type = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            EnumeratedKeyedLoadDescriptor::kCacheType,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_50368.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            EnumeratedKeyedLoadDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_736ee.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            EnumeratedKeyedLoadDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_45873.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            EnumeratedKeyedLoadDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b1c50.p() }),
        );
        let lookup_start_object: nullopt_t = nullopt;
        let p = Self::MakeLoadICParameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional_TNode_JSAny::new(lookup_start_object),
            optional_TNode_Smi::new_TNode_Smi_ref_0(enum_index),
            optional_TNode_Object::__Cr_new_TNode_Object_ref_0_TNode_Object_ref_389_12cda(cache_type),
        );
        Self::KeyedLoadIC(this, &raw const p, accessor_assembler_load_access_mode::kLoad);
    }

    pub unsafe fn GenerateKeyedLoadIC_Megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f6d32.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_61052.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_71d8d.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e29d0.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d21b3.p() }),
        );
        let p = Self::MakeLoadICParameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional_TNode_JSAny::new(nullopt),
            optional_TNode_Smi::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        Self::KeyedLoadICGeneric(this, &raw const p);
    }

    pub unsafe fn GenerateKeyedLoadICTrampoline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8b832.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_960b0.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9ce30.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fc179.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorForStub(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_1595(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::KeyedLoadIC,
            TNode_Object::new_Context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateKeyedLoadICBaseline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadBaselineDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b5279.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1bf8b.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5e12c.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_1595(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::KeyedLoadIC,
            TNode_Object::new_Context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateEnumeratedKeyedLoadICBaseline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            EnumeratedKeyedLoadBaselineDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_84f2d.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            EnumeratedKeyedLoadBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0030a.p() }),
        );
        let enum_index = CodeAssembler::Parameter_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            EnumeratedKeyedLoadBaselineDescriptor::kEnumIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_62da7.p() }),
        );
        let cache_type = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            EnumeratedKeyedLoadBaselineDescriptor::kCacheType,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_176f1.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            EnumeratedKeyedLoadBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c2a7b.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_63db(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::EnumeratedKeyedLoadIC,
            TNode_Object::new_Context(context),
            receiver,
            name,
            enum_index,
            cache_type,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateKeyedLoadICTrampoline_Megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8751e.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dd723.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_72437.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedLoadDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c5bdc.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorForStub(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_1595(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::KeyedLoadIC_Megamorphic,
            TNode_Object::new_Context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateKeyedLoadIC_PolymorphicName(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c80a7.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a9e34.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b97b0.p() }),
        );
        let vector = CodeAssembler::Parameter_FeedbackVector(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c5466.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e0ed4.p() }),
        );
        let p = Self::MakeLoadICParameters(
            this,
            context,
            receiver,
            name,
            slot,
            TNode_HeapObject::new_FeedbackVector(vector),
            optional_TNode_JSAny::new(nullopt),
            optional_TNode_Smi::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        Self::KeyedLoadICPolymorphicName(this, &raw const p, accessor_assembler_load_access_mode::kLoad);
    }

    pub unsafe fn GenerateStoreGlobalIC(this: *mut Self) {
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreGlobalWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_17dfb.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreGlobalWithVectorDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b52fa.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreGlobalWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2572e.p() }),
        );
        let flags: nullopt_t = nullopt;
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            StoreGlobalWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8637c.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            StoreGlobalWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_24fa4.p() }),
        );
        let p = Self::MakeStoreICParameters(
            this,
            context,
            optional_TNode_JSAny::new(nullopt),
            name,
            value,
            optional_TNode_Smi::new_nullopt_t(flags),
            slot,
            vector,
            accessor_assembler_store_ic_mode::kDefault,
        );
        Self::StoreGlobalIC(this, &raw const p);
    }

    pub unsafe fn GenerateStoreGlobalICTrampoline(this: *mut Self) {
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreGlobalDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_87148.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreGlobalDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c3d11.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreGlobalDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5e501.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            StoreGlobalDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ebfba.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorForStub(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_Object_1476(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StoreGlobalIC,
            TNode_Object::new_Context(context),
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateStoreGlobalICBaseline(this: *mut Self) {
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreGlobalBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cc200.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreGlobalBaselineDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5b481.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreGlobalBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7e5ae.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_Object_1476(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StoreGlobalIC,
            TNode_Object::new_Context(context),
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateStoreIC(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_35dc5.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0f329.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c9722.p() }),
        );
        let flags: nullopt_t = nullopt;
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dda27.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b2c1f.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_230e1.p() }),
        );
        let p = Self::MakeStoreICParameters(
            this,
            context,
            optional_TNode_JSAny::new_TNode_JSAny_ref_0(receiver),
            name,
            value,
            optional_TNode_Smi::new_nullopt_t(flags),
            slot,
            vector,
            accessor_assembler_store_ic_mode::kDefault,
        );
        Self::StoreIC(this, &raw const p);
    }

    pub unsafe fn GenerateStoreIC_Megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1660c.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b771c.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_732fb.p() }),
        );
        let flags: nullopt_t = nullopt;
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_594d0.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b6f34.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_27266.p() }),
        );
        let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
        let _direct_exit = rt::guard(&raw mut direct_exit);
        let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
        TypedCodeAssemblerVariable_MaybeObject::ctor(&raw mut var_handler, &raw mut (*this).base.base_CodeAssembler);
        let _var_handler = rt::guard(&raw mut var_handler);
        let mut if_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(&raw mut if_handler);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let p = Self::MakeStoreICParameters(
            this,
            context,
            optional_TNode_JSAny::new_TNode_JSAny_ref_0(receiver),
            name,
            value,
            optional_TNode_Smi::new_nullopt_t(flags),
            slot,
            vector,
            accessor_assembler_store_ic_mode::kDefault,
        );
        Self::TryProbeStubCache(
            this,
            Isolate::store_stub_cache(CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler)),
            AccessorAssembler_StoreICParameters::receiver(&raw const p),
            AccessorAssembler_StoreICParameters::receiver_map(&raw const p),
            CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                name,
                rt::EMPTY.as_ptr(),
            )),
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
        Self::HandleStoreICHandlerCase(
            this,
            &raw const p,
            TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
            &raw mut miss,
            accessor_assembler_ic_mode::kNonGlobalIC,
            Self::kOnlyProperties,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        ExitPoint::ReturnCallRuntime_TNode_Object_588c(
            &raw mut direct_exit,
            Runtime::kStoreIC_Miss,
            context,
            value,
            slot,
            vector,
            AccessorAssembler_StoreICParameters::receiver(&raw const p),
            name,
        );
    }

    pub unsafe fn GenerateStoreICTrampoline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b63cd.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b16da.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cbcea.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3e380.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_42377.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorForStub(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_6b9f(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StoreIC,
            TNode_Object::new_Context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateStoreICTrampoline_Megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fb7ba.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_522a1.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_964d2.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_67add.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_04f7a.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorForStub(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_6b9f(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StoreIC_Megamorphic,
            TNode_Object::new_Context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateStoreICBaseline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            StoreBaselineDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_58383.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3eac3.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreBaselineDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bf594.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c5453.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_6b9f(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StoreIC,
            TNode_Object::new_Context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateDefineNamedOwnIC(this: *mut Self, in_literal: bool) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9576f.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cc9ed.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_58e65.p() }),
        );
        let flags: nullopt_t = nullopt;
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c6f3f.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4529f.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1d8f9.p() }),
        );
        let p = Self::MakeStoreICParameters(
            this,
            context,
            optional_TNode_JSAny::new_TNode_JSAny_ref_0(receiver),
            name,
            value,
            optional_TNode_Smi::new_nullopt_t(flags),
            slot,
            vector,
            if in_literal {
                accessor_assembler_store_ic_mode::kDefineNamedOwnInLiteral
            } else {
                accessor_assembler_store_ic_mode::kDefineNamedOwn
            },
        );
        // StoreIC is a generic helper than handle both set and define own
        // named stores.
        Self::StoreIC(this, &raw const p);
    }

    pub unsafe fn GenerateDefineNamedOwnICTrampoline(this: *mut Self, in_literal: bool) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6b3d3.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_42403.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dfd50.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_903c2.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2cb49.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorForStub(this as *mut CodeStubAssembler);
        let builtin: Builtin = if in_literal { builtin::DefineNamedOwnInLiteralIC } else { builtin::DefineNamedOwnIC };
        CodeAssembler::TailCallBuiltin_TNode_JSAny_6b9f(
            &raw mut (*this).base.base_CodeAssembler,
            builtin,
            TNode_Object::new_Context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateDefineNamedOwnICBaseline(this: *mut Self, in_literal: bool) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d650a.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_998a4.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_408ca.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9a1f3.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        let builtin: Builtin = if in_literal { builtin::DefineNamedOwnInLiteralIC } else { builtin::DefineNamedOwnIC };
        CodeAssembler::TailCallBuiltin_TNode_JSAny_6b9f(
            &raw mut (*this).base.base_CodeAssembler,
            builtin,
            TNode_Object::new_Context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateKeyedStoreIC(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8fb68.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f8b9e.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f4110.p() }),
        );
        let flags: nullopt_t = nullopt;
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b92d7.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aa0e1.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_50782.p() }),
        );
        let p = Self::MakeStoreICParameters(
            this,
            context,
            optional_TNode_JSAny::new_TNode_JSAny_ref_0(receiver),
            name,
            value,
            optional_TNode_Smi::new_nullopt_t(flags),
            slot,
            vector,
            accessor_assembler_store_ic_mode::kDefault,
        );
        Self::KeyedStoreIC(this, &raw const p);
    }

    pub unsafe fn GenerateKeyedStoreICTrampoline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9d9b1.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_96e43.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cec60.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a10bd.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_525d6.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorForStub(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_6b9f(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::KeyedStoreIC,
            TNode_Object::new_Context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateKeyedStoreICTrampoline_Megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_01562.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e756f.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c88e3.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a787b.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            StoreDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c1afd.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorForStub(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_6b9f(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::KeyedStoreIC_Megamorphic,
            TNode_Object::new_Context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateKeyedStoreICBaseline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            StoreBaselineDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9eb3.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_de6b2.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreBaselineDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dbe14.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_20076.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_6b9f(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::KeyedStoreIC,
            TNode_Object::new_Context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateDefineKeyedOwnIC(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e728d.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d68f2.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnWithVectorDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1fd6b.p() }),
        );
        let flags = CodeAssembler::Parameter_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnWithVectorDescriptor::kFlags,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_68c02.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ff6e1.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a71e3.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b73e5.p() }),
        );
        let p = Self::MakeStoreICParameters(
            this,
            context,
            optional_TNode_JSAny::new_TNode_JSAny_ref_0(receiver),
            name,
            value,
            optional_TNode_Smi::new_TNode_Smi_ref_0(flags),
            slot,
            vector,
            accessor_assembler_store_ic_mode::kDefineKeyedOwn,
        );
        Self::DefineKeyedOwnIC(this, &raw const p);
    }

    pub unsafe fn GenerateDefineKeyedOwnICTrampoline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_446dd.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d94e4.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_efee6.p() }),
        );
        let flags = CodeAssembler::Parameter_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnDescriptor::kFlags,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_61272.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b5202.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_51353.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorForStub(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_797a(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::DefineKeyedOwnIC,
            TNode_Object::new_Context(context),
            receiver,
            name,
            value,
            flags,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateDefineKeyedOwnICBaseline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnBaselineDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1aa4a.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_abb41.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnBaselineDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4e514.p() }),
        );
        let flags = CodeAssembler::Parameter_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnBaselineDescriptor::kFlags,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_70c60.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            DefineKeyedOwnBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_63cfb.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_797a(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::DefineKeyedOwnIC,
            TNode_Object::new_Context(context),
            receiver,
            name,
            value,
            flags,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateStoreInArrayLiteralIC(this: *mut Self) {
        let array = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_646b0.p() }),
        );
        let index = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_438d2.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d6550.p() }),
        );
        let flags: nullopt_t = nullopt;
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cadf6.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_03f24.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_13aad.p() }),
        );
        let p = Self::MakeStoreICParameters(
            this,
            context,
            optional_TNode_JSAny::new_TNode_JSAny_ref_0(array),
            index,
            value,
            optional_TNode_Smi::new_nullopt_t(flags),
            slot,
            vector,
            accessor_assembler_store_ic_mode::kDefault,
        );
        Self::StoreInArrayLiteralIC(this, &raw const p);
    }

    pub unsafe fn GenerateStoreInArrayLiteralICBaseline(this: *mut Self) {
        let array = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            StoreBaselineDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0a6e3.p() }),
        );
        let index = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fc254.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreBaselineDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f2d0c.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            StoreBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9e9ae.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_6b9f(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StoreInArrayLiteralIC,
            TNode_Object::new_Context(context),
            array,
            index,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateCloneObjectIC_Slow(this: *mut Self) {
        let source = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CloneObjectWithVectorDescriptor::kSource,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_32b2f.p() }),
        );
        let flags = CodeAssembler::Parameter_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            CloneObjectWithVectorDescriptor::kFlags,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eda1d.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            CloneObjectWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_921c4.p() }),
        );
        // First try a fast case where we copy the properties with a CSA loop.
        let mut try_fast_case = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_fast_case,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _try_fast_case = rt::guard(&raw mut try_fast_case);
        let mut call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _call_runtime = rt::guard(&raw mut call_runtime);
        let mut number_of_properties = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut number_of_properties,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _number_of_properties = rt::guard(&raw mut number_of_properties);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(source),
            )),
            &raw mut try_fast_case,
            goto_hint::kNone,
        );
        let source_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                source,
                rt::EMPTY.as_ptr(),
            )),
        );
        // We still want to stay in the semi-fast case for oddballs, strings,
        // proxies and such. Therefore we continue here, but using 0 in object
        // properties.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSObjectMap(this as *mut CodeStubAssembler, source_map)),
            &raw mut try_fast_case,
            goto_hint::kNone,
        );
        // At this point we don't know yet if ForEachEnumerableOwnProperty can
        // handle the source object. In case it is a dictionary mode object or has
        // non simple properties the latter will bail to `runtime_copy`. For code
        // compactness we don't check it here, assuming that the number of in-object
        // properties is set to 0 (or a reasonable value).
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut number_of_properties,
            CodeStubAssembler::MapUsedInObjectProperties(this as *mut CodeStubAssembler, source_map),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const number_of_properties)),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    JSObject::kMapCacheSize as isize,
                )),
            )),
            &raw mut call_runtime,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut try_fast_case);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_fast_case);
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let initial_map = CodeStubAssembler::LoadCachedMap(
            this as *mut CodeStubAssembler,
            native_context,
            TypedCodeAssemblerVariable_IntPtrT::value(&raw const number_of_properties),
            &raw mut call_runtime,
        );
        let result = CodeStubAssembler::AllocateJSObjectFromMap(
            this as *mut CodeStubAssembler,
            initial_map,
            optional_TNode_HeapObject::new_nullopt_t(nullopt),
            optional_TNode_FixedArray::new_nullopt_t(nullopt),
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            CodeStubAssembler::kNoSlackTracking,
        );
        // Handle the case where the object literal overrides the prototype.
        {
            let mut did_set_proto_if_needed = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut did_set_proto_if_needed,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _did_set_proto_if_needed = rt::guard(&raw mut did_set_proto_if_needed);
            let is_null_proto = CodeStubAssembler::SmiNotEqual(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::SmiAnd(
                    this as *mut CodeStubAssembler,
                    flags,
                    CodeAssembler::SmiConstant_Flags(
                        &raw mut (*this).base.base_CodeAssembler,
                        ObjectLiteral::kHasNullPrototype,
                    ),
                ),
                CodeAssembler::SmiConstant_Tagged_Smi(&raw mut (*this).base.base_CodeAssembler, Smi::zero()),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(is_null_proto),
                &raw mut did_set_proto_if_needed,
                goto_hint::kNone,
            );
            CodeAssembler::CallRuntime_Object_1b12(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kInternalSetPrototype,
                TNode_Object::new_Context(context),
                result,
                CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut did_set_proto_if_needed);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut did_set_proto_if_needed);
        }
        // Early return for when we know there are no properties.
        CodeAssembler::ReturnIf(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::TaggedIsSmi(this as *mut CodeStubAssembler, TNode_MaybeObject::new_Object(source)),
            TNode_Object::new_JSObject(result),
        );
        CodeAssembler::ReturnIf(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::IsNullOrUndefined(this as *mut CodeStubAssembler, source),
            TNode_Object::new_JSObject(result),
        );
        let mut runtime_copy = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut runtime_copy,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _runtime_copy = rt::guard(&raw mut runtime_copy);
        let source_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                source,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSObjectMap(this as *mut CodeStubAssembler, source_map)),
            &raw mut runtime_copy,
            goto_hint::kNone,
        );
        // Takes care of objects with elements.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEmptyFixedArray(
                this as *mut CodeStubAssembler,
                TNode_Object::new_FixedArrayBase(CodeStubAssembler::LoadElements(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        source,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0461c.p() }),
            )),
            &raw mut runtime_copy,
            goto_hint::kNone,
        );
        // TODO(olivf, chrome:1204540) This can still be several times slower than the
        // Babel translation. TF uses FastGetOwnValuesOrEntries -- should we do sth
        // similar here?
        {
            rt::large_temp!(t_1, __Cr_function_fn_3cf56);
            CodeStubAssembler::ForEachEnumerableOwnProperty(
                this as *mut CodeStubAssembler,
                context,
                source_map,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    source,
                    rt::EMPTY.as_ptr(),
                )),
                kPropertyAdditionOrder,
                {
                    __Cr_function_fn_3cf56::__Cr_ctor_Lambda_void_Lambda_647_50543(
                        t_1.p(),
                        AccessorAssembler_GenerateCloneObjectIC_Slow_Lambda { this_: this, context, result },
                    );
                    t_1.live()
                },
                &raw mut runtime_copy,
            );
        }
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_JSObject(result),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut runtime_copy);
        CodeAssembler::CallRuntime_Object_acd4(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kCopyDataProperties,
            TNode_Object::new_Context(context),
            result,
            source,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_JSObject(result),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut call_runtime);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallRuntime_Object_TNode_Object_TNode_Smi(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kCloneObjectIC_Slow,
                TNode_Object::new_Context(context),
                source,
                flags,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateCloneObjectIC_Slow_Lambda {
    pub this_: *mut AccessorAssembler,
    pub context: TNode_Context,
    pub result: TNode_JSObject,
}

impl AccessorAssembler_GenerateCloneObjectIC_Slow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: TNode_Name, value: *mut __Cr_function_fn_64ad2) {
        CodeStubAssembler::CreateDataProperty(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).context,
            (*this).result,
            TNode_Object::new_Name(key),
            __Cr_function_fn_64ad2::call(value),
        );
    }
}

impl AccessorAssembler {
    pub unsafe fn GenerateCloneObjectICBaseline(this: *mut Self) {
        let source = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CloneObjectBaselineDescriptor::kSource,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_37c3b.p() }),
        );
        let flags = CodeAssembler::Parameter_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            CloneObjectBaselineDescriptor::kFlags,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6a6f5.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            CloneObjectBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_273b5.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_Object_89a2(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::CloneObjectIC,
            TNode_Object::new_Context(context),
            source,
            flags,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateCloneObjectIC(this: *mut Self) {
        let mut source = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            CloneObjectWithVectorDescriptor::kSource,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_44dc1.p() }),
        );
        let flags = CodeAssembler::Parameter_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            CloneObjectWithVectorDescriptor::kFlags,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0040c.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            CloneObjectWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4efa8.p() }),
        );
        let maybe_vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            CloneObjectWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_654c1.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            CloneObjectWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_938a4.p() }),
        );
        let mut result_map = rt::room!(TypedCodeAssemblerVariable_Map);
        TypedCodeAssemblerVariable_Map::ctor(&raw mut result_map, &raw mut (*this).base.base_CodeAssembler);
        let _result_map = rt::guard(&raw mut result_map);
        let mut if_result_map = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut if_result_map,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut result_map as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_result_map = rt::guard(&raw mut if_result_map);
        let mut if_empty_object = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_empty_object,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_empty_object = rt::guard(&raw mut if_empty_object);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let mut try_polymorphic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_polymorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_polymorphic = rt::guard(&raw mut try_polymorphic);
        let mut try_megamorphic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_megamorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_megamorphic = rt::guard(&raw mut try_megamorphic);
        let mut slow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut slow,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _slow = rt::guard(&raw mut slow);
        let mut source_map = TNode_Map::new();
        let mut t_2: tuple_TNode_JSAny_TNode_Map = CodeStubAssembler::SanitizeReceiverAndLoadReceiverMap(
            this as *mut CodeStubAssembler,
            TNode_Object::new_JSAny(source),
        );
        tuple_TNode_JSAny_ref_TNode_Map_ref::op_assign_TNode_JSAny_TNode_Map_0(
            &mut tie_TNode_JSAny_TNode_Map(&raw mut source, &raw mut source_map),
            &raw mut t_2,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDeprecatedMap(this as *mut CodeStubAssembler, source_map)),
            &raw mut miss,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(maybe_vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c8845.p() }),
            )),
            &raw mut miss,
            goto_hint::kNone,
        );
        let mut feedback = TNode_HeapObjectReference::new();
        let weak_source_map = TNode_HeapObjectReference::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Map(source_map),
        ));
        // Decide if monomorphic or polymorphic, then dispatch based on the handler.
        {
            let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
            TypedCodeAssemblerVariable_MaybeObject::ctor(
                &raw mut var_handler,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_handler = rt::guard(&raw mut var_handler);
            let mut if_handler = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut if_handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_handler = rt::guard(&raw mut if_handler);
            feedback = Self::TryMonomorphicCase(
                this,
                slot,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        maybe_vector,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                weak_source_map,
                &raw mut if_handler,
                &raw mut var_handler,
                &raw mut try_polymorphic,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_polymorphic);
            let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
                this as *mut CodeStubAssembler,
                feedback,
                &raw mut miss,
            );
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"CloneObjectIC_try_polymorphic".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fa0ae.p() }),
                ),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsWeakFixedArrayMap(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_Map(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, strong_feedback)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c5c3a.p() }),
                )),
                &raw mut try_megamorphic,
                goto_hint::kNone,
            );
            Self::HandlePolymorphicCase(
                this,
                weak_source_map,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_WeakFixedArray_WeakFixedArray(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        strong_feedback,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                &raw mut if_handler,
                &raw mut var_handler,
                &raw mut miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_megamorphic);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"CloneObjectIC_try_megamorphic".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6ac25.p() }),
                ),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_HeapObject(strong_feedback),
                    TNode_0ae0::new_ReadOnly_Symbol(CodeStubAssembler::MegamorphicSymbolConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_006ce.p() }),
                )),
                &raw mut miss,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut slow);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"CloneObjectIC_if_handler".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eaf2e.p() }),
                ),
            );
            // When the result of cloning the object is an empty object literal we store
            // a Smi into the feedback.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                )),
                &raw mut if_empty_object,
                goto_hint::kNone,
            );
            // Handlers for the CloneObjectIC stub are weak references to the Map of
            // a result object.
            TypedCodeAssemblerVariable_Map::op_assign(
                &raw mut result_map,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                        &raw mut miss,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDeprecatedMap(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_Map::value(&raw const result_map),
                )),
                &raw mut miss,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_result_map);
        }
        // Cloning with a concrete result_map.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_result_map);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"CloneObjectIC_if_result_map".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6ea88.p() }),
            ),
        );
        let object =
            CodeStubAssembler::internal_FastCloneJSObject_Lambda_TNode_HeapObject_TNode_Map_TNode_Map_Lambda_ref_43815(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                    &raw mut (*this).base.base_CodeAssembler,
                    source,
                    rt::EMPTY.as_ptr(),
                )),
                source_map,
                TypedCodeAssemblerVariable_Map::value(&raw const result_map),
                &AccessorAssembler_GenerateCloneObjectIC_Lambda { this_: this },
                true,
            );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, object);
        // Case for when the result is the empty object literal. Can't be shared with
        // the above since we must initialize the in-object properties.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_empty_object);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"CloneObjectIC_if_empty_object".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_303b9.p() }),
            ),
        );
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let initial_map =
            CodeStubAssembler::LoadObjectFunctionInitialMap(this as *mut CodeStubAssembler, native_context);
        let object = CodeAssembler::UncheckedCast_JSObject_JSObject(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::AllocateJSObjectFromMap(
                this as *mut CodeStubAssembler,
                initial_map,
                optional_TNode_HeapObject::new(),
                optional_TNode_FixedArray::new(),
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
                CodeStubAssembler::kNoSlackTracking,
            ),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_JSObject(object),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut slow);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_6bcb(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::CloneObjectIC_Slow,
            TNode_Object::new_Context(context),
            source,
            flags,
            slot,
            maybe_vector,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"CloneObjectIC_miss".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_55055.p() }),
                ),
            );
            let map_or_result =
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallRuntime_Object_5874(
                        &raw mut (*this).base.base_CodeAssembler,
                        Runtime::kCloneObjectIC_Miss,
                        TNode_Object::new_Context(context),
                        source,
                        flags,
                        slot,
                        maybe_vector,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            let mut restart = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut restart,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _restart = rt::guard(&raw mut restart);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsMap(this as *mut CodeStubAssembler, map_or_result)),
                &raw mut restart,
                goto_hint::kNone,
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_HeapObject(map_or_result),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut restart);
            TypedCodeAssemblerVariable_Map::op_assign(
                &raw mut result_map,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    map_or_result,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_result_map);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateCloneObjectIC_Lambda {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssembler_GenerateCloneObjectIC_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        map: TNode_Map,
        properties: TNode_HeapObject,
        elements: TNode_FixedArray,
    ) -> TNode_JSObject {
        CodeAssembler::UncheckedCast_JSObject_JSObject(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeStubAssembler::AllocateJSObjectFromMap(
                (*this).this_ as *mut CodeStubAssembler,
                map,
                optional_TNode_HeapObject::new_TNode_HeapObject_ref_0(properties),
                optional_TNode_FixedArray::new_TNode_FixedArray_ref_0(elements),
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
                CodeStubAssembler::kDontInitializeInObjectProperties,
            ),
        )
    }
}

impl AccessorAssembler {
    pub unsafe fn GenerateKeyedHasIC(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedHasICWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_144ac.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedHasICWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3e98b.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedHasICWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_29218.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedHasICWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8f7a5.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedHasICWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_690b6.p() }),
        );
        let p = Self::MakeLoadICParameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional_TNode_JSAny::new(nullopt),
            optional_TNode_Smi::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        Self::KeyedLoadIC(this, &raw const p, accessor_assembler_load_access_mode::kHas);
    }

    pub unsafe fn GenerateKeyedHasICBaseline(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedHasICBaselineDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1646d.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedHasICBaselineDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cd96b.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedHasICBaselineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fd49f.p() }),
        );
        let vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_1595(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::KeyedHasIC,
            TNode_Object::new_Context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn GenerateKeyedHasIC_Megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedHasICWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ce86b.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedHasICWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5d2d9.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedHasICWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c78fa.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedHasICWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_80010.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            KeyedHasICWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c6906.p() }),
        );
        let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
        let _direct_exit = rt::guard(&raw mut direct_exit);
        let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
        TypedCodeAssemblerVariable_MaybeObject::ctor(&raw mut var_handler, &raw mut (*this).base.base_CodeAssembler);
        let _var_handler = rt::guard(&raw mut var_handler);
        let mut if_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(&raw mut if_handler);
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let mut generic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut generic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _generic = rt::guard(&raw mut generic);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_JSAny(receiver),
            )),
            &raw mut generic,
            goto_hint::kNone,
        );
        let receiver_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                &raw mut (*this).base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSReceiverMap(
                this as *mut CodeStubAssembler,
                receiver_map,
            )),
            &raw mut generic,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(name),
            )),
            &raw mut generic,
            goto_hint::kNone,
        );
        let key = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            name,
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUniqueNameNoIndex(this as *mut CodeStubAssembler, key)),
            &raw mut generic,
            goto_hint::kNone,
        );
        // The stub cache is keyed by (JSReceiver map, unique non-index name).
        let unique_name = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_Name_Name(
            &mut CodeAssembler::Cast_HeapObject(&raw mut (*this).base.base_CodeAssembler, key, rt::EMPTY.as_ptr()),
        );
        Self::TryProbeStubCache(
            this,
            Isolate::has_stub_cache(CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler)),
            receiver,
            receiver_map,
            unique_name,
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_handler);
        {
            let p = AccessorAssembler_LoadICParameters::new_TNode_Context(
                context,
                receiver,
                TNode_Object::new_Name(unique_name),
                slot,
                vector,
                receiver,
                receiver_map,
                optional_TNode_Smi::new_nullopt_t(nullopt),
                optional_TNode_Object::new_nullopt_t(nullopt),
            );
            rt::large!(lazy_p, AccessorAssembler_LazyLoadICParameters);
            AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, &raw const p);
            let _lazy_p = rt::guard(lazy_p);
            Self::HandleLoadICHandlerCase(
                this,
                lazy_p,
                TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                &raw mut miss,
                &raw mut direct_exit,
                accessor_assembler_ic_mode::kNonGlobalIC,
                on_non_existent::kReturnUndefined,
                Self::kOnlyProperties,
                accessor_assembler_load_access_mode::kHas,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
        // Without a feedback vector the miss handler won't fill the cache, so
        // don't pay for the runtime call.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4aee3.p() }),
            )),
            &raw mut generic,
            goto_hint::kNone,
        );
        CodeAssembler::TailCallRuntime_TNode_JSAny_e179(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kKeyedHasIC_Miss,
            TNode_Object::new_Context(context),
            receiver,
            unique_name,
            slot,
            vector,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut generic);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeStubAssembler::HasProperty(
                this as *mut CodeStubAssembler,
                context,
                receiver,
                name,
                CodeStubAssembler::kHasProperty,
            )),
        );
    }

    pub unsafe fn GenerateKeyedHasIC_PolymorphicName(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b66df.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7d9a9.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0d6e1.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b0f5a.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            LoadWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_78a5b.p() }),
        );
        let p = Self::MakeLoadICParameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional_TNode_JSAny::new(nullopt),
            optional_TNode_Smi::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        Self::KeyedLoadICPolymorphicName(this, &raw const p, accessor_assembler_load_access_mode::kHas);
    }

    pub unsafe fn BranchIfPrototypesHaveNoElements(
        this: *mut Self,
        receiver_map: TNode_Map,
        definitely_no_elements: *mut CodeAssemblerLabel,
        possibly_elements: *mut CodeAssemblerLabel,
    ) {
        let mut var_map = rt::room!(TypedCodeAssemblerVariable_Map);
        TypedCodeAssemblerVariable_Map::ctor_TNode_Map(
            &raw mut var_map,
            receiver_map,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_map = rt::guard(&raw mut var_map);
        let mut loop_body = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut loop_body,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_map as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop_body = rt::guard(&raw mut loop_body);
        let empty_fixed_array = TNode_FixedArray::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
            this as *mut CodeStubAssembler,
        ));
        let empty_slow_element_dictionary = TNode_NumberDictionary::new_ReadOnly_NumberDictionary(
            CodeStubAssembler::EmptySlowElementDictionaryConstant(this as *mut CodeStubAssembler),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_body);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loop_body);
        {
            let map = TypedCodeAssemblerVariable_Map::value(&raw const var_map);
            let prototype = TNode_HeapObject::new_JSPrototype(CodeStubAssembler::LoadMapPrototype(
                this as *mut CodeStubAssembler,
                map,
            ));
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNull(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_HeapObject(prototype),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_259b3.p() }),
                )),
                definitely_no_elements,
                goto_hint::kNone,
            );
            let prototype_map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, prototype);
            let prototype_instance_type =
                CodeStubAssembler::LoadMapInstanceType(this as *mut CodeStubAssembler, prototype_map);
            // Pessimistically assume elements if a Proxy, Special API Object,
            // or JSPrimitiveWrapper wrapper is found on the prototype chain. After this
            // instance type check, it's not necessary to check for interceptors or
            // access checks.
            let mut if_custom = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_custom,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_custom = rt::guard(&raw mut if_custom);
            let mut if_notcustom = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_notcustom,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_notcustom = rt::guard(&raw mut if_notcustom);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCustomElementsReceiverInstanceType(
                    this as *mut CodeStubAssembler,
                    TNode_Int32T::new_Uint16T(prototype_instance_type),
                )),
                &raw mut if_custom,
                &raw mut if_notcustom,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_custom);
            // For string JSPrimitiveWrapper wrappers we still support the checks as
            // long as they wrap the empty string.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::InstanceTypeEqual(
                    this as *mut CodeStubAssembler,
                    TNode_Int32T::new_Uint16T(prototype_instance_type),
                    JS_PRIMITIVE_WRAPPER_TYPE as i32,
                )),
                possibly_elements,
                goto_hint::kNone,
            );
            let prototype_value = CodeStubAssembler::LoadJSPrimitiveWrapperValue(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSPrimitiveWrapper_JSPrimitiveWrapper(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        prototype,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEmptyString(
                    this as *mut CodeStubAssembler,
                    prototype_value,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0d55f.p() }),
                )),
                &raw mut if_notcustom,
                possibly_elements,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_notcustom);
            let prototype_elements = CodeStubAssembler::LoadElements(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSObject_JSObject(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        prototype,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            TypedCodeAssemblerVariable_Map::op_assign(&raw mut var_map, prototype_map);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_FixedArrayBase(prototype_elements),
                    TNode_0ae0::new_FixedArray(empty_fixed_array),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1a4e7.p() }),
                )),
                &raw mut loop_body,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_FixedArrayBase(prototype_elements),
                    TNode_0ae0::new_NumberDictionary(empty_slow_element_dictionary),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e36eb.p() }),
                )),
                &raw mut loop_body,
                possibly_elements,
                branch_hint::kNone,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for AccessorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccessorAssembler) { AccessorAssembler::dtor(this) }
}

impl AccessorAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }
}

pub type AccessorAssembler_FieldLocation = i32;
pub mod accessor_assembler_field_location {
    pub const kInObject: i32 = 0;
    pub const kOutOfObject: i32 = 1;
    pub const kNotSpecified: i32 = 2;
}

pub type AccessorAssembler_FieldKind = i32;
pub mod accessor_assembler_field_kind {
    pub const kDouble: i32 = 0;
    pub const kNonDouble: i32 = 1;
}

impl AccessorAssembler {
    pub const kNotSpecifiedFieldIndex: i32 = -1;

    #[inline]
    pub unsafe fn StubCachePrimaryOffsetForTesting(this: *mut Self, name: TNode_Name, map: TNode_Map) -> TNode_IntPtrT {
        Self::StubCachePrimaryOffset(this, name, map)
    }

    #[inline]
    pub unsafe fn StubCacheSecondaryOffsetForTesting(
        this: *mut Self,
        name: TNode_Name,
        map: TNode_Map,
    ) -> TNode_IntPtrT {
        Self::StubCacheSecondaryOffset(this, name, map)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_LoadICParameters {
    pub context_: TNode_Context,
    pub receiver_: TNode_JSAny,
    pub name_: TNode_Object,
    pub slot_: TNode_TaggedIndex,
    pub vector_: TNode_HeapObject,
    pub lookup_start_object_: TNode_JSAny,
    pub lookup_start_object_map_: TNode_Map,
    pub enum_index_: optional_TNode_Smi,
    pub cache_type_: optional_TNode_Object,
}

impl AccessorAssembler_LoadICParameters {
    // Use MakeLoadICParameters() helper to construct this object.
    #[inline]
    pub unsafe fn new_TNode_Context(
        context: TNode_Context,
        receiver: TNode_JSAny,
        name: TNode_Object,
        slot: TNode_TaggedIndex,
        vector: TNode_HeapObject,
        lookup_start_object: TNode_JSAny,
        lookup_start_object_map: TNode_Map,
        enum_index: optional_TNode_Smi,
        cache_type: optional_TNode_Object,
    ) -> Self {
        Self {
            context_: context,
            receiver_: receiver,
            name_: name,
            slot_: slot,
            vector_: vector,
            lookup_start_object_: lookup_start_object,
            lookup_start_object_map_: lookup_start_object_map,
            enum_index_: enum_index,
            cache_type_: cache_type,
        }
    }

    #[inline]
    pub unsafe fn new(p: *const Self, unique_name: TNode_Object) -> Self {
        Self {
            context_: (*p).context_,
            receiver_: (*p).receiver_,
            name_: unique_name,
            slot_: (*p).slot_,
            vector_: (*p).vector_,
            lookup_start_object_: (*p).lookup_start_object_,
            lookup_start_object_map_: (*p).lookup_start_object_map_,
            enum_index_: optional_TNode_Smi::new(),
            cache_type_: optional_TNode_Object::new(),
        }
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> TNode_Context { (*this).context_ }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> TNode_JSAny { (*this).receiver_ }

    #[inline]
    pub unsafe fn name(this: *const Self) -> TNode_Object { (*this).name_ }

    #[inline]
    pub unsafe fn slot(this: *const Self) -> TNode_TaggedIndex { (*this).slot_ }

    #[inline]
    pub unsafe fn vector(this: *const Self) -> TNode_HeapObject { (*this).vector_ }

    #[inline]
    pub unsafe fn lookup_start_object(this: *const Self) -> TNode_JSAny { (*this).lookup_start_object_ }

    #[inline]
    pub unsafe fn lookup_start_object_map(this: *const Self) -> TNode_Map { (*this).lookup_start_object_map_ }

    #[inline]
    pub unsafe fn enum_index(this: *const Self) -> TNode_Smi {
        *optional_TNode_Smi::op_deref_const(&raw const (*this).enum_index_)
    }

    #[inline]
    pub unsafe fn cache_type(this: *const Self) -> TNode_Object {
        *optional_TNode_Object::op_deref_const(&raw const (*this).cache_type_)
    }

    // Usable in cases where the receiver and the lookup start object are
    // expected to be the same, i.e., when "receiver != lookup_start_object"
    // case is not supported or not expected by the surrounding code.
    #[inline]
    pub unsafe fn receiver_and_lookup_start_object(this: *const Self) -> TNode_JSAny { (*this).receiver_ }

    #[inline]
    pub unsafe fn receiver_and_lookup_start_object_map(this: *const Self) -> TNode_Map {
        (*this).lookup_start_object_map_
    }

    // This is useful for figuring out whether we know anything about receiver
    // type. If |receiver| and |lookup_start_object| are different TNodes
    // then this ICParameters object belongs to LoadSuperIC.
    #[inline]
    pub unsafe fn IsLoadSuperIC(this: *const Self) -> bool {
        (*this).lookup_start_object_.to_Node_ptr() != (*this).receiver_.to_Node_ptr()
    }

    #[inline]
    pub unsafe fn IsEnumeratedKeyedLoad(this: *const Self) -> bool { !op_eq_TNode_Smi((*this).enum_index_, nullopt) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_LazyLoadICParameters {
    pub context_: __Cr_function_fn_baa93,
    pub receiver_: TNode_JSAny,
    pub name_: __Cr_function_fn_64ad2,
    pub slot_: __Cr_function_fn_049ba,
    pub vector_: TNode_HeapObject,
    pub lookup_start_object_: optional_TNode_JSAny,
    pub lookup_start_object_map_: optional_TNode_Map,
}

impl rt::Destroy for AccessorAssembler_LazyLoadICParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccessorAssembler_LazyLoadICParameters) {
        AccessorAssembler_LazyLoadICParameters::dtor(this)
    }
}

impl AccessorAssembler_LazyLoadICParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_049ba::dtor(&raw mut (*this).slot_);
        __Cr_function_fn_64ad2::dtor(&raw mut (*this).name_);
        __Cr_function_fn_baa93::dtor(&raw mut (*this).context_);
    }

    // Use LazyMakeLoadICParameters() helper to construct this object.
    #[inline]
    pub unsafe fn ctor_function_fn(
        this: *mut Self,
        context: *mut __Cr_function_fn_baa93,
        receiver: TNode_JSAny,
        name: *mut __Cr_function_fn_64ad2,
        slot: *mut __Cr_function_fn_049ba,
        vector: TNode_HeapObject,
        lookup_start_object: optional_TNode_JSAny,
        lookup_start_object_map: optional_TNode_Map,
    ) {
        (*this).context_ = __Cr_function_fn_baa93::new_function_fn_ref(context);
        (*this).receiver_ = receiver;
        (*this).name_ = __Cr_function_fn_64ad2::__Cr_new_function_fn_ref_bb5b5(name);
        (*this).slot_ = __Cr_function_fn_049ba::new_function_fn_ref(slot);
        (*this).vector_ = vector;
        (*this).lookup_start_object_ = lookup_start_object;
        (*this).lookup_start_object_map_ = lookup_start_object_map;
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p: *const AccessorAssembler_LoadICParameters) {
        (*this).context_ = __Cr_function_fn_baa93::new();
        (*this).receiver_ = AccessorAssembler_LoadICParameters::receiver(p);
        (*this).name_ = __Cr_function_fn_64ad2::new();
        (*this).slot_ = __Cr_function_fn_049ba::new();
        (*this).vector_ = AccessorAssembler_LoadICParameters::vector(p);
        (*this).lookup_start_object_ =
            optional_TNode_JSAny::new_TNode_JSAny_0(AccessorAssembler_LoadICParameters::lookup_start_object(p));
        (*this).lookup_start_object_map_ =
            optional_TNode_Map::new_TNode_Map_0(AccessorAssembler_LoadICParameters::lookup_start_object_map(p));
        __Cr_function_fn_049ba::op_assign_Lambda_void(
            &raw mut (*this).slot_,
            &mut AccessorAssembler_LazyLoadICParameters_ctor_Lambda_203 { p },
        );
        __Cr_function_fn_baa93::op_assign_Lambda_void(
            &raw mut (*this).context_,
            &mut AccessorAssembler_LazyLoadICParameters_ctor_Lambda_204 { p },
        );
        __Cr_function_fn_64ad2::op_assign_Lambda_void(
            &raw mut (*this).name_,
            &mut AccessorAssembler_LazyLoadICParameters_ctor_Lambda_205 { p },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_LazyLoadICParameters_ctor_Lambda_203 {
    pub p: *const AccessorAssembler_LoadICParameters,
}

impl AccessorAssembler_LazyLoadICParameters_ctor_Lambda_203 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_TaggedIndex { AccessorAssembler_LoadICParameters::slot((*this).p) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_LazyLoadICParameters_ctor_Lambda_204 {
    pub p: *const AccessorAssembler_LoadICParameters,
}

impl AccessorAssembler_LazyLoadICParameters_ctor_Lambda_204 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { AccessorAssembler_LoadICParameters::context((*this).p) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_LazyLoadICParameters_ctor_Lambda_205 {
    pub p: *const AccessorAssembler_LoadICParameters,
}

impl AccessorAssembler_LazyLoadICParameters_ctor_Lambda_205 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Object { AccessorAssembler_LoadICParameters::name((*this).p) }
}

impl AccessorAssembler_LazyLoadICParameters {
    #[inline]
    pub unsafe fn context(this: *const Self) -> TNode_Context {
        __Cr_function_fn_baa93::call(&raw const (*this).context_)
    }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> TNode_JSAny { (*this).receiver_ }

    #[inline]
    pub unsafe fn name(this: *const Self) -> TNode_Object { __Cr_function_fn_64ad2::call(&raw const (*this).name_) }

    #[inline]
    pub unsafe fn slot(this: *const Self) -> TNode_TaggedIndex {
        __Cr_function_fn_049ba::call(&raw const (*this).slot_)
    }

    #[inline]
    pub unsafe fn vector(this: *const Self) -> TNode_HeapObject { (*this).vector_ }

    #[inline]
    pub unsafe fn lookup_start_object(this: *const Self) -> TNode_JSAny {
        *optional_TNode_JSAny::value_const(&raw const (*this).lookup_start_object_)
    }

    // Usable in cases where the receiver and the lookup start object are
    // expected to be the same, i.e., when "receiver != lookup_start_object"
    // case is not supported or not expected by the surrounding code.
    #[inline]
    pub unsafe fn receiver_and_lookup_start_object(this: *const Self) -> TNode_JSAny { (*this).receiver_ }

    #[inline]
    pub unsafe fn receiver_and_lookup_start_object_map(this: *const Self) -> TNode_Map {
        *optional_TNode_Map::value(&raw const (*this).lookup_start_object_map_)
    }

    // This is useful for figuring out whether we know anything about receiver
    // type. If |receiver| and |lookup_start_object| are different TNodes
    // then this ICParameters object belongs to LoadSuperIC.
    #[inline]
    pub unsafe fn IsLoadSuperIC(this: *const Self) -> bool {
        op_ne_TNode_JSAny_TNode_JSAny_0(&raw const (*this).lookup_start_object_, &raw const (*this).receiver_)
    }
}

impl AccessorAssembler {
    // Sanitizes receiver/lookup_start_object and creates the parameters object.
    #[inline]
    pub unsafe fn MakeLoadICParameters(
        this: *mut Self,
        context: TNode_Context,
        mut receiver: TNode_JSAny,
        name: TNode_Object,
        slot: TNode_TaggedIndex,
        vector: TNode_HeapObject,
        mut maybe_lookup_start_object: optional_TNode_JSAny,
        enum_index: optional_TNode_Smi,
        cache_type: optional_TNode_Object,
    ) -> AccessorAssembler_LoadICParameters {
        let mut lookup_start_object = TNode_JSAny::new();
        let mut lookup_start_object_map = TNode_Map::new();
        if maybe_lookup_start_object.to_bool() {
            let mut t_2: tuple_TNode_JSAny_TNode_Map = CodeStubAssembler::SanitizeReceiverAndLoadReceiverMap(
                this as *mut CodeStubAssembler,
                TNode_Object::new_JSAny(*optional_TNode_JSAny::value(&raw mut maybe_lookup_start_object)),
            );
            tuple_TNode_JSAny_ref_TNode_Map_ref::op_assign_TNode_JSAny_TNode_Map_0(
                &mut tie_TNode_JSAny_TNode_Map(&raw mut lookup_start_object, &raw mut lookup_start_object_map),
                &raw mut t_2,
            );
        } else {
            // "Lookup start object is receiver" case.
            let mut t_4: tuple_TNode_JSAny_TNode_Map = CodeStubAssembler::SanitizeReceiverAndLoadReceiverMap(
                this as *mut CodeStubAssembler,
                TNode_Object::new_JSAny(receiver),
            );
            tuple_TNode_JSAny_ref_TNode_Map_ref::op_assign_TNode_JSAny_TNode_Map_0(
                &mut tie_TNode_JSAny_TNode_Map(&raw mut lookup_start_object, &raw mut lookup_start_object_map),
                &raw mut t_4,
            );
            receiver = lookup_start_object;
        }
        AccessorAssembler_LoadICParameters::new_TNode_Context(
            context,
            receiver,
            name,
            slot,
            vector,
            lookup_start_object,
            lookup_start_object_map,
            enum_index,
            cache_type,
        )
    }

    // Sanitizes receiver/lookup_start_object and creates the parameters object.
    #[inline]
    pub unsafe fn MakeLazyLoadICParameters(
        ret: *mut AccessorAssembler_LazyLoadICParameters,
        this: *mut Self,
        context: *mut __Cr_function_fn_baa93,
        mut receiver: TNode_JSAny,
        name: *mut __Cr_function_fn_64ad2,
        slot: *mut __Cr_function_fn_049ba,
        vector: TNode_HeapObject,
        mut maybe_lookup_start_object: optional_TNode_JSAny,
    ) {
        let mut lookup_start_object = TNode_JSAny::new();
        let mut lookup_start_object_map = TNode_Map::new();
        if maybe_lookup_start_object.to_bool() {
            let mut t_2: tuple_TNode_JSAny_TNode_Map = CodeStubAssembler::SanitizeReceiverAndLoadReceiverMap(
                this as *mut CodeStubAssembler,
                TNode_Object::new_JSAny(*optional_TNode_JSAny::value(&raw mut maybe_lookup_start_object)),
            );
            tuple_TNode_JSAny_ref_TNode_Map_ref::op_assign_TNode_JSAny_TNode_Map_0(
                &mut tie_TNode_JSAny_TNode_Map(&raw mut lookup_start_object, &raw mut lookup_start_object_map),
                &raw mut t_2,
            );
        } else {
            // "Lookup start object is receiver" case.
            let mut t_4: tuple_TNode_JSAny_TNode_Map = CodeStubAssembler::SanitizeReceiverAndLoadReceiverMap(
                this as *mut CodeStubAssembler,
                TNode_Object::new_JSAny(receiver),
            );
            tuple_TNode_JSAny_ref_TNode_Map_ref::op_assign_TNode_JSAny_TNode_Map_0(
                &mut tie_TNode_JSAny_TNode_Map(&raw mut lookup_start_object, &raw mut lookup_start_object_map),
                &raw mut t_4,
            );
            receiver = lookup_start_object;
        }
        AccessorAssembler_LazyLoadICParameters::ctor_function_fn(
            ret,
            &mut rt::scoped(__Cr_function_fn_baa93::new_function_fn_ref(context)).0,
            receiver,
            &mut rt::scoped(__Cr_function_fn_64ad2::__Cr_new_function_fn_ref_bb5b5(name)).0,
            &mut rt::scoped(__Cr_function_fn_049ba::new_function_fn_ref(slot)).0,
            vector,
            optional_TNode_JSAny::new_TNode_JSAny_ref_0(lookup_start_object),
            optional_TNode_Map::new_TNode_Map_ref_0(lookup_start_object_map),
        );
    }
}

pub type AccessorAssembler_StoreICMode = i32;
pub mod accessor_assembler_store_ic_mode {
    pub const kDefault: i32 = 0;
    pub const kDefineNamedOwn: i32 = 1;
    pub const kDefineNamedOwnInLiteral: i32 = 2;
    pub const kDefineKeyedOwn: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_StoreICParameters {
    pub context_: TNode_Context,
    pub receiver_: TNode_JSAny,
    pub receiver_map_: TNode_Map,
    pub name_: TNode_Object,
    pub value_: TNode_Object,
    pub flags_: optional_TNode_Smi,
    pub slot_: TNode_TaggedIndex,
    pub vector_: TNode_HeapObject,
    pub mode_: AccessorAssembler_StoreICMode,
}

impl AccessorAssembler_StoreICParameters {
    #[inline]
    pub unsafe fn new(
        context: TNode_Context,
        receiver: TNode_JSAny,
        receiver_map: TNode_Map,
        name: TNode_Object,
        value: TNode_Object,
        flags: optional_TNode_Smi,
        slot: TNode_TaggedIndex,
        vector: TNode_HeapObject,
        mode: AccessorAssembler_StoreICMode,
    ) -> Self {
        Self {
            context_: context,
            receiver_: receiver,
            receiver_map_: receiver_map,
            name_: name,
            value_: value,
            flags_: flags,
            slot_: slot,
            vector_: vector,
            mode_: mode,
        }
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> TNode_Context { (*this).context_ }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> TNode_JSAny { (*this).receiver_ }

    #[inline]
    pub unsafe fn receiver_map(this: *const Self) -> TNode_Map { (*this).receiver_map_ }

    #[inline]
    pub unsafe fn name(this: *const Self) -> TNode_Object { (*this).name_ }

    #[inline]
    pub unsafe fn value(this: *const Self) -> TNode_Object { (*this).value_ }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> TNode_Smi { *optional_TNode_Smi::value(&raw const (*this).flags_) }

    #[inline]
    pub unsafe fn slot(this: *const Self) -> TNode_TaggedIndex { (*this).slot_ }

    #[inline]
    pub unsafe fn vector(this: *const Self) -> TNode_HeapObject { (*this).vector_ }

    // These two are for the CSA code shared between LoadIC and StoreIC.
    #[inline]
    pub unsafe fn lookup_start_object(this: *const Self) -> TNode_Object {
        TNode_Object::new_JSAny(Self::receiver(this))
    }

    #[inline]
    pub unsafe fn mode(this: *const Self) -> AccessorAssembler_StoreICMode { (*this).mode_ }

    #[inline]
    pub unsafe fn IsDefineNamedOwn(this: *const Self) -> bool {
        (*this).mode_ == accessor_assembler_store_ic_mode::kDefineNamedOwn
    }

    #[inline]
    pub unsafe fn IsDefineNamedOwnInLiteral(this: *const Self) -> bool {
        (*this).mode_ == accessor_assembler_store_ic_mode::kDefineNamedOwnInLiteral
    }

    #[inline]
    pub unsafe fn IsAnyDefineNamedOwn(this: *const Self) -> bool {
        Self::IsDefineNamedOwn(this) || Self::IsDefineNamedOwnInLiteral(this)
    }

    #[inline]
    pub unsafe fn IsDefineKeyedOwn(this: *const Self) -> bool {
        (*this).mode_ == accessor_assembler_store_ic_mode::kDefineKeyedOwn
    }

    #[inline]
    pub unsafe fn IsAnyDefineOwn(this: *const Self) -> bool {
        Self::IsDefineNamedOwn(this) || Self::IsDefineNamedOwnInLiteral(this) || Self::IsDefineKeyedOwn(this)
    }

    #[inline]
    pub unsafe fn stub_cache(this: *const Self, isolate: *mut Isolate) -> *mut StubCache {
        if Self::IsAnyDefineOwn(this) {
            Isolate::define_own_stub_cache(isolate)
        } else {
            Isolate::store_stub_cache(isolate)
        }
    }

    #[inline]
    pub unsafe fn WithName(this: *const Self, name: TNode_Object) -> Self {
        Self::new(
            (*this).context_,
            (*this).receiver_,
            (*this).receiver_map_,
            name,
            (*this).value_,
            (*this).flags_,
            (*this).slot_,
            (*this).vector_,
            (*this).mode_,
        )
    }
}

impl AccessorAssembler {
    // Sanitizes receiver and creates the parameters object.
    #[inline]
    pub unsafe fn MakeStoreICParameters(
        this: *mut Self,
        context: TNode_Context,
        mut maybe_receiver: optional_TNode_JSAny,
        name: TNode_Object,
        value: TNode_Object,
        flags: optional_TNode_Smi,
        slot: TNode_TaggedIndex,
        vector: TNode_HeapObject,
        mode: AccessorAssembler_StoreICMode,
    ) -> AccessorAssembler_StoreICParameters {
        let mut receiver = TNode_JSAny::new();
        let mut receiver_map = TNode_Map::new();
        if maybe_receiver.to_bool() {
            let mut t_2: tuple_TNode_JSAny_TNode_Map = CodeStubAssembler::SanitizeReceiverAndLoadReceiverMap(
                this as *mut CodeStubAssembler,
                TNode_Object::new_JSAny(*optional_TNode_JSAny::value(&raw mut maybe_receiver)),
            );
            tuple_TNode_JSAny_ref_TNode_Map_ref::op_assign_TNode_JSAny_TNode_Map_0(
                &mut tie_TNode_JSAny_TNode_Map(&raw mut receiver, &raw mut receiver_map),
                &raw mut t_2,
            );
        }
        AccessorAssembler_StoreICParameters::new(
            context,
            receiver,
            receiver_map,
            name,
            value,
            flags,
            slot,
            vector,
            mode,
        )
    }

    // This constructor is for the cases when a receiver is known to be not
    // a Smi and thus it does not require receiver sanitation.
    #[inline]
    pub unsafe fn MakeStoreICParameters_TNode_JSAnyNotSmi(
        this: *mut Self,
        context: TNode_Context,
        receiver: TNode_JSAnyNotSmi,
        receiver_map: TNode_Map,
        name: TNode_Object,
        value: TNode_Object,
        flags: optional_TNode_Smi,
        slot: TNode_TaggedIndex,
        vector: TNode_HeapObject,
        mode: AccessorAssembler_StoreICMode,
    ) -> AccessorAssembler_StoreICParameters {
        AccessorAssembler_StoreICParameters::new(
            context,
            TNode_JSAny::new_JSAnyNotSmi(receiver),
            receiver_map,
            name,
            value,
            flags,
            slot,
            vector,
            mode,
        )
    }
}

pub type AccessorAssembler_LoadAccessMode = i32;
pub mod accessor_assembler_load_access_mode {
    pub const kLoad: i32 = 0;
    pub const kHas: i32 = 1;
}

pub type AccessorAssembler_ICMode = i32;
pub mod accessor_assembler_ic_mode {
    pub const kNonGlobalIC: i32 = 0;
    pub const kGlobalIC: i32 = 1;
}

pub type AccessorAssembler_ElementSupport = u32;
impl AccessorAssembler {
    pub const kOnlyProperties: AccessorAssembler_ElementSupport = 0;
    pub const kSupportElements: AccessorAssembler_ElementSupport = 1;
}

pub type AccessorAssembler_StoreTransitionMapFlags = u32;
impl AccessorAssembler {
    pub const kDontCheckPrototypeValidity: AccessorAssembler_StoreTransitionMapFlags = 0;
    pub const kCheckPrototypeValidity: AccessorAssembler_StoreTransitionMapFlags = 1 << 0;
    pub const kValidateTransitionHandler: AccessorAssembler_StoreTransitionMapFlags = 1 << 1;
    pub const kStoreTransitionMapFlagsMask: AccessorAssembler_StoreTransitionMapFlags =
        AccessorAssembler::kCheckPrototypeValidity | AccessorAssembler::kValidateTransitionHandler;
}

pub type AccessorAssembler_UseStubCache = u32;
impl AccessorAssembler {
    pub const kUseStubCache: AccessorAssembler_UseStubCache = 0;
    pub const kDontUseStubCache: AccessorAssembler_UseStubCache = 1;
}

// Abstraction over direct and indirect exit points. Direct exits correspond to
// tailcalls and Return, while indirect exits store the result in a variable
// and then jump to an exit label.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitPoint {
    pub asm_: *mut CodeStubAssembler,
    pub indirect_return_handler_: __Cr_function_fn_b4b16,
}

impl rt::Destroy for ExitPoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExitPoint) { ExitPoint::dtor(this) }
}

impl ExitPoint {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_b4b16::dtor(&raw mut (*this).indirect_return_handler_); }

    #[inline]
    pub unsafe fn new(assembler: *mut CodeStubAssembler) -> Self {
        Self::new_function_fn_ref(
            assembler,
            &mut rt::scoped(__Cr_function_fn_b4b16::new(std::ptr::null_mut::<rt::c_void>())).0,
        )
    }

    #[inline]
    pub unsafe fn new_function_fn_ref(
        assembler: *mut CodeStubAssembler,
        indirect_return_handler: *const __Cr_function_fn_b4b16,
    ) -> Self {
        Self {
            asm_: assembler,
            indirect_return_handler_: __Cr_function_fn_b4b16::new_function_fn_ref(indirect_return_handler),
        }
    }

    #[inline]
    pub unsafe fn new_CodeAssemblerLabel_ptr(
        assembler: *mut CodeStubAssembler,
        out: *mut CodeAssemblerLabel,
        var_result: *mut TypedCodeAssemblerVariable_Object,
    ) -> Self {
        rt::large_temp!(t_1, __Cr_function_fn_b4b16);
        __Cr_function_fn_b4b16::__Cr_ctor_Lambda_void_Lambda_647_a6755(
            t_1.p(),
            ExitPoint_new_Lambda { var_result, assembler, out },
        );
        Self::new_function_fn_ref(assembler, t_1.live())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitPoint_new_Lambda {
    pub var_result: *mut TypedCodeAssemblerVariable_Object,
    pub assembler: *mut CodeStubAssembler,
    pub out: *mut CodeAssemblerLabel,
}

impl ExitPoint_new_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, result: TNode_Object) {
        TypedCodeAssemblerVariable_Object::op_assign((*this).var_result, result);
        CodeAssembler::Goto((*this).assembler as *mut CodeAssembler, (*this).out);
    }
}

impl ExitPoint {
    #[inline]
    pub unsafe fn ReturnCallRuntime_TNode_Name_184c(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode_Context,
        args: TNode_Name,
        args_4: TNode_TaggedIndex,
        args_5: TNode_HeapObject,
        args_6: TNode_Smi,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_Name_28ea(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_d80c(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallRuntime_TNode_Object_05c6(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode_Context,
        args: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_JSAny,
        args_6: TNode_Smi,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_Object_5b99(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_f8e2(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallRuntime_TNode_Object_588c(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode_Context,
        args: TNode_Object,
        args_4: TNode_TaggedIndex,
        args_5: TNode_HeapObject,
        args_6: TNode_JSAny,
        args_7: TNode_Object,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_Object_c8c4(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
                args_6,
                args_7,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_e569(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallRuntime_TNode_Object_d7ac(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode_Context,
        args: TNode_Object,
        args_4: TNode_TaggedIndex,
        args_5: TNode_HeapObject,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_Object_272c(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_309d(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallRuntime_TNode_Object_f67d(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode_Context,
        args: TNode_Object,
        args_4: TNode_JSAny,
        args_5: TNode_Object,
        args_6: TNode_InterceptorInfo,
        args_7: TNode_TaggedIndex,
        args_8: TNode_HeapObject,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_Object_ca67(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_7893(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallRuntime_TNode_Object(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode_Context,
        args: TNode_Object,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_Object(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode_Object::new_Context(context),
                args,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_TNode_Object(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode_Object::new_Context(context),
                    args,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallRuntime_TNode_Smi_ab80(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode_Context,
        args: TNode_Smi,
        args_4: TNode_Name,
        args_5: TNode_HeapObject,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_Smi_e057(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_TNode_Smi_cc21(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallRuntime_TNode_JSAny_c66d(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode_Context,
        args: TNode_JSAny,
        args_4: TNode_Name,
        args_5: TNode_Object,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_JSAny_f3f3(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_7b0b(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallRuntime_TNode_JSAny_d3db(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode_Context,
        args: TNode_JSAny,
        args_4: TNode_Object,
        args_5: TNode_TaggedIndex,
        args_6: TNode_FeedbackVector,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_JSAny_868b(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_ff36(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallRuntime_TNode_JSAny_9259(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode_Context,
        args: TNode_JSAny,
        args_4: TNode_Object,
        args_5: TNode_TaggedIndex,
        args_6: TNode_HeapObject,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_JSAny_3bf6(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_ad68(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallRuntime_TNode_JSAny_437b(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode_Context,
        args: TNode_JSAny,
        args_4: TNode_Object,
        args_5: TNode_JSAny,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_JSAny_279e(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_5252(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallRuntime_TNode_JSAny_TNode_Object(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode_Context,
        args: TNode_JSAny,
        args_4: TNode_Object,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_JSAny_TNode_Object(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode_Object::new_Context(context),
                args,
                args_4,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_TNode_JSAny_TNode_Object(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallRuntime_TNode_JSAny_8d39(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode_Context,
        args: TNode_JSAny,
        args_4: TNode_JSAny,
        args_5: TNode_Object,
        args_6: TNode_TaggedIndex,
        args_7: TNode_HeapObject,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_JSAny_edd2(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
                args_6,
                args_7,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_bf34(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallBuiltin_TNode_Name_TNode_Smi(
        this: *mut Self,
        builtin: Builtin,
        context: TNode_Context,
        args: TNode_Name,
        args_4: TNode_Smi,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallBuiltin_TNode_Name_TNode_Smi(
                (*this).asm_ as *mut CodeAssembler,
                builtin,
                TNode_Object::new_Context(context),
                args,
                args_4,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallBuiltin_Object_TNode_Name_TNode_Smi(
                    (*this).asm_ as *mut CodeAssembler,
                    builtin,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallBuiltin_TNode_Object_243f(
        this: *mut Self,
        builtin: Builtin,
        context: TNode_Context,
        args: TNode_Object,
        args_4: TNode_AccessorInfo,
        args_5: TNode_JSObject,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallBuiltin_TNode_Object_c9b3(
                (*this).asm_ as *mut CodeAssembler,
                builtin,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallBuiltin_Object_815e(
                    (*this).asm_ as *mut CodeAssembler,
                    builtin,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallBuiltin_TNode_Object_5011(
        this: *mut Self,
        builtin: Builtin,
        context: TNode_Context,
        args: TNode_Object,
        args_4: TNode_Name,
        args_5: TNode_JSAny,
        args_6: TNode_Smi,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallBuiltin_TNode_Object_337a(
                (*this).asm_ as *mut CodeAssembler,
                builtin,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallBuiltin_Object_a12d(
                    (*this).asm_ as *mut CodeAssembler,
                    builtin,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallBuiltin_TNode_Object_28b4(
        this: *mut Self,
        builtin: Builtin,
        context: TNode_Context,
        args: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_JSAny,
        args_6: TNode_Smi,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallBuiltin_TNode_Object_aeac(
                (*this).asm_ as *mut CodeAssembler,
                builtin,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallBuiltin_Object_1e71(
                    (*this).asm_ as *mut CodeAssembler,
                    builtin,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallBuiltin_477a(
        this: *mut Self,
        builtin: Builtin,
        context: TNode_Context,
        args: TNode_JSAnyNotSmi,
        args_4: TNode_Name,
        args_5: TNode_JSAny,
        args_6: TNode_Smi,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallBuiltin_10bb(
                (*this).asm_ as *mut CodeAssembler,
                builtin,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallBuiltin_Object_8875(
                    (*this).asm_ as *mut CodeAssembler,
                    builtin,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallBuiltin_TNode_JSAny_aa2e(
        this: *mut Self,
        builtin: Builtin,
        context: TNode_Context,
        args: TNode_JSAny,
        args_4: TNode_Object,
        args_5: TNode_Smi,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallBuiltin_TNode_JSAny_3bea(
                (*this).asm_ as *mut CodeAssembler,
                builtin,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallBuiltin_Object_1633(
                    (*this).asm_ as *mut CodeAssembler,
                    builtin,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallBuiltin_TNode_JSAny_57c6(
        this: *mut Self,
        builtin: Builtin,
        context: TNode_Context,
        args: TNode_JSAny,
        args_4: TNode_Object,
        args_5: TNode_TaggedIndex,
        args_6: TNode_HeapObject,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallBuiltin_TNode_JSAny_fa85(
                (*this).asm_ as *mut CodeAssembler,
                builtin,
                TNode_Object::new_Context(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallBuiltin_Object_0c1f(
                    (*this).asm_ as *mut CodeAssembler,
                    builtin,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallBuiltin_TNode_JSAny_TNode_Object(
        this: *mut Self,
        builtin: Builtin,
        context: TNode_Context,
        args: TNode_JSAny,
        args_4: TNode_Object,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallBuiltin_TNode_JSAny_TNode_Object(
                (*this).asm_ as *mut CodeAssembler,
                builtin,
                TNode_Object::new_Context(context),
                args,
                args_4,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallBuiltin_Object_TNode_JSAny_TNode_Object(
                    (*this).asm_ as *mut CodeAssembler,
                    builtin,
                    TNode_Object::new_Context(context),
                    args,
                    args_4,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallStub_TNode_JSAny_08c3(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Code,
        context: TNode_Context,
        args: TNode_JSAny,
        args_5: TNode_Object,
        args_6: TNode_TaggedIndex,
        args_7: TNode_HeapObject,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallStub_TNode_JSAny_167d(
                (*this).asm_ as *mut CodeAssembler,
                descriptor,
                target,
                TNode_Object::new_Context(context),
                args,
                args_5,
                args_6,
                args_7,
            );
        } else {
            __Cr_function_fn_b4b16::call(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallStub_Object_0bd1(
                    (*this).asm_ as *mut CodeAssembler,
                    descriptor,
                    target,
                    TNode_Object::new_Context(context),
                    args,
                    args_5,
                    args_6,
                    args_7,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn Return(this: *mut Self, result: TNode_Object) {
        if Self::IsDirect(this) {
            CodeAssembler::Return_TNode_Object((*this).asm_ as *mut CodeAssembler, result);
        } else {
            __Cr_function_fn_b4b16::call(&raw const (*this).indirect_return_handler_, result);
        }
    }

    #[inline]
    pub unsafe fn IsDirect(this: *const Self) -> bool {
        !__Cr_function_fn_b4b16::to_bool(&raw const (*this).indirect_return_handler_)
    }
}
