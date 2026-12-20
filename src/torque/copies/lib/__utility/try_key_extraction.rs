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
use crate::lib::__hash_table::{
    __hash_iterator_0065, __hash_iterator_0631, __hash_iterator_0c20, __hash_iterator_8302, __hash_iterator_8e6d,
    __hash_iterator_b6d1, __hash_iterator_c822, __hash_iterator_ee00, __hash_iterator_ffa9,
    __hash_table_251f___emplace_unique_b820_Lambda_792, __hash_table_251f___emplace_unique_b820_Lambda_841,
    __hash_table_29a1___emplace_unique_e4f5_Lambda_792, __hash_table_29a1___emplace_unique_e4f5_Lambda_841,
    __hash_table_46de___emplace_unique_39e7_Lambda_792, __hash_table_46de___emplace_unique_39e7_Lambda_841,
    __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_792,
    __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_841,
    __hash_table_5868___emplace_unique_c034_Lambda_792, __hash_table_5868___emplace_unique_c034_Lambda_841,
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
    __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_792,
    __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_841,
    __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_792,
    __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_841,
    __hash_table_string_e946___emplace_unique_string_ref_Lambda_792,
    __hash_table_string_e946___emplace_unique_string_ref_Lambda_841,
};
use crate::lib::__memory::unique_ptr::unique_ptr_InstanceTypeTree;
use crate::lib::__tree::{
    __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078_19849,
    __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090_3a0e8, __Cr___tree_iterator_0cf1_a0cf1,
    __Cr___tree_iterator_0cf1_e0cf1, __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1078,
    __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1090,
    __tree_0a60___emplace_unique_0d4b_Lambda_1078, __tree_0a60___emplace_unique_0d4b_Lambda_1090,
    __tree_1524___emplace_unique_859f_Lambda_1078, __tree_1524___emplace_unique_859f_Lambda_1090,
    __tree_1b91___emplace_unique_89c7_Lambda_1078, __tree_1b91___emplace_unique_89c7_Lambda_1090,
    __tree_1cc0___emplace_unique_dc4f_Lambda_1078, __tree_1cc0___emplace_unique_dc4f_Lambda_1090,
    __tree_2d39___emplace_unique_10a2_Lambda_1078, __tree_2d39___emplace_unique_10a2_Lambda_1090,
    __tree_2d39___emplace_unique_4bf6_Lambda, __tree_2d39___emplace_unique_6010_Lambda,
    __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078,
    __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1090, __tree_31fe___emplace_unique_38a9_Lambda_1078,
    __tree_31fe___emplace_unique_38a9_Lambda_1090, __tree_336d___emplace_unique_9ad6_Lambda_1078,
    __tree_336d___emplace_unique_9ad6_Lambda_1090, __tree_34ed___emplace_unique_30a0_Lambda_1078,
    __tree_34ed___emplace_unique_30a0_Lambda_1090,
    __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1078,
    __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1090,
    __tree_4ebd___emplace_unique_4883_Lambda_1078, __tree_4ebd___emplace_unique_4883_Lambda_1090,
    __tree_5310___emplace_unique_1ba2_Lambda_1078, __tree_5310___emplace_unique_1ba2_Lambda_1090,
    __tree_5310___emplace_unique_e345_Lambda_1078, __tree_5310___emplace_unique_e345_Lambda_1090,
    __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1078,
    __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1090, __tree_6eee___emplace_unique_332f_Lambda,
    __tree_6eee___emplace_unique_fe02_Lambda, __tree_77e3___emplace_unique_32b5_Lambda_1078,
    __tree_77e3___emplace_unique_32b5_Lambda_1090, __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1078,
    __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1090,
    __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1078,
    __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1090,
    __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1078,
    __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1090, __tree_a362___emplace_unique_cdd6_Lambda_1078,
    __tree_a362___emplace_unique_cdd6_Lambda_1090,
    __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1078,
    __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1090,
    __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1078,
    __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1090,
    __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1078,
    __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1090,
    __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1186,
    __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1202, __tree_d7a3___emplace_unique_d99a_Lambda_1078,
    __tree_d7a3___emplace_unique_d99a_Lambda_1090, __tree_e16a___emplace_unique_65a4_Lambda_1078,
    __tree_e16a___emplace_unique_65a4_Lambda_1090, __tree_iterator_00c8, __tree_iterator_1821, __tree_iterator_1bd3,
    __tree_iterator_2608, __tree_iterator_29fc, __tree_iterator_34c1, __tree_iterator_3813, __tree_iterator_846b,
    __tree_iterator_9fe8, __tree_iterator_CppInclude_d1b0, __tree_iterator_SourceId_d191, __tree_iterator_a6cf,
    __tree_iterator_af2b, __tree_iterator_b06b, __tree_iterator_b180, __tree_iterator_const_Item_ptr_7124,
    __tree_iterator_const_Type_ptr_52c6, __tree_iterator_da91, __tree_iterator_ec79, __tree_iterator_string_d3f1,
    __tree_string_f36e___emplace_unique_string_Lambda_1078, __tree_string_f36e___emplace_unique_string_Lambda_1090,
    __tree_string_f36e___emplace_unique_string_ref_Lambda_1078,
    __tree_string_f36e___emplace_unique_string_ref_Lambda_1090,
    __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda,
    __tree_string_f36e___insert_range_unique_const_string_ptr_eb1e_Lambda,
};
use crate::lib::__utility::pair::{
    pair, pair_00ca, pair_2054, pair_2246, pair_737e, pair_const_DefinitionLocation_string,
    pair_const_string_JsonValue, pair_const_string_LocalValue, pair_const_string_ab2a, pair_const_string_const_string,
    pair_d459, pair_d765, pair_e9ac,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::vector_const_Type_ptr;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::torque::ast::Expression;
use crate::src::torque::cfg::Block;
use crate::src::torque::declarable::{Callable, ExternMacro, Macro, TorqueMacro};
use crate::src::torque::earley_parser::Item;
use crate::src::torque::global_context::CppInclude;
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{BuiltinPointerType, ClassType, Type, UnionType};

pub unsafe fn __try_key_extraction_impl_c2f1(
    p1: __priority_tag_1,
    __with_key: __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_792,
    p3: __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_841,
    __arg: *mut *const ClassType,
) -> pair<__hash_iterator_b6d1, bool> {
    __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_792::call_ClassType_ptr_ref(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_const_Item_ptr_00dd(
    p1: __priority_tag_1,
    __with_key: __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1078,
    p3: __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1090,
    __arg: *mut *const Item,
) -> pair<__tree_iterator_const_Item_ptr_7124, bool> {
    __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1078::call_Item_ptr_ref(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_const_Macro_ptr_d2dc(
    p1: __priority_tag_1,
    __with_key: __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_792,
    p3: __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_841,
    __arg: *const *const Macro,
) -> pair<__hash_iterator_ee00, bool> {
    __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_792::call_Macro_ptr_ref(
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
) -> pair<__tree_iterator_const_Type_ptr_52c6, bool> {
    __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1078::__Cr_call_Type_ptr_ref_Type_ptr_ref_const_7a941(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_const_Type_ptr_0176(
    p1: __priority_tag_1,
    __with_key: __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1078,
    p3: __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1090,
    __arg: *const *const Type,
) -> pair<__tree_iterator_const_Type_ptr_52c6, bool> {
    __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1078::__Cr_call_Type_ptr_ref_Type_ptr_ref_const_62864(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_const_Type_ptr_3378(
    p1: __priority_tag_1,
    __with_key: __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1186,
    p3: __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1202,
    __arg: *const *const Type,
) {
    __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1186::call_Type_ptr_ref(
        &raw const __with_key,
        __arg,
        __arg,
    );
}

pub unsafe fn __try_key_extraction_impl_709e(
    p1: __priority_tag_1,
    __with_key: __tree_a362___emplace_unique_cdd6_Lambda_1078,
    p3: __tree_a362___emplace_unique_cdd6_Lambda_1090,
    __arg: *const pair<*mut TorqueMacro, SourceId>,
) -> pair<__tree_iterator_1bd3, bool> {
    __tree_a362___emplace_unique_cdd6_Lambda_1078::call_pair_TorqueMacro_ptr_SourceId_ref(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_bb81(
    p1: __priority_tag_1,
    __with_key: __hash_table_string_e946___emplace_unique_string_ref_Lambda_792,
    p3: __hash_table_string_e946___emplace_unique_string_ref_Lambda_841,
    __arg: *const basic_string<i8>,
) -> pair_737e {
    __hash_table_string_e946___emplace_unique_string_ref_Lambda_792::__Cr_call_string_ref_string_ref_const_e54ba(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_2143(
    p1: __priority_tag_1,
    __with_key: __tree_string_f36e___emplace_unique_string_ref_Lambda_1078,
    p3: __tree_string_f36e___emplace_unique_string_ref_Lambda_1090,
    __arg: *const basic_string<i8>,
) -> pair<__tree_iterator_string_d3f1, bool> {
    __tree_string_f36e___emplace_unique_string_ref_Lambda_1078::__Cr_call_string_ref_string_ref_const_7ed2a(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_738d(
    p1: __priority_tag_1,
    __with_key: __tree_string_f36e___emplace_unique_string_Lambda_1078,
    p3: __tree_string_f36e___emplace_unique_string_Lambda_1090,
    __arg: *mut basic_string<i8>,
) -> pair<__tree_iterator_string_d3f1, bool> {
    __tree_string_f36e___emplace_unique_string_Lambda_1078::__Cr_call_string_ref_string_ref_const_cf7a2(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_void_d1a1(
    p1: __priority_tag_1,
    __with_key: __tree_string_f36e___insert_range_unique_const_string_ptr_eb1e_Lambda,
    p3: __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda,
    __arg: *const basic_string<i8>,
) {
    __tree_string_f36e___insert_range_unique_const_string_ptr_eb1e_Lambda::__Cr_call_string_ref_string_ref_const_ccd2f(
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
) -> pair<__hash_iterator_c822, bool> {
    __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_792::call_Block_ptr_ref_Block_ptr_ref_const(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_b9df(
    p1: __priority_tag_1,
    __with_key: __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_792,
    p3: __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_841,
    __arg: *mut BuiltinPointerType,
) -> pair<__hash_iterator_ffa9, bool> {
    __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_792::call_BuiltinPointerType_ref(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_CppInclude_3e3f(
    p1: __priority_tag_1,
    __with_key: __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1078,
    p3: __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1090,
    __arg: *mut CppInclude,
) -> pair<__tree_iterator_CppInclude_d1b0, bool> {
    __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1078::call_CppInclude_ref(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_SourceId_cda2(
    p1: __priority_tag_1,
    __with_key: __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1078,
    p3: __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1090,
    __arg: *const SourceId,
) -> pair<__tree_iterator_SourceId_d191, bool> {
    __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1078::__Cr_call_SourceId_ref_SourceId_ref_const_56fcf(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_SourceId_d254(
    p1: __priority_tag_1,
    __with_key: __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1078,
    p3: __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1090,
    __arg: *mut SourceId,
) -> pair<__tree_iterator_SourceId_d191, bool> {
    __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1078::__Cr_call_SourceId_ref_SourceId_ref_const_a577a(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_UnionType_9d38(
    p1: __priority_tag_1,
    __with_key: __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_792,
    p3: __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_841,
    __arg: *mut UnionType,
) -> pair<__hash_iterator_0065, bool> {
    __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_792::call_UnionType_ref(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_d4ea(
    p1: __priority_tag_1,
    __with_key: __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_792,
    p3: __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_841,
    __arg: *const pair_const_string_const_string,
) -> pair<__hash_iterator_0c20, bool> {
    __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_792::call_string_ref_pair_const_string_string_ref_const(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_552e(
    p1: __priority_tag_1,
    __with_key: __tree_77e3___emplace_unique_32b5_Lambda_1078,
    p3: __tree_77e3___emplace_unique_32b5_Lambda_1090,
    __arg: *mut pair_const_string_ab2a,
) -> pair<__tree_iterator_29fc, bool> {
    __tree_77e3___emplace_unique_32b5_Lambda_1078::call_string_ref_pair_const_string_ab2a_ref_const(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_10c0(
    p1: __priority_tag_1,
    __with_key: __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078,
    p3: __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1090,
    __arg: *mut pair_const_string_const_string,
) -> pair<__tree_iterator_af2b, bool> {
    __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078::__Cr_call_string_ref_pair_const_string_string_ref_const_c3831(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_114e(
    p1: __priority_tag_1,
    __with_key: __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1078,
    p3: __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1090,
    __arg: *mut pair_const_string_LocalValue,
) -> pair<__tree_iterator_9fe8, bool> {
    __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1078::call_string_ref_pair_const_string_LocalValue_ref_con(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_04d7(
    p1: __priority_tag_1,
    __with_key: __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1078,
    p3: __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1090,
    __arg: *mut pair_const_string_JsonValue,
) -> pair<__tree_iterator_1821, bool> {
    __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1078::call_string_ref_pair_string_JsonValue_ref_const(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_33e0(
    p1: __priority_tag_1,
    __with_key: __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_792,
    p3: __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_841,
    __arg: *mut pair<usize, usize>,
) -> pair_e9ac {
    __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_792::call_usize_ref_pair_usize_usize_ref_const(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_9f2d(
    p1: __priority_tag_1,
    __with_key: __tree_4ebd___emplace_unique_4883_Lambda_1078,
    p3: __tree_4ebd___emplace_unique_4883_Lambda_1090,
    __arg: *mut pair<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree>,
) -> pair<__tree_iterator_3813, bool> {
    __tree_4ebd___emplace_unique_4883_Lambda_1078::call_InstanceTypeTree_ptr_ref(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_Callable_ptr_2f39(
    p1: __priority_tag_1,
    __with_key: __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_792,
    p3: __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_841,
    __arg: *mut pair<*mut Callable, usize>,
) -> pair_00ca {
    __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_792::call_Callable_ptr_ref(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_0e32(
    p1: __priority_tag_1,
    __with_key: __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1078,
    p3: __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1090,
    __arg: *mut pair_const_DefinitionLocation_string,
) -> pair<__Cr___tree_iterator_0cf1_e0cf1, bool> {
    __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1078::call_DefinitionLocation_ref(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_343e(
    p1: __priority_tag_1,
    __with_key: __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078_19849,
    p3: __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090_3a0e8,
    __arg1: *mut basic_string<i8>,
    __arg2: *const basic_string<i8>,
) -> pair<__tree_iterator_af2b, bool> {
    __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078_19849::__Cr_call_string_ref_string_ref_string_ref_const_44646(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_fn_2b41(
    p1: __priority_tag_1,
    __with_key: __tree_e16a___emplace_unique_65a4_Lambda_1078,
    p3: __tree_e16a___emplace_unique_65a4_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const Option<unsafe fn(*mut *const i8) -> bool>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_b180, bool> {
    __tree_e16a___emplace_unique_65a4_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const Option<unsafe fn(*mut *const i8) -> bool>>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const *const ClassType>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair_2054 {
    __hash_table_adc8___emplace_unique_4f94_Lambda_792::call_ClassType_ptr_ref(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const *const ClassType>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*mut *const Expression>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair_d765 {
    __hash_table_9e14___emplace_unique_1449_Lambda_792::__Cr_call_Expression_ptr_ref_piecewise_construct_t_ref_tu_b0bad(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut *const Expression>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const *const Expression>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair_d765 {
    __hash_table_9e14___emplace_unique_038b_Lambda_792::__Cr_call_Expression_ptr_ref_piecewise_construct_t_ref_tu_3d01b(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const *const Expression>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const *const ExternMacro>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__Cr___tree_iterator_0cf1_a0cf1, bool> {
    __tree_34ed___emplace_unique_30a0_Lambda_1078::call_ExternMacro_ptr_ref(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const *const ExternMacro>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_8302, bool> {
    __hash_table_29a1___emplace_unique_e4f5_Lambda_792::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_86765(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_8e6d, bool> {
    __hash_table_46de___emplace_unique_39e7_Lambda_792::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_77da6(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_0631, bool> {
    __hash_table_9907___emplace_unique_43a4_Lambda_792::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_a1e06(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_ec79, bool> {
    __tree_0a60___emplace_unique_0d4b_Lambda_1078::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_90a8f(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_4f6e(
    p1: __priority_tag_1,
    __with_key: __tree_2d39___emplace_unique_6010_Lambda,
    p3: __tree_2d39___emplace_unique_4bf6_Lambda,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_af2b, bool> {
    __tree_2d39___emplace_unique_6010_Lambda::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_6086f(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_af2b, bool> {
    __tree_2d39___emplace_unique_10a2_Lambda_1078::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_32a77(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_34c1, bool> {
    __tree_336d___emplace_unique_9ad6_Lambda_1078::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_1b50f(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_02db(
    p1: __priority_tag_1,
    __with_key: __tree_6eee___emplace_unique_332f_Lambda,
    p3: __tree_6eee___emplace_unique_fe02_Lambda,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_846b, bool> {
    __tree_6eee___emplace_unique_332f_Lambda::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_49a7b(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_a6cf, bool> {
    __tree_1524___emplace_unique_859f_Lambda_1078::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_90f78(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_b06b, bool> {
    __tree_1b91___emplace_unique_89c7_Lambda_1078::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_fc370(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_1821, bool> {
    __tree_5310___emplace_unique_1ba2_Lambda_1078::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_2b5b1(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_5532(
    p1: __priority_tag_1,
    __with_key: __tree_5310___emplace_unique_e345_Lambda_1078,
    p3: __tree_5310___emplace_unique_e345_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_1821, bool> {
    __tree_5310___emplace_unique_e345_Lambda_1078::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_97d88(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair_d459 {
    __hash_table_5868___emplace_unique_c034_Lambda_792::__Cr_call_vector_const_Type_ptr_ref_piecewise_construct_t_469fc(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const vector_const_Type_ptr>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair_2246 {
    __hash_table_251f___emplace_unique_b820_Lambda_792::__Cr_call_vector_const_Type_ptr_ref_piecewise_construct_t_a1aad(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const vector_const_Type_ptr>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const SourceId>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_2608, bool> {
    __tree_d7a3___emplace_unique_d99a_Lambda_1078::__Cr_call_SourceId_ref_piecewise_construct_t_ref_tuple_So_cd8b8(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const SourceId>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const SourceId>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_00c8, bool> {
    __tree_31fe___emplace_unique_38a9_Lambda_1078::__Cr_call_SourceId_ref_piecewise_construct_t_ref_tuple_So_5fb28(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const SourceId>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const SourceId>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_da91, bool> {
    __tree_1cc0___emplace_unique_dc4f_Lambda_1078::__Cr_call_SourceId_ref_piecewise_construct_t_ref_tuple_So_ec58d(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const SourceId>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_fn_Lambda_Lambda_d032(
    __with_key: __tree_e16a___emplace_unique_65a4_Lambda_1078,
    __without_key: __tree_e16a___emplace_unique_65a4_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const Option<unsafe fn(*mut *const i8) -> bool>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_b180, bool> {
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
    __args_4: *mut __Cr_tuple_39ed7<*const *const ClassType>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair_2054 {
    __try_key_extraction_impl_6dee(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_5f98(
    __with_key: __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_792,
    __without_key: __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_841,
    __args: *mut *const ClassType,
) -> pair<__hash_iterator_b6d1, bool> {
    __try_key_extraction_impl_c2f1(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_54e0(
    __with_key: __hash_table_9e14___emplace_unique_1449_Lambda_792,
    __without_key: __hash_table_9e14___emplace_unique_1449_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut *const Expression>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair_d765 {
    __try_key_extraction_impl_9f6f(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_3d9c(
    __with_key: __hash_table_9e14___emplace_unique_038b_Lambda_792,
    __without_key: __hash_table_9e14___emplace_unique_038b_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const *const Expression>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair_d765 {
    __try_key_extraction_impl_80b5(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_5f91(
    __with_key: __tree_34ed___emplace_unique_30a0_Lambda_1078,
    __without_key: __tree_34ed___emplace_unique_30a0_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const *const ExternMacro>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__Cr___tree_iterator_0cf1_a0cf1, bool> {
    __try_key_extraction_impl_ffb5(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_const_Item_ptr_a0de(
    __with_key: __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1078,
    __without_key: __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1090,
    __args: *mut *const Item,
) -> pair<__tree_iterator_const_Item_ptr_7124, bool> {
    __try_key_extraction_impl_const_Item_ptr_00dd(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_const_Macro_ptr_bd0a(
    __with_key: __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_792,
    __without_key: __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_841,
    __args: *const *const Macro,
) -> pair<__hash_iterator_ee00, bool> {
    __try_key_extraction_impl_const_Macro_ptr_d2dc(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_const_Type_ptr_8fc7(
    __with_key: __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1078,
    __without_key: __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1090,
    __args: *mut *const Type,
) -> pair<__tree_iterator_const_Type_ptr_52c6, bool> {
    __try_key_extraction_impl_const_Type_ptr_3118(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_const_Type_ptr_eea4(
    __with_key: __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1078,
    __without_key: __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1090,
    __args: *const *const Type,
) -> pair<__tree_iterator_const_Type_ptr_52c6, bool> {
    __try_key_extraction_impl_const_Type_ptr_0176(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_const_Type_ptr_1f67(
    __with_key: __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1186,
    __without_key: __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1202,
    __args: *const *const Type,
) {
    __try_key_extraction_impl_const_Type_ptr_3378(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_cd14(
    __with_key: __tree_a362___emplace_unique_cdd6_Lambda_1078,
    __without_key: __tree_a362___emplace_unique_cdd6_Lambda_1090,
    __args: *const pair<*mut TorqueMacro, SourceId>,
) -> pair<__tree_iterator_1bd3, bool> {
    __try_key_extraction_impl_709e(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_d1b2(
    __with_key: __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_792,
    __without_key: __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_841,
    __args: *const pair_const_string_const_string,
) -> pair<__hash_iterator_0c20, bool> {
    __try_key_extraction_impl_string_d4ea(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_c1ec(
    __with_key: __hash_table_46de___emplace_unique_39e7_Lambda_792,
    __without_key: __hash_table_46de___emplace_unique_39e7_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_8e6d, bool> {
    __try_key_extraction_impl_string_d5d6(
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
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_0631, bool> {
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
    __args_4: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_8302, bool> {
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
    __args: *const basic_string<i8>,
) -> pair_737e {
    __try_key_extraction_impl_string_bb81(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_816b(
    __with_key: __tree_336d___emplace_unique_9ad6_Lambda_1078,
    __without_key: __tree_336d___emplace_unique_9ad6_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_34c1, bool> {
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
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_b06b, bool> {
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
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_a6cf, bool> {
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
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_ec79, bool> {
    __try_key_extraction_impl_string_b703(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_aede(
    __with_key: __tree_6eee___emplace_unique_332f_Lambda,
    __without_key: __tree_6eee___emplace_unique_fe02_Lambda,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_846b, bool> {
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
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_1821, bool> {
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
    __with_key: __tree_2d39___emplace_unique_6010_Lambda,
    __without_key: __tree_2d39___emplace_unique_4bf6_Lambda,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_af2b, bool> {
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
    __with_key: __tree_5310___emplace_unique_e345_Lambda_1078,
    __without_key: __tree_5310___emplace_unique_e345_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_1821, bool> {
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
    __args_4: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_af2b, bool> {
    __try_key_extraction_impl_string_a68e(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_55f30(
    __with_key: __tree_string_f36e___emplace_unique_string_ref_Lambda_1078,
    __without_key: __tree_string_f36e___emplace_unique_string_ref_Lambda_1090,
    __args: *const basic_string<i8>,
) -> pair<__tree_iterator_string_d3f1, bool> {
    __try_key_extraction_impl_string_2143(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_014c(
    __with_key: __tree_77e3___emplace_unique_32b5_Lambda_1078,
    __without_key: __tree_77e3___emplace_unique_32b5_Lambda_1090,
    __args: *mut pair_const_string_ab2a,
) -> pair<__tree_iterator_29fc, bool> {
    __try_key_extraction_impl_string_552e(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_5e95(
    __with_key: __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078,
    __without_key: __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1090,
    __args: *mut pair_const_string_const_string,
) -> pair<__tree_iterator_af2b, bool> {
    __try_key_extraction_impl_string_10c0(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_5c61(
    __with_key: __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1078,
    __without_key: __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1090,
    __args: *mut pair_const_string_LocalValue,
) -> pair<__tree_iterator_9fe8, bool> {
    __try_key_extraction_impl_string_114e(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_210f(
    __with_key: __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1078,
    __without_key: __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1090,
    __args: *mut pair_const_string_JsonValue,
) -> pair<__tree_iterator_1821, bool> {
    __try_key_extraction_impl_string_04d7(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_7573(
    __with_key: __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078_19849,
    __without_key: __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090_3a0e8,
    __args: *mut basic_string<i8>,
    __args_4: *const basic_string<i8>,
) -> pair<__tree_iterator_af2b, bool> {
    __try_key_extraction_impl_string_343e(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_Lambda_string(
    __with_key: __tree_string_f36e___emplace_unique_string_Lambda_1078,
    __without_key: __tree_string_f36e___emplace_unique_string_Lambda_1090,
    __args: *mut basic_string<i8>,
) -> pair<__tree_iterator_string_d3f1, bool> {
    __try_key_extraction_impl_string_738d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_41b6a(
    __with_key: __tree_string_f36e___insert_range_unique_const_string_ptr_eb1e_Lambda,
    __without_key: __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda,
    __args: *const basic_string<i8>,
) {
    __try_key_extraction_impl_string_void_d1a1(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_e997(
    __with_key: __hash_table_251f___emplace_unique_b820_Lambda_792,
    __without_key: __hash_table_251f___emplace_unique_b820_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair_2246 {
    __try_key_extraction_impl_2447(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_0ef1(
    __with_key: __hash_table_5868___emplace_unique_c034_Lambda_792,
    __without_key: __hash_table_5868___emplace_unique_c034_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair_d459 {
    __try_key_extraction_impl_072a(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_usize_Lambda_4b17(
    __with_key: __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_792,
    __without_key: __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_841,
    __args: *mut pair<usize, usize>,
) -> pair_e9ac {
    __try_key_extraction_impl_usize_33e0(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_afda(
    __with_key: __tree_4ebd___emplace_unique_4883_Lambda_1078,
    __without_key: __tree_4ebd___emplace_unique_4883_Lambda_1090,
    __args: *mut pair<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree>,
) -> pair<__tree_iterator_3813, bool> {
    __try_key_extraction_impl_9f2d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_Block_ptr_Lambda_c3ee(
    __with_key: __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_792,
    __without_key: __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_841,
    __args: *const *mut Block,
) -> pair<__hash_iterator_c822, bool> {
    __try_key_extraction_impl_Block_ptr_a98a(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_4541(
    __with_key: __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_792,
    __without_key: __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_841,
    __args: *mut BuiltinPointerType,
) -> pair<__hash_iterator_ffa9, bool> {
    __try_key_extraction_impl_b9df(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_Callable_ptr_3b07(
    __with_key: __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_792,
    __without_key: __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_841,
    __args: *mut pair<*mut Callable, usize>,
) -> pair_00ca {
    __try_key_extraction_impl_Callable_ptr_2f39(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_CppInclude_20ec(
    __with_key: __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1078,
    __without_key: __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1090,
    __args: *mut CppInclude,
) -> pair<__tree_iterator_CppInclude_d1b0, bool> {
    __try_key_extraction_impl_CppInclude_3e3f(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_6c6d(
    __with_key: __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1078,
    __without_key: __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1090,
    __args: *mut pair_const_DefinitionLocation_string,
) -> pair<__Cr___tree_iterator_0cf1_e0cf1, bool> {
    __try_key_extraction_impl_0e32(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_SourceId_Lambda_515b(
    __with_key: __tree_1cc0___emplace_unique_dc4f_Lambda_1078,
    __without_key: __tree_1cc0___emplace_unique_dc4f_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const SourceId>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_da91, bool> {
    __try_key_extraction_impl_SourceId_4db8(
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
    __args_4: *mut __Cr_tuple_39ed7<*const SourceId>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_2608, bool> {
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
    __args_4: *mut __Cr_tuple_39ed7<*const SourceId>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_00c8, bool> {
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
) -> pair<__tree_iterator_SourceId_d191, bool> {
    __try_key_extraction_impl_SourceId_cda2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_SourceId_Lambda_Lambda_SourceId(
    __with_key: __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1078,
    __without_key: __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1090,
    __args: *mut SourceId,
) -> pair<__tree_iterator_SourceId_d191, bool> {
    __try_key_extraction_impl_SourceId_d254(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_UnionType_Lambda_83d8(
    __with_key: __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_792,
    __without_key: __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_841,
    __args: *mut UnionType,
) -> pair<__hash_iterator_0065, bool> {
    __try_key_extraction_impl_UnionType_9d38(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}
