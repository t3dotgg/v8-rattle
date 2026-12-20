// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/accessor-assembler.cc, src/ic/accessor-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::{Internals, SmiValuesAre31Bits, kHeapObjectTag, kSmiShiftSize, kSmiTagMask, kSmiTagSize};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{
    __Cr_function_7c2b3, __Cr_function_fn_3cf56, __Cr_function_fn_963e8, __Cr_function_fn_98549, __Cr_function_fn_b4b16,
};
use crate::lib::__optional::comparison::__Cr_op_eq_T_nullopt_t_129_c3e91;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::__Cr_make_pair_T_T_525_9be21;
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::lib::tuple::tuple_TNode_JSAny_ref_TNode_Map_ref;
use crate::opaque::DestroySourceTag;
use crate::src::ast::ast::ObjectLiteral;
use crate::src::base::bit_field::{
    BitField_Display_5_1, BitField_DisposableStackState_0_1, BitField_ElementsKind_9_8, BitField_Kind_0_4,
    BitField_Kind_17_3, BitField_PropertyCellType_5_3, BitField_bool_0_1, BitField_bool_16_1, BitField_bool_17_1,
    BitField_bool_18_1, BitField_bool_20_1, BitField_bool_21_1, BitField_bool_24_1, BitField_bool_30_1,
    BitField_bool_3_1_u8, BitField_bool_4_1, BitField_bool_5_1, BitField_bool_6_1, BitField_bool_7_1,
    BitField_bool_8_1, BitField_i32_0_10, BitField_i32_10_10, BitField_i32_10_20, BitField_u16_19_11,
    BitField_u32_0_12, BitField_u32_12_18, BitField_u32_19_11, BitField_u32_20_11, BitField_u32_6_10,
    BitField_u32_6_11, BitField_u32_6_25, BitField_u32_6_3, BitField_u32_7_23, DisposeHintBit, base_kShift_0b8df,
    base_kShift_185f4, base_kShift_195f7, base_kShift_1b599, base_kShift_2d3a5, base_kShift_41d33, base_kShift_45334,
    base_kShift_46c08, base_kShift_55e82, base_kShift_aba77, base_kShift_f0bc7,
};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpLTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::copies::lib::__optional::comparison::op_ne_TNode_JSAny_TNode_JSAny_0;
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
use crate::src::builtins::copies::lib::tuple::tie_TNode_JSAny_TNode_Map;
use crate::src::builtins::copies::src::codegen::tnode::{
    PhiMachineRepresentationOf_Float64T, PhiMachineRepresentationOf_HeapObject, PhiMachineRepresentationOf_IntPtrT,
    PhiMachineRepresentationOf_Map, PhiMachineRepresentationOf_MaybeObject, PhiMachineRepresentationOf_Name,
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
    BoolT, Float64T, Int16T, Int32T, Int64T, Int8T, IntPtrT, IntegralT, PhiMachineRepresentationOf,
    PhiMachineRepresentationOf_Object, PhiMachineRepresentationOf_RawPtrT, RawPtrT, TNode, Uint16T, Uint32T, Uint8T,
    UintPtrT, Word32T, Word64T, WordT, internal_MachineRepresentationOf_01265, internal_MachineRepresentationOf_8e5b1,
};
use crate::src::common::globals::{
    ContextMode, ConvertReceiverMode, TypeofMode, branch_hint, context_mode, convert_receiver_mode,
    define_keyed_own_property_flag, goto_hint, kPropertyAdditionOrder, kTaggedSize, kTaggedSizeLog2,
    typed_array_access_mode, typeof_mode,
};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, CodeAssembler_CheckedNode,
    CodeAssembler_MessageWithSourceLocation, TypedCodeAssemblerVariable, check_bounds,
};
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::ic::handler_configuration::{LoadHandler, StoreHandler, load_handler_kind, store_handler_kind};
use crate::src::ic::stub_cache::{StubCache, StubCache_Entry, StubCache_Table};
use crate::src::logging::counters::Counters;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext, ScriptContextTable};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape, NumberDictionary};
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, DICTIONARY_ELEMENTS, FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
    FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS,
    HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, HOLEY_FROZEN_ELEMENTS, HOLEY_NONEXTENSIBLE_ELEMENTS, HOLEY_SEALED_ELEMENTS,
    HOLEY_SMI_ELEMENTS, INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS, LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND,
    LAST_ELEMENTS_KIND, LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
    PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS, PACKED_FROZEN_ELEMENTS, PACKED_NONEXTENSIBLE_ELEMENTS,
    PACKED_SEALED_ELEMENTS, PACKED_SMI_ELEMENTS, RAB_GSAB_BIGINT64_ELEMENTS, RAB_GSAB_BIGUINT64_ELEMENTS,
    RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS, RAB_GSAB_INT16_ELEMENTS,
    RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS, RAB_GSAB_UINT32_ELEMENTS,
    RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS, UINT16_ELEMENTS, UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS,
    UINT8_ELEMENTS,
};
use crate::src::objects::feedback_vector::{FeedbackVector, feedback_slot_kind};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{HashTable, ObjectHashTable};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{PropertyCellHole, TheHole};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::Map;
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::module::{JSModuleNamespace, Module};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, OnNonExistent, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, on_non_existent};
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{
    PropertyDetails, Representation, property_cell_type, property_constness, property_kind, property_location,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{ReadOnly, Weak};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{
    HeapObjectReference, JSAny, JSAnyNotSmi, JSAnyOrSharedFunctionInfo, MaybeObject, Numeric,
    Union_HeapObject_Smi_Weak_HeapObject, Union_Smi_Object_aab6, internal_Union_e13b5,
};
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::utils::utils::FeedbackSlot;
use rt::offset_of;

impl AccessorAssembler {
    /// Loads dataX field from the DataHandler object.
    pub unsafe fn LoadHandlerDataField(
        this: *mut Self,
        handler: TNode<DataHandler>,
        mut data_index: i32,
    ) -> TNode<MaybeObject> {
        // data_index is 1-indexed, so subtract one to make it 0-indexed.
        data_index = data_index.wrapping_sub(1);
        let _cmp = CmpGEImpl_i32_i32(data_index, 0);
        rt::check!(_cmp, V8_Fatal, c"data_index >= 0");
        let _cmp = CmpLTImpl_i32_i32(data_index, 5);
        rt::check!(_cmp, V8_Fatal, c"data_index < 5");
        let offset = DataHandler::OffsetOf(data_index);
        CodeStubAssembler::LoadMaybeWeakObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<DataHandler>(handler),
            offset,
        )
    }

    // IC dispatcher behavior.

    /// Checks monomorphic case. Returns {feedback} entry of the vector.
    pub unsafe fn TryMonomorphicCase(
        this: *mut Self,
        slot: TNode<TaggedIndex>,
        vector: TNode<FeedbackVector>,
        weak_lookup_start_object_map: TNode<HeapObjectReference>,
        if_handler: *mut CodeAssemblerLabel,
        var_handler: *mut TypedCodeAssemblerVariable<MaybeObject>,
        if_miss: *mut CodeAssemblerLabel,
    ) -> TNode<HeapObjectReference> {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"TryMonomorphicCase".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9b9e7.p() }),
            ),
        );
        // TODO(ishell): add helper class that hides offset computations for a series
        // of loads.
        let header_size = FeedbackVector::kRawFeedbackSlotsOffset - kHeapObjectTag;
        // Adding |header_size| with a separate IntPtrAdd rather than passing it
        // into ElementOffsetFromIndex() allows it to be folded into a single
        // [base, index, offset] indirect memory access on x64.
        let offset = CodeStubAssembler::ElementOffsetFromIndex_TaggedIndex(
            this as *mut CodeStubAssembler,
            slot,
            HOLEY_ELEMENTS,
            0,
        );
        let feedback = <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_HeapObjectReference_HeapObjectReference(
            &mut CodeAssembler::Cast_T::<MaybeObject>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Load_Node_ptr_TNode_WordT_946::<MaybeObject>(
                    &raw mut (*this).base.base_CodeAssembler,
                    vector.to_Node_ptr(),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        offset,
                        CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, header_size as isize),
                    )),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        // Try to quickly handle the monomorphic case without knowing for sure
        // if we have a weak reference in feedback.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObjectReference>(feedback),
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObjectReference>(weak_lookup_start_object_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ca0f0.p() }),
            )),
            if_miss,
            goto_hint::kNone,
        );
        let handler = CodeAssembler::UncheckedCast_Node_ptr::<MaybeObject>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Load_MachineType_Node_ptr_Node_ptr(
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
        TypedCodeAssemblerVariable::<MaybeObject>::op_assign(var_handler, handler);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_handler);
        feedback
    }

    pub unsafe fn HandlePolymorphicCase(
        this: *mut Self,
        weak_lookup_start_object_map: TNode<HeapObjectReference>,
        feedback: TNode<WeakFixedArray>,
        if_handler: *mut CodeAssemblerLabel,
        var_handler: *mut TypedCodeAssemblerVariable<MaybeObject>,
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
            TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::LoadWeakFixedArrayLengthAsUint32(
                this as *mut CodeStubAssembler,
                feedback,
            )),
        );
        // This is a hand-crafted loop that iterates backwards and only compares
        // against zero at the end, since we already know that we will have at least a
        // single entry in the {feedback} array anyways.
        rt::local!(var_index, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor_T::<{ PhiMachineRepresentationOf }>(
            var_index,
            CodeAssembler::Int32Sub(
                &raw mut (*this).base.base_CodeAssembler,
                length,
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, kEntrySize),
            ),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_index = rt::guard(var_index);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            loop_,
            &raw mut (*this).base.base_CodeAssembler,
            var_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        rt::local!(loop_next, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(loop_next, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _loop_next = rt::guard(loop_next);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loop_);
        let index = CodeStubAssembler::ChangePositiveInt32ToIntPtr(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Int32T>::value(var_index),
        );
        let maybe_cached_map =
            CodeStubAssembler::LoadWeakFixedArrayElement(this as *mut CodeStubAssembler, feedback, index, 0);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(maybe_cached_map),
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObjectReference>(weak_lookup_start_object_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bd925.p() }),
            )),
            loop_next,
            goto_hint::kNone,
        );
        // Found, now call handler.
        let handler =
            CodeStubAssembler::LoadWeakFixedArrayElement(this as *mut CodeStubAssembler, feedback, index, kTaggedSize);
        TypedCodeAssemblerVariable::<MaybeObject>::op_assign(var_handler, handler);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_handler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loop_next);
        TypedCodeAssemblerVariable::<Int32T>::op_assign(
            var_index,
            CodeAssembler::Int32Sub(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<Int32T>::value(var_index),
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, kEntrySize),
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32GreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var_index)),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            loop_,
            if_miss,
            branch_hint::kNone,
        );
    }

    pub unsafe fn TryHomomorphicCase(
        this: *mut Self,
        lookup_start_object: TNode<Object>,
        lookup_start_object_map: TNode<Map>,
        name: TNode<Name>,
        vector: TNode<Object>,
        slot: TNode<TaggedIndex>,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
    ) {
        // Check if feedback is WeakHomomorphicFixedArray.
        let feedback = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                vector,
                rt::EMPTY.as_ptr(),
            )),
            slot,
            0,
        );
        // We assume the caller (LoadIC_Noninlined) has checked that feedback is a
        // WeakHomomorphicFixedArray.
        let array = <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_WeakHomomorphicFixedArray_WeakHomomorphicFixedArray(&mut CodeAssembler::Cast_T::<MaybeObject>(&raw mut (*this).base.base_CodeAssembler, feedback, rt::EMPTY.as_ptr()));
        let handler =
            <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<MaybeObject>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                        Object,
                    >(
                        &raw mut (*this).base.base_CodeAssembler,
                        vector,
                        rt::EMPTY.as_ptr(),
                    )),
                    slot,
                    kTaggedSize,
                ),
                rt::EMPTY.as_ptr(),
            ));
        rt::local!(execute_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            execute_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _execute_handler = rt::guard(execute_handler);
        // Look up in map cache.
        // TODO(leszeks): Could avoid this lookup by fixing the length at build time.
        let length = CodeStubAssembler::LoadWeakFixedArrayLengthAsUint32(
            this as *mut CodeStubAssembler,
            CodeAssembler::ReinterpretCast::<WeakFixedArray>(
                &raw mut (*this).base.base_CodeAssembler,
                array.to_Node_ptr(),
            ),
        );
        // Hash: (map_ptr >> kTaggedSizeLog2) % length
        // We assume length is power of 2.
        let map_intptr = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Map>(lookup_start_object_map),
        );
        let hash = CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateIntPtrToInt32(
                this as *mut CodeStubAssembler,
                CodeAssembler::WordSar_TNode_IntPtrT_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    map_intptr,
                    TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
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
            TNode::<Word32T>::new_T::<Uint32T>(hash),
            CodeAssembler::Int32Sub_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(length),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    1,
                )),
            ),
        );
        let cache_index_intptr = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                &raw mut (*this).base.base_CodeAssembler,
                cache_index,
            )),
        );
        // Check if the cached map matches, and if it does, go immediately to handler
        // execution.
        let element = CodeStubAssembler::LoadWeakFixedArrayElement(
            this as *mut CodeStubAssembler,
            CodeAssembler::ReinterpretCast::<WeakFixedArray>(
                &raw mut (*this).base.base_CodeAssembler,
                array.to_Node_ptr(),
            ),
            cache_index_intptr,
            0,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(element),
                TNode::<Union_Smi_Object_aab6>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<Map>(lookup_start_object_map),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8da46.p() }),
            )),
            execute_handler,
            goto_hint::kNone,
        );
        let handler_value = CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, handler);
        // Decode handler info needed for execution/checks.
        let descriptor_index =
            CodeStubAssembler::DecodeWord32::<{ base_kShift_55e82 }, { BitField_u32_19_11::base_kMask_987e2 }>(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Int32T>(handler_value),
            );
        // Special handling for special descriptor index values.
        // TODO(leszeks): Make this a single check or a different IC type.
        rt::local!(if_array_len, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_array_len,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_array_len = rt::guard(if_array_len);
        rt::local!(if_string_len, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_string_len,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_string_len = rt::guard(if_string_len);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsEqualInWord32::<
                { BitField_u32_19_11::base_kMask_987e2 },
                19,
                11,
                { BitField_u32_19_11::base_kMax_65802 },
                { base_kShift_55e82 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Int32T>(handler_value),
                LoadHandler::kArrayLengthFieldDescriptorIndex,
            )),
            if_array_len,
            goto_hint::kNone,
        );
        // Fallback checks -- decode the handler, and validate against the incoming
        // map's descriptor array.

        // Only field handlers are supported, this is ensured in ic.cc
        // Check that the descriptor index is in-bounds. This will also miss for
        // dictionary maps.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32LessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(descriptor_index),
                TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::LoadNumberOfOwnDescriptors(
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSpecialReceiverMap(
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Name>(
                    CodeStubAssembler::LoadKeyByDescriptorEntry_TNode_IntPtrT(
                        this as *mut CodeStubAssembler,
                        descriptors,
                        CodeAssembler::Signed(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                                &raw mut (*this).base.base_CodeAssembler,
                                TNode::<Word32T>::new_T::<Uint32T>(descriptor_index),
                            )),
                        ),
                    ),
                ),
                TNode::<Union_Smi_Object_aab6>::new_T::<Name>(name),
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
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(descriptor_index),
                )),
            ),
        );
        // Check that this is indeed a data field.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::AreEqualInWord32_77e7(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(entry),
                property_kind::kData,
                property_location::kField,
            )),
            miss,
            goto_hint::kNone,
        );
        // Check is_double flag.
        let is_double = CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
            { BitField_bool_18_1::base_kMask_2aca7 },
        >(this as *mut CodeStubAssembler, TNode::<Word32T>::new_T::<Int32T>(handler_value));
        let repr_is_double =
            CodeStubAssembler::IsEqualInWord32::<
                { BitField_u32_6_3::base_kMask_9ccf6 },
                6,
                3,
                { BitField_u32_6_3::base_kMax_af863 },
                { base_kShift_1b599 },
            >(
                this as *mut CodeStubAssembler, TNode::<Word32T>::new_T::<Uint32T>(entry), Representation::kDouble
            );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<BoolT>(repr_is_double),
                TNode::<Word32T>::new_T::<BoolT>(is_double),
            )),
            miss,
            goto_hint::kNone,
        );
        // Check is_inbobject flag and field offset. These are carefully structured
        // so that they have the same (shifted) mask in both the handler and
        // property details, so that we can compare them both with a single compare.
        let kLoadHandlerMask = (BitField_bool_17_1::base_kMask_11d7b | BitField_u32_6_11::base_kMask_e7015) as i32;
        let kDetailsMask = (BitField_bool_30_1::base_kMask_4f662 | BitField_u16_19_11::base_kMask_0e0d5) as i32;
        // We only need to shift one of the values, whichever has the higher shift.
        let kLoadHandlerShift: i32 = 0;
        let kDetailsShift: i32 = 13;
        // Make sure that the masks are actually the same after shifting, in both
        // shift directions.
        let inobject_and_offset = TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::DecodeWord32_u32(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::new_T::<Int32T>(handler_value),
            kLoadHandlerShift as u32,
            kLoadHandlerMask as u32,
        ));
        let details_inobject_and_offset = TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::DecodeWord32_u32(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(entry),
            kDetailsShift as u32,
            kDetailsMask as u32,
        ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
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
            CodeAssembler::ReinterpretCast::<WeakFixedArray>(
                &raw mut (*this).base.base_CodeAssembler,
                array.to_Node_ptr(),
            ),
            cache_index_intptr,
            TNode::<MaybeObject>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<Map>(lookup_start_object_map),
            )),
            UPDATE_WRITE_BARRIER,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, execute_handler);
        // 3. Execute.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, execute_handler);
        {
            rt::local!(var_double_value, TypedCodeAssemblerVariable<Float64T>);
            TypedCodeAssemblerVariable::<Float64T>::ctor::<{ PhiMachineRepresentationOf_Float64T }>(
                var_double_value,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_double_value = rt::guard(var_double_value);
            rt::local!(rebox_double, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                rebox_double,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _rebox_double = rt::guard(rebox_double);
            Self::HandleLoadField(
                this,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
                TNode::<Word32T>::new_T::<Int32T>(handler_value),
                var_double_value,
                rebox_double,
                miss,
                exit_point,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, rebox_double);
            ExitPoint::Return(
                exit_point,
                TNode::<Object>::new_T::<HeapNumber>(CodeStubAssembler::AllocateHeapNumberWithValue(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<Float64T>::value(var_double_value),
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_array_len);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSArrayMap(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            goto_hint::kNone,
        );
        ExitPoint::Return(
            exit_point,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                TorqueGeneratedExportedMacrosAssembler::LoadJSArrayLength(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSArray(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        lookup_start_object,
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            ),
        );
    }

    pub unsafe fn TryMegaDOMCase(
        this: *mut Self,
        caller_context: TNode<Context>,
        lookup_start_object: TNode<Object>,
        lookup_start_object_map: TNode<Map>,
        var_handler: *mut TypedCodeAssemblerVariable<MaybeObject>,
        vector: TNode<Object>,
        slot: TNode<TaggedIndex>,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
    ) {
        // Check if the receiver is a JS_API_OBJECT
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSApiObjectMap(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            goto_hint::kNone,
        );
        // Check if receiver requires access check
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_592cf::<
                { BitField_bool_3_1_u8::base_kMask_3f4ff },
            >(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::LoadMapBitField(
                    this as *mut CodeStubAssembler,
                    lookup_start_object_map,
                )),
            )),
            miss,
            goto_hint::kNone,
        );
        // In some cases, we load the
        let handler: TNode<MegaDomHandler> =
            if CodeAssemblerVariable::IsBound(var_handler as *const CodeAssemblerVariable) {
                <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_MegaDomHandler_MegaDomHandler(
                    &mut CodeAssembler::Cast_T::<MaybeObject>(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                        rt::EMPTY.as_ptr(),
                    ),
                )
            } else {
                let maybe_handler = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                        Object,
                    >(
                        &raw mut (*this).base.base_CodeAssembler,
                        vector,
                        rt::EMPTY.as_ptr(),
                    )),
                    slot,
                    kTaggedSize,
                );
                <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_MegaDomHandler_MegaDomHandler(
                    &mut CodeAssembler::Cast_T::<MaybeObject>(
                        &raw mut (*this).base.base_CodeAssembler,
                        maybe_handler,
                        rt::EMPTY.as_ptr(),
                    ),
                )
            };
        // Check if dom protector cell is still valid
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsMegaDOMProtectorCellInvalid(
                this as *mut CodeStubAssembler,
            )),
            miss,
            goto_hint::kNone,
        );
        // Load the getter
        let maybe_getter = TNode::<MaybeObject>::new_T::<Union_HeapObject_Smi_Weak_HeapObject>(
            TorqueGeneratedExportedMacrosAssembler::LoadMegaDomHandlerAccessor(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                handler,
            ),
        );
        let getter =
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FunctionTemplateInfo(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                    this as *mut CodeStubAssembler,
                    maybe_getter,
                    miss,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // Load the accessor context
        let maybe_context = TNode::<MaybeObject>::new_T::<Union_HeapObject_Smi_Weak_HeapObject>(
            TorqueGeneratedExportedMacrosAssembler::LoadMegaDomHandlerContext(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                handler,
            ),
        );
        let context =
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_Context(&mut CodeAssembler::Cast_T::<HeapObject>(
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
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<
                FunctionTemplateInfo,
                Int32T,
                Context,
                Object,
                Object,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::CallFunctionTemplate_Generic,
                TNode::<Object>::new_T::<Context>(context),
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
        lookup_start_object_map: TNode<Map>,
        exit_point: *mut ExitPoint,
    ) {
        if !AccessorAssembler_LoadICParameters::IsEnumeratedKeyedLoad(p) {
            return;
        }
        rt::local!(no_enum_cache, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            no_enum_cache,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _no_enum_cache = rt::guard(no_enum_cache);
        // |p->cache_type()| comes from the outer loop's ForIn state.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(AccessorAssembler_LoadICParameters::cache_type(p)),
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(lookup_start_object_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fe9b8.p() }),
            )),
            no_enum_cache,
            goto_hint::kNone,
        );
        // Use field index in EnumCache.
        let descriptors =
            CodeStubAssembler::LoadMapDescriptors(this as *mut CodeStubAssembler, lookup_start_object_map);
        let enum_cache = CodeStubAssembler::LoadObjectField_EnumCache(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<DescriptorArray>(descriptors),
            offset_of!(DescriptorArray, enum_cache_) as i32,
        );
        let enum_keys = CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<EnumCache>(enum_cache),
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(key),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(AccessorAssembler_LoadICParameters::name(p)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_41bee.p() }),
            )),
            no_enum_cache,
            goto_hint::kNone,
        );
        let enum_indices = CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<EnumCache>(enum_cache),
            offset_of!(EnumCache, indices_) as i32,
        );
        // Check if we have enum indices available.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsEmptyFixedArray(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<FixedArray>(enum_indices),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2a75b.p() }),
            )),
            no_enum_cache,
            goto_hint::kNone,
        );
        let mut field_index = CodeStubAssembler::SmiToInt32(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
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
        rt::local!(result, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            result,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _result = rt::guard(result);
        rt::local!(if_double, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_double, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_double = rt::guard(if_double);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            done,
            &raw mut (*this).base.base_CodeAssembler,
            result as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(done);
        // Check if field is a mutable double field.
        let kIsMutableDoubleFieldMask: u32 = 1;
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord32(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Int32T>(field_index),
                kIsMutableDoubleFieldMask,
            )),
            if_double,
            goto_hint::kNone,
        );
        let zero = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0);
        {
            rt::local!(if_outofobject, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_outofobject,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_outofobject = rt::guard(if_outofobject);
            // Check if field is in-object or out-of-object.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(field_index),
                    TNode::<Word32T>::new_T::<Int32T>(zero),
                )),
                if_outofobject,
                goto_hint::kNone,
            );
            // The field is located in the {object} itself.
            let offset = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Add(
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
            TypedCodeAssemblerVariable::<Object>::op_assign(
                result,
                CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p),
                        rt::EMPTY.as_ptr(),
                    )),
                    offset,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            // The field is located in the properties backing store of {object}.
            // The {index} is equal to the negated out of property index plus 1.
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_outofobject);
            let properties =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_PropertyArray(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadFastProperties(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<
                            JSAny,
                        >(
                            &raw mut (*this).base.base_CodeAssembler,
                            AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p),
                            rt::EMPTY.as_ptr(),
                        )),
                        true,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            let offset = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Add(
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
            TypedCodeAssemblerVariable::<Object>::op_assign(
                result,
                CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<PropertyArray>(properties),
                    offset,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        }
        // The field is a Double field, either unboxed in the object on 64-bit
        // architectures, or a mutable HeapNumber.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_double);
        {
            rt::local!(field, TypedCodeAssemblerVariable<Object>);
            TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
                field,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _field = rt::guard(field);
            rt::local!(loaded_field, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                loaded_field,
                &raw mut (*this).base.base_CodeAssembler,
                field as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loaded_field = rt::guard(loaded_field);
            rt::local!(if_outofobject, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_outofobject,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_outofobject_2 = rt::guard(if_outofobject);
            field_index = CodeAssembler::Word32Sar_TNode_Int32T(
                &raw mut (*this).base.base_CodeAssembler,
                field_index,
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
            );
            // Check if field is in-object or out-of-object.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(field_index),
                    TNode::<Word32T>::new_T::<Int32T>(zero),
                )),
                if_outofobject,
                goto_hint::kNone,
            );
            // The field is located in the {object} itself.
            let offset = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Add(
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
            TypedCodeAssemblerVariable::<Object>::op_assign(
                field,
                CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p),
                        rt::EMPTY.as_ptr(),
                    )),
                    offset,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loaded_field);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_outofobject);
            let properties =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_PropertyArray(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadFastProperties(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<
                            JSAny,
                        >(
                            &raw mut (*this).base.base_CodeAssembler,
                            AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p),
                            rt::EMPTY.as_ptr(),
                        )),
                        true,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            let offset = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Add(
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
            TypedCodeAssemblerVariable::<Object>::op_assign(
                field,
                CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<PropertyArray>(properties),
                    offset,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loaded_field);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loaded_field);
            {
                // We may have transitioned in-place away from double, so check that
                // this is a HeapNumber -- otherwise the load is fine and we don't need
                // to copy anything anyway.
                rt::local!(if_not_double, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_not_double,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_not_double = rt::guard(if_not_double);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode::<MaybeObject>::new_T::<Object>(TypedCodeAssemblerVariable::<Object>::value(field)),
                    )),
                    if_not_double,
                    goto_hint::kNone,
                );
                let double_field = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                    &mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Object>::value(field),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let field_map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, double_field);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                        this as *mut CodeStubAssembler,
                        TNode::<Union_Smi_Object_aab6>::new_T::<Map>(field_map),
                        TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Map>>(
                            CodeStubAssembler::HeapNumberMapConstant(this as *mut CodeStubAssembler),
                        ),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_0c92a.p(),
                        }),
                    )),
                    if_not_double,
                    goto_hint::kNone,
                );
                let value = CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, double_field);
                TypedCodeAssemblerVariable::<Object>::op_assign(
                    result,
                    TNode::<Object>::new_T::<HeapNumber>(CodeStubAssembler::AllocateHeapNumberWithValue(
                        this as *mut CodeStubAssembler,
                        value,
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_not_double);
                TypedCodeAssemblerVariable::<Object>::op_assign(
                    result,
                    TypedCodeAssemblerVariable::<Object>::value(field),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        ExitPoint::Return(exit_point, TypedCodeAssemblerVariable::<Object>::value(result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, no_enum_cache);
    }

    /// LoadIC implementation.
    pub unsafe fn HandleLoadICHandlerCase(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        handler: TNode<MaybeObject>,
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
        rt::local!(var_holder, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
            var_holder,
            TNode::<Object>::new_T::<JSAny>(AccessorAssembler_LazyLoadICParameters::lookup_start_object(p)),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_holder = rt::guard(var_holder);
        rt::local!(var_smi_handler, TypedCodeAssemblerVariable<MaybeObject>);
        TypedCodeAssemblerVariable::<MaybeObject>::ctor_T::<{ PhiMachineRepresentationOf_MaybeObject }>(
            var_smi_handler,
            handler,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_smi_handler = rt::guard(var_smi_handler);
        rt::local!(if_smi_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            if_smi_handler,
            &raw mut (*this).base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_holder as *mut CodeAssemblerVariable, var_smi_handler as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_smi_handler = rt::guard(if_smi_handler);
        rt::local!(try_proto_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            try_proto_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_proto_handler = rt::guard(try_proto_handler);
        rt::local!(call_code_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            call_code_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _call_code_handler = rt::guard(call_code_handler);
        rt::local!(call_getter, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(call_getter, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _call_getter = rt::guard(call_getter);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(this as *mut CodeStubAssembler, handler)),
            if_smi_handler,
            try_proto_handler,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_proto_handler);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsWeakOrCleared(
                this as *mut CodeStubAssembler,
                handler,
            )),
            call_getter,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCode(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                    MaybeObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    handler,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            call_code_handler,
            goto_hint::kNone,
        );
        Self::HandleLoadICProtoHandler(
            this,
            p,
            <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_DataHandler(&mut CodeAssembler::Cast_T::<
                MaybeObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                handler,
                rt::EMPTY.as_ptr(),
            )),
            var_holder,
            var_smi_handler,
            if_smi_handler,
            miss,
            exit_point,
            ic_mode,
            access_mode,
        );
        // |handler| is a Smi, encoding what to do. See SmiHandler methods
        // for the encoding format.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_smi_handler);
        Self::HandleLoadICSmiHandlerCase(
            this,
            p,
            TypedCodeAssemblerVariable::<Object>::value(var_holder),
            <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<MaybeObject>(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<MaybeObject>::value(var_smi_handler),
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_getter);
        if access_mode == accessor_assembler_load_access_mode::kHas {
            ExitPoint::Return(
                exit_point,
                TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                    this as *mut CodeStubAssembler,
                )),
            );
        } else {
            let strong_handler = CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                this as *mut CodeStubAssembler,
                handler,
                miss,
            );
            let getter =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadAccessorPairGetter(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_AccessorPair(
                            &mut CodeAssembler::Cast_T::<HeapObject>(
                                &raw mut (*this).base.base_CodeAssembler,
                                strong_handler,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            // LoadIC case: the receiver is definitely not null or undefined.
            // LoadSuperIC case: the receiver might be anything.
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
                TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::CallFunction(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_LazyLoadICParameters::context(p),
                    getter,
                    mode,
                    AccessorAssembler_LazyLoadICParameters::receiver(p),
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_code_handler);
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

    pub unsafe fn CastToCode(this: *mut Self, code_candidate: TNode<MaybeObject>) -> TNode<Code> {
        let mut code = CodeAssembler::compiler_TrustedCast_T_i8_ptr_i8_ptr_600_d39c9::<MaybeObject>(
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
            TNode::<HeapObject>::new_T::<Code>(code),
            offset_of!(ExposedTrustedObject, self_trusted_pointer_) as i32,
        );
        code
    }

    pub unsafe fn HandleLoadCallbackProperty(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        holder: TNode<JSObject>,
        handler_word: TNode<Word32T>,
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
            TNode::<WordT>::new_T::<UintPtrT>(CodeStubAssembler::DecodeWordFromWord32::<
                { base_kShift_1b599 },
                { BitField_u32_6_10::base_kMask_f88c1 },
            >(this as *mut CodeStubAssembler, handler_word)),
        );
        let accessor_info = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_AccessorInfo_AccessorInfo(
            &mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                Self::LoadDescriptorValue(
                    this,
                    CodeStubAssembler::LoadMap(
                        this as *mut CodeStubAssembler,
                        TNode::<HeapObject>::new_T::<JSObject>(holder),
                    ),
                    descriptor,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        ExitPoint::ReturnCallBuiltin_Builtin_TNode_Context_T_T_T_780::<Object, AccessorInfo, JSObject>(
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
        function_template_info: TNode<FunctionTemplateInfo>,
        handler_word: TNode<Word32T>,
        handler: TNode<DataHandler>,
        handler_kind: TNode<Uint32T>,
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
        let context =
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NativeContext(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::GetHeapObjectAssumeWeak(this as *mut CodeStubAssembler, maybe_context),
                rt::EMPTY.as_ptr(),
            ));
        let argc = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0);
        let caller_context = AccessorAssembler_LazyLoadICParameters::context(p);
        ExitPoint::Return(
            exit_point,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<
                Int32T,
                Context,
                FunctionTemplateInfo,
                JSAny,
                Object,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::CallApiCallbackGeneric,
                TNode::<Object>::new_T::<NativeContext>(context),
                argc,
                caller_context,
                function_template_info,
                AccessorAssembler_LazyLoadICParameters::receiver(p),
            ),
        );
    }

    pub unsafe fn HandleLoadField(
        this: *mut Self,
        mut holder: TNode<JSObject>,
        handler_word: TNode<Word32T>,
        var_double_value: *mut TypedCodeAssemblerVariable<Float64T>,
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
            TNode::<WordT>::new_T::<UintPtrT>(CodeStubAssembler::DecodeWordFromWord32::<
                { base_kShift_1b599 },
                { BitField_u32_6_11::base_kMask_e7015 },
            >(this as *mut CodeStubAssembler, handler_word)),
        );
        let offset = CodeAssembler::IntPtrMul_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            offset_in_words,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kTaggedSize as isize),
        );
        let is_inobject = CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
            { BitField_bool_17_1::base_kMask_11d7b },
        >(this as *mut CodeStubAssembler, handler_word);
        let property_storage: TNode<HeapObject> = {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<HeapObject>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<HeapObject>>);
            __Cr_function_7c2b3::<TNode<HeapObject>>::__Cr_ctor_Lambda_void_Lambda_647_6a637(
                t_1.p(),
                AccessorAssembler_HandleLoadField_Lambda_617 { holder: &raw mut holder },
            );
            CodeStubAssembler::Select::<HeapObject, { PhiMachineRepresentationOf_HeapObject }>(
                this as *mut CodeStubAssembler,
                is_inobject,
                t_1.live(),
                {
                    __Cr_function_7c2b3::<TNode<HeapObject>>::__Cr_ctor_Lambda_void_Lambda_647_80a7a(
                        t_2.p(),
                        AccessorAssembler_HandleLoadField_Lambda_618 { this_: this, holder: &raw mut holder },
                    );
                    t_2.live()
                },
                branch_hint::kNone,
            )
        };
        rt::local!(is_double, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(is_double, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _is_double = rt::guard(is_double);
        let value =
            CodeStubAssembler::LoadObjectField_TNode_IntPtrT(this as *mut CodeStubAssembler, property_storage, offset);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
                { BitField_bool_18_1::base_kMask_2aca7 },
            >(this as *mut CodeStubAssembler, handler_word)),
            is_double,
            goto_hint::kNone,
        );
        ExitPoint::Return(exit_point, value);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_double);
        // This is not an "old" Smi value from before a Smi->Double transition.
        // Rather, it's possible that since the last update of this IC, the Double
        // field transitioned to a Tagged field, and was then assigned a Smi.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(value),
            )),
            miss,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            miss,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<Float64T>::op_assign(
            var_double_value,
            CodeStubAssembler::LoadHeapNumberValue(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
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
    pub holder: *mut TNode<JSObject>,
}

impl AccessorAssembler_HandleLoadField_Lambda_617 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSObject> { *(*this).holder }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_HandleLoadField_Lambda_618 {
    pub this_: *mut AccessorAssembler,
    pub holder: *mut TNode<JSObject>,
}

impl AccessorAssembler_HandleLoadField_Lambda_618 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<HeapObject> {
        CodeStubAssembler::LoadFastProperties(
            (*this).this_ as *mut CodeStubAssembler,
            TNode::<JSReceiver>::new_T::<JSObject>(*(*this).holder),
            true,
        )
    }
}

impl AccessorAssembler {
    pub unsafe fn LoadDescriptorValue(
        this: *mut Self,
        map: TNode<Map>,
        descriptor_entry: TNode<IntPtrT>,
    ) -> TNode<Object> {
        <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_Object(&mut CodeAssembler::Cast_T::<MaybeObject>(
            &raw mut (*this).base.base_CodeAssembler,
            Self::LoadDescriptorValueOrFieldType(this, map, descriptor_entry),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn LoadDescriptorValueOrFieldType(
        this: *mut Self,
        map: TNode<Map>,
        descriptor_entry: TNode<IntPtrT>,
    ) -> TNode<MaybeObject> {
        let descriptors = CodeStubAssembler::LoadMapDescriptors(this as *mut CodeStubAssembler, map);
        CodeStubAssembler::LoadFieldTypeByDescriptorEntry(this as *mut CodeStubAssembler, descriptors, descriptor_entry)
    }

    pub unsafe fn HandleLoadICSmiHandlerCase(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        holder: TNode<Object>,
        smi_handler: TNode<Smi>,
        handler: TNode<MaybeObject>,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        ic_mode: AccessorAssembler_ICMode,
        on_nonexistent: OnNonExistent,
        support_elements: AccessorAssembler_ElementSupport,
        access_mode: AccessorAssembler_LoadAccessMode,
    ) {
        rt::local!(var_double_value, TypedCodeAssemblerVariable<Float64T>);
        TypedCodeAssemblerVariable::<Float64T>::ctor::<{ PhiMachineRepresentationOf_Float64T }>(
            var_double_value,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_double_value = rt::guard(var_double_value);
        rt::local!(rebox_double, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            rebox_double,
            &raw mut (*this).base.base_CodeAssembler,
            var_double_value as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _rebox_double = rt::guard(rebox_double);
        let handler_word = CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, smi_handler);
        let handler_kind = CodeStubAssembler::DecodeWord32::<
            { base_kShift_185f4 },
            { BitField_Kind_0_4::base_kMask_cbb72 },
        >(this as *mut CodeStubAssembler, TNode::<Word32T>::new_T::<Int32T>(handler_word));
        if support_elements == Self::kSupportElements {
            rt::local!(if_element, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_element,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_element = rt::guard(if_element);
            rt::local!(if_transition, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_transition,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_transition = rt::guard(if_transition);
            rt::local!(if_indexed_string, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_indexed_string,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_indexed_string = rt::guard(if_indexed_string);
            rt::local!(if_property, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_property,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_property = rt::guard(if_property);
            rt::local!(if_hole, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_hole,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_hole = rt::guard(if_hole);
            rt::local!(unimplemented_elements_kind, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                unimplemented_elements_kind,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _unimplemented_elements_kind = rt::guard(unimplemented_elements_kind);
            rt::local!(if_oob, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(if_oob, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
            let _if_oob = rt::guard(if_oob);
            rt::local!(try_string_to_array_index, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_string_to_array_index,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_string_to_array_index = rt::guard(try_string_to_array_index);
            rt::local!(emit_element_load, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                emit_element_load,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _emit_element_load = rt::guard(emit_element_load);
            rt::local!(var_intptr_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_intptr_index,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_intptr_index = rt::guard(var_intptr_index);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        load_handler_kind::kElement,
                    )),
                )),
                if_element,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        load_handler_kind::kElementWithTransition,
                    )),
                )),
                if_transition,
                goto_hint::kNone,
            );
            if access_mode == accessor_assembler_load_access_mode::kHas {
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_property);
            } else {
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            load_handler_kind::kIndexedString,
                        )),
                    )),
                    if_indexed_string,
                    if_property,
                    branch_hint::kNone,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_element);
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
                rt::local!(var_instance_type, TypedCodeAssemblerVariable<Int32T>);
                TypedCodeAssemblerVariable::<Int32T>::ctor::<{ PhiMachineRepresentationOf }>(
                    var_instance_type,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_instance_type = rt::guard(var_instance_type);
                let intptr_index = CodeStubAssembler::TryToIntptr(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_LazyLoadICParameters::name(p),
                    try_string_to_array_index,
                    var_instance_type,
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(var_intptr_index, intptr_index);
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, emit_element_load);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_string_to_array_index);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsStringInstanceType(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable::<Int32T>::value(var_instance_type),
                    )),
                    miss,
                    goto_hint::kNone,
                );
                let function = CodeAssembler::ExternalConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    ExternalReference::string_to_array_index_function(),
                );
                let result = CodeAssembler::UncheckedCast_Node_ptr::<Int32T>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_1647::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        function.to_Node_ptr(),
                        __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Int32()),
                        __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<Object>>(
                            MachineType::AnyTagged(),
                            AccessorAssembler_LazyLoadICParameters::name(p),
                        ),
                    ),
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            -1,
                        )),
                        TNode::<Word32T>::new_T::<Int32T>(result),
                    )),
                    miss,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_intptr_index,
                    CodeAssembler::ChangeInt32ToIntPtr(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Int32T>(result),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, emit_element_load);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, emit_element_load);
                let is_jsarray_condition = CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
                    { BitField_bool_7_1::base_kMask_b92b5 },
                >(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(handler_word),
                );
                let elements_kind = CodeStubAssembler::DecodeWord32::<
                    { base_kShift_2d3a5 },
                    { BitField_ElementsKind_9_8::base_kMask_084b7 },
                >(
                    this as *mut CodeStubAssembler, TNode::<Word32T>::new_T::<Int32T>(handler_word)
                );
                Self::EmitElementLoad(
                    this,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            holder,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TNode::<Word32T>::new_T::<Uint32T>(elements_kind),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_intptr_index),
                    is_jsarray_condition,
                    if_hole,
                    rebox_double,
                    var_double_value,
                    unimplemented_elements_kind,
                    if_oob,
                    miss,
                    exit_point,
                    access_mode,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_transition);
            let elements_kind = CodeStubAssembler::DecodeWord32::<
                { base_kShift_2d3a5 },
                { BitField_ElementsKind_9_8::base_kMask_084b7 },
            >(
                this as *mut CodeStubAssembler, TNode::<Word32T>::new_T::<Int32T>(handler_word)
            );
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<JSAny, Smi, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kTransitionElementsKindWithKind,
                TNode::<Object>::new_T::<Context>(AccessorAssembler_LazyLoadICParameters::context(p)),
                AccessorAssembler_LazyLoadICParameters::receiver(p),
                CodeStubAssembler::SmiFromUint32(this as *mut CodeStubAssembler, elements_kind),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_element);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, unimplemented_elements_kind);
            // Smi handlers should only be installed for supported elements kinds.
            // Crash if we get here.
            CodeAssembler::DebugBreak(&raw mut (*this).base.base_CodeAssembler);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, miss);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_oob);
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
                rt::local!(return_undefined, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    return_undefined,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _return_undefined = rt::guard(return_undefined);
                // Check if we're allowed to handle OOB accesses.
                let allow_out_of_bounds = CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
                    { BitField_bool_6_1::base_kMask_f0941 },
                >(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(handler_word),
                );
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(allow_out_of_bounds),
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
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSTypedArray(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                            Object,
                        >(
                            &raw mut (*this).base.base_CodeAssembler,
                            holder,
                            rt::EMPTY.as_ptr(),
                        )),
                    )),
                    return_undefined,
                    goto_hint::kNone,
                );
                if CodeAssembler::Is64(&raw const (*this).base.base_CodeAssembler) {
                    CodeAssembler::GotoIfNot(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThanOrEqual(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(
                                var_intptr_index,
                            )),
                            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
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
                        TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(
                                var_intptr_index,
                            )),
                            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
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
                        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                            Object,
                        >(
                            &raw mut (*this).base.base_CodeAssembler,
                            holder,
                            rt::EMPTY.as_ptr(),
                        )),
                    ),
                    return_undefined,
                    miss,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_undefined);
                ExitPoint::Return(
                    exit_point,
                    if access_mode == accessor_assembler_load_access_mode::kHas {
                        TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                            this as *mut CodeStubAssembler,
                        ))
                    } else {
                        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                            this as *mut CodeStubAssembler,
                        ))
                    },
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_hole);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"read hole and convert to undefined".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_24812.p() }),
                ),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
                    { BitField_bool_8_1::base_kMask_60a10 },
                >(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(handler_word),
                )),
                miss,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNoElementsProtectorCellInvalid(
                    this as *mut CodeStubAssembler,
                )),
                miss,
                goto_hint::kNone,
            );
            ExitPoint::Return(
                exit_point,
                if access_mode == accessor_assembler_load_access_mode::kHas {
                    TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                        this as *mut CodeStubAssembler,
                    ))
                } else {
                    TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                        this as *mut CodeStubAssembler,
                    ))
                },
            );
            if access_mode != accessor_assembler_load_access_mode::kHas {
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_indexed_string);
                {
                    rt::local!(if_oob_string, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        if_oob_string,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kDeferred,
                    );
                    let _if_oob_string = rt::guard(if_oob_string);
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"indexed string".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_e57aa.p(),
                            }),
                        ),
                    );
                    let string_holder = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            holder,
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    let index = CodeStubAssembler::TryToIntptr(
                        this as *mut CodeStubAssembler,
                        AccessorAssembler_LazyLoadICParameters::name(p),
                        miss,
                        std::ptr::null_mut::<TypedCodeAssemblerVariable<Int32T>>(),
                    );
                    let length = CodeAssembler::Unsigned(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(CodeStubAssembler::LoadStringLengthAsWord(
                            this as *mut CodeStubAssembler,
                            string_holder,
                        )),
                    );
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrGreaterThanOrEqual(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode::<WordT>::new_T::<IntPtrT>(index),
                            TNode::<WordT>::new_T::<UintPtrT>(length),
                        )),
                        if_oob_string,
                        goto_hint::kNone,
                    );
                    let code = CodeStubAssembler::StringCharCodeAt(
                        this as *mut CodeStubAssembler,
                        string_holder,
                        CodeAssembler::Unsigned(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode::<WordT>::new_T::<IntPtrT>(index),
                        ),
                    );
                    let result =
                        CodeStubAssembler::StringFromSingleCharCode_TNode_Uint16T(this as *mut CodeStubAssembler, code);
                    CodeAssembler::Return_TNode_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Object>::new_T::<String_>(result),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_oob_string);
                    if CodeAssembler::Is64(&raw const (*this).base.base_CodeAssembler) {
                        // Indices >= 4294967295 are stored as named properties; handle them
                        // in the runtime.
                        CodeAssembler::GotoIfNot(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThanOrEqual(
                                &raw mut (*this).base.base_CodeAssembler,
                                TNode::<WordT>::new_T::<IntPtrT>(index),
                                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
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
                            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                                &raw mut (*this).base.base_CodeAssembler,
                                TNode::<WordT>::new_T::<IntPtrT>(index),
                                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    0,
                                )),
                            )),
                            miss,
                            goto_hint::kNone,
                        );
                    }
                    let allow_out_of_bounds = CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
                        { BitField_bool_6_1::base_kMask_f0941 },
                    >(
                        this as *mut CodeStubAssembler,
                        TNode::<Word32T>::new_T::<Int32T>(handler_word),
                    );
                    CodeAssembler::GotoIfNot(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(allow_out_of_bounds),
                        miss,
                        goto_hint::kNone,
                    );
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNoElementsProtectorCellInvalid(
                            this as *mut CodeStubAssembler,
                        )),
                        miss,
                        goto_hint::kNone,
                    );
                    CodeAssembler::Return_TNode_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                            this as *mut CodeStubAssembler,
                        )),
                    );
                }
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_property);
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
                TNode::<Word32T>::new_T::<Int32T>(handler_word),
                rebox_double,
                var_double_value,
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
        mut holder: TNode<Object>,
        handler_kind: TNode<Uint32T>,
        handler_word: TNode<Word32T>,
        rebox_double: *mut CodeAssemblerLabel,
        var_double_value: *mut TypedCodeAssemblerVariable<Float64T>,
        handler: TNode<MaybeObject>,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        mut ic_mode: AccessorAssembler_ICMode,
        on_nonexistent: OnNonExistent,
        support_elements: AccessorAssembler_ElementSupport,
    ) {
        rt::local!(constant, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(constant, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _constant = rt::guard(constant);
        rt::local!(field, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(field, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _field = rt::guard(field);
        rt::local!(normal, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(normal, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _normal = rt::guard(normal);
        rt::local!(slow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(slow, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _slow = rt::guard(slow);
        rt::local!(interceptor, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(interceptor, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _interceptor = rt::guard(interceptor);
        rt::local!(nonexistent, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            nonexistent,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _nonexistent = rt::guard(nonexistent);
        rt::local!(accessor, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(accessor, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _accessor = rt::guard(accessor);
        rt::local!(global, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(global, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _global = rt::guard(global);
        rt::local!(module_export, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            module_export,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _module_export = rt::guard(module_export);
        rt::local!(proxy, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(proxy, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _proxy = rt::guard(proxy);
        rt::local!(native_data_property, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            native_data_property,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _native_data_property = rt::guard(native_data_property);
        rt::local!(api_getter, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(api_getter, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _api_getter = rt::guard(api_getter);
        rt::local!(generic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(generic, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _generic = rt::guard(generic);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kField,
                )),
            )),
            field,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kConstantFromPrototype,
                )),
            )),
            constant,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kNonExistent,
                )),
            )),
            nonexistent,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kNormal,
                )),
            )),
            normal,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kAccessorFromPrototype,
                )),
            )),
            accessor,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kNativeDataProperty,
                )),
            )),
            native_data_property,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kApiGetter,
                )),
            )),
            api_getter,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kGlobal,
                )),
            )),
            global,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kSlow,
                )),
            )),
            slow,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kProxy,
                )),
            )),
            proxy,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kModuleExport,
                )),
            )),
            module_export,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kInterceptor,
                )),
            )),
            interceptor,
            generic,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, field);
        Self::HandleLoadField(
            this,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSObject(&mut CodeAssembler::Cast_T::<Object>(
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, nonexistent);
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
                TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                    this as *mut CodeStubAssembler,
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, constant);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"constant_load".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9ab4e.p() }),
            ),
        );
        ExitPoint::Return(exit_point, holder);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, normal);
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
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                )),
            );
            rt::local!(var_name_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_name_index,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_name_index = rt::guard(var_name_index);
            rt::local!(found, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(found, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _found = rt::guard(found);
            rt::local!(lookup, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                lookup,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _lookup = rt::guard(lookup);
            let mut encoding =
                BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kNormal);
            encoding = BitField_u32_7_23::update_u32_u32::<
                { BitField_u32_7_23::base_kMask_b6bd9 },
                { BitField_u32_7_23::base_kMax_377b5 },
                { base_kShift_0b8df },
            >(encoding, BitField_u32_7_23::base_kMax_377b5);
            let max_normal_handler = CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, encoding);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    handler_word,
                    TNode::<Word32T>::new_T::<Uint32T>(max_normal_handler),
                )),
                lookup,
                goto_hint::kNone,
            );
            let index = CodeStubAssembler::DecodeWord32::<{ base_kShift_0b8df }, { BitField_u32_7_23::base_kMask_b6bd9 }>(
                this as *mut CodeStubAssembler,
                handler_word,
            );
            let index_ptr = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(index),
                )),
            );
            let element_index = CodeStubAssembler::EntryToIndex::<
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(this as *mut CodeStubAssembler, index_ptr);
            let properties_length = CodeStubAssembler::LoadFixedArrayBaseLength(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FixedArrayBase(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    properties,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrGreaterThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(element_index),
                    TNode::<WordT>::new_T::<IntPtrT>(properties_length),
                )),
                lookup,
                goto_hint::kNone,
            );
            let key = CodeStubAssembler::LoadFixedArrayElement_IntPtrT(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    properties,
                    rt::EMPTY.as_ptr(),
                )),
                element_index,
                0,
                check_bounds::kAlways,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedNotEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<Object>(key),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Object>(AccessorAssembler_LazyLoadICParameters::name(p)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5a1be.p() }),
                )),
                lookup,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(var_name_index, element_index);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, found);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, lookup);
            CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NameDictionary(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    properties,
                    rt::EMPTY.as_ptr(),
                )),
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LazyLoadICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                )),
                found,
                var_name_index,
                miss,
                CodeStubAssembler::kFindExisting,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, found);
            {
                rt::local!(var_details, TypedCodeAssemblerVariable<Uint32T>);
                TypedCodeAssemblerVariable::<Uint32T>::ctor::<{ PhiMachineRepresentationOf }>(
                    var_details,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_details = rt::guard(var_details);
                rt::local!(var_value, TypedCodeAssemblerVariable<Object>);
                TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
                    var_value,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_value = rt::guard(var_value);
                CodeStubAssembler::LoadPropertyFromDictionary_NameDictionary(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NameDictionary(
                        &mut CodeAssembler::Cast_T::<HeapObject>(
                            &raw mut (*this).base.base_CodeAssembler,
                            properties,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                    var_details,
                    var_value,
                );
                let expected_receiver_mode: CodeStubAssembler_ExpectedReceiverMode =
                    if AccessorAssembler_LazyLoadICParameters::IsLoadSuperIC(p) {
                        CodeStubAssembler::kExpectingAnyReceiver
                    } else {
                        CodeStubAssembler::kExpectingJSReceiver
                    };
                let value = CodeStubAssembler::CallGetterIfAccessorAndBailoutOnLazyClosures(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<Object>::value(var_value),
                    __Cr_optional_15d95::<TNode<JSReceiver>>::__Cr_new_T_389_ccc6f::<Object>(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            holder,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TypedCodeAssemblerVariable::<Uint32T>::value(var_details),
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, accessor);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"accessor_load".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ccdc1.p() }),
            ),
        );
        // The "holder" slot (data1) in the from-prototype LoadHandler is instead
        // directly the getter function.
        let getter = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
            &mut CodeAssembler::Cast_T::<Object>(&raw mut (*this).base.base_CodeAssembler, holder, rt::EMPTY.as_ptr()),
        );
        ExitPoint::Return(
            exit_point,
            TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::Call::<HeapObject>(
                this as *mut CodeStubAssembler,
                AccessorAssembler_LazyLoadICParameters::context(p),
                getter,
                AccessorAssembler_LazyLoadICParameters::receiver(p),
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, native_data_property);
        Self::HandleLoadCallbackProperty(
            this,
            p,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                holder,
                rt::EMPTY.as_ptr(),
            )),
            handler_word,
            exit_point,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, api_getter);
        if AccessorAssembler_LazyLoadICParameters::receiver(p).to_Node_ptr()
            != AccessorAssembler_LazyLoadICParameters::lookup_start_object(p).to_Node_ptr()
        {
            // Force super ICs using API getters into the slow path, so that we get
            // the correct receiver checks.
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, slow);
        } else {
            Self::HandleLoadAccessor(
                this,
                p,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_FunctionTemplateInfo(&mut CodeAssembler::Cast_T::<
                    Object,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                )),
                handler_word,
                <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_DataHandler(&mut CodeAssembler::Cast_T::<
                    MaybeObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    handler,
                    rt::EMPTY.as_ptr(),
                )),
                handler_kind,
                exit_point,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, proxy);
        {
            // TODO(mythria): LoadGlobals don't use this path. LoadGlobals need special
            // handling with proxies which is currently not supported by builtins. So
            // for such cases, we should install a slow path and never reach here. Fix
            // it to not generate this for LoadGlobals.
            rt::local!(slow_proxy, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                slow_proxy,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _slow_proxy = rt::guard(slow_proxy);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    handler,
                )),
                slow_proxy,
                goto_hint::kNone,
            );
            let handler_object =
                <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                    MaybeObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    handler,
                    rt::EMPTY.as_ptr(),
                ));
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<Map>(CodeStubAssembler::LoadMap(
                        this as *mut CodeStubAssembler,
                        handler_object,
                    )),
                    TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Map>>(CodeStubAssembler::LoadHandler5MapConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0d650.p() }),
                )),
                slow_proxy,
                goto_hint::kNone,
            );
            let data_handler =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_DataHandler(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    handler_object,
                    rt::EMPTY.as_ptr(),
                ));
            let proxy_obj =
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSProxy(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LazyLoadICParameters::lookup_start_object(p),
                    rt::EMPTY.as_ptr(),
                ));
            let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<
                JSProxy,
                Object,
                JSAny,
                DataHandler,
                Object,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ProxyGetPropertyFastPath,
                TNode::<Object>::new_T::<Context>(AccessorAssembler_LazyLoadICParameters::context(p)),
                proxy_obj,
                AccessorAssembler_LazyLoadICParameters::name(p),
                AccessorAssembler_LazyLoadICParameters::receiver(p),
                data_handler,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<Object>(result),
                    TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<TheHole>>(CodeStubAssembler::TheHoleConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d01b2.p() }),
                )),
                miss,
                goto_hint::kNone,
            );
            ExitPoint::Return(exit_point, result);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, slow_proxy);
            rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_index,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_index = rt::guard(var_index);
            rt::local!(var_unique, TypedCodeAssemblerVariable<Name>);
            TypedCodeAssemblerVariable::<Name>::ctor::<{ PhiMachineRepresentationOf_Name }>(
                var_unique,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_unique = rt::guard(var_unique);
            rt::local!(if_index, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_index,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_index = rt::guard(if_index);
            rt::local!(if_unique_name, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_unique_name,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_unique_name = rt::guard(if_unique_name);
            rt::local!(to_name_failed, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                to_name_failed,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _to_name_failed = rt::guard(to_name_failed);
            if support_elements == Self::kSupportElements {
                CodeStubAssembler::TryToName(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_LazyLoadICParameters::name(p),
                    if_index,
                    var_index,
                    if_unique_name,
                    var_unique,
                    to_name_failed,
                    std::ptr::null_mut::<CodeAssemblerLabel>(),
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_unique_name);
                ExitPoint::ReturnCallBuiltin_Builtin_TNode_Context_T_T_T_T_780::<Object, Name, JSAny, Smi>(
                    exit_point,
                    builtin::ProxyGetProperty,
                    AccessorAssembler_LazyLoadICParameters::context(p),
                    holder,
                    TypedCodeAssemblerVariable::<Name>::value(var_unique),
                    AccessorAssembler_LazyLoadICParameters::receiver(p),
                    CodeAssembler::compiler_SmiConstant_T_668_8c835(
                        &raw mut (*this).base.base_CodeAssembler,
                        on_nonexistent,
                    ),
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_index);
                // TODO(mslekova): introduce TryToName that doesn't try to compute
                // the intptr index value
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, to_name_failed);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, to_name_failed);
                // TODO(duongn): use GetPropertyWithReceiver builtin once
                // |lookup_element_in_holder| supports elements.
                ExitPoint::ReturnCallRuntime_TNode_Object_05c6(
                    exit_point,
                    Runtime::kGetPropertyWithReceiver,
                    AccessorAssembler_LazyLoadICParameters::context(p),
                    holder,
                    AccessorAssembler_LazyLoadICParameters::name(p),
                    AccessorAssembler_LazyLoadICParameters::receiver(p),
                    CodeAssembler::compiler_SmiConstant_T_668_8c835(
                        &raw mut (*this).base.base_CodeAssembler,
                        on_nonexistent,
                    ),
                );
            } else {
                ExitPoint::ReturnCallBuiltin_Builtin_TNode_Context_T_T_T_T_780::<Object, Object, JSAny, Smi>(
                    exit_point,
                    builtin::ProxyGetProperty,
                    AccessorAssembler_LazyLoadICParameters::context(p),
                    holder,
                    AccessorAssembler_LazyLoadICParameters::name(p),
                    AccessorAssembler_LazyLoadICParameters::receiver(p),
                    CodeAssembler::compiler_SmiConstant_T_668_8c835(
                        &raw mut (*this).base.base_CodeAssembler,
                        on_nonexistent,
                    ),
                );
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, global);
        // Ensure the property cell doesn't contain the hole.
        let value = TorqueGeneratedExportedMacrosAssembler::LoadPropertyCellValue(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_PropertyCell(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                holder,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsPropertyCellHole(
                this as *mut CodeStubAssembler,
                value,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b3e99.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        let details = CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::LoadAndUntagToWord32ObjectField(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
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
                __Cr_optional_15d95::<TNode<JSReceiver>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                details,
                AccessorAssembler_LazyLoadICParameters::context(p),
                AccessorAssembler_LazyLoadICParameters::receiver(p),
                expected_receiver_mode,
                AccessorAssembler_LazyLoadICParameters::name(p),
                miss,
                CodeStubAssembler::kCallJSGetterDontUseCachedName,
            ),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, interceptor);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"load_interceptor".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_80716.p() }),
                ),
            );
            rt::local!(if_not_intercepted, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_not_intercepted,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_not_intercepted = rt::guard(if_not_intercepted);
            let interceptor_info =
                <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_InterceptorInfo(&mut CodeAssembler::Cast_T::<
                    MaybeObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    Self::LoadHandlerDataField(
                        this,
                        <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_DataHandler(
                            &mut CodeAssembler::Cast_T::<MaybeObject>(
                                &raw mut (*this).base.base_CodeAssembler,
                                handler,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        2,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            // Handlers for interceptors are always complex even when holder is a
            // lookup start object because we are interested in caching interceptor
            // info in the data handler.
            let the_holder: TNode<Object> = {
                rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
                rt::temp!(t_2, __Cr_function_7c2b3<TNode<Object>>);
                CodeStubAssembler::Select::<Object, { PhiMachineRepresentationOf_Object }>(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::IsNull(
                        this as *mut CodeStubAssembler,
                        holder,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_74a6d.p(),
                        }),
                    ),
                    {
                        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_a8e44(
                            t_1.p(),
                            AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1074 {
                                ic_mode: &raw mut ic_mode,
                                p: &raw mut p,
                            },
                        );
                        t_1.live()
                    },
                    {
                        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_57e74(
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
            let result =
                CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<Object, InterceptorInfo, Object, Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::CallNamedInterceptorGetter,
                    TNode::<Object>::new_T::<Context>(AccessorAssembler_LazyLoadICParameters::context(p)),
                    AccessorAssembler_LazyLoadICParameters::name(p),
                    interceptor_info,
                    the_holder,
                );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsNotInterceptedSentinel(
                    this as *mut CodeStubAssembler,
                    result,
                )),
                if_not_intercepted,
                goto_hint::kNone,
            );
            ExitPoint::Return(exit_point, result);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_not_intercepted);
            {
                rt::local!(if_masking, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_masking,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_masking = rt::guard(if_masking);
                rt::local!(if_non_masking, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_non_masking,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_non_masking = rt::guard(if_non_masking);
                let non_masking = CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
                    { BitField_bool_6_1::base_kMask_f0941 },
                >(this as *mut CodeStubAssembler, handler_word);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(non_masking),
                    if_non_masking,
                    if_masking,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_non_masking);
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
                        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                            this as *mut CodeStubAssembler,
                        )),
                    );
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_masking);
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, slow);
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, generic);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"load_generic".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a93d2.p() }),
            ),
        );
        ExitPoint::ReturnCallBuiltin_Builtin_TNode_Context_T_T_T_T_780::<JSAny, Object, TaggedIndex, HeapObject>(
            exit_point,
            builtin::KeyedLoadIC_Megamorphic,
            AccessorAssembler_LazyLoadICParameters::context(p),
            AccessorAssembler_LazyLoadICParameters::receiver(p),
            AccessorAssembler_LazyLoadICParameters::name(p),
            AccessorAssembler_LazyLoadICParameters::slot(p),
            AccessorAssembler_LazyLoadICParameters::vector(p),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, module_export);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"module export".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_12e5b.p() }),
                ),
            );
            let index = CodeStubAssembler::DecodeWordFromWord32::<
                { base_kShift_1b599 },
                { BitField_u32_6_25::base_kMask_f1623 },
            >(this as *mut CodeStubAssembler, handler_word);
            let module = CodeStubAssembler::LoadObjectField_Module(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                )),
                offset_of!(JSModuleNamespace, module_) as i32,
            );
            let exports = CodeStubAssembler::LoadObjectField_ObjectHashTable(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<Module>(module),
                offset_of!(Module, exports_) as i32,
            );
            let cell = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Cell(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadFixedArrayElement_UintPtrT(
                    this as *mut CodeStubAssembler,
                    TNode::<FixedArray>::new_T::<ObjectHashTable>(exports),
                    index,
                    0,
                    check_bounds::kAlways,
                ),
                rt::EMPTY.as_ptr(),
            ));
            // The handler is only installed for exports that exist.
            let value = CodeStubAssembler::LoadCellValue(this as *mut CodeStubAssembler, cell);
            rt::local!(is_the_hole, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                is_the_hole,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _is_the_hole = rt::guard(is_the_hole);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsTdzHole(
                    this as *mut CodeStubAssembler,
                    value,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5d4a3.p() }),
                )),
                is_the_hole,
                goto_hint::kNone,
            );
            ExitPoint::Return(exit_point, value);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_the_hole);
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
            TNode::<Object>::new_T::<HeapNumber>(CodeStubAssembler::AllocateHeapNumberWithValue(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Float64T>::value(var_double_value),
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
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        if *(*this).ic_mode == accessor_assembler_ic_mode::kGlobalIC {
            // In case of LoadGlobalIC the lookup start object is JSGlobalObject
            // and receiver is JSGlobalProxy, so instead of loading the global
            // proxy from the former we just use the latter.
            TNode::<Object>::new_T::<JSAny>(AccessorAssembler_LazyLoadICParameters::receiver(*(*this).p))
        } else {
            TNode::<Object>::new_T::<JSAny>(AccessorAssembler_LazyLoadICParameters::lookup_start_object(*(*this).p))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1085 {
    pub holder: *mut TNode<Object>,
}

impl AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1085 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> { *(*this).holder }
}

impl AccessorAssembler {
    pub unsafe fn HandleLoadICSmiHandlerHasNamedCase(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        holder: TNode<Object>,
        handler_kind: TNode<Uint32T>,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        ic_mode: AccessorAssembler_ICMode,
    ) {
        rt::local!(return_true, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_true,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_true = rt::guard(return_true);
        rt::local!(return_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_false,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_false = rt::guard(return_false);
        rt::local!(return_lookup, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_lookup,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_lookup = rt::guard(return_lookup);
        rt::local!(normal, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(normal, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _normal = rt::guard(normal);
        rt::local!(global, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(global, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _global = rt::guard(global);
        rt::local!(slow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(slow, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _slow = rt::guard(slow);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kField,
                )),
            )),
            return_true,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kConstantFromPrototype,
                )),
            )),
            return_true,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kNonExistent,
                )),
            )),
            return_false,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kNormal,
                )),
            )),
            normal,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kAccessorFromPrototype,
                )),
            )),
            return_true,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kNativeDataProperty,
                )),
            )),
            return_true,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kApiGetter,
                )),
            )),
            return_true,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kSlow,
                )),
            )),
            slow,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    load_handler_kind::kGlobal,
                )),
            )),
            global,
            return_lookup,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_true);
        ExitPoint::Return(
            exit_point,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_false);
        ExitPoint::Return(
            exit_point,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_lookup);
        ExitPoint::ReturnCallBuiltin::<JSAny, Object>(
            exit_point,
            builtin::HasProperty,
            AccessorAssembler_LazyLoadICParameters::context(p),
            AccessorAssembler_LazyLoadICParameters::receiver(p),
            AccessorAssembler_LazyLoadICParameters::name(p),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, normal);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"has_normal".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d7457.p() }),
                ),
            );
            let properties =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NameDictionary(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadSlowProperties(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<
                            Object,
                        >(
                            &raw mut (*this).base.base_CodeAssembler,
                            holder,
                            rt::EMPTY.as_ptr(),
                        )),
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            rt::local!(var_name_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_name_index,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_name_index = rt::guard(var_name_index);
            rt::local!(found, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(found, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _found = rt::guard(found);
            CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                this as *mut CodeStubAssembler,
                properties,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LazyLoadICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                )),
                found,
                var_name_index,
                miss,
                CodeStubAssembler::kFindExisting,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, found);
            ExitPoint::Return(
                exit_point,
                TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                    this as *mut CodeStubAssembler,
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, global);
        // Ensure the property cell doesn't contain the hole.
        let value = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                holder,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(PropertyCell, value_) as i32,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsPropertyCellHole(
                this as *mut CodeStubAssembler,
                value,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_40f3c.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        ExitPoint::Return(
            exit_point,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, slow);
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

    /// Performs actions common to both load and store handlers:
    /// 1. Checks prototype validity cell.
    /// 2. If |on_code_handler| is provided, then it checks if the sub handler is
    ///    a smi or code and if it's a code then it calls |on_code_handler| to
    ///    generate a code that handles Code handlers.
    ///    If |on_code_handler| is not provided, then only smi sub handler are
    ///    expected.
    /// 3. Does access check on lookup start object if
    ///    ICHandler::DoAccessCheckOnLookupStartObjectBits bit is set in the smi
    ///    handler.
    /// 4. Does dictionary lookup on receiver if
    ///    ICHandler::LookupOnLookupStartObjectBits bit is set in the smi handler. If
    ///    |on_found_on_lookup_start_object| is provided then it calls it to
    ///    generate a code that handles the "found on receiver case" or just misses
    ///    if the |on_found_on_lookup_start_object| is not provided.
    /// 5. Falls through in a case of a smi handler which is returned from this
    ///    function (tagged!).
    /// TODO(ishell): Remove templatezation once we move common bits from
    /// Load/StoreHandler to the base class.
    pub unsafe fn HandleProtoHandler_LoadHandler_LazyLoadICParameters(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        handler: TNode<DataHandler>,
        on_code_handler: *const __Cr_function_fn_963e8,
        on_found_on_lookup_start_object: *const __Cr_function_fn_98549,
        miss: *mut CodeAssemblerLabel,
        ic_mode: AccessorAssembler_ICMode,
    ) -> TNode<Object> {
        //
        // Check prototype validity cell.
        //
        let maybe_validity_cell = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<DataHandler>(handler),
            offset_of!(LoadHandler, base.validity_cell_) as i32,
        );
        let validity_cell_value = Self::CheckPrototypeValidityCell(this, maybe_validity_cell, miss);
        // CheckPrototypeValidityCell guarantees that the returned value is not
        // a cleared weak reference value.
        //
        // Check smi handler bits.
        //
        let smi_or_code_handler = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<DataHandler>(handler),
            offset_of!(LoadHandler, base.smi_handler_) as i32,
        );
        if __Cr_function_fn_963e8::to_bool(on_code_handler) {
            rt::local!(if_smi_handler, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_smi_handler,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_smi_handler = rt::guard(if_smi_handler);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<Object>(smi_or_code_handler),
                )),
                if_smi_handler,
                goto_hint::kNone,
            );
            let code = Self::CastToCode(this, TNode::<MaybeObject>::new_T::<Object>(smi_or_code_handler));
            __Cr_function_fn_963e8::__Cr_call_T_const_031c3(on_code_handler, code);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_smi_handler);
        }
        let handler_flags = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                smi_or_code_handler,
                rt::EMPTY.as_ptr(),
            )),
        );
        // Lookup on receiver and access checks are not necessary for global ICs
        // because in the former case the validity cell check guards modifications
        // of the global object and the latter is not applicable to the global
        // object.
        let mask = (BitField_bool_5_1::base_kMask_1b288 | BitField_bool_4_1::base_kMask_3af7d) as i32;
        if ic_mode != accessor_assembler_ic_mode::kGlobalIC {
            rt::local!(done, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _done = rt::guard(done);
            rt::local!(if_do_access_check, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_do_access_check,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_do_access_check = rt::guard(if_do_access_check);
            rt::local!(if_lookup_on_lookup_start_object, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_lookup_on_lookup_start_object,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_lookup_on_lookup_start_object = rt::guard(if_lookup_on_lookup_start_object);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsClearWord(
                    this as *mut CodeStubAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(handler_flags),
                    mask as u32,
                )),
                done,
                goto_hint::kNone,
            );
            // Only one of the bits can be set at a time.
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord_BitField_bool_4_1(
                    this as *mut CodeStubAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(handler_flags),
                )),
                if_do_access_check,
                if_lookup_on_lookup_start_object,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_do_access_check);
            // The expected native context is stored as a weak reference in
            // the validity cell and validity cell check guarantees that it's not
            // cleared.
            let expected_native_context =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NativeContext(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::GetHeapObjectAssumeWeak(this as *mut CodeStubAssembler, validity_cell_value),
                    rt::EMPTY.as_ptr(),
                ));
            Self::EmitAccessCheck(
                this,
                expected_native_context,
                AccessorAssembler_LazyLoadICParameters::context(p),
                TNode::<Object>::new_T::<JSAny>(AccessorAssembler_LazyLoadICParameters::lookup_start_object(p)),
                done,
                miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_lookup_on_lookup_start_object);
            {
                // Dictionary lookup on lookup start object is not necessary for
                // Load/StoreGlobalIC (which is the only case when the
                // lookup_start_object can be a JSGlobalObject) because prototype
                // validity cell check already guards modifications of the global
                // object.
                let properties = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NameDictionary(
                    &mut CodeAssembler::Cast_T::<HeapObject>(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::LoadSlowProperties(
                            this as *mut CodeStubAssembler,
                            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSReceiver(
                                &mut CodeAssembler::Cast_T::<JSAny>(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    AccessorAssembler_LazyLoadICParameters::lookup_start_object(p),
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                rt::local!(var_name_index, TypedCodeAssemblerVariable<IntPtrT>);
                TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                    var_name_index,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_name_index = rt::guard(var_name_index);
                rt::local!(found, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                    found,
                    &raw mut (*this).base.base_CodeAssembler,
                    var_name_index as *mut CodeAssemblerVariable,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _found = rt::guard(found);
                CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                    this as *mut CodeStubAssembler,
                    properties,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_LazyLoadICParameters::name(p),
                        rt::EMPTY.as_ptr(),
                    )),
                    found,
                    var_name_index,
                    done,
                    CodeStubAssembler::kFindExisting,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, found);
                if __Cr_function_fn_98549::to_bool(on_found_on_lookup_start_object) {
                    __Cr_function_fn_98549::__Cr_call_T_T_const_ad0fb(
                        on_found_on_lookup_start_object,
                        properties,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                    );
                } else {
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, miss);
                }
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        }
        smi_or_code_handler
    }

    pub unsafe fn HandleProtoHandler_StoreHandler_StoreICParameters(
        this: *mut Self,
        p: *const AccessorAssembler_StoreICParameters,
        handler: TNode<DataHandler>,
        on_code_handler: *const __Cr_function_fn_963e8,
        on_found_on_lookup_start_object: *const __Cr_function_fn_98549,
        miss: *mut CodeAssemblerLabel,
        ic_mode: AccessorAssembler_ICMode,
    ) -> TNode<Object> {
        //
        // Check prototype validity cell.
        //
        let maybe_validity_cell = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<DataHandler>(handler),
            offset_of!(StoreHandler, base.validity_cell_) as i32,
        );
        let validity_cell_value = Self::CheckPrototypeValidityCell(this, maybe_validity_cell, miss);
        // CheckPrototypeValidityCell guarantees that the returned value is not
        // a cleared weak reference value.
        //
        // Check smi handler bits.
        //
        let smi_or_code_handler = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<DataHandler>(handler),
            offset_of!(StoreHandler, base.smi_handler_) as i32,
        );
        if __Cr_function_fn_963e8::to_bool(on_code_handler) {
            rt::local!(if_smi_handler, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_smi_handler,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_smi_handler = rt::guard(if_smi_handler);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<Object>(smi_or_code_handler),
                )),
                if_smi_handler,
                goto_hint::kNone,
            );
            let code = Self::CastToCode(this, TNode::<MaybeObject>::new_T::<Object>(smi_or_code_handler));
            __Cr_function_fn_963e8::__Cr_call_T_const_031c3(on_code_handler, code);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_smi_handler);
        }
        let handler_flags = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                smi_or_code_handler,
                rt::EMPTY.as_ptr(),
            )),
        );
        // Lookup on receiver and access checks are not necessary for global ICs
        // because in the former case the validity cell check guards modifications
        // of the global object and the latter is not applicable to the global
        // object.
        let mask = (BitField_bool_5_1::base_kMask_1b288 | BitField_bool_4_1::base_kMask_3af7d) as i32;
        if ic_mode != accessor_assembler_ic_mode::kGlobalIC {
            rt::local!(done, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _done = rt::guard(done);
            rt::local!(if_do_access_check, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_do_access_check,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_do_access_check = rt::guard(if_do_access_check);
            rt::local!(if_lookup_on_lookup_start_object, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_lookup_on_lookup_start_object,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_lookup_on_lookup_start_object = rt::guard(if_lookup_on_lookup_start_object);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsClearWord(
                    this as *mut CodeStubAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(handler_flags),
                    mask as u32,
                )),
                done,
                goto_hint::kNone,
            );
            // Only one of the bits can be set at a time.
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord_BitField_bool_4_1(
                    this as *mut CodeStubAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(handler_flags),
                )),
                if_do_access_check,
                if_lookup_on_lookup_start_object,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_do_access_check);
            // The expected native context is stored as a weak reference in
            // the validity cell and validity cell check guarantees that it's not
            // cleared.
            let expected_native_context =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NativeContext(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::GetHeapObjectAssumeWeak(this as *mut CodeStubAssembler, validity_cell_value),
                    rt::EMPTY.as_ptr(),
                ));
            Self::EmitAccessCheck(
                this,
                expected_native_context,
                AccessorAssembler_StoreICParameters::context(p),
                AccessorAssembler_StoreICParameters::lookup_start_object(p),
                done,
                miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_lookup_on_lookup_start_object);
            {
                // Dictionary lookup on lookup start object is not necessary for
                // Load/StoreGlobalIC (which is the only case when the
                // lookup_start_object can be a JSGlobalObject) because prototype
                // validity cell check already guards modifications of the global
                // object.
                let properties = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NameDictionary(
                    &mut CodeAssembler::Cast_T::<HeapObject>(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::LoadSlowProperties(
                            this as *mut CodeStubAssembler,
                            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSReceiver(
                                &mut CodeAssembler::Cast_T::<Object>(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    AccessorAssembler_StoreICParameters::lookup_start_object(p),
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                rt::local!(var_name_index, TypedCodeAssemblerVariable<IntPtrT>);
                TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                    var_name_index,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_name_index = rt::guard(var_name_index);
                rt::local!(found, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                    found,
                    &raw mut (*this).base.base_CodeAssembler,
                    var_name_index as *mut CodeAssemblerVariable,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _found = rt::guard(found);
                CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                    this as *mut CodeStubAssembler,
                    properties,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::name(p),
                        rt::EMPTY.as_ptr(),
                    )),
                    found,
                    var_name_index,
                    done,
                    CodeStubAssembler::kFindExisting,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, found);
                if __Cr_function_fn_98549::to_bool(on_found_on_lookup_start_object) {
                    __Cr_function_fn_98549::__Cr_call_T_T_const_ad0fb(
                        on_found_on_lookup_start_object,
                        properties,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                    );
                } else {
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, miss);
                }
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        }
        smi_or_code_handler
    }

    pub unsafe fn HandleLoadICProtoHandler(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        handler: TNode<DataHandler>,
        var_holder: *mut TypedCodeAssemblerVariable<Object>,
        var_smi_handler: *mut TypedCodeAssemblerVariable<MaybeObject>,
        if_smi_handler: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        ic_mode: AccessorAssembler_ICMode,
        access_mode: AccessorAssembler_LoadAccessMode,
    ) {
        // Code sub-handlers are not expected in LoadICs, so no |on_code_handler|.
        // on_found_on_lookup_start_object
        let smi_handler: TNode<Smi> = {
            rt::temp!(t_2, __Cr_function_fn_963e8);
            rt::temp!(t_1, __Cr_function_fn_98549);
            *t_2.p() = __Cr_function_fn_963e8::__Cr_new_mutrtcvoid_23b37(std::ptr::null_mut::<rt::c_void>());
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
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
        rt::local!(load_from_cached_holder, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            load_from_cached_holder,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _load_from_cached_holder = rt::guard(load_from_cached_holder);
        rt::local!(is_smi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(is_smi, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _is_smi = rt::guard(is_smi);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                maybe_holder_or_constant,
            )),
            is_smi,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(maybe_holder_or_constant),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_20a5f.p() }),
            )),
            done,
            load_from_cached_holder,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_smi);
        // If the "maybe_holder_or_constant" in the handler is a smi, then it's
        // guaranteed that it's not a holder object, but a constant value.
        if access_mode == accessor_assembler_load_access_mode::kHas {
            ExitPoint::Return(
                exit_point,
                TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                    this as *mut CodeStubAssembler,
                )),
            );
        } else {
            ExitPoint::Return(
                exit_point,
                <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_Object(&mut CodeAssembler::Cast_T::<
                    MaybeObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    maybe_holder_or_constant,
                    rt::EMPTY.as_ptr(),
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, load_from_cached_holder);
        // For regular holders, having passed the receiver map check and
        // the validity cell check implies that |holder| is
        // alive. However, for global object receivers, |maybe_holder| may
        // be cleared.
        let holder = CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
            this as *mut CodeStubAssembler,
            maybe_holder_or_constant,
            miss,
        );
        TypedCodeAssemblerVariable::<Object>::op_assign(var_holder, TNode::<Object>::new_T::<HeapObject>(holder));
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        TypedCodeAssemblerVariable::<MaybeObject>::op_assign(
            var_smi_handler,
            TNode::<MaybeObject>::new_T::<Smi>(smi_handler),
        );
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
    pub var_holder: *mut TypedCodeAssemblerVariable<Object>,
    pub miss: *mut CodeAssemblerLabel,
}

impl AccessorAssembler_HandleLoadICProtoHandler_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, properties: TNode<NameDictionary>, name_index: TNode<IntPtrT>) {
        if (*this).access_mode == accessor_assembler_load_access_mode::kHas {
            ExitPoint::Return(
                (*this).exit_point,
                TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                    (*this).this_ as *mut CodeStubAssembler,
                )),
            );
        } else {
            rt::local!(var_details, TypedCodeAssemblerVariable<Uint32T>);
            TypedCodeAssemblerVariable::<Uint32T>::ctor::<{ PhiMachineRepresentationOf }>(
                var_details,
                &raw mut (*(*this).this_).base.base_CodeAssembler,
            );
            let _var_details = rt::guard(var_details);
            rt::local!(var_value, TypedCodeAssemblerVariable<Object>);
            TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
                var_value,
                &raw mut (*(*this).this_).base.base_CodeAssembler,
            );
            let _var_value = rt::guard(var_value);
            CodeStubAssembler::LoadPropertyFromDictionary_NameDictionary(
                (*this).this_ as *mut CodeStubAssembler,
                properties,
                name_index,
                var_details,
                var_value,
            );
            let expected_receiver_mode: CodeStubAssembler_ExpectedReceiverMode =
                if AccessorAssembler_LazyLoadICParameters::IsLoadSuperIC((*this).p) {
                    CodeStubAssembler::kExpectingAnyReceiver
                } else {
                    CodeStubAssembler::kExpectingJSReceiver
                };
            let value = CodeStubAssembler::CallGetterIfAccessorAndBailoutOnLazyClosures(
                (*this).this_ as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Object>::value(var_value),
                __Cr_optional_15d95::<TNode<JSReceiver>>::__Cr_new_T_389_ccc6f::<Object>(&mut CodeAssembler::Cast_T::<
                    Object,
                >(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<Object>::value((*this).var_holder),
                    rt::EMPTY.as_ptr(),
                )),
                TypedCodeAssemblerVariable::<Uint32T>::value(var_details),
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
        expected_native_context: TNode<NativeContext>,
        context: TNode<Context>,
        lookup_start_object: TNode<Object>,
        can_access: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
    ) {
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<NativeContext>(expected_native_context),
                TNode::<Union_Smi_Object_aab6>::new_T::<NativeContext>(native_context),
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(lookup_start_object),
            )),
            miss,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::JSAnyIsPrimitive(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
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
            TNode::<Context>::new_T::<NativeContext>(expected_native_context),
            Context::SECURITY_TOKEN_INDEX as i32,
        );
        let current_token = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode::<Context>::new_T::<NativeContext>(native_context),
            Context::SECURITY_TOKEN_INDEX as i32,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(expected_token),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(current_token),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6dc6a.p() }),
            )),
            can_access,
            miss,
            branch_hint::kNone,
        );
    }

    pub unsafe fn JumpIfDataProperty(
        this: *mut Self,
        details: TNode<Uint32T>,
        writable: *mut CodeAssemblerLabel,
        readonly: *mut CodeAssemblerLabel,
    ) {
        if !readonly.is_null() {
            // Accessor properties never have the READ_ONLY attribute set.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord32(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(details),
                    PropertyDetails::kAttributesReadOnlyMask as u32,
                )),
                readonly,
                goto_hint::kNone,
            );
        }
        let kind = CodeStubAssembler::DecodeWord32::<
            { base_kShift_185f4 },
            { BitField_DisposableStackState_0_1::base_kMask_b80cf },
        >(this as *mut CodeStubAssembler, TNode::<Word32T>::new_T::<Uint32T>(details));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    property_kind::kData,
                )),
            )),
            writable,
            goto_hint::kNone,
        );
        // Fall through if it's an accessor property.
    }

    pub unsafe fn HandleStoreICNativeDataProperty(
        this: *mut Self,
        p: *const AccessorAssembler_StoreICParameters,
        holder: TNode<HeapObject>,
        handler_word: TNode<Word32T>,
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
            TNode::<WordT>::new_T::<UintPtrT>(CodeStubAssembler::DecodeWordFromWord32::<
                { base_kShift_1b599 },
                { BitField_u32_6_10::base_kMask_f88c1 },
            >(this as *mut CodeStubAssembler, handler_word)),
        );
        let accessor_info = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_AccessorInfo_AccessorInfo(
            &mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                Self::LoadDescriptorValue(
                    this,
                    CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, holder),
                    descriptor,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeAssembler::TailCallRuntime_TNode_JSAny_620a(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kStoreCallbackProperty,
            TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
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
        handler: TNode<MaybeObject>,
        miss: *mut CodeAssemblerLabel,
        ic_mode: AccessorAssembler_ICMode,
        support_elements: AccessorAssembler_ElementSupport,
    ) {
        rt::local!(if_smi_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_smi_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_smi_handler = rt::guard(if_smi_handler);
        rt::local!(if_nonsmi_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_nonsmi_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_nonsmi_handler = rt::guard(if_nonsmi_handler);
        rt::local!(if_proto_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_proto_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_proto_handler = rt::guard(if_proto_handler);
        rt::local!(call_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            call_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_handler = rt::guard(call_handler);
        rt::local!(store_transition_or_accessor, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            store_transition_or_accessor,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _store_transition_or_accessor = rt::guard(store_transition_or_accessor);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(this as *mut CodeStubAssembler, handler)),
            if_smi_handler,
            if_nonsmi_handler,
            branch_hint::kNone,
        );
        rt::local!(if_slow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_slow, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_slow = rt::guard(if_slow);
        rt::local!(if_generic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_generic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_generic = rt::guard(if_generic);
        // |handler| is a Smi, encoding what to do. See SmiHandler methods
        // for the encoding format.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_smi_handler);
        {
            let holder = TNode::<Object>::new_T::<JSAny>(AccessorAssembler_StoreICParameters::receiver(p));
            let handler_word = CodeStubAssembler::SmiToInt32(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_Smi(
                    &mut CodeAssembler::Cast_T::<MaybeObject>(
                        &raw mut (*this).base.base_CodeAssembler,
                        handler,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            rt::local!(if_fast_smi, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_fast_smi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_fast_smi = rt::guard(if_fast_smi);
            rt::local!(if_proxy, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_proxy,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_proxy = rt::guard(if_proxy);
            const { assert!(store_handler_kind::kGlobalProxy as isize + 1 == store_handler_kind::kNormal as isize) };
            const { assert!(store_handler_kind::kNormal as isize + 1 == store_handler_kind::kInterceptor as isize) };
            const { assert!(store_handler_kind::kInterceptor as isize + 1 == store_handler_kind::kSlow as isize) };
            const { assert!(store_handler_kind::kSlow as isize + 1 == store_handler_kind::kProxy as isize) };
            const { assert!(store_handler_kind::kProxy as isize + 1 == store_handler_kind::kGeneric as isize) };
            const { assert!(store_handler_kind::kGeneric as isize + 1 == store_handler_kind::kKindsNumber as isize) };
            let handler_kind =
                CodeStubAssembler::DecodeWord32::<{ base_kShift_185f4 }, { BitField_Kind_0_4::base_kMask_4043b }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(handler_word),
                );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kGlobalProxy,
                    )),
                )),
                if_fast_smi,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kProxy,
                    )),
                )),
                if_proxy,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kSlow,
                    )),
                )),
                if_slow,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kGeneric,
                    )),
                )),
                if_generic,
                goto_hint::kNone,
            );
            let properties =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NameDictionary(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadSlowProperties(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<
                            Object,
                        >(
                            &raw mut (*this).base.base_CodeAssembler,
                            holder,
                            rt::EMPTY.as_ptr(),
                        )),
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            rt::local!(var_name_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_name_index,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_name_index = rt::guard(var_name_index);
            rt::local!(dictionary_found, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                dictionary_found,
                &raw mut (*this).base.base_CodeAssembler,
                var_name_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _dictionary_found = rt::guard(dictionary_found);
            if AccessorAssembler_StoreICParameters::IsAnyDefineOwn(p) {
                CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                    this as *mut CodeStubAssembler,
                    properties,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::name(p),
                        rt::EMPTY.as_ptr(),
                    )),
                    if_slow,
                    std::ptr::null_mut::<TypedCodeAssemblerVariable<IntPtrT>>(),
                    miss,
                    CodeStubAssembler::kFindExisting,
                );
            } else {
                CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                    this as *mut CodeStubAssembler,
                    properties,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::name(p),
                        rt::EMPTY.as_ptr(),
                    )),
                    dictionary_found,
                    var_name_index,
                    miss,
                    CodeStubAssembler::kFindExisting,
                );
            }
            // When dealing with class fields defined with DefineKeyedOwnIC or
            // DefineNamedOwnIC, use the slow path to check the existing property.
            if !AccessorAssembler_StoreICParameters::IsAnyDefineOwn(p) {
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, dictionary_found);
                {
                    rt::local!(if_constant, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        if_constant,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_constant = rt::guard(if_constant);
                    rt::local!(done, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        done,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _done = rt::guard(done);
                    let details = CodeStubAssembler::LoadDetailsByKeyIndex_T::<
                        NameDictionary,
                        { NameDictionary::kEntryDetailsIndex },
                    >(
                        this as *mut CodeStubAssembler,
                        properties,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                    );
                    // Check that the property is a writable data property (no accessor).
                    let kTypeAndReadOnlyMask = BitField_DisposableStackState_0_1::base_kMask_b80cf as i32
                        | PropertyDetails::kAttributesReadOnlyMask;
                    const { assert!(property_kind::kData == 0) };
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord32(
                            this as *mut CodeStubAssembler,
                            TNode::<Word32T>::new_T::<Uint32T>(details),
                            kTypeAndReadOnlyMask as u32,
                        )),
                        miss,
                        goto_hint::kNone,
                    );
                    CodeStubAssembler::StoreValueByKeyIndex_NameDictionary(
                        this as *mut CodeStubAssembler,
                        properties,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                        AccessorAssembler_StoreICParameters::value(p),
                        UPDATE_WRITE_BARRIER,
                    );
                    CodeAssembler::Return_TNode_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::value(p),
                    );
                }
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_fast_smi);
            {
                rt::local!(data, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    data,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _data = rt::guard(data);
                rt::local!(native_data_property, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    native_data_property,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _native_data_property = rt::guard(native_data_property);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            store_handler_kind::kNativeDataProperty,
                        )),
                    )),
                    native_data_property,
                    data,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, native_data_property);
                Self::HandleStoreICNativeDataProperty(
                    this,
                    p,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            holder,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TNode::<Word32T>::new_T::<Int32T>(handler_word),
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, data);
                // Handle non-transitioning field stores.
                Self::HandleStoreICSmiHandlerCase(
                    this,
                    TNode::<Word32T>::new_T::<Int32T>(handler_word),
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSObject(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        holder,
                        rt::EMPTY.as_ptr(),
                    )),
                    AccessorAssembler_StoreICParameters::value(p),
                    AccessorAssembler_StoreICParameters::mode(p),
                    miss,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_proxy);
            Self::HandleStoreToProxy(
                this,
                p,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSProxy(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                )),
                miss,
                support_elements,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_slow);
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
                CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_TNode_Object_T_T_T_TNod::<
                    TaggedIndex,
                    HeapObject,
                    JSAny,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStoreGlobalIC_Slow,
                    TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::value(p),
                    AccessorAssembler_StoreICParameters::slot(p),
                    AccessorAssembler_StoreICParameters::vector(p),
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::name(p),
                );
            } else {
                let id: Runtime_FunctionId = if AccessorAssembler_StoreICParameters::IsAnyDefineNamedOwn(p) {
                    Runtime::kDefineNamedOwnIC_Slow
                } else if AccessorAssembler_StoreICParameters::IsDefineKeyedOwn(p) {
                    Runtime::kDefineKeyedOwnIC_Slow
                } else {
                    Runtime::kKeyedStoreIC_Slow
                };
                CodeAssembler::TailCallRuntime_TNode_Object_0f5e(
                    &raw mut (*this).base.base_CodeAssembler,
                    id,
                    TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::value(p),
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::name(p),
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_generic);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"store_generic".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_de28f.p() }),
                ),
            );
            CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481::<
                JSAny,
                Object,
                Object,
                TaggedIndex,
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::KeyedStoreIC_Megamorphic,
                TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                AccessorAssembler_StoreICParameters::receiver(p),
                AccessorAssembler_StoreICParameters::name(p),
                AccessorAssembler_StoreICParameters::value(p),
                AccessorAssembler_StoreICParameters::slot(p),
                AccessorAssembler_StoreICParameters::vector(p),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_nonsmi_handler);
        let ref_handler =
            <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_HeapObjectReference_HeapObjectReference(
                &mut CodeAssembler::Cast_T::<MaybeObject>(
                    &raw mut (*this).base.base_CodeAssembler,
                    handler,
                    rt::EMPTY.as_ptr(),
                ),
            );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsWeakOrCleared_TNode_HeapObjectReference(
                this as *mut CodeStubAssembler,
                ref_handler,
            )),
            store_transition_or_accessor,
            goto_hint::kNone,
        );
        let strong_handler =
            <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                MaybeObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                handler,
                rt::EMPTY.as_ptr(),
            ));
        let handler_map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, strong_handler);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCodeMap(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<Map>(handler_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ca047.p() }),
            )),
            call_handler,
            if_proto_handler,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_proto_handler);
        // Note, although DefineOwnICs don't reqiure checking for prototype
        // chain modifications the proto handlers shape is still used for
        // StoreHandler::StoreElementTransition in order to store both Code
        // handler and transition target map.
        Self::HandleStoreICProtoHandler(
            this,
            p,
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_StoreHandler_StoreHandler(
                &mut CodeAssembler::Cast_T::<HeapObject>(
                    &raw mut (*this).base.base_CodeAssembler,
                    strong_handler,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            if_slow,
            miss,
            ic_mode,
            support_elements,
        );
        // |handler| is a heap object. Must be code, call it.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_handler);
        let code_handler = Self::CastToCode(this, TNode::<MaybeObject>::new_T::<HeapObject>(strong_handler));
        CodeAssembler::compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_4754f::<
            JSAny,
            Object,
            Object,
            TaggedIndex,
            HeapObject,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            &StoreWithVectorDescriptor::new().base.base,
            code_handler,
            TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
            AccessorAssembler_StoreICParameters::receiver(p),
            AccessorAssembler_StoreICParameters::name(p),
            AccessorAssembler_StoreICParameters::value(p),
            AccessorAssembler_StoreICParameters::slot(p),
            AccessorAssembler_StoreICParameters::vector(p),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, store_transition_or_accessor);
        {
            // Load value or miss if the {handler} weak cell is cleared.
            let strong_handler = CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                this as *mut CodeStubAssembler,
                handler,
                miss,
            );
            rt::local!(store_transition, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                store_transition,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _store_transition = rt::guard(store_transition);
            rt::local!(store_accessor, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                store_accessor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _store_accessor = rt::guard(store_accessor);
            let strong_handler_map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, strong_handler);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsAccessorPairMap(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<Map>(strong_handler_map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cb63f.p() }),
                )),
                store_accessor,
                store_transition,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, store_accessor);
            let pair =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_AccessorPair(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    strong_handler,
                    rt::EMPTY.as_ptr(),
                ));
            let setter =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadAccessorPairSetter(this as *mut CodeStubAssembler, pair),
                    rt::EMPTY.as_ptr(),
                ));
            // As long as this code path is not used for StoreSuperIC the receiver
            // is known to be neither undefined nor null.
            let mode = convert_receiver_mode::kNotNullOrUndefined;
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::CallFunction_TNode_Object(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_StoreICParameters::context(p),
                    setter,
                    mode,
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::value(p),
                )),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, store_transition);
            let map =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<HeapObject>(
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
        transition_map: TNode<Map>,
        miss: *mut CodeAssemblerLabel,
        flags: AccessorAssembler_StoreTransitionMapFlags,
    ) {
        if (flags & Self::kCheckPrototypeValidity) as i32 != 0 {
            let maybe_validity_cell = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<Map>(transition_map),
                offset_of!(Map, prototype_validity_cell_) as i32,
            );
            Self::CheckPrototypeValidityCell(this, maybe_validity_cell, miss);
        }
        let bitfield3 = CodeStubAssembler::LoadMapBitField3(this as *mut CodeStubAssembler, transition_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
                { BitField_bool_24_1::base_kMask_19afd },
            >(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(bitfield3),
            )),
            miss,
            goto_hint::kNone,
        );
        // Load last descriptor details.
        let nof = CodeStubAssembler::DecodeWordFromWord32::<
            { base_kShift_f0bc7 },
            { BitField_i32_10_10::base_kMask_c0ddb },
        >(this as *mut CodeStubAssembler, TNode::<Word32T>::new_T::<Uint32T>(bitfield3));
        let descriptors = CodeStubAssembler::LoadMapDescriptors(this as *mut CodeStubAssembler, transition_map);
        let factor = CodeAssembler::IntPtrConstant(
            &raw mut (*this).base.base_CodeAssembler,
            DescriptorArray::kEntrySize as isize,
        );
        let last_key_index = CodeAssembler::UncheckedCast::<WordT, IntPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::IntPtrAdd(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    DescriptorArray::ToKeyIndex(-1) as isize,
                )),
                CodeAssembler::IntPtrMul(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<UintPtrT>(nof),
                    TNode::<WordT>::new_T::<IntPtrT>(factor),
                ),
            ),
        );
        if (flags & Self::kValidateTransitionHandler) as i32 != 0 {
            let key = CodeStubAssembler::LoadKeyByKeyIndex(this as *mut CodeStubAssembler, descriptors, last_key_index);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedNotEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<Name>(key),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Object>(AccessorAssembler_StoreICParameters::name(p)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c63ec.p() }),
                )),
                miss,
                goto_hint::kNone,
            );
        }
        let details =
            CodeStubAssembler::LoadDetailsByKeyIndex(this as *mut CodeStubAssembler, descriptors, last_key_index);
        if (flags & Self::kValidateTransitionHandler) as i32 != 0 {
            // Follow transitions only in the following cases:
            // 1) name is a non-private symbol and attributes equal to NONE,
            // 2) name is a private symbol and attributes equal to DONT_ENUM.
            rt::local!(attributes_ok, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                attributes_ok,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _attributes_ok = rt::guard(attributes_ok);
            let kKindAndAttributesDontDeleteReadOnlyMask = BitField_DisposableStackState_0_1::base_kMask_b80cf as i32
                | PropertyDetails::kAttributesDontDeleteMask
                | PropertyDetails::kAttributesReadOnlyMask;
            const { assert!(property_kind::kData == 0) };
            // Both DontDelete and ReadOnly attributes must not be set and it has to be
            // a kData property.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord32(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(details),
                    kKindAndAttributesDontDeleteReadOnlyMask as u32,
                )),
                miss,
                goto_hint::kNone,
            );
            // DontEnum attribute is allowed only for private symbols and vice versa.
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<BoolT>(CodeStubAssembler::IsSetWord32(
                        this as *mut CodeStubAssembler,
                        TNode::<Word32T>::new_T::<Uint32T>(details),
                        PropertyDetails::kAttributesDontEnumMask as u32,
                    )),
                    TNode::<Word32T>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                            Object,
                        >(
                            &raw mut (*this).base.base_CodeAssembler,
                            AccessorAssembler_StoreICParameters::name(p),
                            rt::EMPTY.as_ptr(),
                        )),
                    )),
                )),
                attributes_ok,
                miss,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, attributes_ok);
        }
        Self::OverwriteExistingFastDataProperty(
            this,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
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

    /// Updates flags on |dict| if |name| is an interesting property.
    pub unsafe fn UpdateMayHaveInterestingProperty(this: *mut Self, dict: TNode<NameDictionary>, name: TNode<Name>) {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"UpdateMayHaveInterestingProperty".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7d433.p() }),
            ),
        );
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsInterestingProperty(
                this as *mut CodeStubAssembler,
                name,
            )),
            done,
            goto_hint::kNone,
        );
        let mut flags = CodeStubAssembler::GetNameDictionaryFlags_NameDictionary(this as *mut CodeStubAssembler, dict);
        flags = CodeStubAssembler::SmiOr(
            this as *mut CodeStubAssembler,
            flags,
            CodeAssembler::SmiConstant(
                &raw mut (*this).base.base_CodeAssembler,
                BitField_bool_0_1::base_encode_bool_2f93b::<{ base_kShift_185f4 }>(true) as i32,
            ),
        );
        CodeStubAssembler::SetNameDictionaryFlags_NameDictionary(this as *mut CodeStubAssembler, dict, flags);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
    }

    pub unsafe fn CheckFieldType(
        this: *mut Self,
        descriptors: TNode<DescriptorArray>,
        name_index: TNode<IntPtrT>,
        representation: TNode<Word32T>,
        value: TNode<Object>,
        bailout: *mut CodeAssemblerLabel,
    ) {
        rt::local!(r_smi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(r_smi, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _r_smi = rt::guard(r_smi);
        rt::local!(r_double, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(r_double, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _r_double = rt::guard(r_double);
        rt::local!(r_heapobject, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            r_heapobject,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _r_heapobject = rt::guard(r_heapobject);
        rt::local!(all_fine, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(all_fine, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _all_fine = rt::guard(all_fine);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                representation,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    Representation::kSmi as i32,
                )),
            )),
            r_smi,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                representation,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    Representation::kDouble as i32,
                )),
            )),
            r_double,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                representation,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    Representation::kHeapObject as i32,
                )),
            )),
            r_heapobject,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                representation,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    Representation::kNone as i32,
                )),
            )),
            bailout,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, all_fine);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, r_smi);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(value),
            )),
            all_fine,
            bailout,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, r_double);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(value),
            )),
            all_fine,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            all_fine,
            bailout,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, r_heapobject);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(value),
            )),
            bailout,
            goto_hint::kNone,
        );
        let field_type =
            CodeStubAssembler::LoadFieldTypeByKeyIndex(this as *mut CodeStubAssembler, descriptors, name_index);
        let kAnyType = FieldType::Any().base.base.ptr();
        // FieldType::Any can hold any value.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(field_type),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(CodeAssembler::BitcastWordToTagged(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kAnyType as isize,
                    )),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a16bb.p() }),
            )),
            all_fine,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<Map>(CodeStubAssembler::LoadMap(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                            Object,
                        >(
                            &raw mut (*this).base.base_CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        )),
                    )),
                )),
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(field_type),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_03238.p() }),
            )),
            all_fine,
            bailout,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, all_fine);
    }

    pub unsafe fn IsPropertyDetailsConst(this: *mut Self, details: TNode<Uint32T>) -> TNode<BoolT> {
        CodeAssembler::Word32Equal_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::DecodeWord32::<
                { base_kShift_41d33 },
                { DisposeHintBit::base_kMask_dbedb },
            >(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(details),
            )),
            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                property_constness::kConst,
            )),
        )
    }

    pub unsafe fn OverwriteExistingFastDataProperty(
        this: *mut Self,
        object: TNode<HeapObject>,
        object_map: TNode<Map>,
        descriptors: TNode<DescriptorArray>,
        descriptor_name_index: TNode<IntPtrT>,
        details: TNode<Uint32T>,
        value: TNode<Object>,
        slow: *mut CodeAssemblerLabel,
        do_transitioning_store: bool,
    ) {
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        rt::local!(if_field, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_field, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_field = rt::guard(if_field);
        rt::local!(if_descriptor, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_descriptor,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_descriptor = rt::guard(if_descriptor);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::DecodeWord32::<
                    { base_kShift_aba77 },
                    { BitField_Display_5_1::base_kMask_75b76 },
                >(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(details),
                )),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    property_location::kField,
                )),
            )),
            if_field,
            if_descriptor,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_field);
        {
            let representation =
                CodeStubAssembler::DecodeWord32::<{ base_kShift_1b599 }, { BitField_u32_6_3::base_kMask_9ccf6 }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(details),
                );
            Self::CheckFieldType(
                this,
                descriptors,
                descriptor_name_index,
                TNode::<Word32T>::new_T::<Uint32T>(representation),
                value,
                slow,
            );
            let field_word_offset =
                CodeStubAssembler::DecodeWordFromWord32::<
                    { base_kShift_55e82 },
                    { BitField_u16_19_11::base_kMask_0e0d5 },
                >(this as *mut CodeStubAssembler, TNode::<Word32T>::new_T::<Uint32T>(details));
            let is_in_object =
                CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
                    { BitField_bool_30_1::base_kMask_4f662 },
                >(this as *mut CodeStubAssembler, TNode::<Word32T>::new_T::<Uint32T>(details));
            rt::local!(inobject, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                inobject,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _inobject = rt::guard(inobject);
            rt::local!(backing_store, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                backing_store,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _backing_store = rt::guard(backing_store);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(is_in_object),
                inobject,
                backing_store,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, inobject);
            {
                let field_offset = CodeAssembler::Signed(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<UintPtrT>(CodeStubAssembler::TimesTaggedSize_TNode_UintPtrT(
                        this as *mut CodeStubAssembler,
                        field_word_offset,
                    )),
                );
                rt::local!(tagged_rep, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    tagged_rep,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _tagged_rep = rt::guard(tagged_rep);
                rt::local!(double_rep, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    double_rep,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _double_rep = rt::guard(double_rep);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Uint32T>(representation),
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            Representation::kDouble as i32,
                        )),
                    )),
                    double_rep,
                    tagged_rep,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, double_rep);
                let double_value = CodeStubAssembler::ChangeNumberToFloat64(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Number(&mut CodeAssembler::Cast_T::<Object>(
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
                        TNode::<Object>::new_T::<HeapNumber>(heap_number),
                    );
                } else {
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(Self::IsPropertyDetailsConst(this, details)),
                        slow,
                        goto_hint::kNone,
                    );
                    let heap_number =
                        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_7ba5_7cb7(&mut CodeAssembler::Cast_T::<
                            Object,
                        >(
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
                        TNode::<HeapObject>::new_T::<internal_Union_e13b5<HeapNumber, UninitializedHeapNumber>>(
                            heap_number,
                        ),
                        root_index::kHeapNumberMap,
                    );
                }
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, tagged_rep);
                if do_transitioning_store {
                    CodeStubAssembler::StoreMap(this as *mut CodeStubAssembler, object, object_map);
                } else {
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(Self::IsPropertyDetailsConst(this, details)),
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
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, backing_store);
            // TODO(leszeks): The field_word_offset already represents the offset
            // inside the property array, we could do a direct (scaled) access to the
            // property array.
            let backing_store_index = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::IntPtrSub(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<UintPtrT>(field_word_offset),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        (PropertyArray::OffsetOfDataStart_PropertyArray() / kTaggedSize) as isize,
                    )),
                ),
            );
            if do_transitioning_store {
                // Allocate mutable heap number before extending properties backing
                // store to ensure that heap verifier will not see the heap in
                // inconsistent state.
                rt::local!(var_value, TypedCodeAssemblerVariable<Object>);
                TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
                    var_value,
                    value,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_value = rt::guard(var_value);
                {
                    rt::local!(cont, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        cont,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _cont = rt::guard(cont);
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode::<Word32T>::new_T::<Uint32T>(representation),
                            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                                &raw mut (*this).base.base_CodeAssembler,
                                Representation::kDouble as i32,
                            )),
                        )),
                        cont,
                        goto_hint::kNone,
                    );
                    let double_value = CodeStubAssembler::ChangeNumberToFloat64(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Number(
                            &mut CodeAssembler::Cast_T::<Object>(
                                &raw mut (*this).base.base_CodeAssembler,
                                value,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    );
                    TypedCodeAssemblerVariable::<Object>::op_assign(
                        var_value,
                        TNode::<Object>::new_T::<HeapNumber>(CodeStubAssembler::AllocateHeapNumberWithValue(
                            this as *mut CodeStubAssembler,
                            double_value,
                        )),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, cont);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, cont);
                }
                let properties = Self::ExtendPropertiesBackingStore(this, object, backing_store_index);
                CodeStubAssembler::StorePropertyArrayElement(
                    this as *mut CodeStubAssembler,
                    properties,
                    backing_store_index,
                    TypedCodeAssemblerVariable::<Object>::value(var_value),
                );
                CodeStubAssembler::StoreMap(this as *mut CodeStubAssembler, object, object_map);
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            } else {
                rt::local!(tagged_rep, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    tagged_rep,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _tagged_rep_2 = rt::guard(tagged_rep);
                rt::local!(double_rep, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    double_rep,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _double_rep_2 = rt::guard(double_rep);
                let properties = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_PropertyArray(
                    &mut CodeAssembler::Cast_T::<HeapObject>(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::LoadFastProperties(
                            this as *mut CodeStubAssembler,
                            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSReceiver(
                                &mut CodeAssembler::Cast_T::<HeapObject>(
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
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Uint32T>(representation),
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            Representation::kDouble as i32,
                        )),
                    )),
                    double_rep,
                    tagged_rep,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, double_rep);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(Self::IsPropertyDetailsConst(this, details)),
                    slow,
                    goto_hint::kNone,
                );
                let heap_number = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_7ba5_7cb7(
                    &mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::LoadPropertyArrayElement(
                            this as *mut CodeStubAssembler,
                            properties,
                            backing_store_index,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let double_value = CodeStubAssembler::ChangeNumberToFloat64(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Number(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        value,
                        rt::EMPTY.as_ptr(),
                    )),
                );
                CodeStubAssembler::StoreHeapNumberValue(this as *mut CodeStubAssembler, heap_number, double_value);
                // Migrate UninitializedHeapNumber to mutable HeapNumber.
                CodeStubAssembler::StoreMapNoWriteBarrier(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<internal_Union_e13b5<HeapNumber, UninitializedHeapNumber>>(
                        heap_number,
                    ),
                    root_index::kHeapNumberMap,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, tagged_rep);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(Self::IsPropertyDetailsConst(this, details)),
                    slow,
                    goto_hint::kNone,
                );
                CodeStubAssembler::StorePropertyArrayElement(
                    this as *mut CodeStubAssembler,
                    properties,
                    backing_store_index,
                    value,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_descriptor);
        // Check that constant matches value.
        let constant =
            CodeStubAssembler::LoadValueByKeyIndex(this as *mut CodeStubAssembler, descriptors, descriptor_name_index);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(value),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(constant),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f82f4.p() }),
            )),
            slow,
            goto_hint::kNone,
        );
        if do_transitioning_store {
            CodeStubAssembler::StoreMap(this as *mut CodeStubAssembler, object, object_map);
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
    }

    pub unsafe fn CheckPrototypeValidityCell(
        this: *mut Self,
        maybe_validity_cell: TNode<Object>,
        miss: *mut CodeAssemblerLabel,
    ) -> TNode<MaybeObject> {
        rt::local!(var_cell_value, TypedCodeAssemblerVariable<MaybeObject>);
        TypedCodeAssemblerVariable::<MaybeObject>::ctor_T::<{ PhiMachineRepresentationOf_MaybeObject }>(
            var_cell_value,
            TNode::<MaybeObject>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                &raw mut (*this).base.base_CodeAssembler,
                Map::kNoValidityCellSentinel,
            )),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_cell_value = rt::guard(var_cell_value);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(maybe_validity_cell),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut (*this).base.base_CodeAssembler,
                    Map::kNoValidityCellSentinel,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_489ea.p() }),
            )),
            done,
            goto_hint::kNone,
        );
        let cell_value = TNode::<MaybeObject>::new_T::<Union_HeapObject_Smi_Weak_HeapObject>(
            TorqueGeneratedExportedMacrosAssembler::LoadCellMaybeValue(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Cell(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    maybe_validity_cell,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        TypedCodeAssemblerVariable::<MaybeObject>::op_assign(var_cell_value, cell_value);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(cell_value),
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(CodeStubAssembler::PrototypeChainInvalidConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_779d5.p() }),
            )),
            miss,
            done,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        TypedCodeAssemblerVariable::<MaybeObject>::value(var_cell_value)
    }

    // StoreIC implementation.

    pub unsafe fn HandleStoreICProtoHandler(
        this: *mut Self,
        p: *const AccessorAssembler_StoreICParameters,
        handler: TNode<StoreHandler>,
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
        let mut on_code_handler = __Cr_function_fn_963e8::__Cr_new_32698();
        let _on_code_handler = rt::guard(&raw mut on_code_handler);
        if support_elements == Self::kSupportElements {
            // Code sub-handlers are expected only in KeyedStoreICs.
            __Cr_function_fn_963e8::__Cr_op_assign_Lambda_void_Lambda_ref_675_817e8(
                &raw mut on_code_handler,
                &mut AccessorAssembler_HandleStoreICProtoHandler_Lambda_2033 { this_: this, handler, p, miss },
            );
        }
        // on_found_on_lookup_start_object
        let smi_handler: TNode<Object> = {
            rt::temp!(t_1, __Cr_function_fn_98549);
            Self::HandleProtoHandler_StoreHandler_StoreICParameters(
                this,
                p,
                TNode::<DataHandler>::new_T::<StoreHandler>(handler),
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
            rt::local!(if_add_normal, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_add_normal,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_add_normal = rt::guard(if_add_normal);
            rt::local!(if_store_global_proxy, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_store_global_proxy,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_store_global_proxy = rt::guard(if_store_global_proxy);
            rt::local!(if_api_setter, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_api_setter,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_api_setter = rt::guard(if_api_setter);
            rt::local!(if_accessor, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_accessor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_accessor = rt::guard(if_accessor);
            rt::local!(if_native_data_property, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_native_data_property,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_native_data_property = rt::guard(if_native_data_property);
            rt::local!(if_interceptor, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_interceptor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_interceptor = rt::guard(if_interceptor);
            let handler_word = CodeStubAssembler::SmiToInt32(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    smi_handler,
                    rt::EMPTY.as_ptr(),
                )),
            );
            let handler_kind =
                CodeStubAssembler::DecodeWord32::<{ base_kShift_185f4 }, { BitField_Kind_0_4::base_kMask_4043b }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(handler_word),
                );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kNormal,
                    )),
                )),
                if_add_normal,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kSlow,
                    )),
                )),
                slow,
                goto_hint::kNone,
            );
            let maybe_holder =
                Self::LoadHandlerDataField(this, TNode::<DataHandler>::new_T::<StoreHandler>(handler), 1);
            let holder = CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                this as *mut CodeStubAssembler,
                maybe_holder,
                miss,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kGlobalProxy,
                    )),
                )),
                if_store_global_proxy,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kAccessorFromPrototype,
                    )),
                )),
                if_accessor,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kNativeDataProperty,
                    )),
                )),
                if_native_data_property,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kApiSetter,
                    )),
                )),
                if_api_setter,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(handler_kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        store_handler_kind::kInterceptor,
                    )),
                )),
                if_interceptor,
                goto_hint::kNone,
            );
            Self::HandleStoreToProxy(
                this,
                p,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSProxy(
                    &mut CodeAssembler::Cast_T::<HeapObject>(
                        &raw mut (*this).base.base_CodeAssembler,
                        holder,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                miss,
                support_elements,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_interceptor);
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
                rt::local!(if_not_intercepted, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_not_intercepted,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_not_intercepted = rt::guard(if_not_intercepted);
                let receiver =
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::receiver(p),
                        rt::EMPTY.as_ptr(),
                    ));
                // Handlers for interceptors are always complex even when holder is a
                // lookup start object because we are interested in caching interceptor
                // info in the data handler.
                let interceptor_info = <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_InterceptorInfo(
                    &mut CodeAssembler::Cast_T::<MaybeObject>(
                        &raw mut (*this).base.base_CodeAssembler,
                        Self::LoadHandlerDataField(this, TNode::<DataHandler>::new_T::<StoreHandler>(handler), 2),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1449::<
                    Object,
                    InterceptorInfo,
                    JSObject,
                    Smi,
                    Object,
                    Object,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::CallNamedInterceptorSetter,
                    TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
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
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsNotInterceptedSentinel(
                        this as *mut CodeStubAssembler,
                        result,
                    )),
                    if_not_intercepted,
                    goto_hint::kNone,
                );
                CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_not_intercepted);
                CodeAssembler::TailCallRuntime_TNode_Object_dbb0(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStorePropertyPastInterceptor,
                    TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::value(p),
                    receiver,
                    AccessorAssembler_StoreICParameters::name(p),
                    interceptor_info,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_add_normal);
            {
                // This is a case of "transitioning store" to a dictionary mode object
                // when the property does not exist. The "existing property" case is
                // covered above by LookupOnLookupStartObject bit handling of the smi
                // handler.
                rt::local!(slow_runtime_call, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    slow_runtime_call,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _slow_runtime_call = rt::guard(slow_runtime_call);
                let receiver_map = CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::receiver(p),
                        rt::EMPTY.as_ptr(),
                    )),
                );
                Self::InvalidateValidityCellIfPrototype(
                    this,
                    receiver_map,
                    __Cr_optional_15d95::<TNode<Uint32T>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                );
                let properties = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NameDictionary(
                    &mut CodeAssembler::Cast_T::<HeapObject>(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::LoadSlowProperties(
                            this as *mut CodeStubAssembler,
                            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSReceiver(
                                &mut CodeAssembler::Cast_T::<JSAny>(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    AccessorAssembler_StoreICParameters::receiver(p),
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let name =
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::name(p),
                        rt::EMPTY.as_ptr(),
                    ));
                CodeStubAssembler::AddToDictionary_NameDictionary(
                    this as *mut CodeStubAssembler,
                    properties,
                    name,
                    AccessorAssembler_StoreICParameters::value(p),
                    slow_runtime_call,
                    __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                );
                Self::UpdateMayHaveInterestingProperty(this, properties, name);
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_StoreICParameters::value(p),
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, slow_runtime_call);
                CodeAssembler::compiler_TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_TNode_Ob_6980f::<JSAny>(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kAddDictionaryProperty,
                    TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::name(p),
                    AccessorAssembler_StoreICParameters::value(p),
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_accessor);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"accessor_store".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f0709.p() }),
                ),
            );
            // The "holder" slot (data1) in the from-prototype StoreHandler is
            // instead directly the setter function.
            let setter =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                ));
            // As long as this code path is not used for StoreSuperIC the receiver
            // is known to be neither undefined nor null.
            let mode = convert_receiver_mode::kNotNullOrUndefined;
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::CallFunction_TNode_Object(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_StoreICParameters::context(p),
                    setter,
                    mode,
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::value(p),
                )),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_native_data_property);
            Self::HandleStoreICNativeDataProperty(this, p, holder, TNode::<Word32T>::new_T::<Int32T>(handler_word));
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_api_setter);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"api_setter".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6367b.p() }),
                ),
            );
            let function_template_info = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FunctionTemplateInfo(
                &mut CodeAssembler::Cast_T::<HeapObject>(
                    &raw mut (*this).base.base_CodeAssembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let maybe_context =
                Self::LoadHandlerDataField(this, TNode::<DataHandler>::new_T::<StoreHandler>(handler), 2);
            CodeStubAssembler::FastCheck(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::IsNotCleared(this as *mut CodeStubAssembler, maybe_context),
            );
            let context =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NativeContext(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::GetHeapObjectAssumeWeak(this as *mut CodeStubAssembler, maybe_context),
                    rt::EMPTY.as_ptr(),
                ));
            let argc = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 1);
            let caller_context = AccessorAssembler_StoreICParameters::context(p);
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1449::<
                    Int32T,
                    Context,
                    FunctionTemplateInfo,
                    JSAny,
                    Object,
                    Object,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::CallApiCallbackGeneric,
                    TNode::<Object>::new_T::<NativeContext>(context),
                    argc,
                    caller_context,
                    function_template_info,
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::value(p),
                ),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_store_global_proxy);
            {
                let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
                let _direct_exit = rt::guard(&raw mut direct_exit);
                // StoreGlobalIC_PropertyCellCase doesn't properly handle private names
                // but they are not expected here anyway.
                Self::StoreGlobalIC_PropertyCellCase(
                    this,
                    <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_PropertyCell(&mut CodeAssembler::Cast_T::<
                        HeapObject,
                    >(
                        &raw mut (*this).base.base_CodeAssembler,
                        holder,
                        rt::EMPTY.as_ptr(),
                    )),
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
    pub handler: TNode<StoreHandler>,
    pub p: *const AccessorAssembler_StoreICParameters,
    pub miss: *mut CodeAssemblerLabel,
}

impl AccessorAssembler_HandleStoreICProtoHandler_Lambda_2033 {
    #[inline]
    pub unsafe fn call(this: *const Self, code_handler: TNode<Code>) {
        // This is either element store or transitioning element store.
        rt::local!(if_element_store, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_element_store,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_element_store = rt::guard(if_element_store);
        rt::local!(if_transitioning_element_store, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_transitioning_element_store,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_transitioning_element_store = rt::guard(if_transitioning_element_store);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsStoreHandler0Map(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<Map>(CodeStubAssembler::LoadMap(
                    (*this).this_ as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<StoreHandler>((*this).handler),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f58cb.p() }),
            )),
            if_element_store,
            if_transitioning_element_store,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, if_element_store);
        CodeAssembler::compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_4754f::<
            JSAny,
            Object,
            Object,
            TaggedIndex,
            HeapObject,
        >(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            &StoreWithVectorDescriptor::new().base.base,
            code_handler,
            TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context((*this).p)),
            AccessorAssembler_StoreICParameters::receiver((*this).p),
            AccessorAssembler_StoreICParameters::name((*this).p),
            AccessorAssembler_StoreICParameters::value((*this).p),
            AccessorAssembler_StoreICParameters::slot((*this).p),
            AccessorAssembler_StoreICParameters::vector((*this).p),
        );
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, if_transitioning_element_store);
        let maybe_transition_map = AccessorAssembler::LoadHandlerDataField(
            (*this).this_,
            TNode::<DataHandler>::new_T::<StoreHandler>((*this).handler),
            1,
        );
        let transition_map =
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<HeapObject>(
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDeprecatedMap(
                (*this).this_ as *mut CodeStubAssembler,
                transition_map,
            )),
            (*this).miss,
            goto_hint::kNone,
        );
        CodeAssembler::compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_aa325::<
            JSAny,
            Map,
            Object,
            TaggedIndex,
            HeapObject,
        >(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            &StoreTransitionDescriptor::new().base.base,
            code_handler,
            TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context((*this).p)),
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
    pub unsafe fn call(this: *const Self, properties: TNode<NameDictionary>, name_index: TNode<IntPtrT>) {
        let details = CodeStubAssembler::LoadDetailsByKeyIndex_T::<
            NameDictionary,
            { NameDictionary::kEntryDetailsIndex },
        >((*this).this_ as *mut CodeStubAssembler, properties, name_index);
        // Check that the property is a writable data property (no accessor).
        let kTypeAndReadOnlyMask =
            BitField_DisposableStackState_0_1::base_kMask_b80cf as i32 | PropertyDetails::kAttributesReadOnlyMask;
        const { assert!(property_kind::kData == 0) };
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord32(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(details),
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
        proxy: TNode<JSProxy>,
        miss: *mut CodeAssemblerLabel,
        support_elements: AccessorAssembler_ElementSupport,
    ) {
        rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_index,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_index = rt::guard(var_index);
        rt::local!(var_unique, TypedCodeAssemblerVariable<Name>);
        TypedCodeAssemblerVariable::<Name>::ctor::<{ PhiMachineRepresentationOf_Name }>(
            var_unique,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_unique = rt::guard(var_unique);
        rt::local!(if_index, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_index, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_index = rt::guard(if_index);
        rt::local!(if_unique_name, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_unique_name,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_unique_name = rt::guard(if_unique_name);
        rt::local!(to_name_failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            to_name_failed,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _to_name_failed = rt::guard(to_name_failed);
        if support_elements == Self::kSupportElements {
            CodeStubAssembler::TryToName(
                this as *mut CodeStubAssembler,
                AccessorAssembler_StoreICParameters::name(p),
                if_index,
                var_index,
                if_unique_name,
                var_unique,
                to_name_failed,
                std::ptr::null_mut::<CodeAssemblerLabel>(),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_unique_name);
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<JSProxy, Name, Object, JSAny, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ProxySetProperty,
                TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                proxy,
                TypedCodeAssemblerVariable::<Name>::value(var_unique),
                AccessorAssembler_StoreICParameters::value(p),
                AccessorAssembler_StoreICParameters::receiver(p),
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_StoreICParameters::value(p),
            );
            // The index case is handled earlier by the runtime.
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_index);
            // TODO(mslekova): introduce TryToName that doesn't try to compute
            // the intptr index value
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, to_name_failed);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, to_name_failed);
            CodeAssembler::TailCallRuntime_TNode_JSProxy_732c(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kSetPropertyWithReceiver,
                TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                proxy,
                AccessorAssembler_StoreICParameters::name(p),
                AccessorAssembler_StoreICParameters::value(p),
                AccessorAssembler_StoreICParameters::receiver(p),
            );
        } else {
            let name = CodeAssembler::CallBuiltin::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ToName,
                TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                AccessorAssembler_StoreICParameters::name(p),
            );
            CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<JSProxy, Object, Object, JSAny>(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ProxySetProperty,
                TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                proxy,
                name,
                AccessorAssembler_StoreICParameters::value(p),
                AccessorAssembler_StoreICParameters::receiver(p),
            );
        }
    }

    pub unsafe fn HandleStoreICSmiHandlerCase(
        this: *mut Self,
        handler_word: TNode<Word32T>,
        holder: TNode<JSObject>,
        value: TNode<Object>,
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
        let field_representation = CodeStubAssembler::DecodeWord32::<
            { base_kShift_45334 },
            { BitField_Kind_17_3::base_kMask_7c6a8 },
        >(this as *mut CodeStubAssembler, handler_word);
        rt::local!(if_smi_field, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_smi_field,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_smi_field = rt::guard(if_smi_field);
        rt::local!(if_double_field, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_double_field,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_double_field = rt::guard(if_double_field);
        rt::local!(if_heap_object_field, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_heap_object_field,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_heap_object_field = rt::guard(if_heap_object_field);
        rt::local!(if_tagged_field, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_tagged_field,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_tagged_field = rt::guard(if_tagged_field);
        let mut case_values: [i32; 3] =
            [Representation::kTagged as i32, Representation::kHeapObject as i32, Representation::kSmi as i32];
        let mut case_labels: [*mut CodeAssemblerLabel; 3] = [if_tagged_field, if_heap_object_field, if_smi_field];
        CodeAssembler::Switch(
            &raw mut (*this).base.base_CodeAssembler,
            field_representation.to_Node_ptr(),
            if_double_field,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            3,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_tagged_field);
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
            __Cr_optional_15d95::<TNode<Float64T>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            Representation::Tagged(),
            mode,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_heap_object_field);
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
            __Cr_optional_15d95::<TNode<Float64T>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            Representation::HeapObject(),
            mode,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_smi_field);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"smi field checks".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_04c17.p() }),
            ),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(value),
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
            __Cr_optional_15d95::<TNode<Float64T>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            Representation::Smi(),
            mode,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_double_field);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"double field checks".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aef4b.p() }),
            ),
        );
        // V8_ENABLE_UNDEFINED_DOUBLE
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
            __Cr_optional_15d95::<TNode<Float64T>>::__Cr_new_T_389_124fd(double_value),
            Representation::Double(),
            mode,
            miss,
        );
    }

    pub unsafe fn CheckHeapObjectTypeMatchesDescriptor(
        this: *mut Self,
        handler_word: TNode<Word32T>,
        holder: TNode<JSObject>,
        value: TNode<Object>,
        mode: AccessorAssembler_StoreICMode,
        bailout: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(value),
            )),
            bailout,
            goto_hint::kNone,
        );
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        match mode {
            accessor_assembler_store_ic_mode::kDefault => {
                // Skip field type check in favor of constant value check when storing
                // to constant field.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::DecodeWord32::<
                            { base_kShift_185f4 },
                            { BitField_Kind_0_4::base_kMask_4043b },
                        >(
                            this as *mut CodeStubAssembler, handler_word
                        )),
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            store_handler_kind::kConstField,
                        )),
                    )),
                    done,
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
            TNode::<WordT>::new_T::<UintPtrT>(CodeStubAssembler::DecodeWordFromWord32::<
                { base_kShift_1b599 },
                { BitField_u32_6_10::base_kMask_f88c1 },
            >(this as *mut CodeStubAssembler, handler_word)),
        );
        let field_type = Self::LoadDescriptorValueOrFieldType(
            this,
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode::<HeapObject>::new_T::<JSObject>(holder)),
            descriptor,
        );
        let kAnyType = FieldType::Any().base.base.ptr();
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(field_type),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(CodeAssembler::BitcastWordToTagged(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kAnyType as isize,
                    )),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6f866.p() }),
            )),
            done,
            goto_hint::kNone,
        );
        // Check that value type matches the field type.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<Map>(CodeStubAssembler::LoadMap(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                            Object,
                        >(
                            &raw mut (*this).base.base_CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        )),
                    )),
                )),
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(field_type),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_47350.p() }),
            )),
            done,
            bailout,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
    }

    /// Double fields store double values in a mutable box, where stores are
    /// writes into this box rather than HeapNumber assignment.
    pub unsafe fn CheckDescriptorConsidersNumbersMutable(
        this: *mut Self,
        handler_word: TNode<Word32T>,
        holder: TNode<JSObject>,
        bailout: *mut CodeAssemblerLabel,
    ) {
        // We have to check that the representation is Double. Checking the value
        // (either in the field or being assigned) is not enough, as we could have
        // transitioned to Tagged but still be holding a HeapNumber, which would no
        // longer be allowed to be mutable.

        // TODO(leszeks): We could skip the representation check in favor of a
        // constant value check in HandleStoreFieldAndReturn here, but then
        // HandleStoreFieldAndReturn would need an IsHeapNumber check in case both the
        // representation changed and the value is no longer a HeapNumber.
        let descriptor_entry = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(CodeStubAssembler::DecodeWordFromWord32::<
                { base_kShift_1b599 },
                { BitField_u32_6_10::base_kMask_f88c1 },
            >(this as *mut CodeStubAssembler, handler_word)),
        );
        let descriptors = CodeStubAssembler::LoadMapDescriptors(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode::<HeapObject>::new_T::<JSObject>(holder)),
        );
        let details = CodeStubAssembler::LoadDetailsByDescriptorEntry_TNode_IntPtrT(
            this as *mut CodeStubAssembler,
            descriptors,
            descriptor_entry,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsEqualInWord32::<
                { BitField_u32_6_3::base_kMask_9ccf6 },
                6,
                3,
                { BitField_u32_6_3::base_kMax_af863 },
                { base_kShift_1b599 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(details),
                Representation::kDouble,
            )),
            bailout,
            goto_hint::kNone,
        );
    }

    pub unsafe fn GotoIfNotSameNumberBitPattern(
        this: *mut Self,
        left: TNode<Float64T>,
        right: TNode<Float64T>,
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
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word64Equal(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word64T>::new_T::<Int64T>(CodeAssembler::BitcastFloat64ToInt64(
                        &raw mut (*this).base.base_CodeAssembler,
                        left,
                    )),
                    TNode::<Word64T>::new_T::<Int64T>(CodeAssembler::BitcastFloat64ToInt64(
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
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(lhs_hi),
                    TNode::<Word32T>::new_T::<Uint32T>(rhs_hi),
                )),
                miss,
                goto_hint::kNone,
            );
            let lhs_lo = CodeAssembler::Float64ExtractLowWord32(&raw mut (*this).base.base_CodeAssembler, left);
            let rhs_lo = CodeAssembler::Float64ExtractLowWord32(&raw mut (*this).base.base_CodeAssembler, right);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(lhs_lo),
                    TNode::<Word32T>::new_T::<Uint32T>(rhs_lo),
                )),
                miss,
                goto_hint::kNone,
            );
        }
    }

    pub unsafe fn HandleStoreFieldAndReturn(
        this: *mut Self,
        handler_word: TNode<Word32T>,
        mut holder: TNode<JSObject>,
        value: TNode<Object>,
        mut double_value: __Cr_optional_15d95<TNode<Float64T>>,
        representation: Representation,
        mode: AccessorAssembler_StoreICMode,
        miss: *mut CodeAssemblerLabel,
    ) {
        let store_value_as_double = representation.IsDouble();
        let mut maybe_initializing_store = false;
        match mode {
            // This might or might not be an initializing store; but this direction
            // (setting maybe_initializing_store to true) is fine.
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
        let is_inobject = CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
            { BitField_bool_16_1::base_kMask_9e95b },
        >(this as *mut CodeStubAssembler, handler_word);
        let mut property_storage: TNode<HeapObject> = {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<HeapObject>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<HeapObject>>);
            __Cr_function_7c2b3::<TNode<HeapObject>>::__Cr_ctor_Lambda_void_Lambda_647_5eddc(
                t_1.p(),
                AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2444 { holder: &raw mut holder },
            );
            CodeStubAssembler::Select::<HeapObject, { PhiMachineRepresentationOf_HeapObject }>(
                this as *mut CodeStubAssembler,
                is_inobject,
                t_1.live(),
                {
                    __Cr_function_7c2b3::<TNode<HeapObject>>::__Cr_ctor_Lambda_void_Lambda_647_31c43(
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
        let offset_in_words = CodeStubAssembler::DecodeWordFromWord32::<
            { base_kShift_195f7 },
            { BitField_u32_20_11::base_kMask_7e9d4 },
        >(this as *mut CodeStubAssembler, handler_word);
        let mut offset = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(CodeStubAssembler::TimesTaggedSize_TNode_UintPtrT(
                this as *mut CodeStubAssembler,
                offset_in_words,
            )),
        );
        // For Double fields, we want to mutate the current double-value
        // field rather than changing it to point at a new HeapNumber.
        if store_value_as_double {
            rt::local!(actual_property_storage, TypedCodeAssemblerVariable<HeapObject>);
            TypedCodeAssemblerVariable::<HeapObject>::ctor_T::<{ PhiMachineRepresentationOf_HeapObject }>(
                actual_property_storage,
                property_storage,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _actual_property_storage = rt::guard(actual_property_storage);
            rt::local!(actual_offset, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
                actual_offset,
                offset,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _actual_offset = rt::guard(actual_offset);
            rt::local!(property_and_offset_ready, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                property_and_offset_ready,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _property_and_offset_ready = rt::guard(property_and_offset_ready);
            // Store the double value directly into the mutable HeapNumber.
            let field = CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
                this as *mut CodeStubAssembler,
                property_storage,
                offset,
            );
            TypedCodeAssemblerVariable::<HeapObject>::op_assign(
                actual_property_storage,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    field,
                    rt::EMPTY.as_ptr(),
                )),
            );
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                actual_offset,
                CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    offset_of!(HeapNumber, value_) as isize,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, property_and_offset_ready);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, property_and_offset_ready);
            property_storage = TypedCodeAssemblerVariable::<HeapObject>::value(actual_property_storage);
            offset = TypedCodeAssemblerVariable::<IntPtrT>::value(actual_offset);
        }
        // Do constant value check if necessary. In
        // StoreICMode::kDefineNamedOwnInLiteral, we can store to const fields without
        // invalidating the constness because the freshly created literal object is
        // not yet observable.
        rt::local!(do_store, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(do_store, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _do_store = rt::guard(do_store);
        match mode {
            accessor_assembler_store_ic_mode::kDefineNamedOwnInLiteral => {
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, do_store);
            }
            accessor_assembler_store_ic_mode::kDefault
            | accessor_assembler_store_ic_mode::kDefineNamedOwn
            | accessor_assembler_store_ic_mode::kDefineKeyedOwn => {
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::DecodeWord32::<
                            { base_kShift_185f4 },
                            { BitField_Kind_0_4::base_kMask_4043b },
                        >(
                            this as *mut CodeStubAssembler, handler_word
                        )),
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            store_handler_kind::kConstField,
                        )),
                    )),
                    do_store,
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
                        *__Cr_optional_15d95::<TNode<Float64T>>::__Cr_op_deref_67575(&raw mut double_value),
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
                        TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                            this as *mut CodeStubAssembler,
                            TNode::<Union_Smi_Object_aab6>::new_T::<Object>(current_value),
                            TNode::<Union_Smi_Object_aab6>::new_T::<Object>(value),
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, do_store);
        // Do the store.
        if store_value_as_double {
            CodeStubAssembler::StoreObjectFieldNoWriteBarrier_TNode_IntPtrT::<
                Float64T,
                { internal_MachineRepresentationOf_8e5b1::<Float64T>::internal_value_1c25c },
            >(
                this as *mut CodeStubAssembler,
                property_storage,
                offset,
                *__Cr_optional_15d95::<TNode<Float64T>>::__Cr_op_deref_67575(&raw mut double_value),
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
            let value_smi =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                ));
            CodeStubAssembler::StoreObjectFieldNoWriteBarrier_TNode_IntPtrT::<
                Smi,
                { internal_MachineRepresentationOf_01265::<Smi>::value },
            >(this as *mut CodeStubAssembler, property_storage, offset, value_smi);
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
    pub holder: *mut TNode<JSObject>,
}

impl AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2444 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSObject> { *(*this).holder }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2445 {
    pub this_: *mut AccessorAssembler,
    pub holder: *mut TNode<JSObject>,
}

impl AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2445 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<HeapObject> {
        CodeStubAssembler::LoadFastProperties(
            (*this).this_ as *mut CodeStubAssembler,
            TNode::<JSReceiver>::new_T::<JSObject>(*(*this).holder),
            true,
        )
    }
}

impl AccessorAssembler {
    /// Extends properties backing store by JSObject::kFieldsAdded elements,
    /// returns updated properties backing store.
    pub unsafe fn ExtendPropertiesBackingStore(
        this: *mut Self,
        object: TNode<HeapObject>,
        index: TNode<IntPtrT>,
    ) -> TNode<PropertyArray> {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"[ Extend storage".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0e5f1.p() }),
            ),
        );
        rt::local!(var_properties, TypedCodeAssemblerVariable<HeapObject>);
        TypedCodeAssemblerVariable::<HeapObject>::ctor::<{ PhiMachineRepresentationOf_HeapObject }>(
            var_properties,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_properties = rt::guard(var_properties);
        rt::local!(var_encoded_hash, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor::<{ PhiMachineRepresentationOf }>(
            var_encoded_hash,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_encoded_hash = rt::guard(var_encoded_hash);
        rt::local!(var_length, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_length,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_length = rt::guard(var_length);
        let properties = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            object,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
        );
        rt::local!(if_smi_hash, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_smi_hash,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_smi_hash = rt::guard(if_smi_hash);
        rt::local!(if_property_array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_property_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_property_array = rt::guard(if_property_array);
        rt::local!(extend_store, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            extend_store,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _extend_store = rt::guard(extend_store);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(properties),
            )),
            if_smi_hash,
            if_property_array,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_smi_hash);
        let hash = CodeStubAssembler::SmiToInt32(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                properties,
                rt::EMPTY.as_ptr(),
            )),
        );
        let encoded_hash = CodeAssembler::Word32Shl_TNode_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            hash,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, base_kShift_f0bc7),
        );
        TypedCodeAssemblerVariable::<Int32T>::op_assign(var_encoded_hash, encoded_hash);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_length,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
        TypedCodeAssemblerVariable::<HeapObject>::op_assign(
            var_properties,
            TNode::<HeapObject>::new_T::<ReadOnly<FixedArray>>(CodeStubAssembler::EmptyFixedArrayConstant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, extend_store);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_property_array);
        TypedCodeAssemblerVariable::<HeapObject>::op_assign(
            var_properties,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                properties,
                rt::EMPTY.as_ptr(),
            )),
        );
        let length_and_hash_int32 = CodeStubAssembler::LoadAndUntagToWord32ObjectField(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<HeapObject>::value(var_properties),
            offset_of!(PropertyArray, length_and_hash_) as i32,
        );
        TypedCodeAssemblerVariable::<Int32T>::op_assign(
            var_encoded_hash,
            CodeAssembler::Word32And_TNode_Int32T(
                &raw mut (*this).base.base_CodeAssembler,
                length_and_hash_int32,
                CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    BitField_i32_10_20::base_kMask_7f76e as i32,
                ),
            ),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_length,
            CodeAssembler::ChangeInt32ToIntPtr(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32And_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    length_and_hash_int32,
                    CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        BitField_i32_0_10::base_kMask_8d526 as i32,
                    ),
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, extend_store);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, extend_store);
        {
            rt::local!(var_new_properties, TypedCodeAssemblerVariable<HeapObject>);
            TypedCodeAssemblerVariable::<HeapObject>::ctor_T::<{ PhiMachineRepresentationOf_HeapObject }>(
                var_new_properties,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_properties),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_new_properties = rt::guard(var_new_properties);
            rt::local!(done, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _done = rt::guard(done);
            // Previous property deletion could have left behind unused backing store
            // capacity even for a map that think it doesn't have any unused fields.
            // Perform a bounds check to see if we actually have to grow the array.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(index),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeStubAssembler::ParameterToIntPtr_TNode_IntPtrT(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_length),
                    )),
                )),
                done,
                goto_hint::kNone,
            );
            let delta = CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                JSObject::kFieldsAdded as isize,
            );
            let new_capacity = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_length),
                delta,
            );
            // Grow properties array.
            // The size of a new properties backing store is guaranteed to be small
            // enough that the new backing store will be allocated in new space.
            let new_properties = CodeStubAssembler::AllocatePropertyArray(this as *mut CodeStubAssembler, new_capacity);
            TypedCodeAssemblerVariable::<HeapObject>::op_assign(
                var_new_properties,
                TNode::<HeapObject>::new_T::<PropertyArray>(new_properties),
            );
            CodeStubAssembler::FillPropertyArrayWithUndefined(
                this as *mut CodeStubAssembler,
                new_properties,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_length),
                new_capacity,
            );
            // |new_properties| is guaranteed to be in new space, so we can skip
            // the write barrier.
            CodeStubAssembler::CopyPropertyArrayValues(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_properties),
                new_properties,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_length),
                SKIP_WRITE_BARRIER,
                StrongAlias::<DestroySourceTag, bool>::base_new_T_68e01(true),
            );
            let new_capacity_int32 =
                CodeStubAssembler::TruncateIntPtrToInt32(this as *mut CodeStubAssembler, new_capacity);
            let new_length_and_hash_int32 = CodeAssembler::Word32Or_TNode_Int32T(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<Int32T>::value(var_encoded_hash),
                new_capacity_int32,
            );
            CodeStubAssembler::StoreObjectField(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<PropertyArray>(new_properties),
                offset_of!(PropertyArray, length_and_hash_) as i32,
                CodeStubAssembler::SmiFromInt32(this as *mut CodeStubAssembler, new_length_and_hash_int32),
            );
            CodeStubAssembler::StoreObjectField_TNode_Object(
                this as *mut CodeStubAssembler,
                object,
                offset_of!(JSObject, base.properties_or_hash_) as i32,
                TNode::<Object>::new_T::<PropertyArray>(new_properties),
            );
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"] Extend storage".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_705c4.p() }),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_PropertyArray(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_new_properties),
                rt::EMPTY.as_ptr(),
            ))
        }
    }

    pub unsafe fn EmitFastElementsBoundsCheck(
        this: *mut Self,
        object: TNode<JSObject>,
        elements: TNode<FixedArrayBase>,
        intptr_index: TNode<IntPtrT>,
        is_jsarray_condition: TNode<BoolT>,
        miss: *mut CodeAssemblerLabel,
    ) {
        rt::local!(var_length, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_length,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_length = rt::guard(var_length);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Fast elements bounds check".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7aab9.p() }),
            ),
        );
        rt::local!(if_array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_array, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_array = rt::guard(if_array);
        rt::local!(length_loaded, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            length_loaded,
            &raw mut (*this).base.base_CodeAssembler,
            var_length as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _length_loaded = rt::guard(length_loaded);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(is_jsarray_condition),
            if_array,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_length,
            CodeStubAssembler::LoadFixedArrayBaseLength(this as *mut CodeStubAssembler, elements),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, length_loaded);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_array);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_length,
            CodeStubAssembler::PositiveSmiUntag(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadFastJSArrayLength(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<JSObject, true>>::to_TNode_JSArray(
                        &mut CodeAssembler::Cast_T::<JSObject>(
                            &raw mut (*this).base.base_CodeAssembler,
                            object,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, length_loaded);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, length_loaded);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(intptr_index),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_length)),
            )),
            miss,
            goto_hint::kNone,
        );
    }

    pub unsafe fn EmitElementLoad(
        this: *mut Self,
        object: TNode<HeapObject>,
        elements_kind: TNode<Word32T>,
        intptr_index: TNode<IntPtrT>,
        is_jsarray_condition: TNode<BoolT>,
        if_hole: *mut CodeAssemblerLabel,
        rebox_double: *mut CodeAssemblerLabel,
        var_double_value: *mut TypedCodeAssemblerVariable<Float64T>,
        unimplemented_elements_kind: *mut CodeAssemblerLabel,
        out_of_bounds: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        access_mode: AccessorAssembler_LoadAccessMode,
    ) {
        rt::local!(if_rab_gsab_typed_array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_rab_gsab_typed_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_typed_array = rt::guard(if_rab_gsab_typed_array);
        rt::local!(if_typed_array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_typed_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_typed_array = rt::guard(if_typed_array);
        rt::local!(if_fast, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_fast, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_fast = rt::guard(if_fast);
        rt::local!(if_fast_packed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_fast_packed,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast_packed = rt::guard(if_fast_packed);
        rt::local!(if_fast_holey, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_fast_holey,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast_holey = rt::guard(if_fast_holey);
        rt::local!(if_fast_double, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_fast_double,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast_double = rt::guard(if_fast_double);
        rt::local!(if_fast_holey_double, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_fast_holey_double,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast_holey_double = rt::guard(if_fast_holey_double);
        rt::local!(if_nonfast, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_nonfast,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_nonfast = rt::guard(if_nonfast);
        rt::local!(if_dictionary, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_dictionary,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_dictionary = rt::guard(if_dictionary);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32GreaterThan(
                &raw mut (*this).base.base_CodeAssembler,
                elements_kind,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND as i32,
                )),
            )),
            if_nonfast,
            if_fast,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_fast);
        {
            let elements = TorqueGeneratedExportedMacrosAssembler::LoadJSObjectElements(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSObject(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            );
            Self::EmitFastElementsBoundsCheck(
                this,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSObject(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
                elements,
                intptr_index,
                is_jsarray_condition,
                out_of_bounds,
            );
            // Handled by if_fast_packed.
            // Handled by if_fast_holey.
            // Handled by if_fast_double.
            // Handled by if_fast_holey_double.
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
            // FAST_{SMI,}_ELEMENTS
            // FAST_HOLEY_{SMI,}_ELEMENTS
            // PACKED_DOUBLE_ELEMENTS
            // HOLEY_DOUBLE_ELEMENTS
            let mut labels: [*mut CodeAssemblerLabel; 12] = [
                if_fast_packed,
                if_fast_packed,
                if_fast_packed,
                if_fast_packed,
                if_fast_packed,
                if_fast_holey,
                if_fast_holey,
                if_fast_holey,
                if_fast_holey,
                if_fast_holey,
                if_fast_double,
                if_fast_holey_double,
            ];
            CodeAssembler::Switch(
                &raw mut (*this).base.base_CodeAssembler,
                elements_kind.to_Node_ptr(),
                unimplemented_elements_kind,
                &raw mut kinds as *const i32,
                &raw mut labels as *mut *mut CodeAssemblerLabel,
                rt::len(&raw const kinds),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_fast_packed);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"fast packed elements".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_30d6e.p() }),
                ),
            );
            {
                let mut t_1 = rt::room!(CodeAssembler_CheckedNode<FixedArrayBase, true>);
                ExitPoint::Return(
                    exit_point,
                    if access_mode == accessor_assembler_load_access_mode::kHas {
                        TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                            this as *mut CodeStubAssembler,
                        ))
                    } else {
                        t_1 = CodeAssembler::Cast_T::<FixedArrayBase>(
                            &raw mut (*this).base.base_CodeAssembler,
                            elements,
                            rt::EMPTY.as_ptr(),
                        );
                        CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
                            this as *mut CodeStubAssembler,
                            <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedArray(&raw mut t_1),
                            intptr_index,
                            0,
                        )
                    },
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_fast_holey);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"fast holey elements".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e1742.p() }),
                ),
            );
            let element = CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
                    FixedArrayBase,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    elements,
                    rt::EMPTY.as_ptr(),
                )),
                intptr_index,
                0,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<Object>(element),
                    TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<TheHole>>(CodeStubAssembler::TheHoleConstant(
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
                    TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                        this as *mut CodeStubAssembler,
                    ))
                } else {
                    element
                },
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_fast_double);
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
                    TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            } else {
                TypedCodeAssemblerVariable::<Float64T>::op_assign(
                    var_double_value,
                    CodeStubAssembler::LoadFixedDoubleArrayElement(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedDoubleArray(
                            &mut CodeAssembler::Cast_T::<FixedArrayBase>(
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
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_fast_holey_double);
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
                    <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedDoubleArray(
                        &mut CodeAssembler::Cast_T::<FixedArrayBase>(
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
                    TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            } else {
                TypedCodeAssemblerVariable::<Float64T>::op_assign(
                    var_double_value,
                    CodeStubAssembler::LoadFixedDoubleArrayElement(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedDoubleArray(
                            &mut CodeAssembler::Cast_T::<FixedArrayBase>(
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_nonfast);
        {
            rt::local!(uint8_elements, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                uint8_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _uint8_elements = rt::guard(uint8_elements);
            rt::local!(int8_elements, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                int8_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _int8_elements = rt::guard(int8_elements);
            rt::local!(uint16_elements, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                uint16_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _uint16_elements = rt::guard(uint16_elements);
            rt::local!(int16_elements, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                int16_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _int16_elements = rt::guard(int16_elements);
            rt::local!(uint32_elements, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                uint32_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _uint32_elements = rt::guard(uint32_elements);
            rt::local!(int32_elements, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                int32_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _int32_elements = rt::guard(int32_elements);
            rt::local!(float32_elements, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                float32_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _float32_elements = rt::guard(float32_elements);
            rt::local!(float64_elements, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                float64_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _float64_elements = rt::guard(float64_elements);
            rt::local!(bigint64_elements, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                bigint64_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _bigint64_elements = rt::guard(bigint64_elements);
            rt::local!(biguint64_elements, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                biguint64_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _biguint64_elements = rt::guard(biguint64_elements);
            rt::local!(float16_elements, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                float16_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _float16_elements = rt::guard(float16_elements);
            const { assert!(LAST_ELEMENTS_KIND as i32 == LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) };
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32GreaterThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    elements_kind,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
                    )),
                )),
                if_rab_gsab_typed_array,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32GreaterThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    elements_kind,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
                    )),
                )),
                if_typed_array,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    elements_kind,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        DICTIONARY_ELEMENTS as i32,
                    )),
                )),
                if_dictionary,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, unimplemented_elements_kind);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_dictionary);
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
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThan(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            JSObject::kMaxElementIndex as isize,
                        )),
                        TNode::<WordT>::new_T::<IntPtrT>(intptr_index),
                    )),
                    out_of_bounds,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(intptr_index),
                        TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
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
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSObject(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            );
            let value = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::BasicLoadNumberDictionaryElement(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_NumberDictionary(
                    &mut CodeAssembler::Cast_T::<FixedArrayBase>(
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
                    TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                        this as *mut CodeStubAssembler,
                    ))
                } else {
                    value
                },
            );
            {
                rt::local!(data_ptr, TypedCodeAssemblerVariable<RawPtrT>);
                TypedCodeAssemblerVariable::<RawPtrT>::ctor::<{ PhiMachineRepresentationOf_RawPtrT }>(
                    data_ptr,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _data_ptr = rt::guard(data_ptr);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rab_gsab_typed_array);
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
                    rt::local!(variable_length, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        variable_length,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _variable_length = rt::guard(variable_length);
                    rt::local!(normal, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        normal,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _normal = rt::guard(normal);
                    rt::local!(length_check_ok, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        length_check_ok,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _length_check_ok = rt::guard(length_check_ok);
                    let array = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSTypedArray(
                        &mut CodeAssembler::Cast_T::<HeapObject>(
                            &raw mut (*this).base.base_CodeAssembler,
                            object,
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    let buffer = CodeStubAssembler::LoadJSArrayBufferViewBuffer(
                        this as *mut CodeStubAssembler,
                        TNode::<JSArrayBufferView>::new_T::<JSTypedArray>(array),
                    );
                    // Bounds check (incl. detachedness check).
                    let length = CodeStubAssembler::LoadVariableLengthJSTypedArrayLength(
                        this as *mut CodeStubAssembler,
                        array,
                        buffer,
                        typed_array_access_mode::kRead,
                        miss,
                        __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                    );
                    CodeAssembler::Branch_TNode_IntegralT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThan(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode::<WordT>::new_T::<IntPtrT>(intptr_index),
                            TNode::<WordT>::new_T::<UintPtrT>(length),
                        )),
                        length_check_ok,
                        out_of_bounds,
                        branch_hint::kNone,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, length_check_ok);
                    if access_mode == accessor_assembler_load_access_mode::kHas {
                        ExitPoint::Return(
                            exit_point,
                            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                                this as *mut CodeStubAssembler,
                            )),
                        );
                    } else {
                        TypedCodeAssemblerVariable::<RawPtrT>::op_assign(
                            data_ptr,
                            CodeStubAssembler::LoadJSTypedArrayDataPtr(this as *mut CodeStubAssembler, array),
                        );
                        let mut elements_kind_labels: [*mut CodeAssemblerLabel; 12] = [
                            uint8_elements,
                            uint8_elements,
                            int8_elements,
                            uint16_elements,
                            int16_elements,
                            uint32_elements,
                            int32_elements,
                            float32_elements,
                            float64_elements,
                            bigint64_elements,
                            biguint64_elements,
                            float16_elements,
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
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_typed_array);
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
                    <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSArrayBufferView(
                        &mut CodeAssembler::Cast_T::<HeapObject>(
                            &raw mut (*this).base.base_CodeAssembler,
                            object,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsDetachedBuffer(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        buffer,
                    )),
                    miss,
                    goto_hint::kNone,
                );
                // Bounds check.
                let length = CodeStubAssembler::LoadJSTypedArrayLength(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSTypedArray(&mut CodeAssembler::Cast_T::<
                        HeapObject,
                    >(
                        &raw mut (*this).base.base_CodeAssembler,
                        object,
                        rt::EMPTY.as_ptr(),
                    )),
                    __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                );
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThan(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(intptr_index),
                        TNode::<WordT>::new_T::<UintPtrT>(length),
                    )),
                    out_of_bounds,
                    goto_hint::kNone,
                );
                if access_mode == accessor_assembler_load_access_mode::kHas {
                    ExitPoint::Return(
                        exit_point,
                        TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                            this as *mut CodeStubAssembler,
                        )),
                    );
                } else {
                    TypedCodeAssemblerVariable::<RawPtrT>::op_assign(
                        data_ptr,
                        CodeStubAssembler::LoadJSTypedArrayDataPtr(
                            this as *mut CodeStubAssembler,
                            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSTypedArray(
                                &mut CodeAssembler::Cast_T::<HeapObject>(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    object,
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                    );
                    let mut elements_kind_labels: [*mut CodeAssemblerLabel; 12] = [
                        uint8_elements,
                        uint8_elements,
                        int8_elements,
                        uint16_elements,
                        int16_elements,
                        uint32_elements,
                        int32_elements,
                        float32_elements,
                        float64_elements,
                        bigint64_elements,
                        biguint64_elements,
                        float16_elements,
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
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, uint8_elements);
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"UINT8_ELEMENTS".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_4bd86.p(),
                            }),
                        ),
                    ); // Handles UINT8_CLAMPED_ELEMENTS too.
                    let element = TNode::<Int32T>::new_T::<Uint8T>(CodeAssembler::Load_Uint8T_TNode_WordT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_Node_ptr(),
                        TNode::<WordT>::new_T::<IntPtrT>(intptr_index),
                    ));
                    ExitPoint::Return(
                        exit_point,
                        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                            this as *mut CodeStubAssembler,
                            element,
                        )),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, int8_elements);
                    CodeAssembler::Comment(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler_MessageWithSourceLocation::new(
                            c"INT8_ELEMENTS".as_ptr(),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_98984.p(),
                            }),
                        ),
                    );
                    let element = TNode::<Int32T>::new_T::<Int8T>(CodeAssembler::Load_Int8T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_Node_ptr(),
                        TNode::<WordT>::new_T::<IntPtrT>(intptr_index),
                    ));
                    ExitPoint::Return(
                        exit_point,
                        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                            this as *mut CodeStubAssembler,
                            element,
                        )),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, uint16_elements);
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
                        TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            1,
                        )),
                    );
                    let element = TNode::<Int32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_Node_ptr(),
                        TNode::<WordT>::new_T::<IntPtrT>(index),
                    ));
                    ExitPoint::Return(
                        exit_point,
                        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                            this as *mut CodeStubAssembler,
                            element,
                        )),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, int16_elements);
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
                        TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            1,
                        )),
                    );
                    let element = TNode::<Int32T>::new_T::<Int16T>(CodeAssembler::Load_Int16T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_Node_ptr(),
                        TNode::<WordT>::new_T::<IntPtrT>(index),
                    ));
                    ExitPoint::Return(
                        exit_point,
                        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                            this as *mut CodeStubAssembler,
                            element,
                        )),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, uint32_elements);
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
                        TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            2,
                        )),
                    );
                    let element = CodeAssembler::Load_Uint32T_TNode_WordT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_Node_ptr(),
                        TNode::<WordT>::new_T::<IntPtrT>(index),
                    );
                    ExitPoint::Return(
                        exit_point,
                        TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                            CodeStubAssembler::ChangeUint32ToTagged(this as *mut CodeStubAssembler, element),
                        ),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, int32_elements);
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
                        TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            2,
                        )),
                    );
                    let element = CodeAssembler::Load_Int32T_TNode_WordT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_Node_ptr(),
                        TNode::<WordT>::new_T::<IntPtrT>(index),
                    );
                    ExitPoint::Return(
                        exit_point,
                        TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                            CodeStubAssembler::ChangeInt32ToTagged(this as *mut CodeStubAssembler, element),
                        ),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, float16_elements);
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
                        TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            1,
                        )),
                    );
                    let raw_element = CodeAssembler::Load_Float16RawBitsT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_Node_ptr(),
                        TNode::<WordT>::new_T::<IntPtrT>(index),
                    );
                    TypedCodeAssemblerVariable::<Float64T>::op_assign(
                        var_double_value,
                        CodeStubAssembler::ChangeFloat16ToFloat64(this as *mut CodeStubAssembler, raw_element),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, rebox_double);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, float32_elements);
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
                        TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            2,
                        )),
                    );
                    let element = CodeAssembler::Load_Float32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_Node_ptr(),
                        TNode::<WordT>::new_T::<IntPtrT>(index),
                    );
                    TypedCodeAssemblerVariable::<Float64T>::op_assign(
                        var_double_value,
                        CodeAssembler::ChangeFloat32ToFloat64(&raw mut (*this).base.base_CodeAssembler, element),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, rebox_double);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, float64_elements);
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
                        TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            3,
                        )),
                    );
                    let element = CodeAssembler::Load_Float64T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_Node_ptr(),
                        TNode::<WordT>::new_T::<IntPtrT>(index),
                    );
                    TypedCodeAssemblerVariable::<Float64T>::op_assign(var_double_value, element);
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, rebox_double);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, bigint64_elements);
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
                        TNode::<Object>::new_T::<Numeric>(CodeStubAssembler::LoadFixedTypedArrayElementAsTagged(
                            this as *mut CodeStubAssembler,
                            TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr),
                            CodeAssembler::Unsigned(
                                &raw mut (*this).base.base_CodeAssembler,
                                TNode::<WordT>::new_T::<IntPtrT>(intptr_index),
                            ),
                            BIGINT64_ELEMENTS,
                        )),
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, biguint64_elements);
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
                        TNode::<Object>::new_T::<Numeric>(CodeStubAssembler::LoadFixedTypedArrayElementAsTagged(
                            this as *mut CodeStubAssembler,
                            TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr),
                            CodeAssembler::Unsigned(
                                &raw mut (*this).base.base_CodeAssembler,
                                TNode::<WordT>::new_T::<IntPtrT>(intptr_index),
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
        map: TNode<Map>,
        mut maybe_bitfield3: __Cr_optional_15d95<TNode<Uint32T>>,
    ) {
        rt::local!(is_prototype, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            is_prototype,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_prototype = rt::guard(is_prototype);
        rt::local!(cont, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(cont, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _cont = rt::guard(cont);
        let bitfield3: TNode<Uint32T> = if maybe_bitfield3.__Cr_to_bool_const_b2e93() {
            *__Cr_optional_15d95::<TNode<Uint32T>>::__Cr_value_f7c19(&raw mut maybe_bitfield3)
        } else {
            CodeStubAssembler::LoadMapBitField3(this as *mut CodeStubAssembler, map)
        };
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord32(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(bitfield3),
                BitField_bool_20_1::base_kMask_411ae,
            )),
            is_prototype,
            cont,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_prototype);
        let maybe_prototype_info = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<Map>(map),
            offset_of!(Map, transitions_or_prototype_info_) as i32,
        );
        // If there's no prototype info then there's nothing to invalidate.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(maybe_prototype_info),
            )),
            cont,
            goto_hint::kNone,
        );
        let function = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::invalidate_prototype_chains_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_1647::<Map>(
            &raw mut (*this).base.base_CodeAssembler,
            function.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<Map>>(MachineType::AnyTagged(), map),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, cont);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, cont);
    }

    // KeyedLoadIC_Generic implementation.

    pub unsafe fn GenericElementLoad(
        this: *mut Self,
        lookup_start_object: TNode<JSAnyNotSmi>,
        lookup_start_object_map: TNode<Map>,
        lookup_start_object_instance_type: TNode<Int32T>,
        index: TNode<IntPtrT>,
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
        rt::local!(if_custom, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_custom, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_custom = rt::guard(if_custom);
        rt::local!(if_element_hole, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_element_hole,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_element_hole = rt::guard(if_element_hole);
        rt::local!(if_oob, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_oob, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_oob = rt::guard(if_oob);
        rt::local!(return_undefined, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_undefined,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_undefined = rt::guard(return_undefined);
        // Receivers requiring non-standard element accesses (interceptors, access
        // checks, strings and string wrappers, proxies) are handled in the runtime.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCustomElementsReceiverInstanceType(
                this as *mut CodeStubAssembler,
                lookup_start_object_instance_type,
            )),
            if_custom,
            goto_hint::kNone,
        );
        let elements_kind =
            CodeStubAssembler::LoadMapElementsKind(this as *mut CodeStubAssembler, lookup_start_object_map);
        let is_jsarray_condition =
            CodeStubAssembler::IsJSArrayInstanceType(this as *mut CodeStubAssembler, lookup_start_object_instance_type);
        rt::local!(var_double_value, TypedCodeAssemblerVariable<Float64T>);
        TypedCodeAssemblerVariable::<Float64T>::ctor::<{ PhiMachineRepresentationOf_Float64T }>(
            var_double_value,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_double_value = rt::guard(var_double_value);
        rt::local!(rebox_double, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            rebox_double,
            &raw mut (*this).base.base_CodeAssembler,
            var_double_value as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _rebox_double = rt::guard(rebox_double);
        // Unimplemented elements kinds fall back to a runtime call.
        let unimplemented_elements_kind = slow;
        Self::EmitElementLoad(
            this,
            TNode::<HeapObject>::new_T::<JSAnyNotSmi>(lookup_start_object),
            TNode::<Word32T>::new_T::<Int32T>(elements_kind),
            index,
            is_jsarray_condition,
            if_element_hole,
            rebox_double,
            var_double_value,
            unimplemented_elements_kind,
            if_oob,
            slow,
            &raw mut direct_exit,
            accessor_assembler_load_access_mode::kLoad,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, rebox_double);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<HeapNumber>(CodeStubAssembler::AllocateHeapNumberWithValue(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Float64T>::value(var_double_value),
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_oob);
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSTypedArrayInstanceType(
                this as *mut CodeStubAssembler,
                lookup_start_object_instance_type,
            )),
            return_undefined,
            goto_hint::kNone,
        );
        // Positive OOB indices within elements index range are effectively the same
        // as hole loads. Larger keys and negative keys are named loads.
        if CodeAssembler::Is64(&raw const (*this).base.base_CodeAssembler) {
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(index),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        JSObject::kMaxElementIndex as isize,
                    )),
                )),
                if_element_hole,
                slow,
                branch_hint::kNone,
            );
        } else {
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(index),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                slow,
                if_element_hole,
                branch_hint::kNone,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_element_hole);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"found the hole".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f311e.p() }),
            ),
        );
        Self::BranchIfPrototypesHaveNoElements(this, lookup_start_object_map, return_undefined, slow);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_custom);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"check if string".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a4689.p() }),
            ),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsStringInstanceType(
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
            <CodeAssembler_CheckedNode<JSAnyNotSmi, true>>::to_TNode_String_(
                &mut CodeAssembler::Cast_T::<JSAnyNotSmi>(
                    &raw mut (*this).base.base_CodeAssembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(index),
                TNode::<WordT>::new_T::<IntPtrT>(length),
            )),
            slow,
            goto_hint::kNone,
        );
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<JSAnyNotSmi, IntPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StringCharAt,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
            lookup_start_object,
            index,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_undefined);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                this as *mut CodeStubAssembler,
            )),
        );
    }

    pub unsafe fn GenericPropertyLoad(
        this: *mut Self,
        lookup_start_object: TNode<JSAnyNotSmi>,
        lookup_start_object_map: TNode<Map>,
        lookup_start_object_instance_type: TNode<Int32T>,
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
        rt::local!(if_found_on_lookup_start_object, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_found_on_lookup_start_object,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_found_on_lookup_start_object = rt::guard(if_found_on_lookup_start_object);
        rt::local!(if_property_dictionary, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_property_dictionary,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_property_dictionary = rt::guard(if_property_dictionary);
        rt::local!(lookup_prototype_chain, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            lookup_prototype_chain,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _lookup_prototype_chain = rt::guard(lookup_prototype_chain);
        rt::local!(special_receiver, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            special_receiver,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _special_receiver = rt::guard(special_receiver);
        rt::local!(var_details, TypedCodeAssemblerVariable<Uint32T>);
        TypedCodeAssemblerVariable::<Uint32T>::ctor::<{ PhiMachineRepresentationOf }>(
            var_details,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_details = rt::guard(var_details);
        rt::local!(var_value, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_value,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_value = rt::guard(var_value);
        let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            AccessorAssembler_LoadICParameters::name(p),
            rt::EMPTY.as_ptr(),
        ));
        // Receivers requiring non-standard accesses (interceptors, access
        // checks, strings and string wrappers) are handled in the runtime.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSpecialReceiverInstanceType(
                this as *mut CodeStubAssembler,
                lookup_start_object_instance_type,
            )),
            special_receiver,
            goto_hint::kNone,
        );
        // Check if the lookup_start_object has fast or slow properties.
        let bitfield3 = CodeStubAssembler::LoadMapBitField3(this as *mut CodeStubAssembler, lookup_start_object_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
                { BitField_bool_21_1::base_kMask_2f521 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(bitfield3),
            )),
            if_property_dictionary,
            goto_hint::kNone,
        );
        {
            // Try looking up the property on the lookup_start_object; if unsuccessful,
            // look for a handler in the stub cache.
            let descriptors =
                CodeStubAssembler::LoadMapDescriptors(this as *mut CodeStubAssembler, lookup_start_object_map);
            rt::local!(if_descriptor_found, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_descriptor_found,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_descriptor_found = rt::guard(if_descriptor_found);
            rt::local!(try_stub_cache, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_stub_cache,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_stub_cache = rt::guard(try_stub_cache);
            rt::local!(var_name_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_name_index,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_name_index = rt::guard(var_name_index);
            let notfound: *mut CodeAssemblerLabel =
                if use_stub_cache == Self::kUseStubCache { try_stub_cache } else { lookup_prototype_chain };
            CodeStubAssembler::DescriptorLookup(
                this as *mut CodeStubAssembler,
                name,
                descriptors,
                bitfield3,
                if_descriptor_found,
                var_name_index,
                notfound,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_descriptor_found);
            CodeStubAssembler::LoadPropertyFromFastObject_TypedCodeAssemblerVariable_Uint32T_ptr(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSAnyNotSmi>(lookup_start_object),
                lookup_start_object_map,
                descriptors,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                var_details,
                var_value,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_found_on_lookup_start_object);
            if use_stub_cache == Self::kUseStubCache {
                rt::local!(stub_cache, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    stub_cache,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _stub_cache = rt::guard(stub_cache);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_stub_cache);
                // When there is no feedback vector don't use stub cache.
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                        this as *mut CodeStubAssembler,
                        TNode::<Object>::new_T::<HeapObject>(AccessorAssembler_LoadICParameters::vector(p)),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_f4ca2.p(),
                        }),
                    )),
                    stub_cache,
                    goto_hint::kNone,
                );
                // Fall back to the slow path for private symbols.
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        TNode::<HeapObject>::new_T::<Name>(name),
                    )),
                    slow,
                    lookup_prototype_chain,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, stub_cache);
                CodeAssembler::Comment(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler_MessageWithSourceLocation::new(
                        c"stub cache probe for fast property load".as_ptr(),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_c6784.p(),
                        }),
                    ),
                );
                rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
                TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
                    var_handler,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_handler = rt::guard(var_handler);
                rt::local!(found_handler, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                    found_handler,
                    &raw mut (*this).base.base_CodeAssembler,
                    var_handler as *mut CodeAssemblerVariable,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _found_handler = rt::guard(found_handler);
                rt::local!(stub_cache_miss, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    stub_cache_miss,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _stub_cache_miss = rt::guard(stub_cache_miss);
                Self::TryProbeStubCache(
                    this,
                    Isolate::load_stub_cache(CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler)),
                    TNode::<JSAny>::new_T::<JSAnyNotSmi>(lookup_start_object),
                    lookup_start_object_map,
                    name,
                    found_handler,
                    var_handler,
                    stub_cache_miss,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, found_handler);
                {
                    rt::local!(lazy_p, AccessorAssembler_LazyLoadICParameters);
                    AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, p);
                    let _lazy_p = rt::guard(lazy_p);
                    Self::HandleLoadICHandlerCase(
                        this,
                        lazy_p,
                        TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                        stub_cache_miss,
                        &raw mut direct_exit,
                        accessor_assembler_ic_mode::kNonGlobalIC,
                        on_non_existent::kReturnUndefined,
                        Self::kOnlyProperties,
                        accessor_assembler_load_access_mode::kLoad,
                    );
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, stub_cache_miss);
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
                CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_T_T_T_1417::<
                    JSAny,
                    Name,
                    TaggedIndex,
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kKeyedLoadIC_Miss,
                    TNode::<Object>::new_T::<Context>(AccessorAssembler_LoadICParameters::context(p)),
                    AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p),
                    name,
                    AccessorAssembler_LoadICParameters::slot(p),
                    AccessorAssembler_LoadICParameters::vector(p),
                );
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_property_dictionary);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"dictionary property load".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6f157.p() }),
                ),
            );
            // We checked for LAST_CUSTOM_ELEMENTS_RECEIVER before, which rules out
            // seeing global objects here (which would need special handling).

            rt::local!(var_name_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_name_index,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_name_index_2 = rt::guard(var_name_index);
            rt::local!(dictionary_found, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                dictionary_found,
                &raw mut (*this).base.base_CodeAssembler,
                var_name_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _dictionary_found = rt::guard(dictionary_found);
            let properties =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NameDictionary(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadSlowProperties(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<JSAnyNotSmi, true>>::to_TNode_JSReceiver(
                            &mut CodeAssembler::Cast_T::<JSAnyNotSmi>(
                                &raw mut (*this).base.base_CodeAssembler,
                                lookup_start_object,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                this as *mut CodeStubAssembler,
                properties,
                name,
                dictionary_found,
                var_name_index,
                lookup_prototype_chain,
                CodeStubAssembler::kFindExisting,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, dictionary_found);
            CodeStubAssembler::LoadPropertyFromDictionary_NameDictionary(
                this as *mut CodeStubAssembler,
                properties,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                var_details,
                var_value,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_found_on_lookup_start_object);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_found_on_lookup_start_object);
        let expected_receiver_mode: CodeStubAssembler_ExpectedReceiverMode =
            if AccessorAssembler_LoadICParameters::IsLoadSuperIC(p) {
                CodeStubAssembler::kExpectingAnyReceiver
            } else {
                CodeStubAssembler::kExpectingJSReceiver
            };
        let value =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAnyOrSharedFunctionInfo_JSAnyOrSharedFunctionInfo(
                &mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::CallGetterIfAccessorAndBailoutOnLazyClosures(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable::<Object>::value(var_value),
                        __Cr_optional_15d95::<TNode<JSReceiver>>::__Cr_new_T_389_ccc6f::<JSAnyNotSmi>(
                            &mut CodeAssembler::Cast_T::<JSAnyNotSmi>(
                                &raw mut (*this).base.base_CodeAssembler,
                                lookup_start_object,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_details),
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
            TNode::<Object>::new_T::<JSAnyOrSharedFunctionInfo>(value),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, lookup_prototype_chain);
        {
            rt::local!(var_holder_map, TypedCodeAssemblerVariable<Map>);
            TypedCodeAssemblerVariable::<Map>::ctor::<{ PhiMachineRepresentationOf_Map }>(
                var_holder_map,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_holder_map = rt::guard(var_holder_map);
            rt::local!(var_holder_instance_type, TypedCodeAssemblerVariable<Int32T>);
            TypedCodeAssemblerVariable::<Int32T>::ctor::<{ PhiMachineRepresentationOf }>(
                var_holder_instance_type,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_holder_instance_type = rt::guard(var_holder_instance_type);
            rt::local!(return_undefined, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                return_undefined,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _return_undefined = rt::guard(return_undefined);
            rt::local!(is_private_symbol, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                is_private_symbol,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_private_symbol = rt::guard(is_private_symbol);
            rt::local!(loop_, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
                loop_,
                &raw mut (*this).base.base_CodeAssembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin_: &[
                        var_holder_map as *mut CodeAssemblerVariable,
                        var_holder_instance_type as *mut CodeAssemblerVariable,
                    ] as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 2,
                },
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loop = rt::guard(loop_);
            TypedCodeAssemblerVariable::<Map>::op_assign(var_holder_map, lookup_start_object_map);
            TypedCodeAssemblerVariable::<Int32T>::op_assign(
                var_holder_instance_type,
                lookup_start_object_instance_type,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<HeapObject>::new_T::<Name>(name),
                )),
                is_private_symbol,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loop_);
            {
                // Bailout if it can be an integer indexed exotic case.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSTypedArrayInstanceType(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable::<Int32T>::value(var_holder_instance_type),
                    )),
                    slow,
                    goto_hint::kNone,
                );
                let proto = TNode::<HeapObject>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(
                    CodeStubAssembler::LoadMapPrototype(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable::<Map>::value(var_holder_map),
                    ),
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                        this as *mut CodeStubAssembler,
                        TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(proto),
                        TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(
                            this as *mut CodeStubAssembler,
                        )),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_4d1c6.p(),
                        }),
                    )),
                    return_undefined,
                    goto_hint::kNone,
                );
                let proto_map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, proto);
                let proto_instance_type =
                    CodeStubAssembler::LoadMapInstanceType(this as *mut CodeStubAssembler, proto_map);
                TypedCodeAssemblerVariable::<Map>::op_assign(var_holder_map, proto_map);
                TypedCodeAssemblerVariable::<Int32T>::op_assign(
                    var_holder_instance_type,
                    TNode::<Int32T>::new_T::<Uint16T>(proto_instance_type),
                );
                rt::local!(next_proto, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next_proto,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_proto = rt::guard(next_proto);
                rt::local!(return_value, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                    return_value,
                    &raw mut (*this).base.base_CodeAssembler,
                    var_value as *mut CodeAssemblerVariable,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _return_value = rt::guard(return_value);
                rt::local!(goto_slow, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    goto_slow,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _goto_slow = rt::guard(goto_slow);
                CodeStubAssembler::TryGetOwnProperty(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_LoadICParameters::context(p),
                    AccessorAssembler_LoadICParameters::receiver(p),
                    <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<
                        HeapObject,
                    >(
                        &raw mut (*this).base.base_CodeAssembler,
                        proto,
                        rt::EMPTY.as_ptr(),
                    )),
                    proto_map,
                    TNode::<Int32T>::new_T::<Uint16T>(proto_instance_type),
                    name,
                    return_value,
                    var_value,
                    next_proto,
                    goto_slow,
                    CodeStubAssembler::kExpectingAnyReceiver,
                );
                // This trampoline and the next are required to appease Turbofan's
                // variable merging.
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next_proto);
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, goto_slow);
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, slow);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_value);
                CodeStubAssembler::GotoIfLazyClosure(this as *mut CodeStubAssembler, <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAnyOrSharedFunctionInfo_JSAnyOrSharedFunctionInfo(&mut CodeAssembler::Cast_T::<Object>(&raw mut (*this).base.base_CodeAssembler, TypedCodeAssemblerVariable::<Object>::value(var_value), rt::EMPTY.as_ptr())), slow);
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<Object>::value(var_value),
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_private_symbol);
            // For private names that don't exist on the receiver, we bail
            // to the runtime to throw. For private symbols, we just return
            // undefined.
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsAnyPrivateName(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Name, true>>::to_TNode_Symbol(&mut CodeAssembler::Cast_T::<Name>(
                        &raw mut (*this).base.base_CodeAssembler,
                        name,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                slow,
                return_undefined,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_undefined);
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                    this as *mut CodeStubAssembler,
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, special_receiver);
        // TODO(ishell): Consider supporting WasmObjects.
        // TODO(jkummerow): Consider supporting JSModuleNamespace.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                this as *mut CodeStubAssembler,
                lookup_start_object_instance_type,
                instance_types::JS_PROXY_TYPE as i32,
            )),
            slow,
            goto_hint::kNone,
        );
        // Private field/symbol lookup is not supported.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode::<HeapObject>::new_T::<Name>(name),
            )),
            slow,
            goto_hint::kNone,
        );
        ExitPoint::ReturnCallBuiltin_Builtin_TNode_Context_T_T_T_T_780::<JSAnyNotSmi, Name, JSAny, Smi>(
            &raw mut direct_exit,
            builtin::ProxyGetProperty,
            AccessorAssembler_LoadICParameters::context(p),
            lookup_start_object,
            name,
            AccessorAssembler_LoadICParameters::receiver(p),
            CodeAssembler::compiler_SmiConstant_T_668_8c835(
                &raw mut (*this).base.base_CodeAssembler,
                on_non_existent::kReturnUndefined,
            ),
        );
    }
}

// Stub cache access helpers.

pub type AccessorAssembler_StubCacheTable = i32;
impl AccessorAssembler {
    pub const kPrimary: AccessorAssembler_StubCacheTable = StubCache::kPrimary as i32;
    pub const kSecondary: AccessorAssembler_StubCacheTable = StubCache::kSecondary as i32;

    pub unsafe fn StubCachePrimaryOffset(this: *mut Self, name: TNode<Name>, map: TNode<Map>) -> TNode<IntPtrT> {
        // Compute the hash of the name (use entire hash field).
        let raw_hash_field = TorqueGeneratedExportedMacrosAssembler::LoadNameRawHashField(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            name,
        );
        // Using only the low bits in 64-bit mode is unlikely to increase the
        // risk of collision even if the heap is spread over an area larger than
        // 4Gb (and not at all if it isn't).
        let map_word = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Map>(map),
        );
        let map32 = CodeStubAssembler::TruncateIntPtrToInt32(
            this as *mut CodeStubAssembler,
            CodeAssembler::UncheckedCast::<WordT, IntPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::WordXor(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(map_word),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::WordShr_TNode_IntPtrT(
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
            TNode::<Word32T>::new_T::<Uint32T>(raw_hash_field),
            TNode::<Word32T>::new_T::<Int32T>(map32),
        );
        let mask = ((StubCache::kPrimaryTableSize - 1) << StubCache::kCacheIndexShift) as u32;
        let result = CodeAssembler::ChangeUint32ToWord(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Word32And_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                hash,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    mask as i32,
                )),
            ),
        );
        CodeAssembler::Signed(&raw mut (*this).base.base_CodeAssembler, TNode::<WordT>::new_T::<UintPtrT>(result))
    }

    pub unsafe fn StubCacheSecondaryOffset(this: *mut Self, name: TNode<Name>, map: TNode<Map>) -> TNode<IntPtrT> {
        // See v8::internal::StubCache::SecondaryOffset().

        // Use the seed from the primary cache in the secondary cache.
        let name32 = CodeStubAssembler::TruncateIntPtrToInt32(
            this as *mut CodeStubAssembler,
            CodeAssembler::BitcastTaggedToWord(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Object>::new_T::<Name>(name),
            ),
        );
        let map32 = CodeStubAssembler::TruncateIntPtrToInt32(
            this as *mut CodeStubAssembler,
            CodeAssembler::BitcastTaggedToWord(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Object>::new_T::<Map>(map),
            ),
        );
        // Base the offset on a simple combination of name and map.
        let hash_a = TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Add(
            &raw mut (*this).base.base_CodeAssembler,
            map32,
            name32,
        ));
        let hash_b =
            CodeAssembler::Word32Shr(&raw mut (*this).base.base_CodeAssembler, hash_a, StubCache::kSecondaryTableBits);
        let hash = CodeAssembler::Int32Add_TNode_Word32T(&raw mut (*this).base.base_CodeAssembler, hash_a, hash_b);
        let mask = (StubCache::kSecondaryTableSize - 1) << StubCache::kCacheIndexShift;
        let result = CodeAssembler::ChangeUint32ToWord(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Word32And_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                hash,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    mask,
                )),
            ),
        );
        CodeAssembler::Signed(&raw mut (*this).base.base_CodeAssembler, TNode::<WordT>::new_T::<UintPtrT>(result))
    }

    pub unsafe fn TryProbeStubCacheTable(
        this: *mut Self,
        stub_cache: *mut StubCache,
        table_id: AccessorAssembler_StubCacheTable,
        mut entry_offset: TNode<IntPtrT>,
        name: TNode<Object>,
        map: TNode<Map>,
        if_handler: *mut CodeAssemblerLabel,
        var_handler: *mut TypedCodeAssemblerVariable<MaybeObject>,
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
        const { assert!(0 == offset_of!(StubCache_Entry, key)) };
        let cached_key = CodeAssembler::Load_Object_TNode_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            key_base.to_Node_ptr(),
            TNode::<WordT>::new_T::<IntPtrT>(entry_offset),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(name),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(cached_key),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_966b5.p() }),
            )),
            if_miss,
            goto_hint::kNone,
        );
        // Check that the map in the entry matches.
        let cached_map = CodeAssembler::Load_Object_TNode_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            key_base.to_Node_ptr(),
            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(map),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(cached_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2e8c8.p() }),
            )),
            if_miss,
            goto_hint::kNone,
        );
        let handler = CodeAssembler::ReinterpretCast::<MaybeObject>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Load_MachineType_Node_ptr_Node_ptr(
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
        TypedCodeAssemblerVariable::<MaybeObject>::op_assign(var_handler, handler);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_handler);
    }

    pub unsafe fn TryProbeStubCache(
        this: *mut Self,
        stub_cache: *mut StubCache,
        lookup_start_object: TNode<JSAny>,
        lookup_start_object_map: TNode<Map>,
        name: TNode<Name>,
        if_handler: *mut CodeAssemblerLabel,
        var_handler: *mut TypedCodeAssemblerVariable<MaybeObject>,
        if_miss: *mut CodeAssemblerLabel,
    ) {
        rt::local!(try_secondary, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            try_secondary,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _try_secondary = rt::guard(try_secondary);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _miss = rt::guard(miss);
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
            TNode::<Object>::new_T::<Name>(name),
            lookup_start_object_map,
            if_handler,
            var_handler,
            try_secondary,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_secondary);
        // Probe the secondary table.
        let secondary_offset = Self::StubCacheSecondaryOffset(this, name, lookup_start_object_map);
        Self::TryProbeStubCacheTable(
            this,
            stub_cache,
            Self::kSecondary,
            secondary_offset,
            TNode::<Object>::new_T::<Name>(name),
            lookup_start_object_map,
            if_handler,
            var_handler,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        CodeStubAssembler::IncrementCounter(
            this as *mut CodeStubAssembler,
            Counters::megamorphic_stub_cache_misses(counters),
            1,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_miss);
    }

    // Entry points into private implementation (one per stub).

    /// Specialized LoadIC for inlined bytecode handler, hand-tuned to omit frame
    /// construction on common paths.
    pub unsafe fn LoadIC_BytecodeHandler(
        this: *mut Self,
        p: *const AccessorAssembler_LazyLoadICParameters,
        exit_point: *mut ExitPoint,
    ) {
        // Must be kept in sync with LoadIC.

        // This function is hand-tuned to omit frame construction for common cases,
        // e.g.: monomorphic field and constant loads through smi handlers.
        // Polymorphic ICs with a hit in the first two entries also omit frames.
        // TODO(jgruber): Frame omission is fragile and can be affected by minor
        // changes in control flow and logic. We currently have no way of ensuring
        // that no frame is constructed, so it's easy to break this optimization by
        // accident.
        rt::local!(stub_call, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(stub_call, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _stub_call = rt::guard(stub_call);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        rt::local!(no_feedback, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(no_feedback, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _no_feedback = rt::guard(no_feedback);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<HeapObject>(AccessorAssembler_LazyLoadICParameters::vector(p)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f47d7.p() }),
            )),
            no_feedback,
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
            rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
            TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
                var_handler,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_handler = rt::guard(var_handler);
            rt::local!(try_polymorphic, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_polymorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_polymorphic = rt::guard(try_polymorphic);
            rt::local!(if_handler, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                if_handler,
                &raw mut (*this).base.base_CodeAssembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_handler = rt::guard(if_handler);
            let weak_lookup_start_object_map =
                TNode::<HeapObjectReference>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<Map>(lookup_start_object_map),
                ));
            let feedback = Self::TryMonomorphicCase(
                this,
                AccessorAssembler_LazyLoadICParameters::slot(p),
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LazyLoadICParameters::vector(p),
                    rt::EMPTY.as_ptr(),
                )),
                weak_lookup_start_object_map,
                if_handler,
                var_handler,
                try_polymorphic,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
            Self::HandleLoadICHandlerCase(
                this,
                p,
                TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                miss,
                exit_point,
                accessor_assembler_ic_mode::kNonGlobalIC,
                on_non_existent::kReturnUndefined,
                Self::kOnlyProperties,
                accessor_assembler_load_access_mode::kLoad,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_polymorphic);
            let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
                this as *mut CodeStubAssembler,
                feedback,
                miss,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsWeakFixedArrayMap(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<Map>(CodeStubAssembler::LoadMap(
                        this as *mut CodeStubAssembler,
                        strong_feedback,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_95fa4.p() }),
                )),
                stub_call,
                goto_hint::kNone,
            );
            Self::HandlePolymorphicCase(
                this,
                weak_lookup_start_object_map,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_WeakFixedArray(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    strong_feedback,
                    rt::EMPTY.as_ptr(),
                )),
                if_handler,
                var_handler,
                miss,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, stub_call);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"LoadIC_BytecodeHandler_noninlined".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_feab3.p() }),
            ),
        );
        // Call into the stub that implements the non-inlined parts of LoadIC.
        ExitPoint::ReturnCallBuiltin_Builtin_TNode_Context_T_T_T_T_780::<JSAny, Object, TaggedIndex, HeapObject>(
            exit_point,
            builtin::LoadIC_Noninlined,
            AccessorAssembler_LazyLoadICParameters::context(p),
            AccessorAssembler_LazyLoadICParameters::receiver_and_lookup_start_object(p),
            AccessorAssembler_LazyLoadICParameters::name(p),
            AccessorAssembler_LazyLoadICParameters::slot(p),
            AccessorAssembler_LazyLoadICParameters::vector(p),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, no_feedback);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"LoadIC_BytecodeHandler_nofeedback".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1aa84.p() }),
            ),
        );
        // Call into the stub that implements the non-inlined parts of LoadIC.
        ExitPoint::ReturnCallBuiltin_Builtin_TNode_Context_T_T_T_780::<JSAny, Object, Smi>(
            exit_point,
            builtin::LoadIC_NoFeedback,
            AccessorAssembler_LazyLoadICParameters::context(p),
            AccessorAssembler_LazyLoadICParameters::receiver(p),
            AccessorAssembler_LazyLoadICParameters::name(p),
            CodeAssembler::compiler_SmiConstant_T_668_e27d9(
                &raw mut (*this).base.base_CodeAssembler,
                feedback_slot_kind::kLoadProperty,
            ),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"LoadIC_BytecodeHandler_miss".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d8e8c.p() }),
            ),
        );
        ExitPoint::ReturnCallRuntime::<HeapObject>(
            exit_point,
            Runtime::kLoadIC_Miss,
            AccessorAssembler_LazyLoadICParameters::context(p),
            AccessorAssembler_LazyLoadICParameters::receiver(p),
            AccessorAssembler_LazyLoadICParameters::name(p),
            AccessorAssembler_LazyLoadICParameters::slot(p),
            AccessorAssembler_LazyLoadICParameters::vector(p),
        );
    }

    // Stub generation entry points.

    /// LoadIC contains the full LoadIC logic, while LoadIC_Noninlined contains
    /// logic not inlined into Ignition bytecode handlers.
    pub unsafe fn LoadIC(this: *mut Self, p: *const AccessorAssembler_LoadICParameters) {
        // Must be kept in sync with LoadIC_BytecodeHandler.

        let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
        let _direct_exit = rt::guard(&raw mut direct_exit);
        rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
        TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
            var_handler,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_handler = rt::guard(var_handler);
        rt::local!(if_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(if_handler);
        rt::local!(non_inlined, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(non_inlined, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _non_inlined = rt::guard(non_inlined);
        rt::local!(try_polymorphic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            try_polymorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _try_polymorphic = rt::guard(try_polymorphic);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        let lookup_start_object_map = AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object_map(p);
        // Check monomorphic case.
        let weak_lookup_start_object_map =
            TNode::<HeapObjectReference>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<Map>(lookup_start_object_map),
            ));
        let feedback = Self::TryMonomorphicCase(
            this,
            AccessorAssembler_LoadICParameters::slot(p),
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_LoadICParameters::vector(p),
                rt::EMPTY.as_ptr(),
            )),
            weak_lookup_start_object_map,
            if_handler,
            var_handler,
            try_polymorphic,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
        {
            rt::local!(lazy_p, AccessorAssembler_LazyLoadICParameters);
            AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, p);
            let _lazy_p = rt::guard(lazy_p);
            Self::HandleLoadICHandlerCase(
                this,
                lazy_p,
                TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                miss,
                &raw mut direct_exit,
                accessor_assembler_ic_mode::kNonGlobalIC,
                on_non_existent::kReturnUndefined,
                Self::kOnlyProperties,
                accessor_assembler_load_access_mode::kLoad,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_polymorphic);
        let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
            this as *mut CodeStubAssembler,
            feedback,
            miss,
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsWeakFixedArrayMap(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<Map>(CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    strong_feedback,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e338f.p() }),
            )),
            non_inlined,
            goto_hint::kNone,
        );
        Self::HandlePolymorphicCase(
            this,
            weak_lookup_start_object_map,
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_WeakFixedArray(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                strong_feedback,
                rt::EMPTY.as_ptr(),
            )),
            if_handler,
            var_handler,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, non_inlined);
        Self::LoadIC_Noninlined(
            this,
            p,
            lookup_start_object_map,
            strong_feedback,
            var_handler,
            if_handler,
            miss,
            &raw mut direct_exit,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        ExitPoint::ReturnCallRuntime::<HeapObject>(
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
        rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
        TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
            var_handler,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_handler = rt::guard(var_handler);
        rt::local!(if_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(if_handler);
        rt::local!(no_feedback, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            no_feedback,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _no_feedback = rt::guard(no_feedback);
        rt::local!(non_inlined, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(non_inlined, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _non_inlined = rt::guard(non_inlined);
        rt::local!(try_polymorphic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            try_polymorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _try_polymorphic = rt::guard(try_polymorphic);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<HeapObject>(AccessorAssembler_LoadICParameters::vector(p)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d1c0d.p() }),
            )),
            no_feedback,
            goto_hint::kNone,
        );
        // The lookup start object cannot be a SMI, since it's the home object's
        // prototype, and it's not possible to set SMIs as prototypes.
        let lookup_start_object_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_LoadICParameters::lookup_start_object(p),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDeprecatedMap(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            goto_hint::kNone,
        );
        let weak_lookup_start_object_map =
            TNode::<HeapObjectReference>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<Map>(lookup_start_object_map),
            ));
        let feedback = Self::TryMonomorphicCase(
            this,
            AccessorAssembler_LoadICParameters::slot(p),
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_LoadICParameters::vector(p),
                rt::EMPTY.as_ptr(),
            )),
            weak_lookup_start_object_map,
            if_handler,
            var_handler,
            try_polymorphic,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
        {
            rt::local!(lazy_p, AccessorAssembler_LazyLoadICParameters);
            AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, p);
            let _lazy_p = rt::guard(lazy_p);
            Self::HandleLoadICHandlerCase(
                this,
                lazy_p,
                TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                miss,
                &raw mut direct_exit,
                accessor_assembler_ic_mode::kNonGlobalIC,
                on_non_existent::kReturnUndefined,
                Self::kOnlyProperties,
                accessor_assembler_load_access_mode::kLoad,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, no_feedback);
        Self::LoadSuperIC_NoFeedback(this, p);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_polymorphic);
        let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
            this as *mut CodeStubAssembler,
            feedback,
            miss,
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsWeakFixedArrayMap(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<Map>(CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    strong_feedback,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ed208.p() }),
            )),
            non_inlined,
            goto_hint::kNone,
        );
        Self::HandlePolymorphicCase(
            this,
            weak_lookup_start_object_map,
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_WeakFixedArray(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                strong_feedback,
                rt::EMPTY.as_ptr(),
            )),
            if_handler,
            var_handler,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, non_inlined);
        // LoadIC_Noninlined can be used here, since it handles the
        // lookup_start_object != receiver case gracefully.
        Self::LoadIC_Noninlined(
            this,
            p,
            lookup_start_object_map,
            strong_feedback,
            var_handler,
            if_handler,
            miss,
            &raw mut direct_exit,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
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
        rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
        TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
            var_handler,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_handler = rt::guard(var_handler);
        rt::local!(if_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(if_handler);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        let mut receiver = TNode::<Object>::new_T::<JSAny>(AccessorAssembler_LazyLoadICParameters::receiver(p));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(receiver),
            )),
            miss,
            goto_hint::kNone,
        );
        let map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler::UncheckedCast::<Object, HeapObject>(&raw mut (*this).base.base_CodeAssembler, receiver),
        );
        let weak_map = TNode::<HeapObjectReference>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<Map>(map),
        ));
        Self::TryMonomorphicCase(
            this,
            AccessorAssembler_LazyLoadICParameters::slot(p),
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_LazyLoadICParameters::vector(p),
                rt::EMPTY.as_ptr(),
            )),
            weak_map,
            if_handler,
            var_handler,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
        let offset: TNode<IntPtrT>;
        let holder: TNode<HeapObject>;
        if field_index != Self::kNotSpecifiedFieldIndex {
            // Specified field index.
            // Currently we only support handlers for loading non-double fields with
            // specified location and index.
            let field_offset: i32 = if field_location == accessor_assembler_field_location::kInObject {
                JSObject::kHeaderSize.wrapping_add(field_index.wrapping_mul(kTaggedSize))
            } else {
                PropertyArray::OffsetOfElementAt(field_index)
            };
            let target_handler = LoadHandler::LoadField_i32_bool_bool_InternalIndex(
                field_offset / kTaggedSize,
                field_location == accessor_assembler_field_location::kInObject,
                false,
                InternalIndex::NotFound(),
            );
            let mut mask = Smi::From31BitPattern(
                (BitField_Kind_0_4::base_kMask_cbb72
                    | BitField_bool_17_1::base_kMask_11d7b
                    | BitField_bool_18_1::base_kMask_2aca7
                    | BitField_u32_6_11::base_kMask_e7015) as i32,
            )
            .base
            .ptr()
                | kSmiTagMask as usize;
            if SmiValuesAre31Bits() {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(kSmiShiftSize + kSmiTagSize, 1);
                rt::check!(_cmp, V8_Fatal, c"kSmiShiftSize + kSmiTagSize == 1");
                let handler_word = TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateIntPtrToInt32(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::BitcastTaggedToWordForTagAndSmiBits(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(
                            TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                        ),
                    ),
                ));
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::Word32And_TNode_Word32T(
                            &raw mut (*this).base.base_CodeAssembler,
                            handler_word,
                            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                                &raw mut (*this).base.base_CodeAssembler,
                                mask as i32,
                            )),
                        ),
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            (target_handler.base.ptr() & mask) as i32,
                        )),
                    )),
                    miss,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::WordAnd_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            CodeAssembler::BitcastTaggedToWordForTagAndSmiBits(
                                &raw mut (*this).base.base_CodeAssembler,
                                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(TypedCodeAssemblerVariable::<
                                    MaybeObject,
                                >::value(
                                    var_handler
                                )),
                            ),
                            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, mask as isize),
                        )),
                        TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            (target_handler.base.ptr() & mask) as isize,
                        )),
                    )),
                    miss,
                    goto_hint::kNone,
                );
            }
            offset = CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, field_offset as isize);
            holder = if field_location == accessor_assembler_field_location::kInObject {
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                ))
            } else {
                CodeStubAssembler::LoadFastProperties(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSReceiver(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            receiver,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    true,
                )
            };
        } else {
            // Not specified field index.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                )),
                miss,
                goto_hint::kNone,
            );
            let smi_handler = <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_Smi(
                &mut CodeAssembler::Cast_T::<MaybeObject>(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                    rt::EMPTY.as_ptr(),
                ),
            );
            let handler_word = CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, smi_handler);
            let mut mask = (BitField_Kind_0_4::base_kMask_cbb72 | BitField_bool_18_1::base_kMask_2aca7) as i32;
            // Only check field location if it is not kNotSpecified.
            if field_location != accessor_assembler_field_location::kNotSpecified {
                // For non-double field, the field location must be specified since we
                // have handlers to deal with these situations.
                mask |= BitField_bool_17_1::base_kMask_11d7b as i32;
            }
            // Compute target_handler.
            let target_handler = LoadHandler::LoadField_i32_bool_bool_InternalIndex(
                /* ignored */ 0,
                field_location == accessor_assembler_field_location::kInObject,
                field_kind == accessor_assembler_field_kind::kDouble,
                InternalIndex::NotFound(),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32And_TNode_Int32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        handler_word,
                        CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, mask),
                    )),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        target_handler.value(),
                    )),
                )),
                miss,
                goto_hint::kNone,
            );
            let offset_in_words = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeStubAssembler::DecodeWordFromWord32::<
                    { base_kShift_1b599 },
                    { BitField_u32_6_11::base_kMask_e7015 },
                >(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(handler_word),
                )),
            );
            offset = CodeStubAssembler::TimesTaggedSize_TNode_IntPtrT(this as *mut CodeStubAssembler, offset_in_words);
            if field_location == accessor_assembler_field_location::kInObject {
                holder = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                    Object,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                ));
            } else if field_location == accessor_assembler_field_location::kOutOfObject {
                holder = CodeStubAssembler::LoadFastProperties(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSReceiver(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            receiver,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    true,
                );
            } else {
                let is_inobject = CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
                    { BitField_bool_17_1::base_kMask_11d7b },
                >(
                    this as *mut CodeStubAssembler, TNode::<Word32T>::new_T::<Int32T>(handler_word)
                );
                {
                    rt::temp!(t_1, __Cr_function_7c2b3<TNode<HeapObject>>);
                    rt::temp!(t_2, __Cr_function_7c2b3<TNode<HeapObject>>);
                    __Cr_function_7c2b3::<TNode<HeapObject>>::__Cr_ctor_Lambda_void_Lambda_647_1719c(
                        t_1.p(),
                        AccessorAssembler_LoadIC_Field_Lambda_3606 { this_: this, receiver: &raw mut receiver },
                    );
                    holder = CodeStubAssembler::Select::<HeapObject, { PhiMachineRepresentationOf_HeapObject }>(
                        this as *mut CodeStubAssembler,
                        is_inobject,
                        t_1.live(),
                        {
                            __Cr_function_7c2b3::<TNode<HeapObject>>::__Cr_ctor_Lambda_void_Lambda_647_c0586(
                                t_2.p(),
                                AccessorAssembler_LoadIC_Field_Lambda_3607 { this_: this, receiver: &raw mut receiver },
                            );
                            t_2.live()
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
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<Object>(value),
                )),
                miss,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                miss,
                goto_hint::kNone,
            );
            // Rebox double.
            ExitPoint::Return(
                &raw mut direct_exit,
                TNode::<Object>::new_T::<HeapNumber>(CodeStubAssembler::AllocateHeapNumberWithValue(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::LoadHeapNumberValue(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                            Object,
                        >(
                            &raw mut (*this).base.base_CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        )),
                    ),
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        ExitPoint::ReturnCallRuntime::<HeapObject>(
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
    pub receiver: *mut TNode<Object>,
}

impl AccessorAssembler_LoadIC_Field_Lambda_3606 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> CodeAssembler_CheckedNode<Object, true> {
        CodeAssembler::Cast_T::<Object>(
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
    pub receiver: *mut TNode<Object>,
}

impl AccessorAssembler_LoadIC_Field_Lambda_3607 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<HeapObject> {
        CodeStubAssembler::LoadFastProperties(
            (*this).this_ as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                *(*this).receiver,
                rt::EMPTY.as_ptr(),
            )),
            true,
        )
    }
}

impl AccessorAssembler {
    /// Can be used in the receiver != lookup_start_object case.
    pub unsafe fn LoadIC_Noninlined(
        this: *mut Self,
        p: *const AccessorAssembler_LoadICParameters,
        lookup_start_object_map: TNode<Map>,
        feedback: TNode<HeapObject>,
        var_handler: *mut TypedCodeAssemblerVariable<MaybeObject>,
        if_handler: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
    ) {
        // Not monomorphic -- this cases is handled in the bytecode handler.
        {
            rt::local!(try_megamorphic, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_megamorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_megamorphic = rt::guard(try_megamorphic);
            rt::local!(try_homomorphic, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_homomorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_homomorphic = rt::guard(try_homomorphic);
            rt::local!(try_megadom, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_megadom,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_megadom = rt::guard(try_megadom);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(feedback),
                    TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Symbol>>(
                        CodeStubAssembler::MegamorphicSymbolConstant(this as *mut CodeStubAssembler),
                    ),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fb49e.p() }),
                )),
                try_megamorphic,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsWeakHomomorphicFixedArrayMap(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<Map>(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, feedback)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d1258.p() }),
                )),
                try_homomorphic,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(feedback),
                    TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Symbol>>(
                        CodeStubAssembler::MegaDOMSymbolConstant(this as *mut CodeStubAssembler),
                    ),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a1061.p() }),
                )),
                try_megadom,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, miss);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_megamorphic);
            Self::TryProbeStubCache(
                this,
                Isolate::load_stub_cache(CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler)),
                AccessorAssembler_LoadICParameters::lookup_start_object(p),
                lookup_start_object_map,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LoadICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                )),
                if_handler,
                var_handler,
                miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_homomorphic);
            Self::TryHomomorphicCase(
                this,
                TNode::<Object>::new_T::<JSAny>(AccessorAssembler_LoadICParameters::lookup_start_object(p)),
                lookup_start_object_map,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LoadICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                )),
                TNode::<Object>::new_T::<HeapObject>(AccessorAssembler_LoadICParameters::vector(p)),
                AccessorAssembler_LoadICParameters::slot(p),
                miss,
                exit_point,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_megadom);
            Self::TryMegaDOMCase(
                this,
                AccessorAssembler_LoadICParameters::context(p),
                TNode::<Object>::new_T::<JSAny>(AccessorAssembler_LoadICParameters::lookup_start_object(p)),
                lookup_start_object_map,
                var_handler,
                TNode::<Object>::new_T::<HeapObject>(AccessorAssembler_LoadICParameters::vector(p)),
                AccessorAssembler_LoadICParameters::slot(p),
                miss,
                exit_point,
            );
        }
    }

    pub unsafe fn LoadIC_NoFeedback(
        this: *mut Self,
        p: *const AccessorAssembler_LoadICParameters,
        ic_kind: TNode<Smi>,
    ) {
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        let lookup_start_object =
            TNode::<Object>::new_T::<JSAny>(AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(lookup_start_object),
            )),
            miss,
            goto_hint::kNone,
        );
        let lookup_start_object_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                lookup_start_object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDeprecatedMap(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            goto_hint::kNone,
        );
        {
            // Special case for Function.prototype load, because it's very common
            // for ICs that are only executed once (MyFunc.prototype.foo = ...).
            rt::local!(not_function_prototype, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                not_function_prototype,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _not_function_prototype = rt::guard(not_function_prototype);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsPrototypeString(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_LoadICParameters::name(p),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2ba8e.p() }),
                )),
                not_function_prototype,
                goto_hint::kNone,
            );
            CodeStubAssembler::GotoIfPrototypeRequiresRuntimeLookup(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
                lookup_start_object_map,
                not_function_prototype,
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::LoadJSFunctionPrototype(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            lookup_start_object,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    miss,
                    std::ptr::null_mut::<CodeAssemblerLabel>(),
                    std::ptr::null_mut::<TypedCodeAssemblerVariable<JSAny>>(),
                )),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, not_function_prototype);
        }
        let instance_type =
            CodeStubAssembler::LoadMapInstanceType(this as *mut CodeStubAssembler, lookup_start_object_map);
        Self::GenericPropertyLoad(
            this,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAnyNotSmi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                lookup_start_object,
                rt::EMPTY.as_ptr(),
            )),
            lookup_start_object_map,
            TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            p,
            miss,
            Self::kDontUseStubCache,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_TNode_JSAny_TNode_Objec::<Smi>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kLoadNoFeedbackIC_Miss,
            TNode::<Object>::new_T::<Context>(AccessorAssembler_LoadICParameters::context(p)),
            AccessorAssembler_LoadICParameters::receiver(p),
            AccessorAssembler_LoadICParameters::name(p),
            ic_kind,
        );
    }

    pub unsafe fn LoadSuperIC_NoFeedback(this: *mut Self, p: *const AccessorAssembler_LoadICParameters) {
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        let lookup_start_object =
            TNode::<Object>::new_T::<JSAny>(AccessorAssembler_LoadICParameters::lookup_start_object(p));
        // The lookup start object cannot be a SMI, since it's the home object's
        // prototype, and it's not possible to set SMIs as prototypes.
        let lookup_start_object_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                lookup_start_object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDeprecatedMap(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            goto_hint::kNone,
        );
        let instance_type =
            CodeStubAssembler::LoadMapInstanceType(this as *mut CodeStubAssembler, lookup_start_object_map);
        Self::GenericPropertyLoad(
            this,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAnyNotSmi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                lookup_start_object,
                rt::EMPTY.as_ptr(),
            )),
            lookup_start_object_map,
            TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            p,
            miss,
            Self::kDontUseStubCache,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_TNode_JSAny_T_TNode_Obj::<JSAny>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kLoadWithReceiverNoFeedbackIC_Miss,
            TNode::<Object>::new_T::<Context>(AccessorAssembler_LoadICParameters::context(p)),
            AccessorAssembler_LoadICParameters::receiver(p),
            AccessorAssembler_LoadICParameters::lookup_start_object(p),
            AccessorAssembler_LoadICParameters::name(p),
        );
    }

    pub unsafe fn LoadGlobalIC(
        this: *mut Self,
        maybe_feedback_vector: TNode<HeapObject>,
        lazy_slot: *const __Cr_function_7c2b3<TNode<TaggedIndex>>,
        lazy_context: *const __Cr_function_7c2b3<TNode<Context>>,
        lazy_name: *const __Cr_function_7c2b3<TNode<Name>>,
        typeof_mode: TypeofMode,
        exit_point: *mut ExitPoint,
    ) {
        rt::local!(try_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(try_handler, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _try_handler = rt::guard(try_handler);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        rt::local!(no_feedback, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(no_feedback, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _no_feedback = rt::guard(no_feedback);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<HeapObject>(maybe_feedback_vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dcb71.p() }),
            )),
            no_feedback,
            goto_hint::kNone,
        );
        let slot = __Cr_function_7c2b3::<TNode<TaggedIndex>>::call(lazy_slot);
        let vector =
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_feedback_vector,
                rt::EMPTY.as_ptr(),
            ));
        Self::LoadGlobalIC_TryPropertyCellCase(this, vector, slot, lazy_context, exit_point, try_handler, miss);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_handler);
        Self::LoadGlobalIC_TryHandlerCase(this, vector, slot, lazy_context, lazy_name, typeof_mode, exit_point, miss);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"LoadGlobalIC_MissCase".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b1ab5.p() }),
            ),
        );
        let context = __Cr_function_7c2b3::<TNode<Context>>::call(lazy_context);
        let name = __Cr_function_7c2b3::<TNode<Name>>::call(lazy_name);
        ExitPoint::ReturnCallRuntime_TNode_Name_184c(
            exit_point,
            Runtime::kLoadGlobalIC_Miss,
            context,
            name,
            slot,
            maybe_feedback_vector,
            CodeAssembler::compiler_SmiConstant_T_668_8c835(&raw mut (*this).base.base_CodeAssembler, typeof_mode),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, no_feedback);
        let ic_kind = if typeof_mode == typeof_mode::kInside {
            feedback_slot_kind::kLoadGlobalInsideTypeof
        } else {
            feedback_slot_kind::kLoadGlobalNotInsideTypeof
        } as i32;
        ExitPoint::ReturnCallBuiltin::<Name, Smi>(
            exit_point,
            builtin::LoadGlobalIC_NoFeedback,
            __Cr_function_7c2b3::<TNode<Context>>::call(lazy_context),
            __Cr_function_7c2b3::<TNode<Name>>::call(lazy_name),
            CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, ic_kind),
        );
    }

    // LoadGlobalIC implementation.

    pub unsafe fn LoadGlobalIC_TryPropertyCellCase(
        this: *mut Self,
        vector: TNode<FeedbackVector>,
        slot: TNode<TaggedIndex>,
        lazy_context: *const __Cr_function_7c2b3<TNode<Context>>,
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
        rt::local!(if_lexical_var, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_lexical_var,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_lexical_var = rt::guard(if_lexical_var);
        rt::local!(if_property_cell, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_property_cell,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_property_cell = rt::guard(if_property_cell);
        let maybe_weak_ref =
            CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(this as *mut CodeStubAssembler, vector, slot, 0);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                maybe_weak_ref,
            )),
            if_lexical_var,
            if_property_cell,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_property_cell);
        // This branch also handles the "handler mode": the weak reference is
        // cleared, the feedback extra is the handler. In that case we jump to
        // try_handler. (See FeedbackNexus::ConfigureHandlerMode.)
        let property_cell =
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_PropertyCell(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                    this as *mut CodeStubAssembler,
                    maybe_weak_ref,
                    try_handler,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let value = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<PropertyCell>(property_cell),
            offset_of!(PropertyCell, value_) as i32,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(value),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<PropertyCellHole>>(
                    CodeStubAssembler::PropertyCellHoleConstant(this as *mut CodeStubAssembler),
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e1fa3.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        ExitPoint::Return(exit_point, value);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_lexical_var);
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
            <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<MaybeObject>(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_weak_ref,
                rt::EMPTY.as_ptr(),
            )),
        );
        let context_index = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(CodeStubAssembler::DecodeWord::<
                { base_kShift_185f4 },
                { BitField_u32_0_12::base_kMask_4fe2a },
            >(
                this as *mut CodeStubAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(lexical_handler),
            )),
        );
        let slot_index = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(CodeStubAssembler::DecodeWord::<
                { base_kShift_46c08 },
                { BitField_u32_12_18::base_kMask_70702 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(lexical_handler),
            )),
        );
        let context = __Cr_function_7c2b3::<TNode<Context>>::call(lazy_context);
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
        vector: TNode<FeedbackVector>,
        slot: TNode<TaggedIndex>,
        lazy_context: *const __Cr_function_7c2b3<TNode<Context>>,
        lazy_name: *const __Cr_function_7c2b3<TNode<Name>>,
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
        rt::local!(call_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            call_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_handler = rt::guard(call_handler);
        rt::local!(non_smi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(non_smi, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _non_smi = rt::guard(non_smi);
        let feedback_element = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
            this as *mut CodeStubAssembler,
            vector,
            slot,
            kTaggedSize,
        );
        let handler =
            <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_Object(&mut CodeAssembler::Cast_T::<MaybeObject>(
                &raw mut (*this).base.base_CodeAssembler,
                feedback_element,
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(handler),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Symbol>>(
                    CodeStubAssembler::UninitializedSymbolConstant(this as *mut CodeStubAssembler),
                ),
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
        let context = __Cr_function_7c2b3::<TNode<Context>>::call(lazy_context);
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let receiver =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSGlobalProxy(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    Context::GLOBAL_PROXY_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let global = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode::<Context>::new_T::<NativeContext>(native_context),
                Context::EXTENSION_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        rt::local!(lazy_p, AccessorAssembler_LazyLoadICParameters);
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Context>>);
            rt::temp!(t_4, __Cr_function_7c2b3<TNode<Name>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<TaggedIndex>>);
            __Cr_function_7c2b3::<TNode<Context>>::__Cr_ctor_Lambda_void_Lambda_647_6ac14(
                t_1.p(),
                AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3843 { context },
            );
            Self::MakeLazyLoadICParameters(
                lazy_p,
                this,
                t_1.live(),
                TNode::<JSAny>::new_T::<JSGlobalProxy>(receiver),
                {
                    __Cr_function_7c2b3::<TNode<Object>>::ctor_function_fn_void(t_2.p(), {
                        *t_4.p() = __Cr_function_7c2b3::<TNode<Name>>::__Cr_new_function_fn_ref_44b63(lazy_name);
                        t_4.live()
                    });
                    t_2.live()
                },
                {
                    __Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_ctor_Lambda_void_Lambda_647_cb9d4(
                        t_3.p(),
                        AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3844 { slot },
                    );
                    t_3.live()
                },
                TNode::<HeapObject>::new_T::<FeedbackVector>(vector),
                __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_T_389_124fd(global),
            );
        }
        let _lazy_p = rt::guard(lazy_p);
        Self::HandleLoadICHandlerCase(
            this,
            lazy_p,
            TNode::<MaybeObject>::new_T::<Object>(handler),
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
    pub context: TNode<Context>,
}

impl AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3843 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3844 {
    pub slot: TNode<TaggedIndex>,
}

impl AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3844 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> { (*this).slot }
}

impl AccessorAssembler {
    /// This is a copy of ScriptContextTable::Lookup. They should be kept in sync.
    pub unsafe fn ScriptContextTableLookup(
        this: *mut Self,
        name: TNode<Name>,
        native_context: TNode<NativeContext>,
        found_hole: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) {
        let script_context_table =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_ScriptContextTable_ScriptContextTable(
                &mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        TNode::<Context>::new_T::<NativeContext>(native_context),
                        Context::SCRIPT_CONTEXT_TABLE_INDEX as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
        rt::local!(context_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            context_index,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, -1),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _context_index = rt::guard(context_index);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            loop_,
            &raw mut (*this).base.base_CodeAssembler,
            context_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        let num_script_contexts = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::LoadObjectField_Uint32T(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<ScriptContextTable>(script_context_table),
                    offset_of!(ScriptContextTable, length_) as i32,
                )),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loop_);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            context_index,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(context_index),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
            ),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(context_index)),
                TNode::<WordT>::new_T::<IntPtrT>(num_script_contexts),
            )),
            not_found,
            goto_hint::kNone,
        );
        let script_context = CodeStubAssembler::LoadArrayElement_ScriptContextTable_IntPtrT(
            this as *mut CodeStubAssembler,
            script_context_table,
            TypedCodeAssemblerVariable::<IntPtrT>::value(context_index),
            0,
        );
        let scope_info =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_ScopeInfo(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    script_context,
                    Context::SCOPE_INFO_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let context_local_index =
            CodeStubAssembler::IndexOfLocalName(this as *mut CodeStubAssembler, scope_info, name, loop_);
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsTdzHole(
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
        context: TNode<Context>,
        name: TNode<Object>,
        smi_typeof_mode: TNode<Smi>,
    ) {
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        rt::local!(regular_load, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            regular_load,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _regular_load = rt::guard(regular_load);
        rt::local!(throw_reference_error, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            throw_reference_error,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _throw_reference_error = rt::guard(throw_reference_error);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsString(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    name,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            regular_load,
            goto_hint::kNone,
        );
        Self::ScriptContextTableLookup(
            this,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                name,
                rt::EMPTY.as_ptr(),
            )),
            native_context,
            throw_reference_error,
            regular_load,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, throw_reference_error);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kThrowReferenceError,
                TNode::<Object>::new_T::<Context>(context),
                name,
            ),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, regular_load);
        let global_object = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSGlobalObject_JSGlobalObject(
            &mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    Context::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_1481::<JSGlobalObject, Object, Smi>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::LoadIC_NoFeedback,
            TNode::<Object>::new_T::<Context>(context),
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
        rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
        TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
            var_handler,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_handler = rt::guard(var_handler);
        rt::local!(if_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(if_handler);
        rt::local!(try_polymorphic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            try_polymorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_polymorphic = rt::guard(try_polymorphic);
        rt::local!(try_megamorphic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            try_megamorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_megamorphic = rt::guard(try_megamorphic);
        rt::local!(try_uninitialized, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            try_uninitialized,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_uninitialized = rt::guard(try_uninitialized);
        rt::local!(try_polymorphic_name, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            try_polymorphic_name,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_polymorphic_name = rt::guard(try_polymorphic_name);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        rt::local!(generic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(generic, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _generic = rt::guard(generic);
        let lookup_start_object_map = AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object_map(p);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDeprecatedMap(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            goto_hint::kNone,
        );
        Self::TryEnumeratedKeyedLoad(this, p, lookup_start_object_map, &raw mut direct_exit);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<HeapObject>(AccessorAssembler_LoadICParameters::vector(p)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7825a.p() }),
            )),
            generic,
            goto_hint::kNone,
        );
        // Check monomorphic case.
        let weak_lookup_start_object_map =
            TNode::<HeapObjectReference>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<Map>(lookup_start_object_map),
            ));
        let feedback = Self::TryMonomorphicCase(
            this,
            AccessorAssembler_LoadICParameters::slot(p),
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_LoadICParameters::vector(p),
                rt::EMPTY.as_ptr(),
            )),
            weak_lookup_start_object_map,
            if_handler,
            var_handler,
            try_polymorphic,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
        {
            rt::local!(lazy_p, AccessorAssembler_LazyLoadICParameters);
            AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, p);
            let _lazy_p = rt::guard(lazy_p);
            Self::HandleLoadICHandlerCase(
                this,
                lazy_p,
                TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                miss,
                &raw mut direct_exit,
                accessor_assembler_ic_mode::kNonGlobalIC,
                on_non_existent::kReturnUndefined,
                Self::kSupportElements,
                access_mode,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_polymorphic);
        let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
            this as *mut CodeStubAssembler,
            feedback,
            miss,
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsWeakFixedArrayMap(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<Map>(CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    strong_feedback,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6559f.p() }),
            )),
            try_megamorphic,
            goto_hint::kNone,
        );
        Self::HandlePolymorphicCase(
            this,
            weak_lookup_start_object_map,
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_WeakFixedArray(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                strong_feedback,
                rt::EMPTY.as_ptr(),
            )),
            if_handler,
            var_handler,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_megamorphic);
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(strong_feedback),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Symbol>>(
                    CodeStubAssembler::MegamorphicSymbolConstant(this as *mut CodeStubAssembler),
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3a7c1.p() }),
            )),
            generic,
            try_uninitialized,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, generic);
        // TODO(jkummerow): Inline this? Or some of it?
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<JSAny, Object, TaggedIndex, HeapObject>(
            &raw mut (*this).base.base_CodeAssembler,
            if access_mode == accessor_assembler_load_access_mode::kLoad {
                builtin::KeyedLoadIC_Megamorphic
            } else {
                builtin::KeyedHasIC_Megamorphic
            },
            TNode::<Object>::new_T::<Context>(AccessorAssembler_LoadICParameters::context(p)),
            AccessorAssembler_LoadICParameters::receiver(p),
            AccessorAssembler_LoadICParameters::name(p),
            AccessorAssembler_LoadICParameters::slot(p),
            AccessorAssembler_LoadICParameters::vector(p),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_uninitialized);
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(strong_feedback),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Symbol>>(
                    CodeStubAssembler::UninitializedSymbolConstant(this as *mut CodeStubAssembler),
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f7ed6.p() }),
            )),
            miss,
            try_polymorphic_name,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_polymorphic_name);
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
            rt::local!(var_name, TypedCodeAssemblerVariable<Name>);
            TypedCodeAssemblerVariable::<Name>::ctor::<{ PhiMachineRepresentationOf_Name }>(
                var_name,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_name = rt::guard(var_name);
            rt::local!(if_polymorphic_name, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_polymorphic_name,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_polymorphic_name = rt::guard(if_polymorphic_name);
            rt::local!(feedback_matches, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                feedback_matches,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _feedback_matches = rt::guard(feedback_matches);
            rt::local!(if_internalized, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_internalized,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_internalized = rt::guard(if_internalized);
            rt::local!(if_notinternalized, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_notinternalized,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_notinternalized = rt::guard(if_notinternalized);
            // Fast-case: The recorded {feedback} matches the {name}.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(strong_feedback),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Object>(AccessorAssembler_LoadICParameters::name(p)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2e6f4.p() }),
                )),
                feedback_matches,
                goto_hint::kNone,
            );
            {
                // Try to internalize the {name} if it isn't already.
                rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
                TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                    var_index,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_index = rt::guard(var_index);
                CodeStubAssembler::TryToName(
                    this as *mut CodeStubAssembler,
                    AccessorAssembler_LoadICParameters::name(p),
                    miss,
                    var_index,
                    if_internalized,
                    var_name,
                    miss,
                    if_notinternalized,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_internalized);
            // The {var_name} now contains a unique name.
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(strong_feedback),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Name>(TypedCodeAssemblerVariable::<Name>::value(var_name)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c7de1.p() }),
                )),
                if_polymorphic_name,
                miss,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_notinternalized);
            {
                rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
                TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                    var_index,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_index_2 = rt::guard(var_index);
                CodeStubAssembler::TryInternalizeString(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_LoadICParameters::name(p),
                        rt::EMPTY.as_ptr(),
                    )),
                    miss,
                    var_index,
                    if_internalized,
                    var_name,
                    miss,
                    miss,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, feedback_matches);
            TypedCodeAssemblerVariable::<Name>::op_assign(
                var_name,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_LoadICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_polymorphic_name);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_polymorphic_name);
            // If the name comparison succeeded, we know we have a weak fixed array
            // with at least one map/handler pair.
            CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<JSAny, Name, TaggedIndex, HeapObject>(
                &raw mut (*this).base.base_CodeAssembler,
                if access_mode == accessor_assembler_load_access_mode::kLoad {
                    builtin::KeyedLoadIC_PolymorphicName
                } else {
                    builtin::KeyedHasIC_PolymorphicName
                },
                TNode::<Object>::new_T::<Context>(AccessorAssembler_LoadICParameters::context(p)),
                AccessorAssembler_LoadICParameters::receiver(p),
                TypedCodeAssemblerVariable::<Name>::value(var_name),
                AccessorAssembler_LoadICParameters::slot(p),
                AccessorAssembler_LoadICParameters::vector(p),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"KeyedLoadIC_miss".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2f60a.p() }),
            ),
        );
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_T_T_1417::<JSAny, TaggedIndex, HeapObject>(
            &raw mut (*this).base.base_CodeAssembler,
            if access_mode == accessor_assembler_load_access_mode::kLoad {
                Runtime::kKeyedLoadIC_Miss
            } else {
                Runtime::kKeyedHasIC_Miss
            },
            TNode::<Object>::new_T::<Context>(AccessorAssembler_LoadICParameters::context(p)),
            AccessorAssembler_LoadICParameters::receiver(p),
            AccessorAssembler_LoadICParameters::name(p),
            AccessorAssembler_LoadICParameters::slot(p),
            AccessorAssembler_LoadICParameters::vector(p),
        );
    }

    pub unsafe fn KeyedLoadICGeneric(this: *mut Self, p: *const AccessorAssembler_LoadICParameters) {
        rt::local!(var_name, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
            var_name,
            AccessorAssembler_LoadICParameters::name(p),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_name = rt::guard(var_name);
        rt::local!(if_runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_runtime, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_runtime = rt::guard(if_runtime);
        let lookup_start_object =
            TNode::<Object>::new_T::<JSAny>(AccessorAssembler_LoadICParameters::lookup_start_object(p));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(lookup_start_object),
            )),
            if_runtime,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNullOrUndefined(
                this as *mut CodeStubAssembler,
                lookup_start_object,
            )),
            if_runtime,
            goto_hint::kNone,
        );
        {
            rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_index,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_index = rt::guard(var_index);
            rt::local!(var_unique, TypedCodeAssemblerVariable<Name>);
            TypedCodeAssemblerVariable::<Name>::ctor::<{ PhiMachineRepresentationOf_Name }>(
                var_unique,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_unique = rt::guard(var_unique);
            rt::local!(if_index, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_index,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_index = rt::guard(if_index);
            rt::local!(if_unique_name, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                if_unique_name,
                &raw mut (*this).base.base_CodeAssembler,
                var_name as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_unique_name = rt::guard(if_unique_name);
            rt::local!(if_notunique, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_notunique,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_notunique = rt::guard(if_notunique);
            rt::local!(if_other, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(if_other, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
            let _if_other = rt::guard(if_other);
            CodeStubAssembler::TryToName(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Object>::value(var_name),
                if_index,
                var_index,
                if_unique_name,
                var_unique,
                if_other,
                if_notunique,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_unique_name);
            let pp = AccessorAssembler_LoadICParameters::new(
                p,
                TNode::<Object>::new_T::<Name>(TypedCodeAssemblerVariable::<Name>::value(var_unique)),
            );
            let lookup_start_object_map = CodeStubAssembler::LoadMap(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
            );
            Self::GenericPropertyLoad(
                this,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAnyNotSmi(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
                lookup_start_object_map,
                TNode::<Int32T>::new_T::<Uint16T>(CodeStubAssembler::LoadMapInstanceType(
                    this as *mut CodeStubAssembler,
                    lookup_start_object_map,
                )),
                &raw const pp,
                if_runtime,
                Self::kUseStubCache,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_other);
            TypedCodeAssemblerVariable::<Object>::op_assign(
                var_name,
                CodeAssembler::CallBuiltin::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::ToName,
                    TNode::<Object>::new_T::<Context>(AccessorAssembler_LoadICParameters::context(p)),
                    TypedCodeAssemblerVariable::<Object>::value(var_name),
                ),
            );
            CodeStubAssembler::TryToName(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Object>::value(var_name),
                if_index,
                var_index,
                if_unique_name,
                var_unique,
                if_runtime,
                if_notunique,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_notunique);
            if FlagValues::internalize_on_the_fly.to_bool() {
                // Ideally we could return undefined directly here if the name is not
                // found in the string table, i.e. it was never internalized, but that
                // invariant doesn't hold with named property interceptors (at this
                // point), so we take the {if_runtime} path instead.
                rt::local!(if_in_string_table, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_in_string_table,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_in_string_table = rt::guard(if_in_string_table);
                CodeStubAssembler::TryInternalizeString(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Object>::value(var_name),
                        rt::EMPTY.as_ptr(),
                    )),
                    if_index,
                    var_index,
                    if_in_string_table,
                    var_unique,
                    if_runtime,
                    if_runtime,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_in_string_table);
                // TODO(bmeurer): We currently use a version of GenericPropertyLoad
                // here, where we don't try to probe the megamorphic stub cache
                // after successfully internalizing the incoming string. Past
                // experiments with this have shown that it causes too much traffic
                // on the stub cache. We may want to re-evaluate that in the future.
                let pp = AccessorAssembler_LoadICParameters::new(
                    p,
                    TNode::<Object>::new_T::<Name>(TypedCodeAssemblerVariable::<Name>::value(var_unique)),
                );
                let lookup_start_object_map = CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            lookup_start_object,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                Self::GenericPropertyLoad(
                    this,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAnyNotSmi(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            lookup_start_object,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    lookup_start_object_map,
                    TNode::<Int32T>::new_T::<Uint16T>(CodeStubAssembler::LoadMapInstanceType(
                        this as *mut CodeStubAssembler,
                        lookup_start_object_map,
                    )),
                    &raw const pp,
                    if_runtime,
                    Self::kDontUseStubCache,
                );
            } else {
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_runtime);
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_index);
            let lookup_start_object_map = CodeStubAssembler::LoadMap(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
            );
            Self::GenericElementLoad(
                this,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAnyNotSmi(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
                lookup_start_object_map,
                TNode::<Int32T>::new_T::<Uint16T>(CodeStubAssembler::LoadMapInstanceType(
                    this as *mut CodeStubAssembler,
                    lookup_start_object_map,
                )),
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
                if_runtime,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_runtime);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"KeyedLoadGeneric_slow".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9f4b9.p() }),
            ),
        );
        // TODO(jkummerow): Should we use the GetProperty TF stub instead?
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_1417::<JSAny>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kGetProperty,
            TNode::<Object>::new_T::<Context>(AccessorAssembler_LoadICParameters::context(p)),
            AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p),
            TypedCodeAssemblerVariable::<Object>::value(var_name),
        );
    }

    pub unsafe fn KeyedLoadICPolymorphicName(
        this: *mut Self,
        p: *const AccessorAssembler_LoadICParameters,
        access_mode: AccessorAssembler_LoadAccessMode,
    ) {
        rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
        TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
            var_handler,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_handler = rt::guard(var_handler);
        rt::local!(if_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(if_handler);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        let lookup_start_object_map = AccessorAssembler_LoadICParameters::lookup_start_object_map(p);
        let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            AccessorAssembler_LoadICParameters::name(p),
            rt::EMPTY.as_ptr(),
        ));
        let vector =
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_LoadICParameters::vector(p),
                rt::EMPTY.as_ptr(),
            ));
        let slot = AccessorAssembler_LoadICParameters::slot(p);
        let context = AccessorAssembler_LoadICParameters::context(p);
        // When we get here, we know that the {name} matches the recorded
        // feedback name in the {vector} and can safely be used for the
        // LoadIC handler logic below.
        // Check if we have a matching handler for the {lookup_start_object_map}.
        let feedback_element = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
            this as *mut CodeStubAssembler,
            vector,
            slot,
            kTaggedSize,
        );
        let array =
            <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_WeakFixedArray(&mut CodeAssembler::Cast_T::<
                MaybeObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                feedback_element,
                rt::EMPTY.as_ptr(),
            ));
        Self::HandlePolymorphicCase(
            this,
            TNode::<HeapObjectReference>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<Map>(lookup_start_object_map),
            )),
            array,
            if_handler,
            var_handler,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
        {
            let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
            let _direct_exit = rt::guard(&raw mut direct_exit);
            rt::local!(lazy_p, AccessorAssembler_LazyLoadICParameters);
            AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, p);
            let _lazy_p = rt::guard(lazy_p);
            Self::HandleLoadICHandlerCase(
                this,
                lazy_p,
                TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                miss,
                &raw mut direct_exit,
                accessor_assembler_ic_mode::kNonGlobalIC,
                on_non_existent::kReturnUndefined,
                Self::kOnlyProperties,
                access_mode,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"KeyedLoadIC_miss".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d6ee5.p() }),
            ),
        );
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_T_T_T_1417::<JSAny, Name, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_CodeAssembler,
            if access_mode == accessor_assembler_load_access_mode::kLoad {
                Runtime::kKeyedLoadIC_Miss
            } else {
                Runtime::kKeyedHasIC_Miss
            },
            TNode::<Object>::new_T::<Context>(context),
            AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(p),
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn StoreIC(this: *mut Self, p: *const AccessorAssembler_StoreICParameters) {
        rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
        TypedCodeAssemblerVariable::<MaybeObject>::ctor_T::<{ PhiMachineRepresentationOf_MaybeObject }>(
            var_handler,
            CodeAssembler::ReinterpretCast::<MaybeObject>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0).to_Node_ptr(),
            ),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_handler = rt::guard(var_handler);
        rt::local!(if_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(if_handler);
        rt::local!(if_handler_from_stub_cache, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            if_handler_from_stub_cache,
            &raw mut (*this).base.base_CodeAssembler,
            var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_handler_from_stub_cache = rt::guard(if_handler_from_stub_cache);
        rt::local!(try_polymorphic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            try_polymorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_polymorphic = rt::guard(try_polymorphic);
        rt::local!(try_megamorphic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            try_megamorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_megamorphic = rt::guard(try_megamorphic);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        rt::local!(no_feedback, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(no_feedback, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _no_feedback = rt::guard(no_feedback);
        let receiver_map = AccessorAssembler_StoreICParameters::receiver_map(p);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDeprecatedMap(
                this as *mut CodeStubAssembler,
                receiver_map,
            )),
            miss,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<HeapObject>(AccessorAssembler_StoreICParameters::vector(p)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_14042.p() }),
            )),
            no_feedback,
            goto_hint::kNone,
        );
        // Check monomorphic case.
        let weak_receiver_map = TNode::<HeapObjectReference>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<Map>(receiver_map),
        ));
        let feedback = Self::TryMonomorphicCase(
            this,
            AccessorAssembler_StoreICParameters::slot(p),
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_StoreICParameters::vector(p),
                rt::EMPTY.as_ptr(),
            )),
            weak_receiver_map,
            if_handler,
            var_handler,
            try_polymorphic,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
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
            TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
            miss,
            accessor_assembler_ic_mode::kNonGlobalIC,
            Self::kOnlyProperties,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_polymorphic);
        let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
            this as *mut CodeStubAssembler,
            feedback,
            miss,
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsWeakFixedArrayMap(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<Map>(CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    strong_feedback,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_62dc4.p() }),
            )),
            try_megamorphic,
            goto_hint::kNone,
        );
        Self::HandlePolymorphicCase(
            this,
            weak_receiver_map,
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_WeakFixedArray(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                strong_feedback,
                rt::EMPTY.as_ptr(),
            )),
            if_handler,
            var_handler,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_megamorphic);
        // Check megamorphic case.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(strong_feedback),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Symbol>>(
                    CodeStubAssembler::MegamorphicSymbolConstant(this as *mut CodeStubAssembler),
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e697a.p() }),
            )),
            miss,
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
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_StoreICParameters::name(p),
                rt::EMPTY.as_ptr(),
            )),
            if_handler,
            var_handler,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, no_feedback);
        // TODO(v8:12548): refactor SetNamedIC as a subclass of StoreIC, which can
        // be called here and below when !p->IsDefineNamedOwn().
        let builtin: Builtin = if AccessorAssembler_StoreICParameters::IsAnyDefineNamedOwn(p) {
            builtin::DefineNamedOwnIC_NoFeedback
        } else {
            builtin::StoreIC_NoFeedback
        };
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_1481::<JSAny, Object, Object>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin,
            TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
            AccessorAssembler_StoreICParameters::receiver(p),
            AccessorAssembler_StoreICParameters::name(p),
            AccessorAssembler_StoreICParameters::value(p),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        let runtime: Runtime_FunctionId = if AccessorAssembler_StoreICParameters::IsAnyDefineNamedOwn(p) {
            Runtime::kDefineNamedOwnIC_Miss
        } else {
            Runtime::kStoreIC_Miss
        };
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_TNode_Object_T_T_T_TNod::<TaggedIndex, HeapObject, JSAny>(
            &raw mut (*this).base.base_CodeAssembler,
            runtime,
            TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
            AccessorAssembler_StoreICParameters::value(p),
            AccessorAssembler_StoreICParameters::slot(p),
            AccessorAssembler_StoreICParameters::vector(p),
            AccessorAssembler_StoreICParameters::receiver(p),
            AccessorAssembler_StoreICParameters::name(p),
        );
    }

    pub unsafe fn StoreGlobalIC(this: *mut Self, pp: *const AccessorAssembler_StoreICParameters) {
        rt::local!(no_feedback, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(no_feedback, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _no_feedback = rt::guard(no_feedback);
        rt::local!(if_lexical_var, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_lexical_var,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_lexical_var = rt::guard(if_lexical_var);
        rt::local!(if_heapobject, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_heapobject,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_heapobject = rt::guard(if_heapobject);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<HeapObject>(AccessorAssembler_StoreICParameters::vector(pp)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2208f.p() }),
            )),
            no_feedback,
            goto_hint::kNone,
        );
        let maybe_weak_ref = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                AccessorAssembler_StoreICParameters::vector(pp),
                rt::EMPTY.as_ptr(),
            )),
            AccessorAssembler_StoreICParameters::slot(pp),
            0,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                maybe_weak_ref,
            )),
            if_lexical_var,
            if_heapobject,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_heapobject);
        {
            rt::local!(try_handler, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_handler,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_handler = rt::guard(try_handler);
            rt::local!(miss, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
            let _miss = rt::guard(miss);
            // This branch also handles the "handler mode": the weak reference is
            // cleared, the feedback extra is the handler. In that case we jump to
            // try_handler. (See FeedbackNexus::ConfigureHandlerMode.)
            let property_cell =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_PropertyCell(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                        this as *mut CodeStubAssembler,
                        maybe_weak_ref,
                        try_handler,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            let mut direct_exit = ExitPoint::new(this as *mut CodeStubAssembler);
            let _direct_exit = rt::guard(&raw mut direct_exit);
            Self::StoreGlobalIC_PropertyCellCase(
                this,
                property_cell,
                AccessorAssembler_StoreICParameters::value(pp),
                &raw mut direct_exit,
                miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_handler);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"StoreGlobalIC_try_handler".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2a405.p() }),
                ),
            );
            let handler = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_StoreICParameters::vector(pp),
                    rt::EMPTY.as_ptr(),
                )),
                AccessorAssembler_StoreICParameters::slot(pp),
                kTaggedSize,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(handler),
                    TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Symbol>>(
                        CodeStubAssembler::UninitializedSymbolConstant(this as *mut CodeStubAssembler),
                    ),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ff3ac.p() }),
                )),
                miss,
                goto_hint::kNone,
            );
            let native_context = CodeStubAssembler::LoadNativeContext(
                this as *mut CodeStubAssembler,
                AccessorAssembler_StoreICParameters::context(pp),
            );
            let receiver =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        TNode::<Context>::new_T::<NativeContext>(native_context),
                        Context::GLOBAL_PROXY_INDEX as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            let p = Self::MakeStoreICParameters(
                this,
                AccessorAssembler_StoreICParameters::context(pp),
                __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_T_389_224b1::<JSReceiver>(receiver),
                AccessorAssembler_StoreICParameters::name(pp),
                AccessorAssembler_StoreICParameters::value(pp),
                __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                AccessorAssembler_StoreICParameters::slot(pp),
                AccessorAssembler_StoreICParameters::vector(pp),
                accessor_assembler_store_ic_mode::kDefault,
            );
            Self::HandleStoreICHandlerCase(
                this,
                &raw const p,
                handler,
                miss,
                accessor_assembler_ic_mode::kGlobalIC,
                Self::kOnlyProperties,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
            CodeAssembler::TailCallRuntime_TNode_Object_33ce(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kStoreGlobalIC_Miss,
                TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(pp)),
                AccessorAssembler_StoreICParameters::value(pp),
                AccessorAssembler_StoreICParameters::slot(pp),
                AccessorAssembler_StoreICParameters::vector(pp),
                AccessorAssembler_StoreICParameters::name(pp),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_lexical_var);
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
            <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<MaybeObject>(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_weak_ref,
                rt::EMPTY.as_ptr(),
            )),
        );
        let context_index = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(CodeStubAssembler::DecodeWord::<
                { base_kShift_185f4 },
                { BitField_u32_0_12::base_kMask_4fe2a },
            >(
                this as *mut CodeStubAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(lexical_handler),
            )),
        );
        let slot_index = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(CodeStubAssembler::DecodeWord::<
                { base_kShift_46c08 },
                { BitField_u32_12_18::base_kMask_70702 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(lexical_handler),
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, no_feedback);
        CodeAssembler::TailCallRuntime_TNode_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kStoreGlobalICNoFeedback_Miss,
            TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(pp)),
            AccessorAssembler_StoreICParameters::value(pp),
            AccessorAssembler_StoreICParameters::name(pp),
        );
    }

    pub unsafe fn StoreGlobalIC_PropertyCellCase(
        this: *mut Self,
        property_cell: TNode<PropertyCell>,
        value: TNode<Object>,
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
            TNode::<HeapObject>::new_T::<PropertyCell>(property_cell),
            offset_of!(PropertyCell, value_) as i32,
        );
        let details = CodeStubAssembler::LoadAndUntagToWord32ObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<PropertyCell>(property_cell),
            offset_of!(PropertyCell, property_details_raw_) as i32,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord32(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Int32T>(details),
                PropertyDetails::kAttributesReadOnlyMask as u32,
            )),
            miss,
            goto_hint::kNone,
        );
        let type_ = CodeStubAssembler::DecodeWord32::<
            { base_kShift_aba77 },
            { BitField_PropertyCellType_5_3::base_kMask_e4e00 },
        >(this as *mut CodeStubAssembler, TNode::<Word32T>::new_T::<Int32T>(details));
        rt::local!(constant, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(constant, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _constant = rt::guard(constant);
        rt::local!(store, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(store, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _store = rt::guard(store);
        rt::local!(not_smi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(not_smi, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _not_smi = rt::guard(not_smi);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(type_),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    property_cell_type::kConstant,
                )),
            )),
            constant,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(type_),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    property_cell_type::kMutable,
                )),
            )),
            store,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(cell_contents),
            )),
            not_smi,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(value),
            )),
            miss,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, store);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, not_smi);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(value),
            )),
            miss,
            goto_hint::kNone,
        );
        let expected_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                cell_contents,
                rt::EMPTY.as_ptr(),
            )),
        );
        let map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                value,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(expected_map),
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d358f.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, store);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, store);
        CodeStubAssembler::StoreObjectField_TNode_Object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<PropertyCell>(property_cell),
            offset_of!(PropertyCell, value_) as i32,
            value,
        );
        ExitPoint::Return(exit_point, value);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, constant);
        // Since |value| is never the hole, the equality check below also handles an
        // invalidated property cell correctly.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(cell_contents),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(value),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_29ec6.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        ExitPoint::Return(exit_point, value);
    }

    pub unsafe fn KeyedStoreIC(this: *mut Self, p: *const AccessorAssembler_StoreICParameters) {
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        {
            rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
            TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
                var_handler,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_handler = rt::guard(var_handler);
            rt::local!(if_handler, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                if_handler,
                &raw mut (*this).base.base_CodeAssembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_handler = rt::guard(if_handler);
            rt::local!(try_polymorphic, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_polymorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_polymorphic = rt::guard(try_polymorphic);
            rt::local!(try_megamorphic, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_megamorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_megamorphic = rt::guard(try_megamorphic);
            rt::local!(no_feedback, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                no_feedback,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _no_feedback = rt::guard(no_feedback);
            rt::local!(try_polymorphic_name, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_polymorphic_name,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_polymorphic_name = rt::guard(try_polymorphic_name);
            let receiver_map = AccessorAssembler_StoreICParameters::receiver_map(p);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDeprecatedMap(
                    this as *mut CodeStubAssembler,
                    receiver_map,
                )),
                miss,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<HeapObject>(AccessorAssembler_StoreICParameters::vector(p)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3b4bd.p() }),
                )),
                no_feedback,
                goto_hint::kNone,
            );
            // Check monomorphic case.
            let weak_receiver_map =
                TNode::<HeapObjectReference>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<Map>(receiver_map),
                ));
            let feedback = Self::TryMonomorphicCase(
                this,
                AccessorAssembler_StoreICParameters::slot(p),
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_StoreICParameters::vector(p),
                    rt::EMPTY.as_ptr(),
                )),
                weak_receiver_map,
                if_handler,
                var_handler,
                try_polymorphic,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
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
                TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                miss,
                accessor_assembler_ic_mode::kNonGlobalIC,
                Self::kSupportElements,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_polymorphic);
            let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
                this as *mut CodeStubAssembler,
                feedback,
                miss,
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
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsWeakFixedArrayMap(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<Map>(CodeStubAssembler::LoadMap(
                        this as *mut CodeStubAssembler,
                        strong_feedback,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_60ab5.p() }),
                )),
                try_megamorphic,
                goto_hint::kNone,
            );
            Self::HandlePolymorphicCase(
                this,
                weak_receiver_map,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_WeakFixedArray(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    strong_feedback,
                    rt::EMPTY.as_ptr(),
                )),
                if_handler,
                var_handler,
                miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_megamorphic);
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
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(strong_feedback),
                    TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Symbol>>(
                        CodeStubAssembler::MegamorphicSymbolConstant(this as *mut CodeStubAssembler),
                    ),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_86630.p() }),
                )),
                no_feedback,
                try_polymorphic_name,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, no_feedback);
            CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481::<
                JSAny,
                Object,
                Object,
                TaggedIndex,
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::KeyedStoreIC_Megamorphic,
                TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                AccessorAssembler_StoreICParameters::receiver(p),
                AccessorAssembler_StoreICParameters::name(p),
                AccessorAssembler_StoreICParameters::value(p),
                AccessorAssembler_StoreICParameters::slot(p),
                AccessorAssembler_StoreICParameters::vector(p),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_polymorphic_name);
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
                rt::local!(var_name, TypedCodeAssemblerVariable<Name>);
                TypedCodeAssemblerVariable::<Name>::ctor::<{ PhiMachineRepresentationOf_Name }>(
                    var_name,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_name = rt::guard(var_name);
                rt::local!(if_polymorphic_name, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_polymorphic_name,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_polymorphic_name = rt::guard(if_polymorphic_name);
                rt::local!(feedback_matches, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    feedback_matches,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _feedback_matches = rt::guard(feedback_matches);
                rt::local!(if_internalized, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_internalized,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_internalized = rt::guard(if_internalized);
                rt::local!(if_notinternalized, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_notinternalized,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _if_notinternalized = rt::guard(if_notinternalized);
                // Fast-case: The recorded {feedback} matches the {name}.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                        this as *mut CodeStubAssembler,
                        TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(strong_feedback),
                        TNode::<Union_Smi_Object_aab6>::new_T::<Object>(AccessorAssembler_StoreICParameters::name(p)),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_cc43a.p(),
                        }),
                    )),
                    feedback_matches,
                    goto_hint::kNone,
                );
                {
                    // Try to internalize the {name} if it isn't already.
                    rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
                    TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                        var_index,
                        &raw mut (*this).base.base_CodeAssembler,
                    );
                    let _var_index = rt::guard(var_index);
                    CodeStubAssembler::TryToName(
                        this as *mut CodeStubAssembler,
                        AccessorAssembler_StoreICParameters::name(p),
                        miss,
                        var_index,
                        if_internalized,
                        var_name,
                        miss,
                        if_notinternalized,
                    );
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_internalized);
                // The {var_name} now contains a unique name.
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                        this as *mut CodeStubAssembler,
                        TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(strong_feedback),
                        TNode::<Union_Smi_Object_aab6>::new_T::<Name>(TypedCodeAssemblerVariable::<Name>::value(
                            var_name,
                        )),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_ca434.p(),
                        }),
                    )),
                    if_polymorphic_name,
                    miss,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_notinternalized);
                {
                    rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
                    TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                        var_index,
                        &raw mut (*this).base.base_CodeAssembler,
                    );
                    let _var_index_2 = rt::guard(var_index);
                    CodeStubAssembler::TryInternalizeString(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(
                            &mut CodeAssembler::Cast_T::<Object>(
                                &raw mut (*this).base.base_CodeAssembler,
                                AccessorAssembler_StoreICParameters::name(p),
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        miss,
                        var_index,
                        if_internalized,
                        var_name,
                        miss,
                        miss,
                    );
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, feedback_matches);
                TypedCodeAssemblerVariable::<Name>::op_assign(
                    var_name,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::name(p),
                        rt::EMPTY.as_ptr(),
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_polymorphic_name);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_polymorphic_name);
                {
                    // If the name comparison succeeded, we know we have a feedback vector
                    // with at least one map/handler pair.
                    let feedback_element = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(
                            &mut CodeAssembler::Cast_T::<HeapObject>(
                                &raw mut (*this).base.base_CodeAssembler,
                                AccessorAssembler_StoreICParameters::vector(p),
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        AccessorAssembler_StoreICParameters::slot(p),
                        kTaggedSize,
                    );
                    let array = <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_WeakFixedArray(
                        &mut CodeAssembler::Cast_T::<MaybeObject>(
                            &raw mut (*this).base.base_CodeAssembler,
                            feedback_element,
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    rt::local!(var_polymorphic_handler, TypedCodeAssemblerVariable<MaybeObject>);
                    TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
                        var_polymorphic_handler,
                        &raw mut (*this).base.base_CodeAssembler,
                    );
                    let _var_polymorphic_handler = rt::guard(var_polymorphic_handler);
                    rt::local!(if_polymorphic_handler, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                        if_polymorphic_handler,
                        &raw mut (*this).base.base_CodeAssembler,
                        var_polymorphic_handler as *mut CodeAssemblerVariable,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_polymorphic_handler = rt::guard(if_polymorphic_handler);
                    Self::HandlePolymorphicCase(
                        this,
                        weak_receiver_map,
                        array,
                        if_polymorphic_handler,
                        var_polymorphic_handler,
                        miss,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_polymorphic_handler);
                    let name_p = AccessorAssembler_StoreICParameters::WithName(
                        p,
                        TNode::<Object>::new_T::<Name>(TypedCodeAssemblerVariable::<Name>::value(var_name)),
                    );
                    Self::HandleStoreICHandlerCase(
                        this,
                        &raw const name_p,
                        TypedCodeAssemblerVariable::<MaybeObject>::value(var_polymorphic_handler),
                        miss,
                        accessor_assembler_ic_mode::kNonGlobalIC,
                        Self::kSupportElements,
                    );
                }
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"KeyedStoreIC_miss".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9490e.p() }),
            ),
        );
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_TNode_Object_T_T_T_TNod::<TaggedIndex, HeapObject, JSAny>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kKeyedStoreIC_Miss,
            TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
            AccessorAssembler_StoreICParameters::value(p),
            AccessorAssembler_StoreICParameters::slot(p),
            AccessorAssembler_StoreICParameters::vector(p),
            AccessorAssembler_StoreICParameters::receiver(p),
            AccessorAssembler_StoreICParameters::name(p),
        );
    }

    pub unsafe fn DefineKeyedOwnIC(this: *mut Self, p: *const AccessorAssembler_StoreICParameters) {
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        {
            {
                // TODO(v8:13451): Port SetFunctionName to an ic so that we can remove
                // the runtime call here. Potentially we may also remove the
                // StoreICParameters flags and have builtins:kDefineKeyedOwnIC reusing
                // StoreWithVectorDescriptor again.
                rt::local!(did_set_function_name_if_needed, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    did_set_function_name_if_needed,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _did_set_function_name_if_needed = rt::guard(did_set_function_name_if_needed);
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
                    TNode::<IntegralT>::new_T::<Int32T>(needs_set_function_name),
                    did_set_function_name_if_needed,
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
                CodeAssembler::compiler_CallRuntime_FunctionId_TNode_Object_TNode_Object_TNode_Obje_f2713::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kSetFunctionName,
                    TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::value(p),
                    AccessorAssembler_StoreICParameters::name(p),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, did_set_function_name_if_needed);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, did_set_function_name_if_needed);
            }
            rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
            TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
                var_handler,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_handler = rt::guard(var_handler);
            rt::local!(if_handler, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                if_handler,
                &raw mut (*this).base.base_CodeAssembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_handler = rt::guard(if_handler);
            rt::local!(try_polymorphic, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_polymorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_polymorphic = rt::guard(try_polymorphic);
            rt::local!(try_megamorphic, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_megamorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_megamorphic = rt::guard(try_megamorphic);
            rt::local!(no_feedback, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                no_feedback,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _no_feedback = rt::guard(no_feedback);
            rt::local!(try_polymorphic_name, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_polymorphic_name,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_polymorphic_name = rt::guard(try_polymorphic_name);
            let receiver_map = AccessorAssembler_StoreICParameters::receiver_map(p);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDeprecatedMap(
                    this as *mut CodeStubAssembler,
                    receiver_map,
                )),
                miss,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<HeapObject>(AccessorAssembler_StoreICParameters::vector(p)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b913d.p() }),
                )),
                no_feedback,
                goto_hint::kNone,
            );
            // Check monomorphic case.
            let weak_receiver_map =
                TNode::<HeapObjectReference>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<Map>(receiver_map),
                ));
            let feedback = Self::TryMonomorphicCase(
                this,
                AccessorAssembler_StoreICParameters::slot(p),
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_StoreICParameters::vector(p),
                    rt::EMPTY.as_ptr(),
                )),
                weak_receiver_map,
                if_handler,
                var_handler,
                try_polymorphic,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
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
                TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                miss,
                accessor_assembler_ic_mode::kNonGlobalIC,
                Self::kSupportElements,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_polymorphic);
            let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
                this as *mut CodeStubAssembler,
                feedback,
                miss,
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
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsWeakFixedArrayMap(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<Map>(CodeStubAssembler::LoadMap(
                        this as *mut CodeStubAssembler,
                        strong_feedback,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f4e40.p() }),
                )),
                try_megamorphic,
                goto_hint::kNone,
            );
            Self::HandlePolymorphicCase(
                this,
                weak_receiver_map,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_WeakFixedArray(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    strong_feedback,
                    rt::EMPTY.as_ptr(),
                )),
                if_handler,
                var_handler,
                miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_megamorphic);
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
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(strong_feedback),
                    TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Symbol>>(
                        CodeStubAssembler::MegamorphicSymbolConstant(this as *mut CodeStubAssembler),
                    ),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_71a5e.p() }),
                )),
                no_feedback,
                try_polymorphic_name,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, no_feedback);
            CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_1481::<JSAny, Object, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::DefineKeyedOwnIC_Megamorphic,
                TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                AccessorAssembler_StoreICParameters::receiver(p),
                AccessorAssembler_StoreICParameters::name(p),
                AccessorAssembler_StoreICParameters::value(p),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_polymorphic_name);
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
                rt::local!(var_name, TypedCodeAssemblerVariable<Name>);
                TypedCodeAssemblerVariable::<Name>::ctor::<{ PhiMachineRepresentationOf_Name }>(
                    var_name,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_name = rt::guard(var_name);
                rt::local!(if_polymorphic_name, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_polymorphic_name,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_polymorphic_name = rt::guard(if_polymorphic_name);
                rt::local!(feedback_matches, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    feedback_matches,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _feedback_matches = rt::guard(feedback_matches);
                rt::local!(if_internalized, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_internalized,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_internalized = rt::guard(if_internalized);
                rt::local!(if_notinternalized, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_notinternalized,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _if_notinternalized = rt::guard(if_notinternalized);
                // Fast-case: The recorded {feedback} matches the {name}.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                        this as *mut CodeStubAssembler,
                        TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(strong_feedback),
                        TNode::<Union_Smi_Object_aab6>::new_T::<Object>(AccessorAssembler_StoreICParameters::name(p)),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_70bd5.p(),
                        }),
                    )),
                    feedback_matches,
                    goto_hint::kNone,
                );
                {
                    // Try to internalize the {name} if it isn't already.
                    rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
                    TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                        var_index,
                        &raw mut (*this).base.base_CodeAssembler,
                    );
                    let _var_index = rt::guard(var_index);
                    CodeStubAssembler::TryToName(
                        this as *mut CodeStubAssembler,
                        AccessorAssembler_StoreICParameters::name(p),
                        miss,
                        var_index,
                        if_internalized,
                        var_name,
                        miss,
                        if_notinternalized,
                    );
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_internalized);
                // The {var_name} now contains a unique name.
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                        this as *mut CodeStubAssembler,
                        TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(strong_feedback),
                        TNode::<Union_Smi_Object_aab6>::new_T::<Name>(TypedCodeAssemblerVariable::<Name>::value(
                            var_name,
                        )),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_04888.p(),
                        }),
                    )),
                    if_polymorphic_name,
                    miss,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_notinternalized);
                {
                    rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
                    TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                        var_index,
                        &raw mut (*this).base.base_CodeAssembler,
                    );
                    let _var_index_2 = rt::guard(var_index);
                    CodeStubAssembler::TryInternalizeString(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(
                            &mut CodeAssembler::Cast_T::<Object>(
                                &raw mut (*this).base.base_CodeAssembler,
                                AccessorAssembler_StoreICParameters::name(p),
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        miss,
                        var_index,
                        if_internalized,
                        var_name,
                        miss,
                        miss,
                    );
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, feedback_matches);
                TypedCodeAssemblerVariable::<Name>::op_assign(
                    var_name,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        AccessorAssembler_StoreICParameters::name(p),
                        rt::EMPTY.as_ptr(),
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_polymorphic_name);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_polymorphic_name);
                {
                    // If the name comparison succeeded, we know we have a feedback vector
                    // with at least one map/handler pair.
                    let feedback_element = CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(
                            &mut CodeAssembler::Cast_T::<HeapObject>(
                                &raw mut (*this).base.base_CodeAssembler,
                                AccessorAssembler_StoreICParameters::vector(p),
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        AccessorAssembler_StoreICParameters::slot(p),
                        kTaggedSize,
                    );
                    let array = <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_WeakFixedArray(
                        &mut CodeAssembler::Cast_T::<MaybeObject>(
                            &raw mut (*this).base.base_CodeAssembler,
                            feedback_element,
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    rt::local!(var_polymorphic_handler, TypedCodeAssemblerVariable<MaybeObject>);
                    TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
                        var_polymorphic_handler,
                        &raw mut (*this).base.base_CodeAssembler,
                    );
                    let _var_polymorphic_handler = rt::guard(var_polymorphic_handler);
                    rt::local!(if_polymorphic_handler, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                        if_polymorphic_handler,
                        &raw mut (*this).base.base_CodeAssembler,
                        var_polymorphic_handler as *mut CodeAssemblerVariable,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_polymorphic_handler = rt::guard(if_polymorphic_handler);
                    Self::HandlePolymorphicCase(
                        this,
                        weak_receiver_map,
                        array,
                        if_polymorphic_handler,
                        var_polymorphic_handler,
                        miss,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_polymorphic_handler);
                    let name_p = AccessorAssembler_StoreICParameters::WithName(
                        p,
                        TNode::<Object>::new_T::<Name>(TypedCodeAssemblerVariable::<Name>::value(var_name)),
                    );
                    Self::HandleStoreICHandlerCase(
                        this,
                        &raw const name_p,
                        TypedCodeAssemblerVariable::<MaybeObject>::value(var_polymorphic_handler),
                        miss,
                        accessor_assembler_ic_mode::kNonGlobalIC,
                        Self::kSupportElements,
                    );
                }
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"DefineKeyedOwnIC_miss".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_76253.p() }),
            ),
        );
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_TNode_Object_T_T_T_TNod::<TaggedIndex, HeapObject, JSAny>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kDefineKeyedOwnIC_Miss,
            TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
            AccessorAssembler_StoreICParameters::value(p),
            AccessorAssembler_StoreICParameters::slot(p),
            AccessorAssembler_StoreICParameters::vector(p),
            AccessorAssembler_StoreICParameters::receiver(p),
            AccessorAssembler_StoreICParameters::name(p),
        );
    }

    pub unsafe fn StoreInArrayLiteralIC(this: *mut Self, p: *const AccessorAssembler_StoreICParameters) {
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        rt::local!(no_feedback, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(no_feedback, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _no_feedback = rt::guard(no_feedback);
        {
            rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
            TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
                var_handler,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_handler = rt::guard(var_handler);
            rt::local!(if_handler, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                if_handler,
                &raw mut (*this).base.base_CodeAssembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_handler = rt::guard(if_handler);
            rt::local!(try_polymorphic, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_polymorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_polymorphic = rt::guard(try_polymorphic);
            rt::local!(try_megamorphic, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_megamorphic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _try_megamorphic = rt::guard(try_megamorphic);
            let array_map = AccessorAssembler_StoreICParameters::receiver_map(p);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDeprecatedMap(
                    this as *mut CodeStubAssembler,
                    array_map,
                )),
                miss,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<HeapObject>(AccessorAssembler_StoreICParameters::vector(p)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_07a0d.p() }),
                )),
                no_feedback,
                goto_hint::kNone,
            );
            let weak_array_map = TNode::<HeapObjectReference>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<Map>(array_map),
            ));
            let feedback = Self::TryMonomorphicCase(
                this,
                AccessorAssembler_StoreICParameters::slot(p),
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    AccessorAssembler_StoreICParameters::vector(p),
                    rt::EMPTY.as_ptr(),
                )),
                weak_array_map,
                if_handler,
                var_handler,
                try_polymorphic,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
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
                rt::local!(if_transitioning_element_store, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_transitioning_element_store,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_transitioning_element_store = rt::guard(if_transitioning_element_store);
                rt::local!(if_smi_handler, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_smi_handler,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_smi_handler = rt::guard(if_smi_handler);
                // Check used to identify the Slow case.
                // Currently only the Slow case uses a Smi handler.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                    )),
                    if_smi_handler,
                    goto_hint::kNone,
                );
                let handler =
                    <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                        MaybeObject,
                    >(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                        rt::EMPTY.as_ptr(),
                    ));
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCode(
                        this as *mut CodeStubAssembler,
                        handler,
                    )),
                    if_transitioning_element_store,
                    goto_hint::kNone,
                );
                let code_handler = Self::CastToCode(this, TNode::<MaybeObject>::new_T::<HeapObject>(handler));
                CodeAssembler::compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_4754f::<
                    JSAny,
                    Object,
                    Object,
                    TaggedIndex,
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    &StoreWithVectorDescriptor::new().base.base,
                    code_handler,
                    TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::name(p),
                    AccessorAssembler_StoreICParameters::value(p),
                    AccessorAssembler_StoreICParameters::slot(p),
                    AccessorAssembler_StoreICParameters::vector(p),
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_transitioning_element_store);
                let maybe_transition_map = Self::LoadHandlerDataField(
                    this,
                    <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_DataHandler(&mut CodeAssembler::Cast_T::<
                        HeapObject,
                    >(
                        &raw mut (*this).base.base_CodeAssembler,
                        handler,
                        rt::EMPTY.as_ptr(),
                    )),
                    1,
                );
                let transition_map = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_Map(
                    &mut CodeAssembler::Cast_T::<HeapObject>(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                            this as *mut CodeStubAssembler,
                            maybe_transition_map,
                            miss,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDeprecatedMap(
                        this as *mut CodeStubAssembler,
                        transition_map,
                    )),
                    miss,
                    goto_hint::kNone,
                );
                let code = Self::CastToCode(
                    this,
                    TNode::<MaybeObject>::new_T::<Object>(CodeStubAssembler::LoadObjectField(
                        this as *mut CodeStubAssembler,
                        handler,
                        offset_of!(StoreHandler, base.smi_handler_) as i32,
                    )),
                );
                CodeAssembler::compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_aa325::<
                    JSAny,
                    Map,
                    Object,
                    TaggedIndex,
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    &StoreTransitionDescriptor::new().base.base,
                    code,
                    TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::name(p),
                    transition_map,
                    AccessorAssembler_StoreICParameters::value(p),
                    AccessorAssembler_StoreICParameters::slot(p),
                    AccessorAssembler_StoreICParameters::vector(p),
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_smi_handler);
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
                    TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                    AccessorAssembler_StoreICParameters::value(p),
                    AccessorAssembler_StoreICParameters::receiver(p),
                    AccessorAssembler_StoreICParameters::name(p),
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_polymorphic);
            let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
                this as *mut CodeStubAssembler,
                feedback,
                miss,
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
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsWeakFixedArrayMap(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<Map>(CodeStubAssembler::LoadMap(
                        this as *mut CodeStubAssembler,
                        strong_feedback,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d43eb.p() }),
                )),
                try_megamorphic,
                goto_hint::kNone,
            );
            Self::HandlePolymorphicCase(
                this,
                weak_array_map,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_WeakFixedArray(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    strong_feedback,
                    rt::EMPTY.as_ptr(),
                )),
                if_handler,
                var_handler,
                miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_megamorphic);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"StoreInArrayLiteralIC_try_megamorphic".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0959d.p() }),
                ),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(strong_feedback),
                    TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Symbol>>(
                        CodeStubAssembler::MegamorphicSymbolConstant(this as *mut CodeStubAssembler),
                    ),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ee812.p() }),
                )),
                miss,
                goto_hint::kNone,
            );
            CodeAssembler::TailCallRuntime_TNode_Object_0f5e(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kStoreInArrayLiteralIC_Slow,
                TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                AccessorAssembler_StoreICParameters::value(p),
                AccessorAssembler_StoreICParameters::receiver(p),
                AccessorAssembler_StoreICParameters::name(p),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, no_feedback);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"StoreInArrayLiteralIC_NoFeedback".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3d357.p() }),
            ),
        );
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_1481::<JSAny, Object, Object>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::CreateDataProperty,
            TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
            AccessorAssembler_StoreICParameters::receiver(p),
            AccessorAssembler_StoreICParameters::name(p),
            AccessorAssembler_StoreICParameters::value(p),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"StoreInArrayLiteralIC_miss".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b9d58.p() }),
            ),
        );
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_TNode_Object_T_T_T_TNod::<TaggedIndex, HeapObject, JSAny>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kStoreInArrayLiteralIC_Miss,
            TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
            AccessorAssembler_StoreICParameters::value(p),
            AccessorAssembler_StoreICParameters::slot(p),
            AccessorAssembler_StoreICParameters::vector(p),
            AccessorAssembler_StoreICParameters::receiver(p),
            AccessorAssembler_StoreICParameters::name(p),
        );
    }

    // Public methods.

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
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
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
        rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
        TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
            var_handler,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_handler = rt::guard(var_handler);
        rt::local!(if_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(if_handler);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        let p = Self::MakeLoadICParameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        Self::TryProbeStubCache(
            this,
            Isolate::load_stub_cache(CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler)),
            AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object(&raw const p),
            AccessorAssembler_LoadICParameters::receiver_and_lookup_start_object_map(&raw const p),
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                name,
                rt::EMPTY.as_ptr(),
            )),
            if_handler,
            var_handler,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
        rt::local!(lazy_p, AccessorAssembler_LazyLoadICParameters);
        AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, &raw const p);
        let _lazy_p = rt::guard(lazy_p);
        Self::HandleLoadICHandlerCase(
            this,
            lazy_p,
            TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
            miss,
            &raw mut direct_exit,
            accessor_assembler_ic_mode::kNonGlobalIC,
            on_non_existent::kReturnUndefined,
            Self::kOnlyProperties,
            accessor_assembler_load_access_mode::kLoad,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        ExitPoint::ReturnCallRuntime::<HeapObject>(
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
        rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
        TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
            var_handler,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_handler = rt::guard(var_handler);
        rt::local!(if_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(if_handler);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        let feedback_element =
            CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(this as *mut CodeStubAssembler, vector, slot, 0);
        let feedback =
            <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                MaybeObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                feedback_element,
                rt::EMPTY.as_ptr(),
            ));
        let p = Self::MakeLoadICParameters(
            this,
            context,
            receiver,
            name,
            slot,
            TNode::<HeapObject>::new_T::<FeedbackVector>(vector),
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        let lookup_start_object_map = AccessorAssembler_LoadICParameters::lookup_start_object_map(&raw const p);
        Self::LoadIC_Noninlined(
            this,
            &raw const p,
            lookup_start_object_map,
            feedback,
            var_handler,
            if_handler,
            miss,
            &raw mut direct_exit,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
        {
            rt::local!(lazy_p, AccessorAssembler_LazyLoadICParameters);
            AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, &raw const p);
            let _lazy_p = rt::guard(lazy_p);
            Self::HandleLoadICHandlerCase(
                this,
                lazy_p,
                TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                miss,
                &raw mut direct_exit,
                accessor_assembler_ic_mode::kNonGlobalIC,
                on_non_existent::kReturnUndefined,
                Self::kOnlyProperties,
                accessor_assembler_load_access_mode::kLoad,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        ExitPoint::ReturnCallRuntime::<FeedbackVector>(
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
            TNode::<HeapObject>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                this as *mut CodeStubAssembler,
            )),
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<JSAny, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::LoadIC,
            TNode::<Object>::new_T::<Context>(context),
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
        rt::local!(uninitialized, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            uninitialized,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _uninitialized = rt::guard(uninitialized);
        // Load feedback slot.
        let header_size = FeedbackVector::kRawFeedbackSlotsOffset - kHeapObjectTag;
        // Adding |header_size| with a separate IntPtrAdd rather than passing it
        // into ElementOffsetFromIndex() allows it to be folded into a single
        // [base, index, offset] indirect memory access on x64.
        let offset = CodeStubAssembler::ElementOffsetFromIndex_TaggedIndex(
            this as *mut CodeStubAssembler,
            slot,
            HOLEY_ELEMENTS,
            0,
        );
        let feedback = <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_HeapObjectReference_HeapObjectReference(
            &mut CodeAssembler::Cast_T::<MaybeObject>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Load_Node_ptr_TNode_WordT_946::<MaybeObject>(
                    &raw mut (*this).base.base_CodeAssembler,
                    vector.to_Node_ptr(),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObjectReference>(feedback),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Symbol>>(
                    CodeStubAssembler::UninitializedSymbolConstant(this as *mut CodeStubAssembler),
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_14dda.p() }),
            )),
            uninitialized,
            goto_hint::kNone,
        );
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_T_T_1417::<
            JSAny,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kPatchLoadICUninitializedBaseline,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            name,
            slot,
            vector,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, uninitialized);
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_T_T_1417::<
            JSAny,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kLoadIC_Miss_FromBaseline,
            TNode::<Object>::new_T::<Context>(context),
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
            TNode::<HeapObject>::new_T::<FeedbackVector>(vector),
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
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
        // lazy_context
        // lazy_name
        // lazy_slot
        rt::local!(lazy_p, AccessorAssembler_LazyLoadICParameters);
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Context>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<TaggedIndex>>);
            __Cr_function_7c2b3::<TNode<Context>>::__Cr_ctor_Lambda_void_Lambda_647_9aea5(
                t_1.p(),
                AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4939 { this_: this },
            );
            AccessorAssembler_LazyLoadICParameters::ctor_function_fn(
                lazy_p,
                t_1.live(),
                receiver,
                {
                    __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_9073b(
                        t_2.p(),
                        AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4941 { name: &raw mut name },
                    );
                    t_2.live()
                },
                {
                    __Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_ctor_Lambda_void_Lambda_647_d0cfc(
                        t_3.p(),
                        AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4943 { slot: &raw mut slot },
                    );
                    t_3.live()
                },
                TNode::<HeapObject>::new_T::<FeedbackVector>(vector),
                __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                __Cr_optional_15d95::<TNode<Map>>::__Cr_new_nullopt_t_7c9c5(nullopt),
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
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4941 {
    pub name: *mut TNode<Object>,
}

impl AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4941 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> { *(*this).name }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4943 {
    pub slot: *mut TNode<TaggedIndex>,
}

impl AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4943 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> { *(*this).slot }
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
        rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
        TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
            var_handler,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_handler = rt::guard(var_handler);
        rt::local!(if_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(if_handler);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<JSAny>(receiver),
            )),
            miss,
            goto_hint::kNone,
        );
        let map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler::UncheckedCast::<JSAny, HeapObject>(&raw mut (*this).base.base_CodeAssembler, receiver),
        );
        let weak_map = TNode::<HeapObjectReference>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<Map>(map),
        ));
        Self::TryMonomorphicCase(this, slot, vector, weak_map, if_handler, var_handler, miss);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
        {
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsStrong(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                )),
                miss,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCode(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                        MaybeObject,
                    >(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                miss,
                goto_hint::kNone,
            );
            let handler =
                <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_DataHandler(&mut CodeAssembler::Cast_T::<
                    MaybeObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                    rt::EMPTY.as_ptr(),
                ));
            // Check prototype validity cell.
            let maybe_validity_cell = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<DataHandler>(handler),
                offset_of!(LoadHandler, base.validity_cell_) as i32,
            );
            let validity_cell_value = Self::CheckPrototypeValidityCell(this, maybe_validity_cell, miss);
            // CheckPrototypeValidityCell guarantees that the returned value is not
            // a cleared weak reference value.
            // Check handler's kind.
            let smi_handler =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadObjectField(
                        this as *mut CodeStubAssembler,
                        TNode::<HeapObject>::new_T::<DataHandler>(handler),
                        offset_of!(LoadHandler, base.smi_handler_) as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                    this as *mut CodeStubAssembler,
                    smi_handler,
                    CodeAssembler::SmiConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(
                            load_handler_kind::kConstantFromPrototype,
                        ) as i32,
                    ),
                )),
                miss,
                goto_hint::kNone,
            );
            // Load constant from the handler.
            rt::local!(is_smi, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                is_smi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_smi = rt::guard(is_smi);
            rt::local!(is_not_smi, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                is_not_smi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_not_smi = rt::guard(is_not_smi);
            let constant = Self::LoadHandlerDataField(this, handler, 1);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    constant,
                )),
                is_smi,
                is_not_smi,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_smi);
            let result = <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_Object(&mut CodeAssembler::Cast_T::<
                MaybeObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                constant,
                rt::EMPTY.as_ptr(),
            ));
            ExitPoint::Return(&raw mut direct_exit, result);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_not_smi);
            let result = TNode::<Object>::new_T::<HeapObject>(
                CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                    this as *mut CodeStubAssembler,
                    constant,
                    miss,
                ),
            );
            ExitPoint::Return(&raw mut direct_exit, result);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        ExitPoint::ReturnCallRuntime::<FeedbackVector>(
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
        rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
        TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
            var_handler,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_handler = rt::guard(var_handler);
        rt::local!(update_feedback, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            update_feedback,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _update_feedback = rt::guard(update_feedback);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<JSAny>(receiver),
            )),
            miss,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsString(
                this as *mut CodeStubAssembler,
                CodeAssembler::UncheckedCast::<JSAny, HeapObject>(&raw mut (*this).base.base_CodeAssembler, receiver),
            )),
            miss,
            goto_hint::kNone,
        );
        let result = CodeStubAssembler::LoadStringLengthAsSmi(
            this as *mut CodeStubAssembler,
            CodeAssembler::UncheckedCast::<JSAny, String_>(&raw mut (*this).base.base_CodeAssembler, receiver),
        );
        // Check if feedback slot is uninitialized.
        // TODO(chromium:429351411): Consider removing this check when we have a
        // bytecode hint.
        let header_size = FeedbackVector::kRawFeedbackSlotsOffset - kHeapObjectTag;
        // Adding |header_size| with a separate IntPtrAdd rather than passing it
        // into ElementOffsetFromIndex() allows it to be folded into a single
        // [base, index, offset] indirect memory access on x64.
        let offset = CodeStubAssembler::ElementOffsetFromIndex_TaggedIndex(
            this as *mut CodeStubAssembler,
            slot,
            HOLEY_ELEMENTS,
            0,
        );
        let feedback = <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_HeapObjectReference_HeapObjectReference(
            &mut CodeAssembler::Cast_T::<MaybeObject>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Load_Node_ptr_TNode_WordT_946::<MaybeObject>(
                    &raw mut (*this).base.base_CodeAssembler,
                    vector.to_Node_ptr(),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObjectReference>(feedback),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Symbol>>(
                    CodeStubAssembler::UninitializedSymbolConstant(this as *mut CodeStubAssembler),
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9efd8.p() }),
            )),
            update_feedback,
            goto_hint::kNone,
        );
        ExitPoint::Return(&raw mut direct_exit, TNode::<Object>::new_T::<Smi>(result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, update_feedback);
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_T_T_1417::<JSAny, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kGetStringLengthAndUpdateFeedback,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            slot,
            vector,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        ExitPoint::ReturnCallRuntime::<FeedbackVector>(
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<JSAny, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::LoadIC_Megamorphic,
            TNode::<Object>::new_T::<Context>(context),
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
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_T_389_124fd(lookup_start_object),
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481::<
            JSAny,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::LoadSuperIC,
            TNode::<Object>::new_T::<Context>(context),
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
        // lazy_slot
        // lazy_context
        // lazy_name
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<TaggedIndex>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<Context>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<Name>>);
            __Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_ctor_Lambda_void_Lambda_647_87a4c(
                t_1.p(),
                AccessorAssembler_GenerateLoadGlobalIC_Lambda_5119 { slot },
            );
            Self::LoadGlobalIC(
                this,
                vector,
                t_1.live(),
                {
                    __Cr_function_7c2b3::<TNode<Context>>::__Cr_ctor_Lambda_void_Lambda_647_32a96(
                        t_2.p(),
                        AccessorAssembler_GenerateLoadGlobalIC_Lambda_5121 { context },
                    );
                    t_2.live()
                },
                {
                    __Cr_function_7c2b3::<TNode<Name>>::__Cr_ctor_Lambda_void_Lambda_647_880a7(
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
    pub slot: TNode<TaggedIndex>,
}

impl AccessorAssembler_GenerateLoadGlobalIC_Lambda_5119 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> { (*this).slot }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLoadGlobalIC_Lambda_5121 {
    pub context: TNode<Context>,
}

impl AccessorAssembler_GenerateLoadGlobalIC_Lambda_5121 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_GenerateLoadGlobalIC_Lambda_5123 {
    pub name: TNode<Name>,
}

impl AccessorAssembler_GenerateLoadGlobalIC_Lambda_5123 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Name> { (*this).name }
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_1481::<Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_CodeAssembler,
            Builtins::LoadGlobalICInOptimizedCode(typeof_mode),
            TNode::<Object>::new_T::<Context>(context),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_1481::<Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_CodeAssembler,
            Builtins::LoadGlobalICInOptimizedCode(typeof_mode),
            TNode::<Object>::new_T::<Context>(context),
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn LookupContext(
        this: *mut Self,
        lazy_name: *mut __Cr_function_7c2b3<TNode<Object>>,
        depth: TNode<TaggedIndex>,
        lazy_slot: *mut __Cr_function_7c2b3<TNode<TaggedIndex>>,
        context: TNode<Context>,
        typeof_mode: TypeofMode,
        context_mode: ContextMode,
    ) {
        rt::local!(slowpath, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(slowpath, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _slowpath = rt::guard(slowpath);
        // Check for context extensions to allow the fast path.
        let slot_context = CodeStubAssembler::GotoIfHasContextExtensionUpToDepth(
            this as *mut CodeStubAssembler,
            context,
            CodeAssembler::Unsigned_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateWordToInt32(
                    this as *mut CodeStubAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(CodeStubAssembler::TaggedIndexToIntPtr(
                        this as *mut CodeStubAssembler,
                        depth,
                    )),
                )),
            ),
            slowpath,
        );
        // Fast path does a normal load context.
        let slot = __Cr_function_7c2b3::<TNode<TaggedIndex>>::call(lazy_slot);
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
        // Slow path when we have to call out to the runtime.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, slowpath);
        let name = __Cr_function_7c2b3::<TNode<Object>>::call(lazy_name);
        let function_id: Runtime_FunctionId = if typeof_mode == typeof_mode::kInside {
            Runtime::kLoadLookupSlotInsideTypeof
        } else {
            Runtime::kLoadLookupSlot
        };
        CodeAssembler::TailCallRuntime_TNode_Object_FunctionId_TNode_Object_TNode_Object_1417(
            &raw mut (*this).base.base_CodeAssembler,
            function_id,
            TNode::<Object>::new_T::<Context>(context),
            name,
        );
    }

    pub unsafe fn GenerateLookupContextTrampoline(this: *mut Self, typeof_mode: TypeofMode, context_mode: ContextMode) {
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<TaggedIndex>>);
            __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_aa458(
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
                    __Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_ctor_Lambda_void_Lambda_647_4a7b4(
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
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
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
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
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
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<TaggedIndex>>);
            __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_57626(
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
                    __Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_ctor_Lambda_void_Lambda_647_6005a(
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
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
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
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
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
        lazy_name: *mut __Cr_function_7c2b3<TNode<Object>>,
        depth: TNode<TaggedIndex>,
        lazy_slot: *mut __Cr_function_7c2b3<TNode<TaggedIndex>>,
        context: TNode<Context>,
        lazy_feedback_vector: *mut __Cr_function_7c2b3<TNode<FeedbackVector>>,
        typeof_mode: TypeofMode,
    ) {
        rt::local!(slowpath, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(slowpath, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _slowpath = rt::guard(slowpath);
        // Check for context extensions to allow the fast path
        CodeStubAssembler::GotoIfHasContextExtensionUpToDepth(
            this as *mut CodeStubAssembler,
            context,
            CodeAssembler::Unsigned_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateWordToInt32(
                    this as *mut CodeStubAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(CodeStubAssembler::TaggedIndexToIntPtr(
                        this as *mut CodeStubAssembler,
                        depth,
                    )),
                )),
            ),
            slowpath,
        );
        // Fast path does a normal load global
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_1481::<Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_CodeAssembler,
            Builtins::LoadGlobalICInOptimizedCode(typeof_mode),
            TNode::<Object>::new_T::<Context>(context),
            __Cr_function_7c2b3::<TNode<Object>>::call(lazy_name),
            __Cr_function_7c2b3::<TNode<TaggedIndex>>::call(lazy_slot),
            __Cr_function_7c2b3::<TNode<FeedbackVector>>::call(lazy_feedback_vector),
        );
        // Slow path when we have to call out to the runtime
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, slowpath);
        let function_id: Runtime_FunctionId = if typeof_mode == typeof_mode::kInside {
            Runtime::kLoadLookupSlotInsideTypeof
        } else {
            Runtime::kLoadLookupSlot
        };
        CodeAssembler::TailCallRuntime_TNode_Object_FunctionId_TNode_Object_TNode_Object_1417(
            &raw mut (*this).base.base_CodeAssembler,
            function_id,
            TNode::<Object>::new_T::<Context>(context),
            __Cr_function_7c2b3::<TNode<Object>>::call(lazy_name),
        );
    }

    pub unsafe fn GenerateLookupGlobalIC(this: *mut Self, typeof_mode: TypeofMode) {
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<TaggedIndex>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<FeedbackVector>>);
            __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_cfc4a(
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
                    __Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_ctor_Lambda_void_Lambda_647_b409c(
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
                    __Cr_function_7c2b3::<TNode<FeedbackVector>>::__Cr_ctor_Lambda_void_Lambda_647_48e20(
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
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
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
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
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
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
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
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<TaggedIndex>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<FeedbackVector>>);
            __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_cb318(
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
                    __Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_ctor_Lambda_void_Lambda_647_d74ad(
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
                    __Cr_function_7c2b3::<TNode<FeedbackVector>>::__Cr_ctor_Lambda_void_Lambda_647_c76d7(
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
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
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
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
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
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        CodeStubAssembler::LoadFeedbackVectorForStub((*this).this_ as *mut CodeStubAssembler)
    }
}

impl AccessorAssembler {
    pub unsafe fn GenerateLookupGlobalICBaseline(this: *mut Self, typeof_mode: TypeofMode) {
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<TaggedIndex>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<FeedbackVector>>);
            __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_27feb(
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
                    __Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_ctor_Lambda_void_Lambda_647_85b3a(
                        t_2.p(),
                        AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5251 { this_: this },
                    );
                    t_2.live()
                },
                CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler),
                {
                    __Cr_function_7c2b3::<TNode<FeedbackVector>>::__Cr_ctor_Lambda_void_Lambda_647_9b6e3(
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
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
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
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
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
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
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
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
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
        let lookup_start_object = nullopt;
        let p = Self::MakeLoadICParameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(lookup_start_object),
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_T_389_124fd(enum_index),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_124fd(cache_type),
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
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<JSAny, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::KeyedLoadIC,
            TNode::<Object>::new_T::<Context>(context),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<JSAny, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::KeyedLoadIC,
            TNode::<Object>::new_T::<Context>(context),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_TNode_Object_T_T_T_T_148::<
            JSAny,
            Smi,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::EnumeratedKeyedLoadIC,
            TNode::<Object>::new_T::<Context>(context),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<JSAny, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::KeyedLoadIC_Megamorphic,
            TNode::<Object>::new_T::<Context>(context),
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
            TNode::<HeapObject>::new_T::<FeedbackVector>(vector),
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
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
        let flags = nullopt;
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
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            name,
            value,
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(flags),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<Object, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StoreGlobalIC,
            TNode::<Object>::new_T::<Context>(context),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<Object, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StoreGlobalIC,
            TNode::<Object>::new_T::<Context>(context),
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
        let flags = nullopt;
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
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_T_389_124fd(receiver),
            name,
            value,
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(flags),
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
        let flags = nullopt;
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
        rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
        TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
            var_handler,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_handler = rt::guard(var_handler);
        rt::local!(if_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(if_handler);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        let p = Self::MakeStoreICParameters(
            this,
            context,
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_T_389_124fd(receiver),
            name,
            value,
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(flags),
            slot,
            vector,
            accessor_assembler_store_ic_mode::kDefault,
        );
        Self::TryProbeStubCache(
            this,
            Isolate::store_stub_cache(CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler)),
            AccessorAssembler_StoreICParameters::receiver(&raw const p),
            AccessorAssembler_StoreICParameters::receiver_map(&raw const p),
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                name,
                rt::EMPTY.as_ptr(),
            )),
            if_handler,
            var_handler,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
        Self::HandleStoreICHandlerCase(
            this,
            &raw const p,
            TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
            miss,
            accessor_assembler_ic_mode::kNonGlobalIC,
            Self::kOnlyProperties,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481::<
            JSAny,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StoreIC,
            TNode::<Object>::new_T::<Context>(context),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481::<
            JSAny,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StoreIC_Megamorphic,
            TNode::<Object>::new_T::<Context>(context),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481::<
            JSAny,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StoreIC,
            TNode::<Object>::new_T::<Context>(context),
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
        let flags = nullopt;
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
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_T_389_124fd(receiver),
            name,
            value,
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(flags),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481::<
            JSAny,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            builtin,
            TNode::<Object>::new_T::<Context>(context),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481::<
            JSAny,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            builtin,
            TNode::<Object>::new_T::<Context>(context),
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
        let flags = nullopt;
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
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_T_389_124fd(receiver),
            name,
            value,
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(flags),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481::<
            JSAny,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::KeyedStoreIC,
            TNode::<Object>::new_T::<Context>(context),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481::<
            JSAny,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::KeyedStoreIC_Megamorphic,
            TNode::<Object>::new_T::<Context>(context),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481::<
            JSAny,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::KeyedStoreIC,
            TNode::<Object>::new_T::<Context>(context),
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
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_T_389_124fd(receiver),
            name,
            value,
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_T_389_124fd(flags),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_TNode_Object_T_T_T_T_148::<
            JSAny,
            Object,
            Smi,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::DefineKeyedOwnIC,
            TNode::<Object>::new_T::<Context>(context),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_TNode_Object_T_T_T_T_148::<
            JSAny,
            Object,
            Smi,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::DefineKeyedOwnIC,
            TNode::<Object>::new_T::<Context>(context),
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
        let flags = nullopt;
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
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_T_389_124fd(array),
            index,
            value,
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(flags),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481::<
            JSAny,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StoreInArrayLiteralIC,
            TNode::<Object>::new_T::<Context>(context),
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
        // The CloneObjectIC_Slow implementation uses the same call interface as
        // CloneObjectIC, so that it can be tail called from it. However, the feedback
        // slot and vector are not used.

        // First try a fast case where we copy the properties with a CSA loop.
        rt::local!(try_fast_case, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            try_fast_case,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _try_fast_case = rt::guard(try_fast_case);
        rt::local!(call_runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(call_runtime, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _call_runtime = rt::guard(call_runtime);
        // For SMIs and non JSObjects we use 0 in object properties.
        rt::local!(number_of_properties, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            number_of_properties,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _number_of_properties = rt::guard(number_of_properties);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(source),
            )),
            try_fast_case,
            goto_hint::kNone,
        );
        let source_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSObjectMap(
                this as *mut CodeStubAssembler,
                source_map,
            )),
            try_fast_case,
            goto_hint::kNone,
        );
        // At this point we don't know yet if ForEachEnumerableOwnProperty can
        // handle the source object. In case it is a dictionary mode object or has
        // non simple properties the latter will bail to `runtime_copy`. For code
        // compactness we don't check it here, assuming that the number of in-object
        // properties is set to 0 (or a reasonable value).
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            number_of_properties,
            CodeStubAssembler::MapUsedInObjectProperties(this as *mut CodeStubAssembler, source_map),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(number_of_properties)),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    JSObject::kMapCacheSize as isize,
                )),
            )),
            call_runtime,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, try_fast_case);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_fast_case);
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let initial_map = CodeStubAssembler::LoadCachedMap(
            this as *mut CodeStubAssembler,
            native_context,
            TypedCodeAssemblerVariable::<IntPtrT>::value(number_of_properties),
            call_runtime,
        );
        let result = CodeStubAssembler::AllocateJSObjectFromMap(
            this as *mut CodeStubAssembler,
            initial_map,
            __Cr_optional_15d95::<TNode<HeapObject>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<FixedArray>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
            CodeStubAssembler::kNoSlackTracking,
        );
        // Handle the case where the object literal overrides the prototype.
        {
            rt::local!(did_set_proto_if_needed, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                did_set_proto_if_needed,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _did_set_proto_if_needed = rt::guard(did_set_proto_if_needed);
            let is_null_proto = CodeStubAssembler::SmiNotEqual(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::SmiAnd(
                    this as *mut CodeStubAssembler,
                    flags,
                    CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                        &raw mut (*this).base.base_CodeAssembler,
                        ObjectLiteral::kHasNullPrototype,
                    ),
                ),
                CodeAssembler::SmiConstant_Tagged_Smi(&raw mut (*this).base.base_CodeAssembler, Smi::zero()),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(is_null_proto),
                did_set_proto_if_needed,
                goto_hint::kNone,
            );
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<JSObject, ReadOnly<Null>, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kInternalSetPrototype,
                TNode::<Object>::new_T::<Context>(context),
                result,
                CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, did_set_proto_if_needed);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, did_set_proto_if_needed);
        }
        // Early return for when we know there are no properties.
        CodeAssembler::ReturnIf(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(source),
            ),
            TNode::<Object>::new_T::<JSObject>(result),
        );
        CodeAssembler::ReturnIf(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::IsNullOrUndefined(this as *mut CodeStubAssembler, source),
            TNode::<Object>::new_T::<JSObject>(result),
        );
        rt::local!(runtime_copy, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(runtime_copy, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _runtime_copy = rt::guard(runtime_copy);
        let source_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                source,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSObjectMap(
                this as *mut CodeStubAssembler,
                source_map,
            )),
            runtime_copy,
            goto_hint::kNone,
        );
        // Takes care of objects with elements.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsEmptyFixedArray(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<FixedArrayBase>(CodeStubAssembler::LoadElements(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSObject(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        source,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0461c.p() }),
            )),
            runtime_copy,
            goto_hint::kNone,
        );
        // TODO(olivf, chrome:1204540) This can still be several times slower than the
        // Babel translation. TF uses FastGetOwnValuesOrEntries -- should we do sth
        // similar here?
        {
            rt::temp!(t_1, __Cr_function_fn_3cf56);
            CodeStubAssembler::ForEachEnumerableOwnProperty(
                this as *mut CodeStubAssembler,
                context,
                source_map,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSObject(&mut CodeAssembler::Cast_T::<Object>(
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
                runtime_copy,
            );
        }
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSObject>(result),
        );
        // This is the fall-back case for the above fastcase, where we allocated an
        // object, but failed to copy the properties in CSA.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, runtime_copy);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_TNode_Object_1410::<JSObject, Object>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kCopyDataProperties,
            TNode::<Object>::new_T::<Context>(context),
            result,
            source,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSObject>(result),
        );
        // Final fallback is to call into the runtime version.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_runtime);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_T_1410::<Smi>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kCloneObjectIC_Slow,
                TNode::<Object>::new_T::<Context>(context),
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
    pub context: TNode<Context>,
    pub result: TNode<JSObject>,
}

impl AccessorAssembler_GenerateCloneObjectIC_Slow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: TNode<Name>, value: *mut __Cr_function_7c2b3<TNode<Object>>) {
        CodeStubAssembler::CreateDataProperty(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).context,
            (*this).result,
            TNode::<Object>::new_T::<Name>(key),
            __Cr_function_7c2b3::<TNode<Object>>::call(value),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<Object, Smi, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::CloneObjectIC,
            TNode::<Object>::new_T::<Context>(context),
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
        rt::local!(result_map, TypedCodeAssemblerVariable<Map>);
        TypedCodeAssemblerVariable::<Map>::ctor::<{ PhiMachineRepresentationOf_Map }>(
            result_map,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _result_map = rt::guard(result_map);
        rt::local!(if_result_map, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            if_result_map,
            &raw mut (*this).base.base_CodeAssembler,
            result_map as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_result_map = rt::guard(if_result_map);
        rt::local!(if_empty_object, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_empty_object,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_empty_object = rt::guard(if_empty_object);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        rt::local!(try_polymorphic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            try_polymorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_polymorphic = rt::guard(try_polymorphic);
        rt::local!(try_megamorphic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            try_megamorphic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_megamorphic = rt::guard(try_megamorphic);
        rt::local!(slow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(slow, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _slow = rt::guard(slow);
        let mut source_map = TNode::<Map>::new();
        let mut t_2 = CodeStubAssembler::SanitizeReceiverAndLoadReceiverMap(
            this as *mut CodeStubAssembler,
            TNode::<Object>::new_T::<JSAny>(source),
        );
        tuple_TNode_JSAny_ref_TNode_Map_ref::op_assign_TNode_JSAny_TNode_Map_0(
            &mut tie_TNode_JSAny_TNode_Map(&raw mut source, &raw mut source_map),
            &raw mut t_2,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDeprecatedMap(
                this as *mut CodeStubAssembler,
                source_map,
            )),
            miss,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<HeapObject>(maybe_vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c8845.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        let weak_source_map = TNode::<HeapObjectReference>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<Map>(source_map),
        ));
        // Decide if monomorphic or polymorphic, then dispatch based on the handler.
        let feedback: TNode<HeapObjectReference>;
        {
            rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
            TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
                var_handler,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_handler = rt::guard(var_handler);
            rt::local!(if_handler, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                if_handler,
                &raw mut (*this).base.base_CodeAssembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_handler = rt::guard(if_handler);
            feedback = Self::TryMonomorphicCase(
                this,
                slot,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    maybe_vector,
                    rt::EMPTY.as_ptr(),
                )),
                weak_source_map,
                if_handler,
                var_handler,
                try_polymorphic,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_polymorphic);
            let strong_feedback = CodeStubAssembler::GetHeapObjectIfStrong_TNode_HeapObjectReference(
                this as *mut CodeStubAssembler,
                feedback,
                miss,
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
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsWeakFixedArrayMap(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<Map>(CodeStubAssembler::LoadMap(
                        this as *mut CodeStubAssembler,
                        strong_feedback,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c5c3a.p() }),
                )),
                try_megamorphic,
                goto_hint::kNone,
            );
            Self::HandlePolymorphicCase(
                this,
                weak_source_map,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_WeakFixedArray(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    strong_feedback,
                    rt::EMPTY.as_ptr(),
                )),
                if_handler,
                var_handler,
                miss,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_megamorphic);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"CloneObjectIC_try_megamorphic".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6ac25.p() }),
                ),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(strong_feedback),
                    TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Symbol>>(
                        CodeStubAssembler::MegamorphicSymbolConstant(this as *mut CodeStubAssembler),
                    ),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_006ce.p() }),
                )),
                miss,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, slow);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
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
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                )),
                if_empty_object,
                goto_hint::kNone,
            );
            // Handlers for the CloneObjectIC stub are weak references to the Map of
            // a result object.
            TypedCodeAssemblerVariable::<Map>::op_assign(
                result_map,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<HeapObject>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                        miss,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDeprecatedMap(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<Map>::value(result_map),
                )),
                miss,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_result_map);
        }
        // Cloning with a concrete result_map.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_result_map);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"CloneObjectIC_if_result_map".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6ea88.p() }),
            ),
        );
        // target_is_new
        let object =
            CodeStubAssembler::internal_FastCloneJSObject_Lambda_TNode_HeapObject_TNode_Map_TNode_Map_Lambda_ref_43815(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base_CodeAssembler,
                    source,
                    rt::EMPTY.as_ptr(),
                )),
                source_map,
                TypedCodeAssemblerVariable::<Map>::value(result_map),
                &AccessorAssembler_GenerateCloneObjectIC_Lambda { this_: this },
                true,
            );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, object);
        // Case for when the result is the empty object literal. Can't be shared with
        // the above since we must initialize the in-object properties.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_empty_object);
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
        let object = CodeAssembler::UncheckedCast::<JSObject, JSObject>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::AllocateJSObjectFromMap(
                this as *mut CodeStubAssembler,
                initial_map,
                __Cr_optional_15d95::<TNode<HeapObject>>::__Cr_new_0c043(),
                __Cr_optional_15d95::<TNode<FixedArray>>::__Cr_new_0c043(),
                <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
                CodeStubAssembler::kNoSlackTracking,
            ),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSObject>(object),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, slow);
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<JSAny, Smi, TaggedIndex, HeapObject>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::CloneObjectIC_Slow,
            TNode::<Object>::new_T::<Context>(context),
            source,
            flags,
            slot,
            maybe_vector,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"CloneObjectIC_miss".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_55055.p() }),
                ),
            );
            let map_or_result =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_T_T_1410::<
                        JSAny,
                        Smi,
                        TaggedIndex,
                        HeapObject,
                        Object,
                    >(
                        &raw mut (*this).base.base_CodeAssembler,
                        Runtime::kCloneObjectIC_Miss,
                        TNode::<Object>::new_T::<Context>(context),
                        source,
                        flags,
                        slot,
                        maybe_vector,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            rt::local!(restart, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                restart,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _restart = rt::guard(restart);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsMap(
                    this as *mut CodeStubAssembler,
                    map_or_result,
                )),
                restart,
                goto_hint::kNone,
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Object>::new_T::<HeapObject>(map_or_result),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, restart);
            TypedCodeAssemblerVariable::<Map>::op_assign(
                result_map,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<HeapObject>(
                    &raw mut (*this).base.base_CodeAssembler,
                    map_or_result,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_result_map);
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
        map: TNode<Map>,
        properties: TNode<HeapObject>,
        elements: TNode<FixedArray>,
    ) -> TNode<JSObject> {
        CodeAssembler::UncheckedCast::<JSObject, JSObject>(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeStubAssembler::AllocateJSObjectFromMap(
                (*this).this_ as *mut CodeStubAssembler,
                map,
                __Cr_optional_15d95::<TNode<HeapObject>>::__Cr_new_T_389_124fd(properties),
                __Cr_optional_15d95::<TNode<FixedArray>>::__Cr_new_T_389_124fd(elements),
                <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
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
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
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
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<JSAny, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::KeyedHasIC,
            TNode::<Object>::new_T::<Context>(context),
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
        rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
        TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
            var_handler,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_handler = rt::guard(var_handler);
        rt::local!(if_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            if_handler,
            &raw mut (*this).base.base_CodeAssembler,
            var_handler as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(if_handler);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        rt::local!(generic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(generic, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _generic = rt::guard(generic);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<JSAny>(receiver),
            )),
            generic,
            goto_hint::kNone,
        );
        let receiver_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSReceiverMap(
                this as *mut CodeStubAssembler,
                receiver_map,
            )),
            generic,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(name),
            )),
            generic,
            goto_hint::kNone,
        );
        let key = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            name,
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUniqueNameNoIndex(
                this as *mut CodeStubAssembler,
                key,
            )),
            generic,
            goto_hint::kNone,
        );
        // The stub cache is keyed by (JSReceiver map, unique non-index name).
        let unique_name =
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<HeapObject>(
                &raw mut (*this).base.base_CodeAssembler,
                key,
                rt::EMPTY.as_ptr(),
            ));
        Self::TryProbeStubCache(
            this,
            Isolate::has_stub_cache(CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler)),
            receiver,
            receiver_map,
            unique_name,
            if_handler,
            var_handler,
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_handler);
        {
            let p = AccessorAssembler_LoadICParameters::new_TNode_Context(
                context,
                receiver,
                TNode::<Object>::new_T::<Name>(unique_name),
                slot,
                vector,
                receiver,
                receiver_map,
                __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            );
            rt::local!(lazy_p, AccessorAssembler_LazyLoadICParameters);
            AccessorAssembler_LazyLoadICParameters::ctor(lazy_p, &raw const p);
            let _lazy_p = rt::guard(lazy_p);
            Self::HandleLoadICHandlerCase(
                this,
                lazy_p,
                TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                miss,
                &raw mut direct_exit,
                accessor_assembler_ic_mode::kNonGlobalIC,
                on_non_existent::kReturnUndefined,
                Self::kOnlyProperties,
                accessor_assembler_load_access_mode::kHas,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        // Without a feedback vector the miss handler won't fill the cache, so
        // don't pay for the runtime call.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<HeapObject>(vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4aee3.p() }),
            )),
            generic,
            goto_hint::kNone,
        );
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_T_T_T_1417::<JSAny, Name, TaggedIndex, HeapObject>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kKeyedHasIC_Miss,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            unique_name,
            slot,
            vector,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, generic);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeStubAssembler::HasProperty(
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
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        Self::KeyedLoadICPolymorphicName(this, &raw const p, accessor_assembler_load_access_mode::kHas);
    }

    pub unsafe fn BranchIfPrototypesHaveNoElements(
        this: *mut Self,
        receiver_map: TNode<Map>,
        definitely_no_elements: *mut CodeAssemblerLabel,
        possibly_elements: *mut CodeAssemblerLabel,
    ) {
        rt::local!(var_map, TypedCodeAssemblerVariable<Map>);
        TypedCodeAssemblerVariable::<Map>::ctor_T::<{ PhiMachineRepresentationOf_Map }>(
            var_map,
            receiver_map,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_map = rt::guard(var_map);
        rt::local!(loop_body, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            loop_body,
            &raw mut (*this).base.base_CodeAssembler,
            var_map as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop_body = rt::guard(loop_body);
        let empty_fixed_array = TNode::<FixedArray>::new_T::<ReadOnly<FixedArray>>(
            CodeStubAssembler::EmptyFixedArrayConstant(this as *mut CodeStubAssembler),
        );
        let empty_slow_element_dictionary = TNode::<NumberDictionary>::new_T::<ReadOnly<NumberDictionary>>(
            CodeStubAssembler::EmptySlowElementDictionaryConstant(this as *mut CodeStubAssembler),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_body);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loop_body);
        {
            let map = TypedCodeAssemblerVariable::<Map>::value(var_map);
            let prototype = TNode::<HeapObject>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(
                CodeStubAssembler::LoadMapPrototype(this as *mut CodeStubAssembler, map),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNull(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<HeapObject>(prototype),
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
            rt::local!(if_custom, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_custom,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_custom = rt::guard(if_custom);
            rt::local!(if_notcustom, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_notcustom,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_notcustom = rt::guard(if_notcustom);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCustomElementsReceiverInstanceType(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::new_T::<Uint16T>(prototype_instance_type),
                )),
                if_custom,
                if_notcustom,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_custom);
            // For string JSPrimitiveWrapper wrappers we still support the checks as
            // long as they wrap the empty string.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::new_T::<Uint16T>(prototype_instance_type),
                    instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32,
                )),
                possibly_elements,
                goto_hint::kNone,
            );
            let prototype_value = CodeStubAssembler::LoadJSPrimitiveWrapperValue(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSPrimitiveWrapper(
                    &mut CodeAssembler::Cast_T::<HeapObject>(
                        &raw mut (*this).base.base_CodeAssembler,
                        prototype,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsEmptyString(
                    this as *mut CodeStubAssembler,
                    prototype_value,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0d55f.p() }),
                )),
                if_notcustom,
                possibly_elements,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_notcustom);
            let prototype_elements = CodeStubAssembler::LoadElements(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSObject(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    prototype,
                    rt::EMPTY.as_ptr(),
                )),
            );
            TypedCodeAssemblerVariable::<Map>::op_assign(var_map, prototype_map);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<FixedArrayBase>(prototype_elements),
                    TNode::<Union_Smi_Object_aab6>::new_T::<FixedArray>(empty_fixed_array),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1a4e7.p() }),
                )),
                loop_body,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<FixedArrayBase>(prototype_elements),
                    TNode::<Union_Smi_Object_aab6>::new_T::<NumberDictionary>(empty_slow_element_dictionary),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e36eb.p() }),
                )),
                loop_body,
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
    pub unsafe fn StubCachePrimaryOffsetForTesting(
        this: *mut Self,
        name: TNode<Name>,
        map: TNode<Map>,
    ) -> TNode<IntPtrT> {
        Self::StubCachePrimaryOffset(this, name, map)
    }

    #[inline]
    pub unsafe fn StubCacheSecondaryOffsetForTesting(
        this: *mut Self,
        name: TNode<Name>,
        map: TNode<Map>,
    ) -> TNode<IntPtrT> {
        Self::StubCacheSecondaryOffset(this, name, map)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_LoadICParameters {
    pub context_: TNode<Context>,
    pub receiver_: TNode<JSAny>,
    pub name_: TNode<Object>,
    pub slot_: TNode<TaggedIndex>,
    pub vector_: TNode<HeapObject>,
    pub lookup_start_object_: TNode<JSAny>,
    pub lookup_start_object_map_: TNode<Map>,
    pub enum_index_: __Cr_optional_15d95<TNode<Smi>>,
    pub cache_type_: __Cr_optional_15d95<TNode<Object>>,
}

impl AccessorAssembler_LoadICParameters {
    /// Use MakeLoadICParameters() helper to construct this object.
    #[inline]
    pub unsafe fn new_TNode_Context(
        context: TNode<Context>,
        receiver: TNode<JSAny>,
        name: TNode<Object>,
        slot: TNode<TaggedIndex>,
        vector: TNode<HeapObject>,
        lookup_start_object: TNode<JSAny>,
        lookup_start_object_map: TNode<Map>,
        enum_index: __Cr_optional_15d95<TNode<Smi>>,
        cache_type: __Cr_optional_15d95<TNode<Object>>,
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
    pub unsafe fn new(p: *const Self, unique_name: TNode<Object>) -> Self {
        Self {
            context_: (*p).context_,
            receiver_: (*p).receiver_,
            name_: unique_name,
            slot_: (*p).slot_,
            vector_: (*p).vector_,
            lookup_start_object_: (*p).lookup_start_object_,
            lookup_start_object_map_: (*p).lookup_start_object_map_,
            enum_index_: __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_0c043(),
            cache_type_: __Cr_optional_15d95::<TNode<Object>>::__Cr_new_0c043(),
        }
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> TNode<Context> { (*this).context_ }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> TNode<JSAny> { (*this).receiver_ }

    #[inline]
    pub unsafe fn name(this: *const Self) -> TNode<Object> { (*this).name_ }

    #[inline]
    pub unsafe fn slot(this: *const Self) -> TNode<TaggedIndex> { (*this).slot_ }

    #[inline]
    pub unsafe fn vector(this: *const Self) -> TNode<HeapObject> { (*this).vector_ }

    #[inline]
    pub unsafe fn lookup_start_object(this: *const Self) -> TNode<JSAny> { (*this).lookup_start_object_ }

    #[inline]
    pub unsafe fn lookup_start_object_map(this: *const Self) -> TNode<Map> { (*this).lookup_start_object_map_ }

    #[inline]
    pub unsafe fn enum_index(this: *const Self) -> TNode<Smi> {
        *__Cr_optional_15d95::<TNode<Smi>>::__Cr_op_deref_const_d5249(&raw const (*this).enum_index_)
    }

    #[inline]
    pub unsafe fn cache_type(this: *const Self) -> TNode<Object> {
        *__Cr_optional_15d95::<TNode<Object>>::__Cr_op_deref_const_d5249(&raw const (*this).cache_type_)
    }

    /// Usable in cases where the receiver and the lookup start object are
    /// expected to be the same, i.e., when "receiver != lookup_start_object"
    /// case is not supported or not expected by the surrounding code.
    #[inline]
    pub unsafe fn receiver_and_lookup_start_object(this: *const Self) -> TNode<JSAny> { (*this).receiver_ }

    #[inline]
    pub unsafe fn receiver_and_lookup_start_object_map(this: *const Self) -> TNode<Map> {
        (*this).lookup_start_object_map_
    }

    /// This is useful for figuring out whether we know anything about receiver
    /// type. If |receiver| and |lookup_start_object| are different TNodes
    /// then this ICParameters object belongs to LoadSuperIC.
    #[inline]
    pub unsafe fn IsLoadSuperIC(this: *const Self) -> bool {
        (*this).lookup_start_object_.to_Node_ptr() != (*this).receiver_.to_Node_ptr()
    }

    #[inline]
    pub unsafe fn IsEnumeratedKeyedLoad(this: *const Self) -> bool {
        !__Cr_op_eq_T_nullopt_t_129_c3e91::<TNode<Smi>>((*this).enum_index_, nullopt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_LazyLoadICParameters {
    pub context_: __Cr_function_7c2b3<TNode<Context>>,
    pub receiver_: TNode<JSAny>,
    pub name_: __Cr_function_7c2b3<TNode<Object>>,
    pub slot_: __Cr_function_7c2b3<TNode<TaggedIndex>>,
    pub vector_: TNode<HeapObject>,
    pub lookup_start_object_: __Cr_optional_15d95<TNode<JSAny>>,
    pub lookup_start_object_map_: __Cr_optional_15d95<TNode<Map>>,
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
        __Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_dtor_8ffdf(&raw mut (*this).slot_);
        __Cr_function_7c2b3::<TNode<Object>>::__Cr_dtor_25504(&raw mut (*this).name_);
        __Cr_function_7c2b3::<TNode<Context>>::__Cr_dtor_8b3d9(&raw mut (*this).context_);
    }

    /// Use LazyMakeLoadICParameters() helper to construct this object.
    #[inline]
    pub unsafe fn ctor_function_fn(
        this: *mut Self,
        context: *mut __Cr_function_7c2b3<TNode<Context>>,
        receiver: TNode<JSAny>,
        name: *mut __Cr_function_7c2b3<TNode<Object>>,
        slot: *mut __Cr_function_7c2b3<TNode<TaggedIndex>>,
        vector: TNode<HeapObject>,
        lookup_start_object: __Cr_optional_15d95<TNode<JSAny>>,
        lookup_start_object_map: __Cr_optional_15d95<TNode<Map>>,
    ) {
        (*this).context_ = __Cr_function_7c2b3::<TNode<Context>>::__Cr_new_function_fn_ref_f9823(context);
        (*this).receiver_ = receiver;
        (*this).name_ = __Cr_function_7c2b3::<TNode<Object>>::__Cr_new_function_fn_ref_bb5b5(name);
        (*this).slot_ = __Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_new_function_fn_ref_183c5(slot);
        (*this).vector_ = vector;
        (*this).lookup_start_object_ = lookup_start_object;
        (*this).lookup_start_object_map_ = lookup_start_object_map;
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p: *const AccessorAssembler_LoadICParameters) {
        (*this).context_ = __Cr_function_7c2b3::<TNode<Context>>::__Cr_new_1f214();
        (*this).receiver_ = AccessorAssembler_LoadICParameters::receiver(p);
        (*this).name_ = __Cr_function_7c2b3::<TNode<Object>>::__Cr_new_e8f03();
        (*this).slot_ = __Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_new_8f289();
        (*this).vector_ = AccessorAssembler_LoadICParameters::vector(p);
        (*this).lookup_start_object_ = __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_T_389_124fd(
            AccessorAssembler_LoadICParameters::lookup_start_object(p),
        );
        (*this).lookup_start_object_map_ = __Cr_optional_15d95::<TNode<Map>>::__Cr_new_T_389_124fd(
            AccessorAssembler_LoadICParameters::lookup_start_object_map(p),
        );
        __Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_op_assign_Lambda_void_Lambda_ref_675_60f9a(
            &raw mut (*this).slot_,
            &mut AccessorAssembler_LazyLoadICParameters_ctor_Lambda_203 { p },
        );
        __Cr_function_7c2b3::<TNode<Context>>::__Cr_op_assign_Lambda_void_Lambda_ref_675_47095(
            &raw mut (*this).context_,
            &mut AccessorAssembler_LazyLoadICParameters_ctor_Lambda_204 { p },
        );
        __Cr_function_7c2b3::<TNode<Object>>::__Cr_op_assign_Lambda_void_Lambda_ref_675_323df(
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
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> { AccessorAssembler_LoadICParameters::slot((*this).p) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_LazyLoadICParameters_ctor_Lambda_204 {
    pub p: *const AccessorAssembler_LoadICParameters,
}

impl AccessorAssembler_LazyLoadICParameters_ctor_Lambda_204 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { AccessorAssembler_LoadICParameters::context((*this).p) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_LazyLoadICParameters_ctor_Lambda_205 {
    pub p: *const AccessorAssembler_LoadICParameters,
}

impl AccessorAssembler_LazyLoadICParameters_ctor_Lambda_205 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> { AccessorAssembler_LoadICParameters::name((*this).p) }
}

impl AccessorAssembler_LazyLoadICParameters {
    #[inline]
    pub unsafe fn context(this: *const Self) -> TNode<Context> {
        __Cr_function_7c2b3::<TNode<Context>>::call(&raw const (*this).context_)
    }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> TNode<JSAny> { (*this).receiver_ }

    #[inline]
    pub unsafe fn name(this: *const Self) -> TNode<Object> {
        __Cr_function_7c2b3::<TNode<Object>>::call(&raw const (*this).name_)
    }

    #[inline]
    pub unsafe fn slot(this: *const Self) -> TNode<TaggedIndex> {
        __Cr_function_7c2b3::<TNode<TaggedIndex>>::call(&raw const (*this).slot_)
    }

    #[inline]
    pub unsafe fn vector(this: *const Self) -> TNode<HeapObject> { (*this).vector_ }

    #[inline]
    pub unsafe fn lookup_start_object(this: *const Self) -> TNode<JSAny> {
        *__Cr_optional_15d95::<TNode<JSAny>>::__Cr_value_const_f94f7(&raw const (*this).lookup_start_object_)
    }

    /// Usable in cases where the receiver and the lookup start object are
    /// expected to be the same, i.e., when "receiver != lookup_start_object"
    /// case is not supported or not expected by the surrounding code.
    #[inline]
    pub unsafe fn receiver_and_lookup_start_object(this: *const Self) -> TNode<JSAny> { (*this).receiver_ }

    #[inline]
    pub unsafe fn receiver_and_lookup_start_object_map(this: *const Self) -> TNode<Map> {
        *__Cr_optional_15d95::<TNode<Map>>::__Cr_value_const_f94f7(&raw const (*this).lookup_start_object_map_)
    }

    /// This is useful for figuring out whether we know anything about receiver
    /// type. If |receiver| and |lookup_start_object| are different TNodes
    /// then this ICParameters object belongs to LoadSuperIC.
    #[inline]
    pub unsafe fn IsLoadSuperIC(this: *const Self) -> bool {
        op_ne_TNode_JSAny_TNode_JSAny_0(&raw const (*this).lookup_start_object_, &raw const (*this).receiver_)
    }
}

impl AccessorAssembler {
    /// Sanitizes receiver/lookup_start_object and creates the parameters object.
    #[inline]
    pub unsafe fn MakeLoadICParameters(
        this: *mut Self,
        context: TNode<Context>,
        mut receiver: TNode<JSAny>,
        name: TNode<Object>,
        slot: TNode<TaggedIndex>,
        vector: TNode<HeapObject>,
        mut maybe_lookup_start_object: __Cr_optional_15d95<TNode<JSAny>>,
        enum_index: __Cr_optional_15d95<TNode<Smi>>,
        cache_type: __Cr_optional_15d95<TNode<Object>>,
    ) -> AccessorAssembler_LoadICParameters {
        let mut lookup_start_object = TNode::<JSAny>::new();
        let mut lookup_start_object_map = TNode::<Map>::new();
        if maybe_lookup_start_object.__Cr_to_bool_const_b2e93() {
            // Don't pass maybe_lookup_start_object in such a case.
            let mut t_2 = CodeStubAssembler::SanitizeReceiverAndLoadReceiverMap(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<JSAny>(*__Cr_optional_15d95::<TNode<JSAny>>::__Cr_value_f7c19(
                    &raw mut maybe_lookup_start_object,
                )),
            );
            tuple_TNode_JSAny_ref_TNode_Map_ref::op_assign_TNode_JSAny_TNode_Map_0(
                &mut tie_TNode_JSAny_TNode_Map(&raw mut lookup_start_object, &raw mut lookup_start_object_map),
                &raw mut t_2,
            );
        } else {
            // "Lookup start object is receiver" case.
            let mut t_4 = CodeStubAssembler::SanitizeReceiverAndLoadReceiverMap(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<JSAny>(receiver),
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

    /// Sanitizes receiver/lookup_start_object and creates the parameters object.
    #[inline]
    pub unsafe fn MakeLazyLoadICParameters(
        ret: *mut AccessorAssembler_LazyLoadICParameters,
        this: *mut Self,
        context: *mut __Cr_function_7c2b3<TNode<Context>>,
        mut receiver: TNode<JSAny>,
        name: *mut __Cr_function_7c2b3<TNode<Object>>,
        slot: *mut __Cr_function_7c2b3<TNode<TaggedIndex>>,
        vector: TNode<HeapObject>,
        mut maybe_lookup_start_object: __Cr_optional_15d95<TNode<JSAny>>,
    ) {
        let mut lookup_start_object = TNode::<JSAny>::new();
        let mut lookup_start_object_map = TNode::<Map>::new();
        if maybe_lookup_start_object.__Cr_to_bool_const_b2e93() {
            // Don't pass maybe_lookup_start_object in such a case.
            let mut t_2 = CodeStubAssembler::SanitizeReceiverAndLoadReceiverMap(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<JSAny>(*__Cr_optional_15d95::<TNode<JSAny>>::__Cr_value_f7c19(
                    &raw mut maybe_lookup_start_object,
                )),
            );
            tuple_TNode_JSAny_ref_TNode_Map_ref::op_assign_TNode_JSAny_TNode_Map_0(
                &mut tie_TNode_JSAny_TNode_Map(&raw mut lookup_start_object, &raw mut lookup_start_object_map),
                &raw mut t_2,
            );
        } else {
            // "Lookup start object is receiver" case.
            let mut t_4 = CodeStubAssembler::SanitizeReceiverAndLoadReceiverMap(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<JSAny>(receiver),
            );
            tuple_TNode_JSAny_ref_TNode_Map_ref::op_assign_TNode_JSAny_TNode_Map_0(
                &mut tie_TNode_JSAny_TNode_Map(&raw mut lookup_start_object, &raw mut lookup_start_object_map),
                &raw mut t_4,
            );
            receiver = lookup_start_object;
        }
        AccessorAssembler_LazyLoadICParameters::ctor_function_fn(
            ret,
            &mut rt::scoped(__Cr_function_7c2b3::<TNode<Context>>::__Cr_new_function_fn_ref_f9823(context)).0,
            receiver,
            &mut rt::scoped(__Cr_function_7c2b3::<TNode<Object>>::__Cr_new_function_fn_ref_bb5b5(name)).0,
            &mut rt::scoped(__Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_new_function_fn_ref_183c5(slot)).0,
            vector,
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_T_389_124fd(lookup_start_object),
            __Cr_optional_15d95::<TNode<Map>>::__Cr_new_T_389_124fd(lookup_start_object_map),
        );
    }
}

pub type AccessorAssembler_StoreICMode = i32;
pub mod accessor_assembler_store_ic_mode {
    /// TODO(v8:12548): rename to kDefineKeyedOwnInLiteral
    pub const kDefault: i32 = 0;
    pub const kDefineNamedOwn: i32 = 1;
    /// Initializing store inside a literal; does not invalidate constness.
    pub const kDefineNamedOwnInLiteral: i32 = 2;
    pub const kDefineKeyedOwn: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler_StoreICParameters {
    pub context_: TNode<Context>,
    pub receiver_: TNode<JSAny>,
    pub receiver_map_: TNode<Map>,
    pub name_: TNode<Object>,
    pub value_: TNode<Object>,
    pub flags_: __Cr_optional_15d95<TNode<Smi>>,
    pub slot_: TNode<TaggedIndex>,
    pub vector_: TNode<HeapObject>,
    pub mode_: AccessorAssembler_StoreICMode,
}

impl AccessorAssembler_StoreICParameters {
    #[inline]
    pub unsafe fn new(
        context: TNode<Context>,
        receiver: TNode<JSAny>,
        receiver_map: TNode<Map>,
        name: TNode<Object>,
        value: TNode<Object>,
        flags: __Cr_optional_15d95<TNode<Smi>>,
        slot: TNode<TaggedIndex>,
        vector: TNode<HeapObject>,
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
    pub unsafe fn context(this: *const Self) -> TNode<Context> { (*this).context_ }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> TNode<JSAny> { (*this).receiver_ }

    #[inline]
    pub unsafe fn receiver_map(this: *const Self) -> TNode<Map> { (*this).receiver_map_ }

    #[inline]
    pub unsafe fn name(this: *const Self) -> TNode<Object> { (*this).name_ }

    #[inline]
    pub unsafe fn value(this: *const Self) -> TNode<Object> { (*this).value_ }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> TNode<Smi> {
        *__Cr_optional_15d95::<TNode<Smi>>::__Cr_value_const_f94f7(&raw const (*this).flags_)
    }

    #[inline]
    pub unsafe fn slot(this: *const Self) -> TNode<TaggedIndex> { (*this).slot_ }

    #[inline]
    pub unsafe fn vector(this: *const Self) -> TNode<HeapObject> { (*this).vector_ }

    /// These two are for the CSA code shared between LoadIC and StoreIC.
    #[inline]
    pub unsafe fn lookup_start_object(this: *const Self) -> TNode<Object> {
        TNode::<Object>::new_T::<JSAny>(Self::receiver(this))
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
    pub unsafe fn WithName(this: *const Self, name: TNode<Object>) -> Self {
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
    /// Sanitizes receiver and creates the parameters object.
    #[inline]
    pub unsafe fn MakeStoreICParameters(
        this: *mut Self,
        context: TNode<Context>,
        mut maybe_receiver: __Cr_optional_15d95<TNode<JSAny>>,
        name: TNode<Object>,
        value: TNode<Object>,
        flags: __Cr_optional_15d95<TNode<Smi>>,
        slot: TNode<TaggedIndex>,
        vector: TNode<HeapObject>,
        mode: AccessorAssembler_StoreICMode,
    ) -> AccessorAssembler_StoreICParameters {
        let mut receiver = TNode::<JSAny>::new();
        let mut receiver_map = TNode::<Map>::new();
        if maybe_receiver.__Cr_to_bool_const_b2e93() {
            let mut t_2 = CodeStubAssembler::SanitizeReceiverAndLoadReceiverMap(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<JSAny>(*__Cr_optional_15d95::<TNode<JSAny>>::__Cr_value_f7c19(
                    &raw mut maybe_receiver,
                )),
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

    /// This constructor is for the cases when a receiver is known to be not
    /// a Smi and thus it does not require receiver sanitation.
    #[inline]
    pub unsafe fn MakeStoreICParameters_TNode_JSAnyNotSmi(
        this: *mut Self,
        context: TNode<Context>,
        receiver: TNode<JSAnyNotSmi>,
        receiver_map: TNode<Map>,
        name: TNode<Object>,
        value: TNode<Object>,
        flags: __Cr_optional_15d95<TNode<Smi>>,
        slot: TNode<TaggedIndex>,
        vector: TNode<HeapObject>,
        mode: AccessorAssembler_StoreICMode,
    ) -> AccessorAssembler_StoreICParameters {
        AccessorAssembler_StoreICParameters::new(
            context,
            TNode::<JSAny>::new_T::<JSAnyNotSmi>(receiver),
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
        Self::kCheckPrototypeValidity | Self::kValidateTransitionHandler;
}

pub type AccessorAssembler_UseStubCache = u32;
impl AccessorAssembler {
    pub const kUseStubCache: AccessorAssembler_UseStubCache = 0;
    pub const kDontUseStubCache: AccessorAssembler_UseStubCache = 1;
}

/// Abstraction over direct and indirect exit points. Direct exits correspond to
/// tailcalls and Return, while indirect exits store the result in a variable
/// and then jump to an exit label.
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
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_b4b16::__Cr_dtor_2fc98(&raw mut (*this).indirect_return_handler_);
    }

    #[inline]
    pub unsafe fn new(assembler: *mut CodeStubAssembler) -> Self {
        Self::new_function_fn_ref(
            assembler,
            &mut rt::scoped(__Cr_function_fn_b4b16::__Cr_new_mutrtcvoid_c7b67(std::ptr::null_mut::<rt::c_void>())).0,
        )
    }

    #[inline]
    pub unsafe fn new_function_fn_ref(
        assembler: *mut CodeStubAssembler,
        indirect_return_handler: *const __Cr_function_fn_b4b16,
    ) -> Self {
        Self {
            asm_: assembler,
            indirect_return_handler_: __Cr_function_fn_b4b16::__Cr_new_function_fn_ref_9558b(indirect_return_handler),
        }
    }

    #[inline]
    pub unsafe fn new_CodeAssemblerLabel_ptr(
        assembler: *mut CodeStubAssembler,
        out: *mut CodeAssemblerLabel,
        var_result: *mut TypedCodeAssemblerVariable<Object>,
    ) -> Self {
        rt::temp!(t_1, __Cr_function_fn_b4b16);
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
    pub var_result: *mut TypedCodeAssemblerVariable<Object>,
    pub assembler: *mut CodeStubAssembler,
    pub out: *mut CodeAssemblerLabel,
}

impl ExitPoint_new_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, result: TNode<Object>) {
        TypedCodeAssemblerVariable::<Object>::op_assign((*this).var_result, result);
        CodeAssembler::Goto((*this).assembler as *mut CodeAssembler, (*this).out);
    }
}

impl ExitPoint {
    #[inline]
    pub unsafe fn ReturnCallRuntime_TNode_Name_184c(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Context>,
        args: TNode<Name>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
        args_6: TNode<Smi>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_T_T_T_1417::<Name, TaggedIndex, HeapObject, Smi>(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode::<Object>::new_T::<Context>(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_T_T_1410::<
                    Name,
                    TaggedIndex,
                    HeapObject,
                    Smi,
                    Object,
                >(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode::<Object>::new_T::<Context>(context),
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
        context: TNode<Context>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<JSAny>,
        args_6: TNode<Smi>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_Object_5b99(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode::<Object>::new_T::<Context>(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::compiler_CallRuntime_FunctionId_TNode_Object_TNode_Object_TNode_Obje_caecb::<JSAny, Smi>(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode::<Object>::new_T::<Context>(context),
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
        context: TNode<Context>,
        args: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
        args_6: TNode<JSAny>,
        args_7: TNode<Object>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_TNode_Object_T_T_T_TNod::<
                TaggedIndex,
                HeapObject,
                JSAny,
            >(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode::<Object>::new_T::<Context>(context),
                args,
                args_4,
                args_5,
                args_6,
                args_7,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_e569(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode::<Object>::new_T::<Context>(context),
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
        context: TNode<Context>,
        args: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_TNode_Object_T_T_1417::<TaggedIndex, HeapObject>(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode::<Object>::new_T::<Context>(context),
                args,
                args_4,
                args_5,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_309d(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode::<Object>::new_T::<Context>(context),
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
        context: TNode<Context>,
        args: TNode<Object>,
        args_4: TNode<JSAny>,
        args_5: TNode<Object>,
        args_6: TNode<InterceptorInfo>,
        args_7: TNode<TaggedIndex>,
        args_8: TNode<HeapObject>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_Object_ca67(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode::<Object>::new_T::<Context>(context),
                args,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_7893(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode::<Object>::new_T::<Context>(context),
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
        context: TNode<Context>,
        args: TNode<Object>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_Object_FunctionId_TNode_Object_TNode_Object_1417(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode::<Object>::new_T::<Context>(context),
                args,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode::<Object>::new_T::<Context>(context),
                    args,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallRuntime_TNode_Smi_ab80(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Context>,
        args: TNode<Smi>,
        args_4: TNode<Name>,
        args_5: TNode<HeapObject>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_T_T_1417::<Smi, Name, HeapObject>(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode::<Object>::new_T::<Context>(context),
                args,
                args_4,
                args_5,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_T_1410::<Smi, Name, HeapObject>(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode::<Object>::new_T::<Context>(context),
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
        context: TNode<Context>,
        args: TNode<JSAny>,
        args_4: TNode<Name>,
        args_5: TNode<Object>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_TNode_JSAny_T_TNode_Obj::<Name>(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode::<Object>::new_T::<Context>(context),
                args,
                args_4,
                args_5,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_TNode_Object_1410::<JSAny, Name>(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode::<Object>::new_T::<Context>(context),
                    args,
                    args_4,
                    args_5,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallRuntime<T: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Context>,
        args: TNode<JSAny>,
        args_4: TNode<Object>,
        args_5: TNode<TaggedIndex>,
        args_6: TNode<T>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_T_T_1417::<JSAny, TaggedIndex, T>(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode::<Object>::new_T::<Context>(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_TNode_JSAny::<T>(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode::<Object>::new_T::<Context>(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallBuiltin<T: Copy, U: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        args: TNode<T>,
        args_4: TNode<U>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<T, U>(
                (*this).asm_ as *mut CodeAssembler,
                builtin,
                TNode::<Object>::new_T::<Context>(context),
                args,
                args_4,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<T, U, Object>(
                    (*this).asm_ as *mut CodeAssembler,
                    builtin,
                    TNode::<Object>::new_T::<Context>(context),
                    args,
                    args_4,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallBuiltin_Builtin_TNode_Context_T_T_T_780<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_1481::<T, U, V>(
                (*this).asm_ as *mut CodeAssembler,
                builtin,
                TNode::<Object>::new_T::<Context>(context),
                args,
                args_4,
                args_5,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<T, U, V, Object>(
                    (*this).asm_ as *mut CodeAssembler,
                    builtin,
                    TNode::<Object>::new_T::<Context>(context),
                    args,
                    args_4,
                    args_5,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ReturnCallBuiltin_Builtin_TNode_Context_T_T_T_T_780<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<T, U, V, W>(
                (*this).asm_ as *mut CodeAssembler,
                builtin,
                TNode::<Object>::new_T::<Context>(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<T, U, V, W, Object>(
                    (*this).asm_ as *mut CodeAssembler,
                    builtin,
                    TNode::<Object>::new_T::<Context>(context),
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
        context: TNode<Context>,
        args: TNode<JSAny>,
        args_4: TNode<Object>,
        args_5: TNode<JSAny>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_TNode_JSAny_TNode_Objec::<JSAny>(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode::<Object>::new_T::<Context>(context),
                args,
                args_4,
                args_5,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_TNode_Object_T_1410::<JSAny, JSAny>(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode::<Object>::new_T::<Context>(context),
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
        context: TNode<Context>,
        args: TNode<JSAny>,
        args_4: TNode<Object>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_1417::<JSAny>(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode::<Object>::new_T::<Context>(context),
                args,
                args_4,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_TNode_Object_1410::<JSAny, Object>(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode::<Object>::new_T::<Context>(context),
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
        context: TNode<Context>,
        args: TNode<JSAny>,
        args_4: TNode<JSAny>,
        args_5: TNode<Object>,
        args_6: TNode<TaggedIndex>,
        args_7: TNode<HeapObject>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::TailCallRuntime_TNode_JSAny_edd2(
                (*this).asm_ as *mut CodeAssembler,
                function,
                TNode::<Object>::new_T::<Context>(context),
                args,
                args_4,
                args_5,
                args_6,
                args_7,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::CallRuntime_Object_bf34(
                    (*this).asm_ as *mut CodeAssembler,
                    function,
                    TNode::<Object>::new_T::<Context>(context),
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
    pub unsafe fn ReturnCallStub_TNode_JSAny_08c3(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Context>,
        args: TNode<JSAny>,
        args_5: TNode<Object>,
        args_6: TNode<TaggedIndex>,
        args_7: TNode<HeapObject>,
    ) {
        if Self::IsDirect(this) {
            CodeAssembler::compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_5b46d::<
                JSAny,
                Object,
                TaggedIndex,
                HeapObject,
            >(
                (*this).asm_ as *mut CodeAssembler,
                descriptor,
                target,
                TNode::<Object>::new_T::<Context>(context),
                args,
                args_5,
                args_6,
                args_7,
            );
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(
                &raw const (*this).indirect_return_handler_,
                CodeAssembler::compiler_CallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_9cf87::<
                    JSAny,
                    Object,
                    TaggedIndex,
                    HeapObject,
                    Object,
                >(
                    (*this).asm_ as *mut CodeAssembler,
                    descriptor,
                    target,
                    TNode::<Object>::new_T::<Context>(context),
                    args,
                    args_5,
                    args_6,
                    args_7,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn Return(this: *mut Self, result: TNode<Object>) {
        if Self::IsDirect(this) {
            CodeAssembler::Return_TNode_Object((*this).asm_ as *mut CodeAssembler, result);
        } else {
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(&raw const (*this).indirect_return_handler_, result);
        }
    }

    #[inline]
    pub unsafe fn IsDirect(this: *const Self) -> bool {
        !__Cr_function_fn_b4b16::to_bool(&raw const (*this).indirect_return_handler_)
    }
}
