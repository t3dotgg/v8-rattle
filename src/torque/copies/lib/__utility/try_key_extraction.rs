//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::copies::lib::__utility::priority_tag::__priority_tag_1;
use crate::lib::__utility::pair::{
    pair_44d5, pair_4f21, pair_737e, pair_9d8a, pair_const_string_string, pair_e210, pair_e9ac, pair_usize_usize,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, tuple};
use crate::src::torque::ast::BitFieldStructDeclaration;
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__hash_table::{
    __hash_table_05a1___emplace_unique_bb12_Lambda_792, __hash_table_05a1___emplace_unique_bb12_Lambda_841,
    __hash_table_179b___emplace_unique_pair_const_Value_ptr_usize_Lambda_792,
    __hash_table_179b___emplace_unique_pair_const_Value_ptr_usize_Lambda_841,
    __hash_table_251f___emplace_unique_b820_Lambda_792, __hash_table_251f___emplace_unique_b820_Lambda_841,
    __hash_table_29a1___emplace_unique_e4f5_Lambda_792, __hash_table_29a1___emplace_unique_e4f5_Lambda_841,
    __hash_table_46de___emplace_unique_39e7_Lambda_792, __hash_table_46de___emplace_unique_39e7_Lambda_841,
    __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_792,
    __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_841,
    __hash_table_5868___emplace_unique_c034_Lambda_792, __hash_table_5868___emplace_unique_c034_Lambda_841,
    __hash_table_5d2b___emplace_unique_3f14_Lambda_792, __hash_table_5d2b___emplace_unique_3f14_Lambda_841,
    __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_792,
    __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_841,
    __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_792,
    __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_841,
    __hash_table_9907___emplace_unique_43a4_Lambda_792, __hash_table_9907___emplace_unique_43a4_Lambda_841,
    __hash_table_9e14___emplace_unique_038b_Lambda_792, __hash_table_9e14___emplace_unique_038b_Lambda_841,
    __hash_table_9e14___emplace_unique_1449_Lambda_792, __hash_table_9e14___emplace_unique_1449_Lambda_841,
    __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_792,
    __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_841,
    __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_792,
    __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_841,
    __hash_table_adc8___emplace_unique_4f94_Lambda_792, __hash_table_adc8___emplace_unique_4f94_Lambda_841,
    __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_792,
    __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_841,
    __hash_table_caa5___emplace_unique_pair_const_Field_ptr_usize_Lambda_792,
    __hash_table_caa5___emplace_unique_pair_const_Field_ptr_usize_Lambda_841,
    __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_792,
    __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_841,
    __hash_table_d359___emplace_unique_pair_const_Declarable_ptr_usize_Lambda_792,
    __hash_table_d359___emplace_unique_pair_const_Declarable_ptr_usize_Lambda_841,
    __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_792,
    __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_841,
    __hash_table_string_e946___emplace_unique_string_ref_Lambda_792,
    __hash_table_string_e946___emplace_unique_string_ref_Lambda_841,
};
use crate::src::torque::copies::lib::__tree::{
    __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1078_666e6,
    __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1078_6ae8d,
    __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1090_a3076,
    __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1090_eaddc,
    __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1078,
    __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1090,
    __tree_0a60___emplace_unique_0d4b_Lambda_1078, __tree_0a60___emplace_unique_0d4b_Lambda_1090,
    __tree_1524___emplace_unique_859f_Lambda_1078, __tree_1524___emplace_unique_859f_Lambda_1090,
    __tree_1b91___emplace_unique_89c7_Lambda_1078, __tree_1b91___emplace_unique_89c7_Lambda_1090,
    __tree_1cc0___emplace_unique_dc4f_Lambda_1078, __tree_1cc0___emplace_unique_dc4f_Lambda_1090,
    __tree_2d39___emplace_unique_10a2_Lambda_1078, __tree_2d39___emplace_unique_10a2_Lambda_1090,
    __tree_2d39___emplace_unique_6010_Lambda_1078, __tree_2d39___emplace_unique_6010_Lambda_1090,
    __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078,
    __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1090,
    __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078,
    __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090, __tree_31fe___emplace_unique_38a9_Lambda_1078,
    __tree_31fe___emplace_unique_38a9_Lambda_1090, __tree_336d___emplace_unique_9ad6_Lambda_1078,
    __tree_336d___emplace_unique_9ad6_Lambda_1090, __tree_34ed___emplace_unique_30a0_Lambda_1078,
    __tree_34ed___emplace_unique_30a0_Lambda_1090,
    __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1078,
    __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1090,
    __tree_4ebd___emplace_unique_4883_Lambda_1078, __tree_4ebd___emplace_unique_4883_Lambda_1090,
    __tree_5261___emplace_unique_string_ref_SourceId_Lambda_1078,
    __tree_5261___emplace_unique_string_ref_SourceId_Lambda_1090, __tree_5310___emplace_unique_1ba2_Lambda_1078,
    __tree_5310___emplace_unique_1ba2_Lambda_1090, __tree_5310___emplace_unique_7c25_Lambda_1078,
    __tree_5310___emplace_unique_7c25_Lambda_1090, __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1078,
    __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1090, __tree_6eee___emplace_unique_332f_Lambda_1078,
    __tree_6eee___emplace_unique_332f_Lambda_1090, __tree_7288___emplace_unique_e40d_Lambda_1078,
    __tree_7288___emplace_unique_e40d_Lambda_1090, __tree_77e3___emplace_unique_32b5_Lambda_1078,
    __tree_77e3___emplace_unique_32b5_Lambda_1090, __tree_789d___emplace_unique_8e99_Lambda_1078,
    __tree_789d___emplace_unique_8e99_Lambda_1090, __tree_87d0___emplace_unique_string_ref_SourcePosition_Lambda_1078,
    __tree_87d0___emplace_unique_string_ref_SourcePosition_Lambda_1090,
    __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1078,
    __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1090,
    __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1078,
    __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1090,
    __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1078,
    __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1090, __tree_a362___emplace_unique_cdd6_Lambda_1078,
    __tree_a362___emplace_unique_cdd6_Lambda_1090, __tree_b174___emplace_unique_93cd_Lambda_1078,
    __tree_b174___emplace_unique_93cd_Lambda_1090,
    __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1078,
    __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1090,
    __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1078,
    __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1090,
    __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1078,
    __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1090,
    __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1186,
    __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1202,
    __tree_d516___emplace_unique_string_ref_c1b3_Lambda_1078, __tree_d516___emplace_unique_string_ref_c1b3_Lambda_1090,
    __tree_d516___emplace_unique_string_ref_d092_Lambda_1078, __tree_d516___emplace_unique_string_ref_d092_Lambda_1090,
    __tree_d7a3___emplace_unique_d99a_Lambda_1078, __tree_d7a3___emplace_unique_d99a_Lambda_1090,
    __tree_d938___emplace_unique_e915_Lambda_1078, __tree_d938___emplace_unique_e915_Lambda_1090,
    __tree_e16a___emplace_unique_65a4_Lambda_1078, __tree_e16a___emplace_unique_65a4_Lambda_1090,
    __tree_string_f36e___emplace_unique_string_Lambda_1078, __tree_string_f36e___emplace_unique_string_Lambda_1090,
    __tree_string_f36e___emplace_unique_string_ref_Lambda_1078,
    __tree_string_f36e___emplace_unique_string_ref_Lambda_1090,
    __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda_1186,
    __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda_1202,
};
use crate::src::torque::copies::lib::__utility::pair::{
    __Cr_pair_const_Declarable_ptr_usize_df493, __Cr_pair_const_Field_ptr_usize_5a304,
    __Cr_pair_const_Value_ptr_usize_4884e, pair_00ca, pair_0490, pair_06fa, pair_0c65, pair_0de8, pair_121b, pair_1cda,
    pair_2054, pair_2246, pair_2a40, pair_2f16, pair_3131, pair_35fc, pair_3732, pair_3795, pair_3c96, pair_3d2f,
    pair_3ef2, pair_42be, pair_4677, pair_4b48, pair_594f, pair_6861, pair_7c13, pair_83db, pair_98b4, pair_9ba9,
    pair_Callable_ptr_usize, pair_DefinitionLocation_string, pair_TorqueMacro_ptr_SourceId, pair_a6d0, pair_b503,
    pair_ba15, pair_bd38, pair_c46d, pair_c608, pair_c991, pair_const_string_LocalValue, pair_const_string_ab2a,
    pair_d049, pair_d200, pair_d238, pair_d459, pair_d53f, pair_d765, pair_d8d9, pair_d9be, pair_e04f, pair_e2c0,
    pair_e64d, pair_ebeb, pair_string_JsonValue,
};
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::copies::lib::tuple::{
    __Cr_get_0_Expression_ptr_ref_tuple_Expression_ptr_ref_ref_1086_0c7ed,
    __Cr_get_0_Expression_ptr_ref_tuple_Expression_ptr_ref_ref_1086_b3884,
    __Cr_get_0_string_ref_tuple_string_ref_ref_1086_29ead, __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd,
    __Cr_tuple_Expression_ptr_ref_1ab56, __Cr_tuple_Expression_ptr_ref_be346, get_0_ClassType_ptr_ref,
    get_0_ExternMacro_ptr_ref, get_0_SourceId_ref, get_0_fn_ref, get_0_vector_const_Type_ptr_ref,
    tuple_ClassType_ptr_ref, tuple_ExternMacro_ptr_ref, tuple_SourceId_ref, tuple_fn_ref,
    tuple_vector_const_Type_ptr_ref,
};
use crate::src::torque::declarable::Macro;
use crate::src::torque::earley_parser::Item;
use crate::src::torque::global_context::CppInclude;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::types::{BuiltinPointerType, ClassType, Type, UnionType};

pub unsafe fn __try_key_extraction_impl_c2f1(
    p1: __priority_tag_1,
    __with_key: __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_792,
    p3: __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_841,
    __arg: *mut *const ClassType,
) -> pair_0c65 {
    __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_const_Item_ptr_00dd(
    p1: __priority_tag_1,
    __with_key: __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1078,
    p3: __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1090,
    __arg: *mut *const Item,
) -> pair_3732 {
    __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_const_Macro_ptr_d2dc(
    p1: __priority_tag_1,
    __with_key: __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_792,
    p3: __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_841,
    __arg: *const *const Macro,
) -> pair_a6d0 {
    __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_792::call(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_const_Type_ptr_3118(
    p1: __priority_tag_1,
    __with_key: __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1078,
    p3: __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1090,
    __arg: *mut *const Type,
) -> pair_4677 {
    __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_const_Type_ptr_0176(
    p1: __priority_tag_1,
    __with_key: __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1078,
    p3: __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1090,
    __arg: *const *const Type,
) -> pair_4677 {
    __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_const_Type_ptr_3378(
    p1: __priority_tag_1,
    __with_key: __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1186,
    p3: __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1202,
    __arg: *const *const Type,
) {
    __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1186::call(&raw const __with_key, __arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_709e(
    p1: __priority_tag_1,
    __with_key: __tree_a362___emplace_unique_cdd6_Lambda_1078,
    p3: __tree_a362___emplace_unique_cdd6_Lambda_1090,
    __arg: *const pair_TorqueMacro_ptr_SourceId,
) -> pair_d238 {
    __tree_a362___emplace_unique_cdd6_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_bb81(
    p1: __priority_tag_1,
    __with_key: __hash_table_string_e946___emplace_unique_string_ref_Lambda_792,
    p3: __hash_table_string_e946___emplace_unique_string_ref_Lambda_841,
    __arg: *const string,
) -> pair_737e {
    __hash_table_string_e946___emplace_unique_string_ref_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_2143(
    p1: __priority_tag_1,
    __with_key: __tree_string_f36e___emplace_unique_string_ref_Lambda_1078,
    p3: __tree_string_f36e___emplace_unique_string_ref_Lambda_1090,
    __arg: *const string,
) -> pair_44d5 {
    __tree_string_f36e___emplace_unique_string_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_738d(
    p1: __priority_tag_1,
    __with_key: __tree_string_f36e___emplace_unique_string_Lambda_1078,
    p3: __tree_string_f36e___emplace_unique_string_Lambda_1090,
    __arg: *mut string,
) -> pair_44d5 {
    __tree_string_f36e___emplace_unique_string_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_void_d1a1(
    p1: __priority_tag_1,
    __with_key: __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda_1186,
    p3: __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda_1202,
    __arg: *const string,
) {
    __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda_1186::call(
        &raw const __with_key,
        __arg,
        __arg,
    );
}

pub unsafe fn __try_key_extraction_impl_Block_ptr_a98a(
    p1: __priority_tag_1,
    __with_key: __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_792,
    p3: __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_841,
    __arg: *const *mut Block,
) -> pair_594f {
    __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_b9df(
    p1: __priority_tag_1,
    __with_key: __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_792,
    p3: __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_841,
    __arg: *mut BuiltinPointerType,
) -> pair_98b4 {
    __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_CppInclude_3e3f(
    p1: __priority_tag_1,
    __with_key: __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1078,
    p3: __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1090,
    __arg: *mut CppInclude,
) -> pair_1cda {
    __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_SourceId_cda2(
    p1: __priority_tag_1,
    __with_key: __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1078,
    p3: __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1090,
    __arg: *const SourceId,
) -> pair_e04f {
    __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_SourceId_d254(
    p1: __priority_tag_1,
    __with_key: __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1078,
    p3: __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1090,
    __arg: *mut SourceId,
) -> pair_e04f {
    __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_UnionType_9d38(
    p1: __priority_tag_1,
    __with_key: __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_792,
    p3: __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_841,
    __arg: *mut UnionType,
) -> pair_3795 {
    __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_7a1f(
    p1: __priority_tag_1,
    __with_key: __hash_table_d359___emplace_unique_pair_const_Declarable_ptr_usize_Lambda_792,
    p3: __hash_table_d359___emplace_unique_pair_const_Declarable_ptr_usize_Lambda_841,
    __arg: *mut __Cr_pair_const_Declarable_ptr_usize_df493,
) -> pair_e2c0 {
    __hash_table_d359___emplace_unique_pair_const_Declarable_ptr_usize_Lambda_792::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_const_Field_ptr_d0fb(
    p1: __priority_tag_1,
    __with_key: __hash_table_caa5___emplace_unique_pair_const_Field_ptr_usize_Lambda_792,
    p3: __hash_table_caa5___emplace_unique_pair_const_Field_ptr_usize_Lambda_841,
    __arg: *mut __Cr_pair_const_Field_ptr_usize_5a304,
) -> pair_7c13 {
    __hash_table_caa5___emplace_unique_pair_const_Field_ptr_usize_Lambda_792::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_const_Value_ptr_9d0e(
    p1: __priority_tag_1,
    __with_key: __hash_table_179b___emplace_unique_pair_const_Value_ptr_usize_Lambda_792,
    p3: __hash_table_179b___emplace_unique_pair_const_Value_ptr_usize_Lambda_841,
    __arg: *mut __Cr_pair_const_Value_ptr_usize_4884e,
) -> pair_2f16 {
    __hash_table_179b___emplace_unique_pair_const_Value_ptr_usize_Lambda_792::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_d4ea(
    p1: __priority_tag_1,
    __with_key: __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_792,
    p3: __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_841,
    __arg: *const pair_const_string_string,
) -> pair_9d8a {
    __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_792::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_552e(
    p1: __priority_tag_1,
    __with_key: __tree_77e3___emplace_unique_32b5_Lambda_1078,
    p3: __tree_77e3___emplace_unique_32b5_Lambda_1090,
    __arg: *mut pair_const_string_ab2a,
) -> pair_3d2f {
    __tree_77e3___emplace_unique_32b5_Lambda_1078::call(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_10c0(
    p1: __priority_tag_1,
    __with_key: __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078,
    p3: __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1090,
    __arg: *mut pair_const_string_string,
) -> pair_4f21 {
    __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_114e(
    p1: __priority_tag_1,
    __with_key: __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1078,
    p3: __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1090,
    __arg: *mut pair_const_string_LocalValue,
) -> pair_3c96 {
    __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1078::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_04d7(
    p1: __priority_tag_1,
    __with_key: __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1078,
    p3: __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1090,
    __arg: *mut pair_string_JsonValue,
) -> pair_2a40 {
    __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1078::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_33e0(
    p1: __priority_tag_1,
    __with_key: __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_792,
    p3: __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_841,
    __arg: *mut pair_usize_usize,
) -> pair_e9ac {
    __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_792::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_9f2d(
    p1: __priority_tag_1,
    __with_key: __tree_4ebd___emplace_unique_4883_Lambda_1078,
    p3: __tree_4ebd___emplace_unique_4883_Lambda_1090,
    __arg: *mut pair_e64d,
) -> pair_9ba9 {
    __tree_4ebd___emplace_unique_4883_Lambda_1078::call(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_Callable_ptr_2f39(
    p1: __priority_tag_1,
    __with_key: __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_792,
    p3: __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_841,
    __arg: *mut pair_Callable_ptr_usize,
) -> pair_00ca {
    __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_792::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_0e32(
    p1: __priority_tag_1,
    __with_key: __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1078,
    p3: __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1090,
    __arg: *mut pair_DefinitionLocation_string,
) -> pair_0de8 {
    __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1078::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_4ed2(
    p1: __priority_tag_1,
    __with_key: __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1078_6ae8d,
    p3: __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1090_a3076,
    __arg1: *const string,
    __arg2: *mut *const JsonObject,
) -> pair_c608 {
    __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1078_6ae8d::call(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_3cbb(
    p1: __priority_tag_1,
    __with_key: __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1078_666e6,
    p3: __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1090_eaddc,
    __arg1: *mut string,
    __arg2: *mut *const JsonObject,
) -> pair_c608 {
    __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1078_666e6::call(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_343e(
    p1: __priority_tag_1,
    __with_key: __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078,
    p3: __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090,
    __arg1: *mut string,
    __arg2: *const string,
) -> pair_4f21 {
    __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_b51b(
    p1: __priority_tag_1,
    __with_key: __tree_d516___emplace_unique_string_ref_c1b3_Lambda_1078,
    p3: __tree_d516___emplace_unique_string_ref_c1b3_Lambda_1090,
    __arg1: *const string,
    __arg2: *mut *mut BitFieldStructDeclaration,
) -> pair_42be {
    __tree_d516___emplace_unique_string_ref_c1b3_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_9ed6(
    p1: __priority_tag_1,
    __with_key: __tree_d516___emplace_unique_string_ref_d092_Lambda_1078,
    p3: __tree_d516___emplace_unique_string_ref_d092_Lambda_1090,
    __arg1: *mut string,
    __arg2: *mut *mut BitFieldStructDeclaration,
) -> pair_42be {
    __tree_d516___emplace_unique_string_ref_d092_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_254c(
    p1: __priority_tag_1,
    __with_key: __tree_5261___emplace_unique_string_ref_SourceId_Lambda_1078,
    p3: __tree_5261___emplace_unique_string_ref_SourceId_Lambda_1090,
    __arg1: *mut string,
    __arg2: *mut SourceId,
) -> pair_3131 {
    __tree_5261___emplace_unique_string_ref_SourceId_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_4146(
    p1: __priority_tag_1,
    __with_key: __tree_87d0___emplace_unique_string_ref_SourcePosition_Lambda_1078,
    p3: __tree_87d0___emplace_unique_string_ref_SourcePosition_Lambda_1090,
    __arg1: *const string,
    __arg2: *mut SourcePosition,
) -> pair_d200 {
    __tree_87d0___emplace_unique_string_ref_SourcePosition_Lambda_1078::call(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_fn_2b41(
    p1: __priority_tag_1,
    __with_key: __tree_e16a___emplace_unique_65a4_Lambda_1078,
    p3: __tree_e16a___emplace_unique_65a4_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_fn_ref,
    __tuple2: *mut tuple,
) -> pair_3ef2 {
    __tree_e16a___emplace_unique_65a4_Lambda_1078::call(
        &raw const __with_key,
        get_0_fn_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_6dee(
    p1: __priority_tag_1,
    __with_key: __hash_table_adc8___emplace_unique_4f94_Lambda_792,
    p3: __hash_table_adc8___emplace_unique_4f94_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_ClassType_ptr_ref,
    __tuple2: *mut tuple,
) -> pair_2054 {
    __hash_table_adc8___emplace_unique_4f94_Lambda_792::call(
        &raw const __with_key,
        get_0_ClassType_ptr_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_9f6f(
    p1: __priority_tag_1,
    __with_key: __hash_table_9e14___emplace_unique_1449_Lambda_792,
    p3: __hash_table_9e14___emplace_unique_1449_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_Expression_ptr_ref_1ab56,
    __tuple2: *mut tuple,
) -> pair_d765 {
    __hash_table_9e14___emplace_unique_1449_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_Expression_ptr_ref_tuple_Expression_ptr_ref_ref_1086_0c7ed(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_80b5(
    p1: __priority_tag_1,
    __with_key: __hash_table_9e14___emplace_unique_038b_Lambda_792,
    p3: __hash_table_9e14___emplace_unique_038b_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_Expression_ptr_ref_be346,
    __tuple2: *mut tuple,
) -> pair_d765 {
    __hash_table_9e14___emplace_unique_038b_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_Expression_ptr_ref_tuple_Expression_ptr_ref_ref_1086_b3884(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_ffb5(
    p1: __priority_tag_1,
    __with_key: __tree_34ed___emplace_unique_30a0_Lambda_1078,
    p3: __tree_34ed___emplace_unique_30a0_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_ExternMacro_ptr_ref,
    __tuple2: *mut tuple,
) -> pair_c991 {
    __tree_34ed___emplace_unique_30a0_Lambda_1078::call(
        &raw const __with_key,
        get_0_ExternMacro_ptr_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_27af(
    p1: __priority_tag_1,
    __with_key: __hash_table_29a1___emplace_unique_e4f5_Lambda_792,
    p3: __hash_table_29a1___emplace_unique_e4f5_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_7c4f5,
    __tuple2: *mut tuple,
) -> pair_35fc {
    __hash_table_29a1___emplace_unique_e4f5_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_29ead(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_2971(
    p1: __priority_tag_1,
    __with_key: __hash_table_5d2b___emplace_unique_3f14_Lambda_792,
    p3: __hash_table_5d2b___emplace_unique_3f14_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_d8d9 {
    __hash_table_5d2b___emplace_unique_3f14_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_0daf(
    p1: __priority_tag_1,
    __with_key: __hash_table_05a1___emplace_unique_bb12_Lambda_792,
    p3: __hash_table_05a1___emplace_unique_bb12_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_06fa {
    __hash_table_05a1___emplace_unique_bb12_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_d5d6(
    p1: __priority_tag_1,
    __with_key: __hash_table_46de___emplace_unique_39e7_Lambda_792,
    p3: __hash_table_46de___emplace_unique_39e7_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_4b48 {
    __hash_table_46de___emplace_unique_39e7_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_f5fb(
    p1: __priority_tag_1,
    __with_key: __hash_table_9907___emplace_unique_43a4_Lambda_792,
    p3: __hash_table_9907___emplace_unique_43a4_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_d049 {
    __hash_table_9907___emplace_unique_43a4_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_196e(
    p1: __priority_tag_1,
    __with_key: __tree_d938___emplace_unique_e915_Lambda_1078,
    p3: __tree_d938___emplace_unique_e915_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_ebeb {
    __tree_d938___emplace_unique_e915_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_a4f6(
    p1: __priority_tag_1,
    __with_key: __tree_b174___emplace_unique_93cd_Lambda_1078,
    p3: __tree_b174___emplace_unique_93cd_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_121b {
    __tree_b174___emplace_unique_93cd_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_b703(
    p1: __priority_tag_1,
    __with_key: __tree_0a60___emplace_unique_0d4b_Lambda_1078,
    p3: __tree_0a60___emplace_unique_0d4b_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_0490 {
    __tree_0a60___emplace_unique_0d4b_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_4f6e(
    p1: __priority_tag_1,
    __with_key: __tree_2d39___emplace_unique_6010_Lambda_1078,
    p3: __tree_2d39___emplace_unique_6010_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_4f21 {
    __tree_2d39___emplace_unique_6010_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_a68e(
    p1: __priority_tag_1,
    __with_key: __tree_2d39___emplace_unique_10a2_Lambda_1078,
    p3: __tree_2d39___emplace_unique_10a2_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_7c4f5,
    __tuple2: *mut tuple,
) -> pair_4f21 {
    __tree_2d39___emplace_unique_10a2_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_29ead(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_c57a(
    p1: __priority_tag_1,
    __with_key: __tree_336d___emplace_unique_9ad6_Lambda_1078,
    p3: __tree_336d___emplace_unique_9ad6_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_c46d {
    __tree_336d___emplace_unique_9ad6_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_02db(
    p1: __priority_tag_1,
    __with_key: __tree_6eee___emplace_unique_332f_Lambda_1078,
    p3: __tree_6eee___emplace_unique_332f_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_e210 {
    __tree_6eee___emplace_unique_332f_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_5c26(
    p1: __priority_tag_1,
    __with_key: __tree_1524___emplace_unique_859f_Lambda_1078,
    p3: __tree_1524___emplace_unique_859f_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_83db {
    __tree_1524___emplace_unique_859f_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_3dd5(
    p1: __priority_tag_1,
    __with_key: __tree_1b91___emplace_unique_89c7_Lambda_1078,
    p3: __tree_1b91___emplace_unique_89c7_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_d53f {
    __tree_1b91___emplace_unique_89c7_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_7634(
    p1: __priority_tag_1,
    __with_key: __tree_5310___emplace_unique_1ba2_Lambda_1078,
    p3: __tree_5310___emplace_unique_1ba2_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_2a40 {
    __tree_5310___emplace_unique_1ba2_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_5532(
    p1: __priority_tag_1,
    __with_key: __tree_5310___emplace_unique_7c25_Lambda_1078,
    p3: __tree_5310___emplace_unique_7c25_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_7c4f5,
    __tuple2: *mut tuple,
) -> pair_2a40 {
    __tree_5310___emplace_unique_7c25_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_29ead(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_072a(
    p1: __priority_tag_1,
    __with_key: __hash_table_5868___emplace_unique_c034_Lambda_792,
    p3: __hash_table_5868___emplace_unique_c034_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_vector_const_Type_ptr_ref,
    __tuple2: *mut tuple,
) -> pair_d459 {
    __hash_table_5868___emplace_unique_c034_Lambda_792::call(
        &raw const __with_key,
        get_0_vector_const_Type_ptr_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_2447(
    p1: __priority_tag_1,
    __with_key: __hash_table_251f___emplace_unique_b820_Lambda_792,
    p3: __hash_table_251f___emplace_unique_b820_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_vector_const_Type_ptr_ref,
    __tuple2: *mut tuple,
) -> pair_2246 {
    __hash_table_251f___emplace_unique_b820_Lambda_792::call(
        &raw const __with_key,
        get_0_vector_const_Type_ptr_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_SourceId_08f2(
    p1: __priority_tag_1,
    __with_key: __tree_d7a3___emplace_unique_d99a_Lambda_1078,
    p3: __tree_d7a3___emplace_unique_d99a_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_SourceId_ref,
    __tuple2: *mut tuple,
) -> pair_bd38 {
    __tree_d7a3___emplace_unique_d99a_Lambda_1078::call(
        &raw const __with_key,
        get_0_SourceId_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_SourceId_c095(
    p1: __priority_tag_1,
    __with_key: __tree_7288___emplace_unique_e40d_Lambda_1078,
    p3: __tree_7288___emplace_unique_e40d_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_SourceId_ref,
    __tuple2: *mut tuple,
) -> pair_b503 {
    __tree_7288___emplace_unique_e40d_Lambda_1078::call(
        &raw const __with_key,
        get_0_SourceId_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_SourceId_e8e0(
    p1: __priority_tag_1,
    __with_key: __tree_789d___emplace_unique_8e99_Lambda_1078,
    p3: __tree_789d___emplace_unique_8e99_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_SourceId_ref,
    __tuple2: *mut tuple,
) -> pair_6861 {
    __tree_789d___emplace_unique_8e99_Lambda_1078::call(
        &raw const __with_key,
        get_0_SourceId_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_SourceId_3661(
    p1: __priority_tag_1,
    __with_key: __tree_31fe___emplace_unique_38a9_Lambda_1078,
    p3: __tree_31fe___emplace_unique_38a9_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_SourceId_ref,
    __tuple2: *mut tuple,
) -> pair_ba15 {
    __tree_31fe___emplace_unique_38a9_Lambda_1078::call(
        &raw const __with_key,
        get_0_SourceId_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_SourceId_4db8(
    p1: __priority_tag_1,
    __with_key: __tree_1cc0___emplace_unique_dc4f_Lambda_1078,
    p3: __tree_1cc0___emplace_unique_dc4f_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_SourceId_ref,
    __tuple2: *mut tuple,
) -> pair_d9be {
    __tree_1cc0___emplace_unique_dc4f_Lambda_1078::call(
        &raw const __with_key,
        get_0_SourceId_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

// This function tries extracting the given _KeyT from _Args...
// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
//
// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_fn_Lambda_Lambda_d032(
    __with_key: __tree_e16a___emplace_unique_65a4_Lambda_1078,
    __without_key: __tree_e16a___emplace_unique_65a4_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_fn_ref,
    __args_5: *mut tuple,
) -> pair_3ef2 {
    __try_key_extraction_impl_fn_2b41(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_5f61(
    __with_key: __hash_table_adc8___emplace_unique_4f94_Lambda_792,
    __without_key: __hash_table_adc8___emplace_unique_4f94_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_ClassType_ptr_ref,
    __args_5: *mut tuple,
) -> pair_2054 {
    __try_key_extraction_impl_6dee(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_5f98(
    __with_key: __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_792,
    __without_key: __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_841,
    __args: *mut *const ClassType,
) -> pair_0c65 {
    __try_key_extraction_impl_c2f1(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_2b7d(
    __with_key: __hash_table_d359___emplace_unique_pair_const_Declarable_ptr_usize_Lambda_792,
    __without_key: __hash_table_d359___emplace_unique_pair_const_Declarable_ptr_usize_Lambda_841,
    __args: *mut __Cr_pair_const_Declarable_ptr_usize_df493,
) -> pair_e2c0 {
    __try_key_extraction_impl_7a1f(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_54e0(
    __with_key: __hash_table_9e14___emplace_unique_1449_Lambda_792,
    __without_key: __hash_table_9e14___emplace_unique_1449_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_Expression_ptr_ref_1ab56,
    __args_5: *mut tuple,
) -> pair_d765 {
    __try_key_extraction_impl_9f6f(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_3d9c(
    __with_key: __hash_table_9e14___emplace_unique_038b_Lambda_792,
    __without_key: __hash_table_9e14___emplace_unique_038b_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_Expression_ptr_ref_be346,
    __args_5: *mut tuple,
) -> pair_d765 {
    __try_key_extraction_impl_80b5(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_5f91(
    __with_key: __tree_34ed___emplace_unique_30a0_Lambda_1078,
    __without_key: __tree_34ed___emplace_unique_30a0_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_ExternMacro_ptr_ref,
    __args_5: *mut tuple,
) -> pair_c991 {
    __try_key_extraction_impl_ffb5(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_const_Field_ptr_c478(
    __with_key: __hash_table_caa5___emplace_unique_pair_const_Field_ptr_usize_Lambda_792,
    __without_key: __hash_table_caa5___emplace_unique_pair_const_Field_ptr_usize_Lambda_841,
    __args: *mut __Cr_pair_const_Field_ptr_usize_5a304,
) -> pair_7c13 {
    __try_key_extraction_impl_const_Field_ptr_d0fb(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_const_Item_ptr_a0de(
    __with_key: __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1078,
    __without_key: __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1090,
    __args: *mut *const Item,
) -> pair_3732 {
    __try_key_extraction_impl_const_Item_ptr_00dd(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_const_Macro_ptr_bd0a(
    __with_key: __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_792,
    __without_key: __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_841,
    __args: *const *const Macro,
) -> pair_a6d0 {
    __try_key_extraction_impl_const_Macro_ptr_d2dc(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_const_Type_ptr_8fc7(
    __with_key: __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1078,
    __without_key: __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1090,
    __args: *mut *const Type,
) -> pair_4677 {
    __try_key_extraction_impl_const_Type_ptr_3118(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_const_Type_ptr_eea4(
    __with_key: __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1078,
    __without_key: __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1090,
    __args: *const *const Type,
) -> pair_4677 {
    __try_key_extraction_impl_const_Type_ptr_0176(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_const_Type_ptr_1f67(
    __with_key: __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1186,
    __without_key: __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1202,
    __args: *const *const Type,
) {
    __try_key_extraction_impl_const_Type_ptr_3378(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_const_Value_ptr_cdd7(
    __with_key: __hash_table_179b___emplace_unique_pair_const_Value_ptr_usize_Lambda_792,
    __without_key: __hash_table_179b___emplace_unique_pair_const_Value_ptr_usize_Lambda_841,
    __args: *mut __Cr_pair_const_Value_ptr_usize_4884e,
) -> pair_2f16 {
    __try_key_extraction_impl_const_Value_ptr_9d0e(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_cd14(
    __with_key: __tree_a362___emplace_unique_cdd6_Lambda_1078,
    __without_key: __tree_a362___emplace_unique_cdd6_Lambda_1090,
    __args: *const pair_TorqueMacro_ptr_SourceId,
) -> pair_d238 {
    __try_key_extraction_impl_709e(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_d1b2(
    __with_key: __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_792,
    __without_key: __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_841,
    __args: *const pair_const_string_string,
) -> pair_9d8a {
    __try_key_extraction_impl_string_d4ea(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_0b44(
    __with_key: __hash_table_5d2b___emplace_unique_3f14_Lambda_792,
    __without_key: __hash_table_5d2b___emplace_unique_3f14_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_d8d9 {
    __try_key_extraction_impl_string_2971(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_c1ec(
    __with_key: __hash_table_46de___emplace_unique_39e7_Lambda_792,
    __without_key: __hash_table_46de___emplace_unique_39e7_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_4b48 {
    __try_key_extraction_impl_string_d5d6(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_7a3a(
    __with_key: __hash_table_05a1___emplace_unique_bb12_Lambda_792,
    __without_key: __hash_table_05a1___emplace_unique_bb12_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_06fa {
    __try_key_extraction_impl_string_0daf(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_c16c(
    __with_key: __hash_table_9907___emplace_unique_43a4_Lambda_792,
    __without_key: __hash_table_9907___emplace_unique_43a4_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_d049 {
    __try_key_extraction_impl_string_f5fb(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_98b8(
    __with_key: __hash_table_29a1___emplace_unique_e4f5_Lambda_792,
    __without_key: __hash_table_29a1___emplace_unique_e4f5_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_7c4f5,
    __args_5: *mut tuple,
) -> pair_35fc {
    __try_key_extraction_impl_string_27af(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_3240a(
    __with_key: __hash_table_string_e946___emplace_unique_string_ref_Lambda_792,
    __without_key: __hash_table_string_e946___emplace_unique_string_ref_Lambda_841,
    __args: *const string,
) -> pair_737e {
    __try_key_extraction_impl_string_bb81(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_816b(
    __with_key: __tree_336d___emplace_unique_9ad6_Lambda_1078,
    __without_key: __tree_336d___emplace_unique_9ad6_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_c46d {
    __try_key_extraction_impl_string_c57a(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_5e95_piecewise_construct_t_ref(
    __with_key: __tree_1b91___emplace_unique_89c7_Lambda_1078,
    __without_key: __tree_1b91___emplace_unique_89c7_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_d53f {
    __try_key_extraction_impl_string_3dd5(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_ba8a(
    __with_key: __tree_1524___emplace_unique_859f_Lambda_1078,
    __without_key: __tree_1524___emplace_unique_859f_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_83db {
    __try_key_extraction_impl_string_5c26(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_8c92(
    __with_key: __tree_0a60___emplace_unique_0d4b_Lambda_1078,
    __without_key: __tree_0a60___emplace_unique_0d4b_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_0490 {
    __try_key_extraction_impl_string_b703(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_2526(
    __with_key: __tree_d938___emplace_unique_e915_Lambda_1078,
    __without_key: __tree_d938___emplace_unique_e915_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_ebeb {
    __try_key_extraction_impl_string_196e(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_b611(
    __with_key: __tree_b174___emplace_unique_93cd_Lambda_1078,
    __without_key: __tree_b174___emplace_unique_93cd_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_121b {
    __try_key_extraction_impl_string_a4f6(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_aede(
    __with_key: __tree_6eee___emplace_unique_332f_Lambda_1078,
    __without_key: __tree_6eee___emplace_unique_332f_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_e210 {
    __try_key_extraction_impl_string_02db(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_9aaf(
    __with_key: __tree_5310___emplace_unique_1ba2_Lambda_1078,
    __without_key: __tree_5310___emplace_unique_1ba2_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_2a40 {
    __try_key_extraction_impl_string_7634(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_c4fc(
    __with_key: __tree_2d39___emplace_unique_6010_Lambda_1078,
    __without_key: __tree_2d39___emplace_unique_6010_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_4f21 {
    __try_key_extraction_impl_string_4f6e(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_7b29(
    __with_key: __tree_5310___emplace_unique_7c25_Lambda_1078,
    __without_key: __tree_5310___emplace_unique_7c25_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_7c4f5,
    __args_5: *mut tuple,
) -> pair_2a40 {
    __try_key_extraction_impl_string_5532(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_186e(
    __with_key: __tree_2d39___emplace_unique_10a2_Lambda_1078,
    __without_key: __tree_2d39___emplace_unique_10a2_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_7c4f5,
    __args_5: *mut tuple,
) -> pair_4f21 {
    __try_key_extraction_impl_string_a68e(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_cfee(
    __with_key: __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1078_6ae8d,
    __without_key: __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1090_a3076,
    __args: *const string,
    __args_4: *mut *const JsonObject,
) -> pair_c608 {
    __try_key_extraction_impl_string_4ed2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_764e(
    __with_key: __tree_d516___emplace_unique_string_ref_c1b3_Lambda_1078,
    __without_key: __tree_d516___emplace_unique_string_ref_c1b3_Lambda_1090,
    __args: *const string,
    __args_4: *mut *mut BitFieldStructDeclaration,
) -> pair_42be {
    __try_key_extraction_impl_string_b51b(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_442c(
    __with_key: __tree_87d0___emplace_unique_string_ref_SourcePosition_Lambda_1078,
    __without_key: __tree_87d0___emplace_unique_string_ref_SourcePosition_Lambda_1090,
    __args: *const string,
    __args_4: *mut SourcePosition,
) -> pair_d200 {
    __try_key_extraction_impl_string_4146(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_55f30(
    __with_key: __tree_string_f36e___emplace_unique_string_ref_Lambda_1078,
    __without_key: __tree_string_f36e___emplace_unique_string_ref_Lambda_1090,
    __args: *const string,
) -> pair_44d5 {
    __try_key_extraction_impl_string_2143(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_014c(
    __with_key: __tree_77e3___emplace_unique_32b5_Lambda_1078,
    __without_key: __tree_77e3___emplace_unique_32b5_Lambda_1090,
    __args: *mut pair_const_string_ab2a,
) -> pair_3d2f {
    __try_key_extraction_impl_string_552e(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_5e95(
    __with_key: __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078,
    __without_key: __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1090,
    __args: *mut pair_const_string_string,
) -> pair_4f21 {
    __try_key_extraction_impl_string_10c0(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_5c61(
    __with_key: __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1078,
    __without_key: __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1090,
    __args: *mut pair_const_string_LocalValue,
) -> pair_3c96 {
    __try_key_extraction_impl_string_114e(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_210f(
    __with_key: __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1078,
    __without_key: __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1090,
    __args: *mut pair_string_JsonValue,
) -> pair_2a40 {
    __try_key_extraction_impl_string_04d7(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_4dd6(
    __with_key: __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1078_666e6,
    __without_key: __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1090_eaddc,
    __args: *mut string,
    __args_4: *mut *const JsonObject,
) -> pair_c608 {
    __try_key_extraction_impl_string_3cbb(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_7573(
    __with_key: __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078,
    __without_key: __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090,
    __args: *mut string,
    __args_4: *const string,
) -> pair_4f21 {
    __try_key_extraction_impl_string_343e(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_1790(
    __with_key: __tree_d516___emplace_unique_string_ref_d092_Lambda_1078,
    __without_key: __tree_d516___emplace_unique_string_ref_d092_Lambda_1090,
    __args: *mut string,
    __args_4: *mut *mut BitFieldStructDeclaration,
) -> pair_42be {
    __try_key_extraction_impl_string_9ed6(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_4f26(
    __with_key: __tree_5261___emplace_unique_string_ref_SourceId_Lambda_1078,
    __without_key: __tree_5261___emplace_unique_string_ref_SourceId_Lambda_1090,
    __args: *mut string,
    __args_4: *mut SourceId,
) -> pair_3131 {
    __try_key_extraction_impl_string_254c(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_Lambda_string(
    __with_key: __tree_string_f36e___emplace_unique_string_Lambda_1078,
    __without_key: __tree_string_f36e___emplace_unique_string_Lambda_1090,
    __args: *mut string,
) -> pair_44d5 {
    __try_key_extraction_impl_string_738d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_41b6a(
    __with_key: __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda_1186,
    __without_key: __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda_1202,
    __args: *const string,
) {
    __try_key_extraction_impl_string_void_d1a1(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_e997(
    __with_key: __hash_table_251f___emplace_unique_b820_Lambda_792,
    __without_key: __hash_table_251f___emplace_unique_b820_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_vector_const_Type_ptr_ref,
    __args_5: *mut tuple,
) -> pair_2246 {
    __try_key_extraction_impl_2447(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_0ef1(
    __with_key: __hash_table_5868___emplace_unique_c034_Lambda_792,
    __without_key: __hash_table_5868___emplace_unique_c034_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_vector_const_Type_ptr_ref,
    __args_5: *mut tuple,
) -> pair_d459 {
    __try_key_extraction_impl_072a(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_usize_Lambda_4b17(
    __with_key: __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_792,
    __without_key: __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_841,
    __args: *mut pair_usize_usize,
) -> pair_e9ac {
    __try_key_extraction_impl_usize_33e0(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_afda(
    __with_key: __tree_4ebd___emplace_unique_4883_Lambda_1078,
    __without_key: __tree_4ebd___emplace_unique_4883_Lambda_1090,
    __args: *mut pair_e64d,
) -> pair_9ba9 {
    __try_key_extraction_impl_9f2d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_Block_ptr_Lambda_c3ee(
    __with_key: __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_792,
    __without_key: __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_841,
    __args: *const *mut Block,
) -> pair_594f {
    __try_key_extraction_impl_Block_ptr_a98a(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_4541(
    __with_key: __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_792,
    __without_key: __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_841,
    __args: *mut BuiltinPointerType,
) -> pair_98b4 {
    __try_key_extraction_impl_b9df(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_Callable_ptr_3b07(
    __with_key: __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_792,
    __without_key: __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_841,
    __args: *mut pair_Callable_ptr_usize,
) -> pair_00ca {
    __try_key_extraction_impl_Callable_ptr_2f39(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_CppInclude_20ec(
    __with_key: __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1078,
    __without_key: __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1090,
    __args: *mut CppInclude,
) -> pair_1cda {
    __try_key_extraction_impl_CppInclude_3e3f(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_6c6d(
    __with_key: __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1078,
    __without_key: __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1090,
    __args: *mut pair_DefinitionLocation_string,
) -> pair_0de8 {
    __try_key_extraction_impl_0e32(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_SourceId_Lambda_7e69(
    __with_key: __tree_789d___emplace_unique_8e99_Lambda_1078,
    __without_key: __tree_789d___emplace_unique_8e99_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_SourceId_ref,
    __args_5: *mut tuple,
) -> pair_6861 {
    __try_key_extraction_impl_SourceId_e8e0(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_SourceId_Lambda_515b(
    __with_key: __tree_1cc0___emplace_unique_dc4f_Lambda_1078,
    __without_key: __tree_1cc0___emplace_unique_dc4f_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_SourceId_ref,
    __args_5: *mut tuple,
) -> pair_d9be {
    __try_key_extraction_impl_SourceId_4db8(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_SourceId_Lambda_4fa4(
    __with_key: __tree_7288___emplace_unique_e40d_Lambda_1078,
    __without_key: __tree_7288___emplace_unique_e40d_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_SourceId_ref,
    __args_5: *mut tuple,
) -> pair_b503 {
    __try_key_extraction_impl_SourceId_c095(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_SourceId_Lambda_53a5(
    __with_key: __tree_d7a3___emplace_unique_d99a_Lambda_1078,
    __without_key: __tree_d7a3___emplace_unique_d99a_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_SourceId_ref,
    __args_5: *mut tuple,
) -> pair_bd38 {
    __try_key_extraction_impl_SourceId_08f2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_SourceId_Lambda_2eeb(
    __with_key: __tree_31fe___emplace_unique_38a9_Lambda_1078,
    __without_key: __tree_31fe___emplace_unique_38a9_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_SourceId_ref,
    __args_5: *mut tuple,
) -> pair_ba15 {
    __try_key_extraction_impl_SourceId_3661(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_SourceId_Lambda_36fd(
    __with_key: __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1078,
    __without_key: __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1090,
    __args: *const SourceId,
) -> pair_e04f {
    __try_key_extraction_impl_SourceId_cda2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_SourceId_Lambda_Lambda_SourceId(
    __with_key: __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1078,
    __without_key: __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1090,
    __args: *mut SourceId,
) -> pair_e04f {
    __try_key_extraction_impl_SourceId_d254(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_UnionType_Lambda_83d8(
    __with_key: __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_792,
    __without_key: __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_841,
    __args: *mut UnionType,
) -> pair_3795 {
    __try_key_extraction_impl_UnionType_9d38(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}
