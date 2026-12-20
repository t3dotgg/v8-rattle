// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use crate::lib::__functional::operations::__Cr_less_8c751;
use crate::lib::__memory::allocator::{
    allocator, allocator_143e, allocator_200e, allocator_28b7, allocator_37d1, allocator_3a15, allocator_4e6e,
    allocator_574c, allocator_8968, allocator_9929, allocator___tree_node_CppInclude_void_ptr, allocator_b8d9,
    allocator_cbad, allocator_cbf4, allocator_e28e, allocator_f9d7,
};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::pointer_traits::{
    __Cr___static_fancy_pointer_cast_T_245_164bf, __Cr___static_fancy_pointer_cast_T_245_ec713,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3252_73252, __Cr_unique_ptr_473f_6473f, __Cr_unique_ptr_5f73_65f73, __Cr_unique_ptr_8dbc_18dbc,
    __Cr_unique_ptr_a1da_1a1da, __Cr_unique_ptr_cd7f_7cd7f, unique_ptr_0b15, unique_ptr_23fa, unique_ptr_2e4f,
    unique_ptr_2ec0, unique_ptr_3e87, unique_ptr_5aab, unique_ptr_676c, unique_ptr_85cb, unique_ptr_88b4,
    unique_ptr_959c, unique_ptr_InstanceTypeTree, unique_ptr_adb2, unique_ptr_addd, unique_ptr_b209, unique_ptr_bf15,
    unique_ptr_cc69, unique_ptr_d980, unique_ptr_e913, unique_ptr_eec5, unique_ptr_f3c8,
};
use crate::lib::__tree::{
    __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078_19849,
    __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090_3a0e8, __Cr___tree_iterator_0cf1_a0cf1,
    __Cr___tree_iterator_0cf1_e0cf1, __Cr___tree_node_51565, __Cr___tree_node_c55ed, __tree_07ad,
    __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1078,
    __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1090, __tree_0a60,
    __tree_0a60___emplace_unique_0d4b_Lambda_1078, __tree_0a60___emplace_unique_0d4b_Lambda_1090,
    __tree_0a60___tree_deleter, __tree_1524, __tree_1524___emplace_unique_859f_Lambda_1078,
    __tree_1524___emplace_unique_859f_Lambda_1090, __tree_1524___tree_deleter, __tree_1b91,
    __tree_1b91___emplace_unique_89c7_Lambda_1078, __tree_1b91___emplace_unique_89c7_Lambda_1090,
    __tree_1b91___tree_deleter, __tree_1cc0, __tree_1cc0___emplace_unique_dc4f_Lambda_1078,
    __tree_1cc0___emplace_unique_dc4f_Lambda_1090, __tree_1cc0___tree_deleter, __tree_2d39,
    __tree_2d39___copy_construct_tree_Lambda, __tree_2d39___emplace_unique_10a2_Lambda_1078,
    __tree_2d39___emplace_unique_10a2_Lambda_1090, __tree_2d39___emplace_unique_4bf6_Lambda,
    __tree_2d39___emplace_unique_6010_Lambda, __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078,
    __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1090, __tree_2d39___tree_deleter, __tree_31fe,
    __tree_31fe___emplace_unique_38a9_Lambda_1078, __tree_31fe___emplace_unique_38a9_Lambda_1090,
    __tree_31fe___tree_deleter, __tree_336d, __tree_336d___emplace_unique_9ad6_Lambda_1078,
    __tree_336d___emplace_unique_9ad6_Lambda_1090, __tree_336d___tree_deleter, __tree_34ed,
    __tree_34ed___emplace_unique_30a0_Lambda_1078, __tree_34ed___emplace_unique_30a0_Lambda_1090, __tree_4121,
    __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1078,
    __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1090, __tree_4121___tree_deleter, __tree_4ebd,
    __tree_4ebd___emplace_unique_4883_Lambda_1078, __tree_4ebd___emplace_unique_4883_Lambda_1090, __tree_5261,
    __tree_5310, __tree_5310___emplace_unique_1ba2_Lambda_1078, __tree_5310___emplace_unique_1ba2_Lambda_1090,
    __tree_5310___emplace_unique_e345_Lambda_1078, __tree_5310___emplace_unique_e345_Lambda_1090,
    __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1078,
    __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1090, __tree_5310___tree_deleter, __tree_6eee,
    __tree_6eee___emplace_unique_332f_Lambda, __tree_6eee___emplace_unique_fe02_Lambda, __tree_7288, __tree_77e3,
    __tree_77e3___emplace_unique_32b5_Lambda_1078, __tree_77e3___emplace_unique_32b5_Lambda_1090,
    __tree_77e3___tree_deleter, __tree_789d, __tree_87d0, __tree_CppInclude_ab2b,
    __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1078,
    __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1090, __tree_CppInclude_ab2b___tree_deleter,
    __tree_SourceId_020c, __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1078,
    __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1090,
    __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1078,
    __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1090, __tree_a362,
    __tree_a362___emplace_unique_cdd6_Lambda_1078, __tree_a362___emplace_unique_cdd6_Lambda_1090, __tree_b174,
    __tree_const_Item_ptr_9199, __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1078,
    __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1090, __tree_const_Type_ptr_5ef6,
    __tree_const_Type_ptr_5ef6___copy_construct_tree_Lambda,
    __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1078,
    __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1090,
    __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1078,
    __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1090,
    __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1186,
    __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1202, __tree_const_Type_ptr_5ef6___tree_deleter,
    __tree_const_iterator_22d6, __tree_const_iterator_2344, __tree_const_iterator_const_Type_ptr_01d5,
    __tree_const_iterator_string_3d7e, __tree_d4a6, __tree_d516, __tree_d7a3,
    __tree_d7a3___emplace_unique_d99a_Lambda_1078, __tree_d7a3___emplace_unique_d99a_Lambda_1090,
    __tree_d7a3___tree_deleter, __tree_d938, __tree_e16a, __tree_e16a___emplace_unique_65a4_Lambda_1078,
    __tree_e16a___emplace_unique_65a4_Lambda_1090, __tree_e16a___tree_deleter, __tree_ef20,
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_is_left_child, __tree_iterator_00c8, __tree_iterator_1821,
    __tree_iterator_1bd3, __tree_iterator_2608, __tree_iterator_29fc, __tree_iterator_3432, __tree_iterator_34c1,
    __tree_iterator_3813, __tree_iterator_846b, __tree_iterator_9fe8, __tree_iterator_CppInclude_d1b0,
    __tree_iterator_SourceId_d191, __tree_iterator_a6cf, __tree_iterator_af2b, __tree_iterator_b06b,
    __tree_iterator_b180, __tree_iterator_const_Item_ptr_7124, __tree_iterator_const_Type_ptr_52c6,
    __tree_iterator_da91, __tree_iterator_ec79, __tree_iterator_string_d3f1, __tree_max, __tree_min, __tree_node_087f,
    __tree_node_327a, __tree_node_base_void_ptr, __tree_node_c5c5, __tree_node_destructor, __tree_node_ebfa,
    __tree_node_f607, __tree_node_string_void_ptr, __tree_string_f36e,
    __tree_string_f36e___emplace_unique_string_Lambda_1078, __tree_string_f36e___emplace_unique_string_Lambda_1090,
    __tree_string_f36e___emplace_unique_string_ref_Lambda_1078,
    __tree_string_f36e___emplace_unique_string_ref_Lambda_1090,
    __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda,
    __tree_string_f36e___insert_range_unique_const_string_ptr_eb1e_Lambda,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__type_traits::make_transparent::{__Cr___as_transparent_T_47_66c33, __Cr___as_transparent_T_47_711c7};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __Cr___lazy_synth_three_way_comparator_e8545, __eager_compare_result, __lazy_compare_result,
    __lazy_compare_result_less_SourceId_SourceId_SourceId, __lazy_compare_result_less_fn_fn,
    __lazy_synth_three_way_comparator_less_251b, __lazy_synth_three_way_comparator_less_SourceId_SourceId_SourceId,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_8d36b, __Cr_get_T_610_df36d, pair, pair_const_DefinitionLocation_string,
    pair_const_ExternMacro_ptr_string, pair_const_SourceId_4ea1, pair_const_fn_Symbol, pair_const_string_2a2a,
    pair_const_string_7ce9, pair_const_string_8989, pair_const_string_JsonValue, pair_const_string_LocalValue,
    pair_const_string_Symbol, pair_const_string_VisitResult, pair_const_string_ab2a,
    pair_const_string_const_ClassType_ptr, pair_const_string_const_string, pair_const_string_usize,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::map::{
    __lazy_synth_three_way_comparator_1f98, __lazy_synth_three_way_comparator_2660,
    __lazy_synth_three_way_comparator_37fe, __lazy_synth_three_way_comparator_7831,
    __lazy_synth_three_way_comparator_d486, __map_value_compare_4726, __map_value_compare_9683,
    __map_value_compare_9c07, __map_value_compare_fn_pair_const_fn_Symbol_less, __map_value_compare_string_b5f7,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::{
    __value_type_DefinitionLocation_string, __value_type_SourceId_e699, __value_type_const_ExternMacro_ptr_string,
    __value_type_const_string_const_string, __value_type_fn_Symbol, __value_type_string_3e33, __value_type_string_5731,
    __value_type_string_JsonValue, __value_type_string_LocalValue, __value_type_string_Symbol,
    __value_type_string_VisitResult, __value_type_string_const_ClassType_ptr, __value_type_string_const_JsonObject_ptr,
    __value_type_string_map_string_SourcePosition, __value_type_string_usize,
};
use crate::src::torque::copies::lib::__memory::construct_at::{
    __construct_at_0001, __construct_at_1fd5, __construct_at_2452, __construct_at_2f8b, __construct_at_38cf,
    __construct_at_536e, __construct_at_621c, __construct_at_6829, __construct_at_7dfd, __construct_at_9101,
    __construct_at_95d3, __construct_at_9b74, __construct_at_9d58, __construct_at_acb3, __construct_at_af26,
    __construct_at_c2a4, __construct_at_c798, __construct_at_c9df, __construct_at_cbb0, __construct_at_ce24,
    __construct_at_dcb5, __construct_at_e0cf, __construct_at_f716, __construct_at_fc38,
};
use crate::src::torque::copies::lib::__utility::try_key_extraction::{
    __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_41b6a,
    __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_55f30,
    __try_key_extraction_5f91, __try_key_extraction_6c6d, __try_key_extraction_CppInclude_20ec,
    __try_key_extraction_SourceId_Lambda_2eeb, __try_key_extraction_SourceId_Lambda_36fd,
    __try_key_extraction_SourceId_Lambda_515b, __try_key_extraction_SourceId_Lambda_53a5,
    __try_key_extraction_SourceId_Lambda_Lambda_SourceId, __try_key_extraction_afda, __try_key_extraction_cd14,
    __try_key_extraction_const_Item_ptr_a0de, __try_key_extraction_const_Type_ptr_1f67,
    __try_key_extraction_const_Type_ptr_8fc7, __try_key_extraction_const_Type_ptr_eea4,
    __try_key_extraction_fn_Lambda_Lambda_d032, __try_key_extraction_string_Lambda_014c,
    __try_key_extraction_string_Lambda_186e, __try_key_extraction_string_Lambda_210f,
    __try_key_extraction_string_Lambda_5c61, __try_key_extraction_string_Lambda_5e95,
    __try_key_extraction_string_Lambda_5e95_piecewise_construct_t_ref, __try_key_extraction_string_Lambda_7573,
    __try_key_extraction_string_Lambda_7b29, __try_key_extraction_string_Lambda_816b,
    __try_key_extraction_string_Lambda_8c92, __try_key_extraction_string_Lambda_9aaf,
    __try_key_extraction_string_Lambda_Lambda_string, __try_key_extraction_string_Lambda_aede,
    __try_key_extraction_string_Lambda_ba8a, __try_key_extraction_string_Lambda_c4fc,
};
use crate::src::torque::declarable::{ExternMacro, TorqueMacro};
use crate::src::torque::earley_parser::{Item, Symbol};
use crate::src::torque::global_context::CppInclude;
use crate::src::torque::instance_type_generator::{CompareUnconstrainedTypes, InstanceTypeTree};
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{Type, TypeLess};

/// Returns:  pointer to the previous in-order node before __x.
/// Note: __x may be the end node.
#[inline]
pub unsafe fn __tree_prev_iter_93fe(
    __x: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !(*__x).__left_.is_null() {
        return __tree_max((*__x).__left_);
    }
    let mut xx: *mut __tree_node_base_void_ptr = __Cr___static_fancy_pointer_cast_T_245_164bf::<
        __tree_end_node___tree_node_base_void_ptr_ptr,
        __tree_node_base_void_ptr,
    >(__x);
    while __tree_is_left_child(xx) {
        xx = __tree_node_base_void_ptr::__parent_unsafe(xx);
    }
    __tree_node_base_void_ptr::__parent_unsafe(xx)
}

impl __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol> {
    #[inline]
    pub unsafe fn ctor_8f42(
        this: *mut Self,
        __na: allocator_574c,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const Option<unsafe fn(*mut *const i8) -> bool>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_574c>::construct_bf9e(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_const_ExternMacro_ptr_string, pair_const_ExternMacro_ptr_string> {
    #[inline]
    pub unsafe fn ctor_ddf5(
        this: *mut Self,
        __na: allocator_143e,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const *const ExternMacro>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_143e>::construct_abc0(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a> {
    #[inline]
    pub unsafe fn ctor_1c48(
        this: *mut Self,
        __na: allocator_200e,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_200e>::construct_eebc(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a> {
    #[inline]
    pub unsafe fn ctor_c565(this: *mut Self, __na: allocator_9929, __args: *mut pair_const_string_ab2a) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_9929>::construct_c23a(__na, Self::__get_value(this), __args);
    }
}

impl __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    #[inline]
    pub unsafe fn ctor_f8c0(this: *mut Self, __na: allocator_37d1, __args: *const pair_const_string_const_string) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_37d1>::__Cr_construct_T_T_T_361_b8a59(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_c5d9(
        this: *mut Self,
        __na: allocator_37d1,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_37d1>::construct_de5c(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_d4f9(
        this: *mut Self,
        __na: allocator_37d1,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_37d1>::construct_e132(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_61af(this: *mut Self, __na: allocator_37d1, __args: *mut pair_const_string_const_string) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_37d1>::construct_b755(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_96d4(
        this: *mut Self,
        __na: allocator_37d1,
        __args: *mut basic_string<i8>,
        __args_3: *const basic_string<i8>,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_37d1>::construct_39cb(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_3e33, pair_const_string_7ce9> {
    #[inline]
    pub unsafe fn ctor_1272(
        this: *mut Self,
        __na: allocator_8968,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_8968>::__Cr_construct_T_T_piecewise_construct_t_ref_tuple_string_ref__dacf5::<
            *const ExternMacro,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize> {
    #[inline]
    pub unsafe fn ctor_d490(
        this: *mut Self,
        __na: allocator_28b7,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_28b7>::construct_pair_const_string_usize_ptr(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
            __args_4,
        );
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_LocalValue, pair_const_string_LocalValue> {
    #[inline]
    pub unsafe fn ctor_10d7(this: *mut Self, __na: allocator_f9d7, __args: *mut pair_const_string_LocalValue) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_f9d7>::construct_7994(__na, Self::__get_value(this), __args);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol> {
    #[inline]
    pub unsafe fn ctor_b97d(
        this: *mut Self,
        __na: allocator_e28e,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_e28e>::construct_f60d(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_VisitResult, pair_const_string_VisitResult> {
    #[inline]
    pub unsafe fn ctor_d66f(
        this: *mut Self,
        __na: allocator_b8d9,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_b8d9>::construct_f9f3(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue> {
    #[inline]
    pub unsafe fn ctor_b171(
        this: *mut Self,
        __na: allocator_4e6e,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_4e6e>::construct_eb5d(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_99c3(
        this: *mut Self,
        __na: allocator_4e6e,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_4e6e>::construct_c4b6(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_2c56(this: *mut Self, __na: allocator_4e6e, __args: *mut pair_const_string_JsonValue) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_4e6e>::construct_c6c5(__na, Self::__get_value(this), __args);
    }
}

impl __Cr___tree_node_c55ed<__value_type_DefinitionLocation_string, pair_const_DefinitionLocation_string> {
    #[inline]
    pub unsafe fn ctor_399b(this: *mut Self, __na: allocator_cbf4, __args: *mut pair_const_DefinitionLocation_string) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_cbf4>::construct_ef23(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_ebfa {
    #[inline]
    pub unsafe fn ctor_71ef(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const SourceId>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_9eba(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_327a {
    #[inline]
    pub unsafe fn ctor_200f(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const SourceId>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_5dd5(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1> {
    #[inline]
    pub unsafe fn ctor_599e(
        this: *mut Self,
        __na: allocator_3a15,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const SourceId>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_3a15>::construct_d60f(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_string_void_ptr {
    #[inline]
    pub unsafe fn ctor_e0a2(this: *mut Self, __na: allocator<Self>, __args: *const basic_string<i8>) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::__Cr_construct_T_string_ptr_string_ref_361_db93b(
            __na,
            Self::__get_value(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_76ab(this: *mut Self, __na: allocator<Self>, __args: *mut basic_string<i8>) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::__Cr_construct_T_string_ptr_string_ref_361_3e583(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __Cr___tree_node_c55ed<CppInclude, CppInclude> {
    #[inline]
    pub unsafe fn ctor_f385(this: *mut Self, __na: allocator___tree_node_CppInclude_void_ptr, __args: *mut CppInclude) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator___tree_node_CppInclude_void_ptr>::construct_CppInclude_CppInclude_0(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __tree_node_destructor<allocator_574c> {
    #[inline]
    pub unsafe fn call___tree_node___value_type_fn_Symbol_void_ptr_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_574c>::destroy_pair_const_fn_Symbol_0(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_fn_Symbol, pair_const_fn_Symbol>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_574c>::__Cr_deallocate_T_T_usize_80f13((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_200e> {
    #[inline]
    pub unsafe fn call___tree_node_e12c_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_200e>::destroy_0bad(*(*this).__na_, __Cr___tree_node_c55ed::<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<allocator_200e>::__Cr_deallocate_T_T_usize_80f13((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_9929> {
    #[inline]
    pub unsafe fn call___tree_node_ef39_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_9929>::destroy_94e0(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_string_5731, pair_const_string_ab2a>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_9929>::__Cr_deallocate_T_T_usize_80f13((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_8968> {
    #[inline]
    pub unsafe fn call___tree_node_0a9b_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_3e33, pair_const_string_7ce9>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_8968>::__Cr_destroy_T_T_372_2f3f3::<*const ExternMacro>(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_string_3e33, pair_const_string_7ce9>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_8968>::__Cr_deallocate_T_T_usize_80f13((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_f9d7> {
    #[inline]
    pub unsafe fn call___tree_node_c194_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_LocalValue, pair_const_string_LocalValue>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_f9d7>::destroy_pair_const_string_LocalValue_0(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_string_LocalValue, pair_const_string_LocalValue>::__get_value(
                    __p,
                ),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_f9d7>::__Cr_deallocate_T_T_usize_80f13((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_e28e> {
    #[inline]
    pub unsafe fn call___tree_node_a8af_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_e28e>::destroy_pair_const_string_Symbol_0(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_string_Symbol, pair_const_string_Symbol>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_e28e>::__Cr_deallocate_T_T_usize_80f13((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_b8d9> {
    #[inline]
    pub unsafe fn call___tree_node_d861_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_VisitResult, pair_const_string_VisitResult>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_b8d9>::destroy_pair_const_string_VisitResult_0(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_string_VisitResult, pair_const_string_VisitResult>::__get_value(
                    __p,
                ),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_b8d9>::__Cr_deallocate_T_T_usize_80f13((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_4e6e> {
    #[inline]
    pub unsafe fn call___tree_node_c7d7_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_4e6e>::__Cr_destroy_T_T_372_29a8d(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_string_JsonValue, pair_const_string_JsonValue>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_4e6e>::__Cr_deallocate_T_T_usize_80f13((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_ebfa>> {
    #[inline]
    pub unsafe fn call___tree_node_ebfa_ptr(this: *mut Self, __p: *mut __tree_node_ebfa) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_ebfa>>::__Cr_destroy_T_T_372_8309b::<SourceId, SourceId>(
                *(*this).__na_,
                __tree_node_ebfa::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_ebfa>>::__Cr_deallocate_T_T_usize_80f13((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_327a>> {
    #[inline]
    pub unsafe fn call___tree_node_327a_ptr(this: *mut Self, __p: *mut __tree_node_327a) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_327a>>::destroy_0166(
                *(*this).__na_,
                __tree_node_327a::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_327a>>::__Cr_deallocate_T_T_usize_80f13((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_3a15> {
    #[inline]
    pub unsafe fn call___tree_node_4225_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_3a15>::destroy_fe94(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_SourceId_e699, pair_const_SourceId_4ea1>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_3a15>::__Cr_deallocate_T_T_usize_80f13((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator___tree_node_CppInclude_void_ptr> {
    #[inline]
    pub unsafe fn call___tree_node_CppInclude_void_ptr_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<CppInclude, CppInclude>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator___tree_node_CppInclude_void_ptr>::destroy_CppInclude_0(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<CppInclude, CppInclude>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator___tree_node_CppInclude_void_ptr>::__Cr_deallocate_T_T_usize_80f13(
                (*this).__na_,
                __p,
                1,
            );
        }
    }
}

impl __tree_iterator_a6cf {
    #[inline]
    pub unsafe fn __Cr_op_dec_d09d4(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_end_node___tree_node_base_void_ptr_ptr,
        >(__tree_prev_iter_93fe((*this).__ptr_));
        this
    }
}

impl rt::Destroy for __tree_const_Item_ptr_9199 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_const_Item_ptr_9199) { __tree_const_Item_ptr_9199::__Cr_dtor_f52cd(this) }
}

impl rt::Destroy for __tree_const_Type_ptr_5ef6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_const_Type_ptr_5ef6) { __tree_const_Type_ptr_5ef6::__Cr_dtor_f52cd(this) }
}

impl rt::Destroy for __tree_e16a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_e16a) { __tree_e16a::__Cr_dtor_0abd5(this) }
}

impl rt::Destroy for __tree_34ed {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_34ed) { __tree_34ed::__Cr_dtor_df2a7(this) }
}

impl rt::Destroy for __tree_ef20 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_ef20) { __tree_ef20::__Cr_dtor_5f3ff(this) }
}

impl rt::Destroy for __tree_d4a6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_d4a6) { __tree_d4a6::__Cr_dtor_0b579(this) }
}

impl rt::Destroy for __tree_d938 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_d938) { __tree_d938::__Cr_dtor_0b579(this) }
}

impl rt::Destroy for __tree_b174 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_b174) { __tree_b174::__Cr_dtor_0b579(this) }
}

impl rt::Destroy for __tree_0a60 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_0a60) { __tree_0a60::__Cr_dtor_0c312(this) }
}

impl rt::Destroy for __tree_77e3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_77e3) { __tree_77e3::__Cr_dtor_15740(this) }
}

impl rt::Destroy for __tree_2d39 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_2d39) { __tree_2d39::__Cr_dtor_569d5(this) }
}

impl rt::Destroy for __tree_336d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_336d) { __tree_336d::__Cr_dtor_f918b(this) }
}

impl rt::Destroy for __tree_6eee {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_6eee) { __tree_6eee::__Cr_dtor_0b579(this) }
}

impl rt::Destroy for __tree_d516 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_d516) { __tree_d516::__Cr_dtor_0b579(this) }
}

impl rt::Destroy for __tree_4121 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_4121) { __tree_4121::__Cr_dtor_162d9(this) }
}

impl rt::Destroy for __tree_5261 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_5261) { __tree_5261::__Cr_dtor_0b579(this) }
}

impl rt::Destroy for __tree_87d0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_87d0) { __tree_87d0::__Cr_dtor_0b579(this) }
}

impl rt::Destroy for __tree_1524 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_1524) { __tree_1524::__Cr_dtor_cbc3a(this) }
}

impl rt::Destroy for __tree_1b91 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_1b91) { __tree_1b91::__Cr_dtor_12fdf(this) }
}

impl rt::Destroy for __tree_5310 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_5310) { __tree_5310::__Cr_dtor_21b4a(this) }
}

impl rt::Destroy for __tree_4ebd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_4ebd) { __tree_4ebd::__Cr_dtor_5f3ff(this) }
}

impl rt::Destroy for __tree_07ad {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_07ad) { __tree_07ad::__Cr_dtor_df2a7(this) }
}

impl rt::Destroy for __tree_d7a3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_d7a3) { __tree_d7a3::__Cr_dtor_af361(this) }
}

impl rt::Destroy for __tree_7288 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_7288) { __tree_7288::__Cr_dtor_ee6bf(this) }
}

impl rt::Destroy for __tree_789d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_789d) { __tree_789d::__Cr_dtor_ee6bf(this) }
}

impl rt::Destroy for __tree_31fe {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_31fe) { __tree_31fe::__Cr_dtor_c11c0(this) }
}

impl rt::Destroy for __tree_1cc0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_1cc0) { __tree_1cc0::__Cr_dtor_80b68(this) }
}

impl rt::Destroy for __tree_a362 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_a362) { __tree_a362::__Cr_dtor_f52cd(this) }
}

impl rt::Destroy for __tree_string_f36e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_string_f36e) { __tree_string_f36e::__Cr_dtor_4c8de(this) }
}

impl rt::Destroy for __tree_CppInclude_ab2b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_CppInclude_ab2b) { __tree_CppInclude_ab2b::__Cr_dtor_ee831(this) }
}

impl rt::Destroy for __tree_SourceId_020c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_SourceId_020c) { __tree_SourceId_020c::__Cr_dtor_a2117(this) }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn op_assign___tree_d4a6_ref(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign___tree_d4a6_ref(this, __t, rt::zeroed!(integral_constant<bool>));
        this
    }

    pub unsafe fn __move_assign___tree_d4a6_ref(this: *mut Self, __t: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr_destroy_T_347b3(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_const_JsonObject_ptr, pair_const_string_8989>,
            >((*Self::__end_node(this)).__left_),
        );
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        __map_value_compare_string_b5f7::__Cr_op_assign_T_696b5(
            this as *mut __map_value_compare_string_b5f7,
            __t as *mut __map_value_compare_string_b5f7,
        );
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_ec713::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_e16a {
    #[inline]
    pub unsafe fn __Cr_dtor_0abd5(this: *mut Self) {
        Self::destroy___tree_node___value_type_fn_Symbol_void_ptr_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_65a4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const Option<unsafe fn(*mut *const i8) -> bool>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_b180, bool> {
        __try_key_extraction_fn_Lambda_Lambda_d032(
            __tree_e16a___emplace_unique_65a4_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_e16a___emplace_unique_65a4_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node___value_type_fn_Symbol_void_ptr_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
    ) {
        __tree_e16a___tree_deleter::call___tree_node___value_type_fn_Symbol_void_ptr_ptr(
            &mut __tree_e16a___tree_deleter::new(this as *mut allocator_574c),
            __nd,
        );
    }

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_fn(
        this: *mut Self,
        __v: *const Option<unsafe fn(*mut *const i8) -> bool>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd: *mut __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol> =
            Self::__root::<__Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node___tree_node_base_void_ptr_ptr = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr: *mut *mut __tree_node_base_void_ptr = Self::__root_ptr(this);
        let transparent: __map_value_compare_fn_pair_const_fn_Symbol_less =
            __Cr___as_transparent_T_47_711c7::<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>(
                *Self::__Cr_value_comp_675a7(this),
            );
        let comp: __lazy_synth_three_way_comparator_2660 =
            __lazy_synth_three_way_comparator_2660::__Cr_new_T_c446b(&raw const transparent);
        loop {
            let comp_res: __lazy_compare_result_less_fn_fn =
                __lazy_synth_three_way_comparator_2660::__Cr_call_T_T_const_8a143(
                    &raw const comp,
                    __v,
                    __Cr___tree_node_c55ed::<__value_type_fn_Symbol, pair_const_fn_Symbol>::__get_value(nd),
                );
            if __lazy_compare_result_less_fn_fn::__Cr___less_const_3b031(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_fn_fn::__Cr___greater_const_4a96c(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_3ca3(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const Option<unsafe fn(*mut *const i8) -> bool>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_cc69 {
        let na: *mut allocator_574c = Self::__node_alloc::<allocator_574c>(this);
        let mut h: unique_ptr_cc69 = unique_ptr_cc69::new_T_T_176(
            allocator_traits::<allocator_574c>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_574c>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_7dfd(unique_ptr_cc69::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_cc69::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_0a60 {
    #[inline]
    pub unsafe fn __Cr_dtor_0c312(this: *mut Self) {
        Self::destroy___tree_node_e12c_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a>>(
                this,
            ),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_0d4b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_ec79, bool> {
        __try_key_extraction_string_Lambda_8c92(
            __tree_0a60___emplace_unique_0d4b_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_0a60___emplace_unique_0d4b_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_e12c_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a>,
    ) {
        __tree_0a60___tree_deleter::call___tree_node_e12c_ptr(
            &mut __tree_0a60___tree_deleter::new(this as *mut allocator_200e),
            __nd,
        );
    }

    pub unsafe fn __construct_node_71d6(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_2ec0 {
        let na: *mut allocator_200e = Self::__node_alloc::<allocator_200e>(this);
        let mut h: unique_ptr_2ec0 = unique_ptr_2ec0::new_T_T_176(
            allocator_traits::<allocator_200e>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_200e>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_c9df(unique_ptr_2ec0::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2ec0::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_77e3 {
    #[inline]
    pub unsafe fn __Cr_dtor_15740(this: *mut Self) {
        Self::destroy___tree_node_ef39_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_32b5(
        this: *mut Self,
        __args: *mut pair_const_string_ab2a,
    ) -> pair<__tree_iterator_29fc, bool> {
        __try_key_extraction_string_Lambda_014c(
            __tree_77e3___emplace_unique_32b5_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_77e3___emplace_unique_32b5_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_ef39_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>,
    ) {
        __tree_77e3___tree_deleter::call___tree_node_ef39_ptr(
            &mut __tree_77e3___tree_deleter::new(this as *mut allocator_9929),
            __nd,
        );
    }

    pub unsafe fn __construct_node_8a17(
        this: *mut Self,
        __args: *mut pair_const_string_ab2a,
    ) -> __Cr_unique_ptr_5f73_65f73 {
        let na: *mut allocator_9929 = Self::__node_alloc::<allocator_9929>(this);
        let mut h: __Cr_unique_ptr_5f73_65f73 = __Cr_unique_ptr_5f73_65f73::new_T_T_176(
            allocator_traits::<allocator_9929>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_9929>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_9101(__Cr_unique_ptr_5f73_65f73::op_deref(&raw const h), *na, __args);
        (*__Cr_unique_ptr_5f73_65f73::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_336d {
    #[inline]
    pub unsafe fn __Cr_dtor_f918b(this: *mut Self) {
        Self::destroy___tree_node_0a9b_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_3e33, pair_const_string_7ce9>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_9ad6(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_34c1, bool> {
        __try_key_extraction_string_Lambda_816b(
            __tree_336d___emplace_unique_9ad6_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_336d___emplace_unique_9ad6_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_0a9b_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_3e33, pair_const_string_7ce9>,
    ) {
        __tree_336d___tree_deleter::call___tree_node_0a9b_ptr(
            &mut __tree_336d___tree_deleter::new(this as *mut allocator_8968),
            __nd,
        );
    }

    pub unsafe fn __construct_node_cc3c(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_bf15 {
        let na: *mut allocator_8968 = Self::__node_alloc::<allocator_8968>(this);
        let mut h: unique_ptr_bf15 = unique_ptr_bf15::new_T_T_176(
            allocator_traits::<allocator_8968>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_8968>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_1fd5(unique_ptr_bf15::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_bf15::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_4121 {
    #[inline]
    pub unsafe fn __Cr_dtor_162d9(this: *mut Self) {
        Self::destroy___tree_node_c194_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_LocalValue, pair_const_string_LocalValue>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_const_string_LocalValue(
        this: *mut Self,
        __args: *mut pair_const_string_LocalValue,
    ) -> pair<__tree_iterator_9fe8, bool> {
        __try_key_extraction_string_Lambda_5c61(
            __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_c194_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_LocalValue, pair_const_string_LocalValue>,
    ) {
        __tree_4121___tree_deleter::call___tree_node_c194_ptr(
            &mut __tree_4121___tree_deleter::new(this as *mut allocator_f9d7),
            __nd,
        );
    }

    pub unsafe fn __construct_node_pair_const_string_LocalValue(
        this: *mut Self,
        __args: *mut pair_const_string_LocalValue,
    ) -> __Cr_unique_ptr_a1da_1a1da {
        let na: *mut allocator_f9d7 = Self::__node_alloc::<allocator_f9d7>(this);
        let mut h: __Cr_unique_ptr_a1da_1a1da = __Cr_unique_ptr_a1da_1a1da::new_T_T_176(
            allocator_traits::<allocator_f9d7>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_f9d7>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_0001(__Cr_unique_ptr_a1da_1a1da::op_deref(&raw const h), *na, __args);
        (*__Cr_unique_ptr_a1da_1a1da::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_1524 {
    #[inline]
    pub unsafe fn __Cr_dtor_cbc3a(this: *mut Self) {
        Self::destroy___tree_node_a8af_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_859f_piecewise_construct_t_ref(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_a6cf, bool> {
        __try_key_extraction_string_Lambda_ba8a(
            __tree_1524___emplace_unique_859f_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_1524___emplace_unique_859f_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_a8af_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol>,
    ) {
        __tree_1524___tree_deleter::call___tree_node_a8af_ptr(
            &mut __tree_1524___tree_deleter::new(this as *mut allocator_e28e),
            __nd,
        );
    }

    pub unsafe fn __construct_node_bb4c(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_8dbc_18dbc {
        let na: *mut allocator_e28e = Self::__node_alloc::<allocator_e28e>(this);
        let mut h: __Cr_unique_ptr_8dbc_18dbc = __Cr_unique_ptr_8dbc_18dbc::new_T_T_176(
            allocator_traits::<allocator_e28e>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_e28e>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_38cf(__Cr_unique_ptr_8dbc_18dbc::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_8dbc_18dbc::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_1b91 {
    #[inline]
    pub unsafe fn __Cr_dtor_12fdf(this: *mut Self) {
        Self::destroy___tree_node_d861_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_VisitResult, pair_const_string_VisitResult>>(
                this,
            ),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_89c7(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_b06b, bool> {
        __try_key_extraction_string_Lambda_5e95_piecewise_construct_t_ref(
            __tree_1b91___emplace_unique_89c7_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_1b91___emplace_unique_89c7_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_d861_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_VisitResult, pair_const_string_VisitResult>,
    ) {
        __tree_1b91___tree_deleter::call___tree_node_d861_ptr(
            &mut __tree_1b91___tree_deleter::new(this as *mut allocator_b8d9),
            __nd,
        );
    }

    pub unsafe fn __construct_node_5913(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_88b4 {
        let na: *mut allocator_b8d9 = Self::__node_alloc::<allocator_b8d9>(this);
        let mut h: unique_ptr_88b4 = unique_ptr_88b4::new_T_T_176(
            allocator_traits::<allocator_b8d9>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_b8d9>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_cbb0(unique_ptr_88b4::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_88b4::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr_dtor_21b4a(this: *mut Self) {
        Self::destroy___tree_node_c7d7_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_1ba2(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_1821, bool> {
        __try_key_extraction_string_Lambda_9aaf(
            __tree_5310___emplace_unique_1ba2_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_5310___emplace_unique_1ba2_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_7c25(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_1821, bool> {
        __try_key_extraction_string_Lambda_7b29(
            __tree_5310___emplace_unique_e345_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_5310___emplace_unique_e345_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_string_JsonValue(
        this: *mut Self,
        __args: *mut pair_const_string_JsonValue,
    ) -> pair<__tree_iterator_1821, bool> {
        __try_key_extraction_string_Lambda_210f(
            __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_i8_array_i8_array_ref_const_1267_787ee(
        this: *const Self,
        __key: *const [i8; 7],
    ) -> __tree_const_iterator_22d6 {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            Self::__Cr___find_equal_i8_array_ref_const_1437_08869::<7>(this, __key);
        let match_: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<__Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>>(
                this,
            );
        }
        __tree_const_iterator_22d6::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn destroy___tree_node_c7d7_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
    ) {
        __tree_5310___tree_deleter::call___tree_node_c7d7_ptr(
            &mut __tree_5310___tree_deleter::new(this as *mut allocator_4e6e),
            __nd,
        );
    }

    pub unsafe fn __construct_node_c491(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_cd7f_7cd7f {
        let na: *mut allocator_4e6e = Self::__node_alloc::<allocator_4e6e>(this);
        let mut h: __Cr_unique_ptr_cd7f_7cd7f = __Cr_unique_ptr_cd7f_7cd7f::new_T_T_176(
            allocator_traits::<allocator_4e6e>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_4e6e>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_f716(__Cr_unique_ptr_cd7f_7cd7f::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_cd7f_7cd7f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_eb84(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_cd7f_7cd7f {
        let na: *mut allocator_4e6e = Self::__node_alloc::<allocator_4e6e>(this);
        let mut h: __Cr_unique_ptr_cd7f_7cd7f = __Cr_unique_ptr_cd7f_7cd7f::new_T_T_176(
            allocator_traits::<allocator_4e6e>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_4e6e>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_9b74(__Cr_unique_ptr_cd7f_7cd7f::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_cd7f_7cd7f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_pair_string_JsonValue(
        this: *mut Self,
        __args: *mut pair_const_string_JsonValue,
    ) -> __Cr_unique_ptr_cd7f_7cd7f {
        let na: *mut allocator_4e6e = Self::__node_alloc::<allocator_4e6e>(this);
        let mut h: __Cr_unique_ptr_cd7f_7cd7f = __Cr_unique_ptr_cd7f_7cd7f::new_T_T_176(
            allocator_traits::<allocator_4e6e>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_4e6e>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_6829(__Cr_unique_ptr_cd7f_7cd7f::op_deref(&raw const h), *na, __args);
        (*__Cr_unique_ptr_cd7f_7cd7f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_d7a3 {
    #[inline]
    pub unsafe fn __Cr_dtor_af361(this: *mut Self) {
        Self::destroy___tree_node_ebfa_ptr(this, Self::__root::<__tree_node_ebfa>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_d99a(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const SourceId>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_2608, bool> {
        __try_key_extraction_SourceId_Lambda_53a5(
            __tree_d7a3___emplace_unique_d99a_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_d7a3___emplace_unique_d99a_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_ebfa_ptr(this: *mut Self, __nd: *mut __tree_node_ebfa) {
        __tree_d7a3___tree_deleter::call___tree_node_ebfa_ptr(
            &mut __tree_d7a3___tree_deleter::new(this as *mut allocator<__tree_node_ebfa>),
            __nd,
        );
    }

    pub unsafe fn __construct_node_ae89(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const SourceId>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_2e4f {
        let na: *mut allocator<__tree_node_ebfa> = Self::__node_alloc::<allocator<__tree_node_ebfa>>(this);
        let mut h: unique_ptr_2e4f = unique_ptr_2e4f::new_T_T_176(
            allocator_traits::<allocator<__tree_node_ebfa>>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator<__tree_node_ebfa>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_af26(unique_ptr_2e4f::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2e4f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_31fe {
    #[inline]
    pub unsafe fn __Cr_dtor_c11c0(this: *mut Self) {
        Self::destroy___tree_node_327a_ptr(this, Self::__root::<__tree_node_327a>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_38a9(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const SourceId>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_00c8, bool> {
        __try_key_extraction_SourceId_Lambda_2eeb(
            __tree_31fe___emplace_unique_38a9_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_31fe___emplace_unique_38a9_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_327a_ptr(this: *mut Self, __nd: *mut __tree_node_327a) {
        __tree_31fe___tree_deleter::call___tree_node_327a_ptr(
            &mut __tree_31fe___tree_deleter::new(this as *mut allocator<__tree_node_327a>),
            __nd,
        );
    }

    pub unsafe fn __construct_node_d733(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const SourceId>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_e913 {
        let na: *mut allocator<__tree_node_327a> = Self::__node_alloc::<allocator<__tree_node_327a>>(this);
        let mut h: unique_ptr_e913 = unique_ptr_e913::new_T_T_176(
            allocator_traits::<allocator<__tree_node_327a>>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator<__tree_node_327a>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_fc38(unique_ptr_e913::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_e913::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_1cc0 {
    #[inline]
    pub unsafe fn __Cr_dtor_80b68(this: *mut Self) {
        Self::destroy___tree_node_4225_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_dc4f(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const SourceId>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_da91, bool> {
        __try_key_extraction_SourceId_Lambda_515b(
            __tree_1cc0___emplace_unique_dc4f_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_1cc0___emplace_unique_dc4f_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_4225_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>,
    ) {
        __tree_1cc0___tree_deleter::call___tree_node_4225_ptr(
            &mut __tree_1cc0___tree_deleter::new(this as *mut allocator_3a15),
            __nd,
        );
    }

    pub unsafe fn __construct_node_23f4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const SourceId>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_5aab {
        let na: *mut allocator_3a15 = Self::__node_alloc::<allocator_3a15>(this);
        let mut h: unique_ptr_5aab = unique_ptr_5aab::new_T_T_176(
            allocator_traits::<allocator_3a15>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_3a15>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_2f8b(unique_ptr_5aab::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_5aab::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_CppInclude_ab2b {
    #[inline]
    pub unsafe fn __Cr_dtor_ee831(this: *mut Self) {
        Self::destroy___tree_node_CppInclude_void_ptr_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<CppInclude, CppInclude>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_CppInclude(
        this: *mut Self,
        __args: *mut CppInclude,
    ) -> pair<__tree_iterator_CppInclude_d1b0, bool> {
        __try_key_extraction_CppInclude_20ec(
            __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_CppInclude_void_ptr_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<CppInclude, CppInclude>,
    ) {
        __tree_CppInclude_ab2b___tree_deleter::call___tree_node_CppInclude_void_ptr_ptr(
            &mut __tree_CppInclude_ab2b___tree_deleter::new(this as *mut allocator___tree_node_CppInclude_void_ptr),
            __nd,
        );
    }

    pub unsafe fn __find_equal_CppInclude(
        this: *mut Self,
        __v: *const CppInclude,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd: *mut __Cr___tree_node_c55ed<CppInclude, CppInclude> =
            Self::__root::<__Cr___tree_node_c55ed<CppInclude, CppInclude>>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node___tree_node_base_void_ptr_ptr = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr: *mut *mut __tree_node_base_void_ptr = Self::__root_ptr(this);
        let transparent: __Cr_less_8c751 =
            __Cr___as_transparent_T_47_66c33::<CppInclude>(*Self::__Cr_value_comp_675a7(this));
        let comp: __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, CppInclude> =
            __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, CppInclude>::new(&raw const transparent);
        loop {
            let comp_res: __lazy_compare_result<__Cr_less_8c751, CppInclude> =
                __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, CppInclude>::call(
                    &raw const comp,
                    __v,
                    __Cr___tree_node_c55ed::<CppInclude, CppInclude>::__get_value(nd),
                );
            if __lazy_compare_result::<__Cr_less_8c751, CppInclude>::__Cr___less_const_6594b(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<CppInclude, CppInclude>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<CppInclude, CppInclude>,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result::<__Cr_less_8c751, CppInclude>::__Cr___greater_const_39884(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<CppInclude, CppInclude>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<CppInclude, CppInclude>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<CppInclude, CppInclude>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_CppInclude(this: *mut Self, __args: *mut CppInclude) -> unique_ptr_eec5 {
        let na: *mut allocator___tree_node_CppInclude_void_ptr =
            Self::__node_alloc::<allocator___tree_node_CppInclude_void_ptr>(this);
        let mut h: unique_ptr_eec5 = unique_ptr_eec5::new_T_T_176(
            allocator_traits::<allocator___tree_node_CppInclude_void_ptr>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator___tree_node_CppInclude_void_ptr>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ce24(unique_ptr_eec5::op_deref(&raw const h), *na, __args);
        (*unique_ptr_eec5::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_const_Item_ptr_9199 {
    #[inline]
    pub unsafe fn __emplace_unique_const_Item_ptr(
        this: *mut Self,
        __args: *mut *const Item,
    ) -> pair<__tree_iterator_const_Item_ptr_7124, bool> {
        __try_key_extraction_const_Item_ptr_a0de(
            __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __find_equal_const_Item_ptr(
        this: *mut Self,
        __v: *const *const Item,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd: *mut __Cr___tree_node_c55ed<*const Item, *const Item> =
            Self::__root::<__Cr___tree_node_c55ed<*const Item, *const Item>>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node___tree_node_base_void_ptr_ptr = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr: *mut *mut __tree_node_base_void_ptr = Self::__root_ptr(this);
        let transparent: __Cr_less_8c751 =
            __Cr___as_transparent_T_47_66c33::<*const Item>(*Self::__Cr_value_comp_675a7(this));
        let comp: __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *const Item> =
            __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, *const Item>::new(&raw const transparent);
        loop {
            let comp_res: __lazy_compare_result<__Cr_less_8c751, *const Item> =
                __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, *const Item>::call(
                    &raw const comp,
                    __v,
                    __Cr___tree_node_c55ed::<*const Item, *const Item>::__get_value(nd),
                );
            if __lazy_compare_result::<__Cr_less_8c751, *const Item>::__Cr___less_const_00dd7(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<*const Item, *const Item>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*const Item, *const Item>,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result::<__Cr_less_8c751, *const Item>::__Cr___greater_const_45f4f(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<*const Item, *const Item>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*const Item, *const Item>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<*const Item, *const Item>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn __emplace_unique_const_Type_ptr(
        this: *mut Self,
        __args: *mut *const Type,
    ) -> pair<__tree_iterator_const_Type_ptr_52c6, bool> {
        __try_key_extraction_const_Type_ptr_8fc7(
            __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_Type_ptr_ref(
        this: *mut Self,
        __args: *const *const Type,
    ) -> pair<__tree_iterator_const_Type_ptr_52c6, bool> {
        __try_key_extraction_const_Type_ptr_eea4(
            __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_9b15(
        this: *mut Self,
        mut __first: *const *const Type,
        __last: *const *const Type,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__Cr___tree_node_c55ed<*const Type, *const Type>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*const Type, *const Type>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_676c::release(
                    &mut rt::scoped(Self::__Cr___construct_node_T_2042_46327(this, *__first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node: *mut __Cr___tree_node_c55ed<*const Type, *const Type> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<*const Type, *const Type>,
            >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<*const Type, *const Type>,
                __tree_node_base_void_ptr,
            >(Self::__root::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                this,
            ))));
        while __first != __last {
            __try_key_extraction_const_Type_ptr_1f67(
                __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_Lambda___tree_node_const_Type_ptr_void_ptr_ptr(
        this: *mut Self,
        __src: *mut __Cr___tree_node_c55ed<*const Type, *const Type>,
        __construct: __tree_const_Type_ptr_5ef6___copy_construct_tree_Lambda,
    ) -> *mut __Cr___tree_node_c55ed<*const Type, *const Type> {
        if __src.is_null() {
            return std::ptr::null_mut::<__Cr___tree_node_c55ed<*const Type, *const Type>>();
        }
        let mut new_node: unique_ptr_676c = __tree_const_Type_ptr_5ef6___copy_construct_tree_Lambda::call_Type_ptr_ref(
            &raw const __construct,
            *__Cr___tree_node_c55ed::<*const Type, *const Type>::__get_value(__src),
        );
        let _new_node = rt::guard(&raw mut new_node);
        let mut left: unique_ptr_85cb = unique_ptr_85cb::new_T_T_176(
            Self::__construct_from_tree_Lambda___tree_node_const_Type_ptr_void_ptr_ptr(
                this,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*const Type, *const Type>,
                >((*__src).base.base.__left_),
                __construct,
            ),
            __tree_const_Type_ptr_5ef6___tree_deleter::new(this as *mut allocator_cbad),
        );
        let _left = rt::guard(&raw mut left);
        let right: *mut __Cr___tree_node_c55ed<*const Type, *const Type> =
            Self::__construct_from_tree_Lambda___tree_node_const_Type_ptr_void_ptr_ptr(
                this,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*const Type, *const Type>,
                >((*__src).base.__right_),
                __construct,
            );
        let new_node_ptr: *mut __Cr___tree_node_c55ed<*const Type, *const Type> =
            unique_ptr_676c::release(&raw mut new_node);
        (*new_node_ptr).base.__is_black_ = (*__src).base.__is_black_;
        (*new_node_ptr).base.base.__left_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
            __tree_node_base_void_ptr,
        >(unique_ptr_85cb::release(&raw mut left));
        (*new_node_ptr).base.__right_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
            __tree_node_base_void_ptr,
        >(right);
        if !(*new_node_ptr).base.base.__left_.is_null() {
            (*(*new_node_ptr).base.base.__left_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<*const Type, *const Type>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        if !(*new_node_ptr).base.__right_.is_null() {
            (*(*new_node_ptr).base.__right_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<*const Type, *const Type>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree___tree_node_const_Type_ptr_void_ptr_ptr(
        this: *mut Self,
        __src: *mut __Cr___tree_node_c55ed<*const Type, *const Type>,
    ) -> *mut __Cr___tree_node_c55ed<*const Type, *const Type> {
        Self::__construct_from_tree_Lambda___tree_node_const_Type_ptr_void_ptr_ptr(
            this,
            __src,
            __tree_const_Type_ptr_5ef6___copy_construct_tree_Lambda { this_: this, _of: std::marker::PhantomData },
        )
    }

    pub unsafe fn ctor___tree_const_Type_ptr_5ef6_ref(this: *mut Self, __t: *const Self) {
        (*this).__begin_node_ = Self::__end_node(this);
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::new();
        _ = allocator_traits::<allocator_cbad>::select_on_container_copy_construction(*Self::__node_alloc_const::<
            allocator_cbad,
        >(__t));
        (*this).__size_ = 0;
        _ = *Self::value_comp_const(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
            __tree_node_base_void_ptr,
        >(Self::__copy_construct_tree___tree_node_const_Type_ptr_void_ptr_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<*const Type, *const Type>>(__t),
        ));
        (*Self::__root::<__Cr___tree_node_c55ed<*const Type, *const Type>>(this)).base.__parent_ =
            Self::__end_node(this);
        (*this).__begin_node_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_end_node___tree_node_base_void_ptr_ptr,
        >(__tree_min((*Self::__end_node(this)).__left_));
        (*this).__size_ = Self::size(__t);
    }

    pub unsafe fn __find_equal_const_Type_ptr(
        this: *mut Self,
        __v: *const *const Type,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd: *mut __Cr___tree_node_c55ed<*const Type, *const Type> =
            Self::__root::<__Cr___tree_node_c55ed<*const Type, *const Type>>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node___tree_node_base_void_ptr_ptr = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr: *mut *mut __tree_node_base_void_ptr = Self::__root_ptr(this);
        let transparent: *mut TypeLess = Self::__Cr_value_comp_675a7(this);
        let comp: __Cr___lazy_synth_three_way_comparator_e8545<TypeLess, *const Type> =
            __Cr___lazy_synth_three_way_comparator_e8545::<TypeLess, *const Type>::new(transparent);
        loop {
            let comp_res: __lazy_compare_result<TypeLess, *const Type> =
                __Cr___lazy_synth_three_way_comparator_e8545::<TypeLess, *const Type>::call(
                    &raw const comp,
                    __v,
                    __Cr___tree_node_c55ed::<*const Type, *const Type>::__get_value(nd),
                );
            if __lazy_compare_result::<TypeLess, *const Type>::__Cr___less_const_8de10(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<*const Type, *const Type>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*const Type, *const Type>,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result::<TypeLess, *const Type>::__Cr___greater_const_9b087(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<*const Type, *const Type>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*const Type, *const Type>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<*const Type, *const Type>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn erase___tree_const_iterator_const_Type_ptr_01d5(
        this: *mut Self,
        __p: __tree_const_iterator_const_Type_ptr_01d5,
    ) -> __tree_iterator_const_Type_ptr_52c6 {
        let np: *mut __Cr___tree_node_c55ed<*const Type, *const Type> =
            __tree_const_iterator_const_Type_ptr_01d5::__get_np(&raw const __p);
        let r: __tree_iterator_const_Type_ptr_52c6 = Self::__Cr___remove_node_pointer_T_d1f0d(this, np);
        let na: *mut allocator_cbad = Self::__node_alloc::<allocator_cbad>(this);
        allocator_traits::<allocator_cbad>::__Cr_deallocate_T_T_usize_80f13(na, np, 1);
        r
    }
}

impl __tree_34ed {
    #[inline]
    pub unsafe fn __emplace_unique_30a0(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *const ExternMacro>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__Cr___tree_iterator_0cf1_a0cf1, bool> {
        __try_key_extraction_5f91(
            __tree_34ed___emplace_unique_30a0_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_34ed___emplace_unique_30a0_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __find_equal_const_ExternMacro_ptr(
        this: *mut Self,
        __v: *const *const ExternMacro,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd: *mut __Cr___tree_node_c55ed<
            __value_type_const_ExternMacro_ptr_string,
            pair_const_ExternMacro_ptr_string,
        > = Self::__root::<
            __Cr___tree_node_c55ed<__value_type_const_ExternMacro_ptr_string, pair_const_ExternMacro_ptr_string>,
        >(this);
        if nd.is_null() {
            let end: *mut __tree_end_node___tree_node_base_void_ptr_ptr = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr: *mut *mut __tree_node_base_void_ptr = Self::__root_ptr(this);
        let transparent: __map_value_compare_9c07 = __Cr___as_transparent_T_47_711c7::<
            *const ExternMacro,
            basic_string<i8>,
        >(*Self::__Cr_value_comp_675a7(this));
        let comp: __lazy_synth_three_way_comparator_7831 =
            __lazy_synth_three_way_comparator_7831::__Cr_new_T_c446b(&raw const transparent);
        loop {
            let comp_res: __lazy_compare_result<__Cr_less_8c751, *const ExternMacro> =
                __lazy_synth_three_way_comparator_7831::__Cr_call_T_T_const_8a143(
                    &raw const comp,
                    __v,
                    __Cr___tree_node_c55ed::<
                        __value_type_const_ExternMacro_ptr_string,
                        pair_const_ExternMacro_ptr_string,
                    >::__get_value(nd),
                );
            if __lazy_compare_result::<__Cr_less_8c751, *const ExternMacro>::__Cr___less_const_00dd7(
                &raw const comp_res,
            ) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<
                                __value_type_const_ExternMacro_ptr_string,
                                pair_const_ExternMacro_ptr_string,
                            >,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<
                        __value_type_const_ExternMacro_ptr_string,
                        pair_const_ExternMacro_ptr_string,
                    >,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result::<__Cr_less_8c751, *const ExternMacro>::__Cr___greater_const_45f4f(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<
                                __value_type_const_ExternMacro_ptr_string,
                                pair_const_ExternMacro_ptr_string,
                            >,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<
                        __value_type_const_ExternMacro_ptr_string,
                        pair_const_ExternMacro_ptr_string,
                    >,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_const_ExternMacro_ptr_string, pair_const_ExternMacro_ptr_string>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_0997(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *const ExternMacro>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_b209 {
        let na: *mut allocator_143e = Self::__node_alloc::<allocator_143e>(this);
        let mut h: unique_ptr_b209 = unique_ptr_b209::new_T_T_176(
            allocator_traits::<allocator_143e>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_143e>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_c798(unique_ptr_b209::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_b209::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __emplace_unique_6010(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_af2b, bool> {
        __try_key_extraction_string_Lambda_c4fc(
            __tree_2d39___emplace_unique_6010_Lambda { this_: this, _of: std::marker::PhantomData },
            __tree_2d39___emplace_unique_4bf6_Lambda { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_10a2(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_af2b, bool> {
        __try_key_extraction_string_Lambda_186e(
            __tree_2d39___emplace_unique_10a2_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_2d39___emplace_unique_10a2_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __Cr___emplace_unique_pair_const_string_string_pair_const_string_string_ref_1076_50d0c(
        this: *mut Self,
        __args: *mut pair_const_string_const_string,
    ) -> pair<__tree_iterator_af2b, bool> {
        __try_key_extraction_string_Lambda_5e95(
            __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __Cr___emplace_unique_string_ref_string_ref_string_ref_string_ref_1076_aff0e(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *const basic_string<i8>,
    ) -> pair<__tree_iterator_af2b, bool> {
        __try_key_extraction_string_Lambda_7573(
            __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078_19849 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090_3a0e8 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __Cr___construct_from_tree_Lambda___tree_node_7f6d_ptr_Lambda_1553_63ec0(
        this: *mut Self,
        __src: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        __construct: __tree_2d39___copy_construct_tree_Lambda,
    ) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
        if __src.is_null() {
            return std::ptr::null_mut::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >();
        }
        let mut new_node: __Cr_unique_ptr_473f_6473f = __tree_2d39___copy_construct_tree_Lambda::__Cr_call_pair_const_string_string_ref_const_64e73(&raw const __construct, __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::__get_value(__src));
        let _new_node = rt::guard(&raw mut new_node);
        let mut left: unique_ptr_adb2 = unique_ptr_adb2::new_T_T_176(
            Self::__Cr___construct_from_tree_Lambda___tree_node_7f6d_ptr_Lambda_1553_63ec0(
                this,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >((*__src).base.base.__left_),
                __construct,
            ),
            __tree_2d39___tree_deleter::new(this as *mut allocator_37d1),
        );
        let _left = rt::guard(&raw mut left);
        let right: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> =
            Self::__Cr___construct_from_tree_Lambda___tree_node_7f6d_ptr_Lambda_1553_63ec0(
                this,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >((*__src).base.__right_),
                __construct,
            );
        let new_node_ptr: *mut __Cr___tree_node_c55ed<
            __value_type_const_string_const_string,
            pair_const_string_const_string,
        > = __Cr_unique_ptr_473f_6473f::release(&raw mut new_node);
        (*new_node_ptr).base.__is_black_ = (*__src).base.__is_black_;
        (*new_node_ptr).base.base.__left_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            __tree_node_base_void_ptr,
        >(unique_ptr_adb2::release(&raw mut left));
        (*new_node_ptr).base.__right_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            __tree_node_base_void_ptr,
        >(right);
        if !(*new_node_ptr).base.base.__left_.is_null() {
            (*(*new_node_ptr).base.base.__left_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        if !(*new_node_ptr).base.__right_.is_null() {
            (*(*new_node_ptr).base.__right_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __Cr___copy_construct_tree___tree_node_7f6d_ptr_b4280(
        this: *mut Self,
        __src: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    ) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
        Self::__Cr___construct_from_tree_Lambda___tree_node_7f6d_ptr_Lambda_1553_63ec0(
            this,
            __src,
            __tree_2d39___copy_construct_tree_Lambda { this_: this, _of: std::marker::PhantomData },
        )
    }

    pub unsafe fn __Cr_ctor___tree_2d39_ref_156f5(this: *mut Self, __t: *const Self) {
        (*this).__begin_node_ = Self::__end_node(this);
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::new();
        _ = allocator_traits::<allocator_37d1>::select_on_container_copy_construction(*Self::__node_alloc_const::<
            allocator_37d1,
        >(__t));
        (*this).__size_ = 0;
        _ = *Self::value_comp_const(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            __tree_node_base_void_ptr,
        >(Self::__Cr___copy_construct_tree___tree_node_7f6d_ptr_b4280(
            this,
            Self::__root::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(__t),
        ));
        (*Self::__root::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(this))
        .base
        .__parent_ = Self::__end_node(this);
        (*this).__begin_node_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_end_node___tree_node_base_void_ptr_ptr,
        >(__tree_min((*Self::__end_node(this)).__left_));
        (*this).__size_ = Self::size(__t);
    }

    pub unsafe fn __Cr___construct_node_pair_const_string_string_ref_pair_const_string_string_ref_2042_d3740(
        this: *mut Self,
        __args: *const pair_const_string_const_string,
    ) -> __Cr_unique_ptr_473f_6473f {
        let na: *mut allocator_37d1 = Self::__node_alloc::<allocator_37d1>(this);
        let mut h: __Cr_unique_ptr_473f_6473f = __Cr_unique_ptr_473f_6473f::new(
            allocator_traits::<allocator_37d1>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_37d1>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_e0cf(__Cr_unique_ptr_473f_6473f::op_deref(&raw const h), *na, __args);
        (*__Cr_unique_ptr_473f_6473f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_d943(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_473f_6473f {
        let na: *mut allocator_37d1 = Self::__node_alloc::<allocator_37d1>(this);
        let mut h: __Cr_unique_ptr_473f_6473f = __Cr_unique_ptr_473f_6473f::new(
            allocator_traits::<allocator_37d1>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_37d1>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_9d58(__Cr_unique_ptr_473f_6473f::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_473f_6473f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_8520(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_473f_6473f {
        let na: *mut allocator_37d1 = Self::__node_alloc::<allocator_37d1>(this);
        let mut h: __Cr_unique_ptr_473f_6473f = __Cr_unique_ptr_473f_6473f::new(
            allocator_traits::<allocator_37d1>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_37d1>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_c2a4(__Cr_unique_ptr_473f_6473f::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_473f_6473f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __Cr___construct_node_pair_const_string_string_pair_const_string_string_ref_2042_d38a7(
        this: *mut Self,
        __args: *mut pair_const_string_const_string,
    ) -> __Cr_unique_ptr_473f_6473f {
        let na: *mut allocator_37d1 = Self::__node_alloc::<allocator_37d1>(this);
        let mut h: __Cr_unique_ptr_473f_6473f = __Cr_unique_ptr_473f_6473f::new(
            allocator_traits::<allocator_37d1>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_37d1>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_acb3(__Cr_unique_ptr_473f_6473f::op_deref(&raw const h), *na, __args);
        (*__Cr_unique_ptr_473f_6473f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __Cr___construct_node_string_ref_string_ref_string_ref_string_ref_2042_3a78a(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *const basic_string<i8>,
    ) -> __Cr_unique_ptr_473f_6473f {
        let na: *mut allocator_37d1 = Self::__node_alloc::<allocator_37d1>(this);
        let mut h: __Cr_unique_ptr_473f_6473f = __Cr_unique_ptr_473f_6473f::new(
            allocator_traits::<allocator_37d1>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_37d1>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_621c(__Cr_unique_ptr_473f_6473f::op_deref(&raw const h), *na, __args, __args_2);
        (*__Cr_unique_ptr_473f_6473f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn __emplace_unique_332f(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_846b, bool> {
        __try_key_extraction_string_Lambda_aede(
            __tree_6eee___emplace_unique_332f_Lambda { this_: this, _of: std::marker::PhantomData },
            __tree_6eee___emplace_unique_fe02_Lambda { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_68b6(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_f3c8 {
        let na: *mut allocator_28b7 = Self::__node_alloc::<allocator_28b7>(this);
        let mut h: unique_ptr_f3c8 = unique_ptr_f3c8::new_T_T_176(
            allocator_traits::<allocator_28b7>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_28b7>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_95d3(unique_ptr_f3c8::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_f3c8::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_4ebd {
    #[inline]
    pub unsafe fn __emplace_unique_4883(
        this: *mut Self,
        __args: *mut pair<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree>,
    ) -> pair<__tree_iterator_3813, bool> {
        __try_key_extraction_afda(
            __tree_4ebd___emplace_unique_4883_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_4ebd___emplace_unique_4883_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn __find_equal_InstanceTypeTree_ptr(
        this: *mut Self,
        __v: *const *mut InstanceTypeTree,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd: *mut __tree_node_087f = Self::__root::<__tree_node_087f>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node___tree_node_base_void_ptr_ptr = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr: *mut *mut __tree_node_base_void_ptr = Self::__root_ptr(this);
        let transparent: *mut __map_value_compare_4726 = Self::__Cr_value_comp_675a7(this);
        let comp: __lazy_synth_three_way_comparator_d486 =
            __lazy_synth_three_way_comparator_d486::__Cr_new_T_c446b(transparent);
        loop {
            let comp_res: __lazy_compare_result<CompareUnconstrainedTypes, *mut InstanceTypeTree> =
                __lazy_synth_three_way_comparator_d486::__Cr_call_T_T_const_8a143(
                    &raw const comp,
                    __v,
                    __tree_node_087f::__get_value(nd),
                );
            if __lazy_compare_result::<CompareUnconstrainedTypes, *mut InstanceTypeTree>::__Cr___less_const_2c2f5(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_087f, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_087f>((*nd).base.base.__left_);
            } else if __lazy_compare_result::<CompareUnconstrainedTypes, *mut InstanceTypeTree>::__Cr___greater_const_94f44(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_087f, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_087f>((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_087f, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn erase___tree_const_iterator_2344(
        this: *mut Self,
        __p: __tree_const_iterator_2344,
    ) -> __tree_iterator_3813 {
        let np: *mut __tree_node_087f = __tree_const_iterator_2344::__get_np(&raw const __p);
        let r: __tree_iterator_3813 = Self::__Cr___remove_node_pointer_T_d1f0d(this, np);
        let na: *mut allocator<__tree_node_087f> = Self::__node_alloc::<allocator<__tree_node_087f>>(this);
        allocator_traits::<allocator<__tree_node_087f>>::__Cr_destroy_T_T_372_6963f(
            *na,
            __tree_const_iterator_2344::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree>,
        );
        allocator_traits::<allocator<__tree_node_087f>>::__Cr_deallocate_T_T_usize_80f13(na, np, 1);
        r
    }
}

impl __tree_07ad {
    #[inline]
    pub unsafe fn __emplace_unique_pair_DefinitionLocation_string(
        this: *mut Self,
        __args: *mut pair_const_DefinitionLocation_string,
    ) -> pair<__Cr___tree_iterator_0cf1_e0cf1, bool> {
        __try_key_extraction_6c6d(
            __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_DefinitionLocation(
        this: *mut Self,
        __key: *const DefinitionLocation,
    ) -> __Cr___tree_iterator_0cf1_e0cf1 {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            Self::__find_equal_DefinitionLocation(this, __key);
        let match_: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<
                __Cr___tree_node_c55ed<__value_type_DefinitionLocation_string, pair_const_DefinitionLocation_string>,
            >(this);
        }
        __Cr___tree_iterator_0cf1_e0cf1::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_DefinitionLocation_string, pair_const_DefinitionLocation_string>,
        >(*match_))
    }

    pub unsafe fn __find_equal_DefinitionLocation(
        this: *mut Self,
        __v: *const DefinitionLocation,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd: *mut __Cr___tree_node_c55ed<
            __value_type_DefinitionLocation_string,
            pair_const_DefinitionLocation_string,
        > = Self::__root::<
            __Cr___tree_node_c55ed<__value_type_DefinitionLocation_string, pair_const_DefinitionLocation_string>,
        >(this);
        if nd.is_null() {
            let end: *mut __tree_end_node___tree_node_base_void_ptr_ptr = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr: *mut *mut __tree_node_base_void_ptr = Self::__root_ptr(this);
        let transparent: __map_value_compare_9683 = __Cr___as_transparent_T_47_711c7::<
            DefinitionLocation,
            basic_string<i8>,
        >(*Self::__Cr_value_comp_675a7(this));
        let comp: __lazy_synth_three_way_comparator_1f98 =
            __lazy_synth_three_way_comparator_1f98::__Cr_new_T_c446b(&raw const transparent);
        loop {
            let comp_res: __lazy_compare_result<__Cr_less_8c751, DefinitionLocation> =
                __lazy_synth_three_way_comparator_1f98::__Cr_call_T_T_const_8a143(
                    &raw const comp,
                    __v,
                    __Cr___tree_node_c55ed::<
                        __value_type_DefinitionLocation_string,
                        pair_const_DefinitionLocation_string,
                    >::__get_value(nd),
                );
            if __lazy_compare_result::<__Cr_less_8c751, DefinitionLocation>::__Cr___less_const_bade6(
                &raw const comp_res,
            ) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<
                                __value_type_DefinitionLocation_string,
                                pair_const_DefinitionLocation_string,
                            >,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<
                        __value_type_DefinitionLocation_string,
                        pair_const_DefinitionLocation_string,
                    >,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result::<__Cr_less_8c751, DefinitionLocation>::__Cr___greater_const_91a12(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<
                                __value_type_DefinitionLocation_string,
                                pair_const_DefinitionLocation_string,
                            >,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<
                        __value_type_DefinitionLocation_string,
                        pair_const_DefinitionLocation_string,
                    >,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_DefinitionLocation_string, pair_const_DefinitionLocation_string>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_pair_DefinitionLocation_string(
        this: *mut Self,
        __args: *mut pair_const_DefinitionLocation_string,
    ) -> unique_ptr_d980 {
        let na: *mut allocator_cbf4 = Self::__node_alloc::<allocator_cbf4>(this);
        let mut h: unique_ptr_d980 = unique_ptr_d980::new_T_T_176(
            allocator_traits::<allocator_cbf4>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator_cbf4>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_2452(unique_ptr_d980::op_deref(&raw const h), *na, __args);
        (*unique_ptr_d980::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_a362 {
    #[inline]
    pub unsafe fn __emplace_unique_cdd6(
        this: *mut Self,
        __args: *const pair<*mut TorqueMacro, SourceId>,
    ) -> pair<__tree_iterator_1bd3, bool> {
        __try_key_extraction_cd14(
            __tree_a362___emplace_unique_cdd6_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_a362___emplace_unique_cdd6_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn __find_equal_pair_TorqueMacro_ptr_SourceId(
        this: *mut Self,
        __v: *const pair<*mut TorqueMacro, SourceId>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd: *mut __tree_node_c5c5 = Self::__root::<__tree_node_c5c5>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node___tree_node_base_void_ptr_ptr = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr: *mut *mut __tree_node_base_void_ptr = Self::__root_ptr(this);
        loop {
            let comp_res: __eager_compare_result =
                __lazy_synth_three_way_comparator_less_251b::call_pair_TorqueMacro_ptr_SourceId_ref(
                    *__v,
                    *__tree_node_c5c5::__get_value(nd),
                );
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_c5c5,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_c5c5>(
                    (*nd).base.base.__left_,
                );
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_c5c5,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_c5c5>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_c5c5, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr___emplace_unique_string_ref_string_ref_1076_30f2d(
        this: *mut Self,
        __args: *const basic_string<i8>,
    ) -> pair<__tree_iterator_string_d3f1, bool> {
        __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_55f30(
            __tree_string_f36e___emplace_unique_string_ref_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_string_f36e___emplace_unique_string_ref_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __Cr___emplace_unique_string_string_ref_1076_7f4bc(
        this: *mut Self,
        __args: *mut basic_string<i8>,
    ) -> pair<__tree_iterator_string_d3f1, bool> {
        __try_key_extraction_string_Lambda_Lambda_string(
            __tree_string_f36e___emplace_unique_string_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_string_f36e___emplace_unique_string_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_const_string_ptr_2494(
        this: *mut Self,
        mut __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__tree_node_string_void_ptr>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_void_ptr, __tree_node_base_void_ptr>(
                    unique_ptr_23fa::release(
                        &mut rt::scoped(Self::__construct_node_string_ref_string_ref_2042(this, __first)).0,
                    ),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node: *mut __tree_node_string_void_ptr =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_string_void_ptr>(
                __tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_string_void_ptr,
                    __tree_node_base_void_ptr,
                >(Self::__root::<__tree_node_string_void_ptr>(this))),
            );
        while __first != __last {
            __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_41b6a(
                __tree_string_f36e___insert_range_unique_const_string_ptr_eb1e_Lambda {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn __Cr_find_string_string_ref_const_1267_a05b9(
        this: *const Self,
        __key: *const basic_string<i8>,
    ) -> __tree_const_iterator_string_3d7e {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            Self::__Cr___find_equal_string_string_ref_const_1437_16da1(this, __key);
        let match_: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<__tree_node_string_void_ptr>(this);
        }
        __tree_const_iterator_string_3d7e::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_string_void_ptr,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_string_string_ref_const_1437_16da1(
        this: *const Self,
        __v: *const basic_string<i8>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__Cr___find_equal_string_string_ref_1944_b6e2a(this as *mut Self, __v)
    }

    pub unsafe fn __Cr___find_equal_string_string_ref_1944_b6e2a(
        this: *mut Self,
        __v: *const basic_string<i8>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd: *mut __tree_node_string_void_ptr = Self::__root::<__tree_node_string_void_ptr>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node___tree_node_base_void_ptr_ptr = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr: *mut *mut __tree_node_base_void_ptr = Self::__root_ptr(this);
        loop {
            let comp_res: __eager_compare_result =
                __lazy_synth_three_way_comparator_less_const_string_const_string::__Cr_call_string_ref_string_ref_2c73d(
                    __v,
                    __tree_node_string_void_ptr::__get_value(nd),
                );
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_string_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_string_void_ptr,
                >((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_string_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_string_void_ptr,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_void_ptr, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_string_ref_string_ref_2042(
        this: *mut Self,
        __args: *const basic_string<i8>,
    ) -> unique_ptr_23fa {
        let na: *mut allocator<__tree_node_string_void_ptr> =
            Self::__node_alloc::<allocator<__tree_node_string_void_ptr>>(this);
        let mut h: unique_ptr_23fa = unique_ptr_23fa::new_T_T_176(
            allocator_traits::<allocator<__tree_node_string_void_ptr>>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator<__tree_node_string_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_536e(unique_ptr_23fa::op_deref(&raw const h), *na, __args);
        (*unique_ptr_23fa::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_string(this: *mut Self, __args: *mut basic_string<i8>) -> unique_ptr_23fa {
        let na: *mut allocator<__tree_node_string_void_ptr> =
            Self::__node_alloc::<allocator<__tree_node_string_void_ptr>>(this);
        let mut h: unique_ptr_23fa = unique_ptr_23fa::new_T_T_176(
            allocator_traits::<allocator<__tree_node_string_void_ptr>>::__Cr_allocate_T_usize_3aed9(na, 1),
            __tree_node_destructor::<allocator<__tree_node_string_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_dcb5(unique_ptr_23fa::op_deref(&raw const h), *na, __args);
        (*unique_ptr_23fa::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_SourceId_020c {
    #[inline]
    pub unsafe fn __emplace_unique_SourceId_ref(
        this: *mut Self,
        __args: *const SourceId,
    ) -> pair<__tree_iterator_SourceId_d191, bool> {
        __try_key_extraction_SourceId_Lambda_36fd(
            __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_SourceId(
        this: *mut Self,
        __args: *mut SourceId,
    ) -> pair<__tree_iterator_SourceId_d191, bool> {
        __try_key_extraction_SourceId_Lambda_Lambda_SourceId(
            __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn __find_equal_SourceId(
        this: *mut Self,
        __v: *const SourceId,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd: *mut __Cr___tree_node_51565<SourceId> = Self::__root::<__Cr___tree_node_51565<SourceId>>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node___tree_node_base_void_ptr_ptr = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr: *mut *mut __tree_node_base_void_ptr = Self::__root_ptr(this);
        let transparent: __Cr_less_8c751 =
            __Cr___as_transparent_T_47_66c33::<SourceId>(*Self::__Cr_value_comp_675a7(this));
        let comp: __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, SourceId> =
            __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, SourceId>::new(&raw const transparent);
        loop {
            let comp_res: __lazy_compare_result<__Cr_less_8c751, SourceId> =
                __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, SourceId>::call(
                    &raw const comp,
                    __v,
                    <__Cr___tree_node_51565<SourceId>>::__get_value(nd),
                );
            if __lazy_compare_result::<__Cr_less_8c751, SourceId>::__Cr___less_const_77c24(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<SourceId>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<SourceId>,
                >((*nd).base.__left_);
            } else if __lazy_compare_result::<__Cr_less_8c751, SourceId>::__Cr___greater_const_96baf(
                &raw const comp_res,
            ) {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<SourceId>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<SourceId>,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<SourceId>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __count_unique_SourceId(this: *const Self, __k: *const SourceId) -> usize {
        let mut rt_: *mut __Cr___tree_node_51565<SourceId> = Self::__root::<__Cr___tree_node_51565<SourceId>>(this);
        let comp: __lazy_synth_three_way_comparator_less_SourceId_SourceId_SourceId =
            __lazy_synth_three_way_comparator_less_SourceId_SourceId_SourceId::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res: __lazy_compare_result_less_SourceId_SourceId_SourceId =
                __lazy_synth_three_way_comparator_less_SourceId_SourceId_SourceId::call(
                    &raw const comp,
                    __k,
                    <__Cr___tree_node_51565<SourceId>>::__get_value(rt_),
                );
            if __lazy_compare_result_less_SourceId_SourceId_SourceId::__Cr___less_const_9da62(&raw const comp_res) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<SourceId>,
                >((*rt_).base.__left_);
            } else if __lazy_compare_result_less_SourceId_SourceId_SourceId::__Cr___greater_const_181bf(
                &raw const comp_res,
            ) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<SourceId>,
                >((*rt_).__right_);
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Item_ptr_ref(
        this: *const Self,
        __key: *const *const Item,
        __args2: *mut *const Item,
    ) -> pair<__tree_iterator_const_Item_ptr_7124, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_const_Item_ptr_9199::__find_equal_const_Item_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<*const Item, *const Item> = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<*const Item, *const Item>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_0b15 =
                __tree_const_Item_ptr_9199::__Cr___construct_node_T_2042_46327((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_const_Item_ptr_9199::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*const Item, *const Item>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_0b15::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_0b15::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_const_Item_ptr_7124, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_const_Item_ptr_7124::new_T(r),
            inserted,
        )
    }
}

impl __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_Type_ptr_ref_Type_ptr_ref_const_7a941(
        this: *const Self,
        __key: *const *const Type,
        __args2: *mut *const Type,
    ) -> pair<__tree_iterator_const_Type_ptr_52c6, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_const_Type_ptr_5ef6::__find_equal_const_Type_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<*const Type, *const Type> = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<*const Type, *const Type>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_676c =
                __tree_const_Type_ptr_5ef6::__Cr___construct_node_T_2042_46327((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_const_Type_ptr_5ef6::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*const Type, *const Type>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_676c::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_676c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_const_Type_ptr_52c6, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_const_Type_ptr_52c6::new_T(r),
            inserted,
        )
    }
}

impl __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_Type_ptr_ref_Type_ptr_ref_const_62864(
        this: *const Self,
        __key: *const *const Type,
        __args2: *const *const Type,
    ) -> pair<__tree_iterator_const_Type_ptr_52c6, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_const_Type_ptr_5ef6::__find_equal_const_Type_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<*const Type, *const Type> = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<*const Type, *const Type>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_676c =
                __tree_const_Type_ptr_5ef6::__Cr___construct_node_T_2042_46327((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_const_Type_ptr_5ef6::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*const Type, *const Type>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_676c::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_676c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_const_Type_ptr_52c6, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_const_Type_ptr_52c6::new_T(r),
            inserted,
        )
    }
}

impl __tree_e16a___emplace_unique_65a4_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Option<unsafe fn(*mut *const i8) -> bool>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const Option<unsafe fn(*mut *const i8) -> bool>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_b180, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_e16a::__find_equal_fn((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_cc69 =
                __tree_e16a::__construct_node_3ca3((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_e16a::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_cc69::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_cc69::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_b180, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_b180::new_T(r), inserted)
    }
}

impl __tree_34ed___emplace_unique_30a0_Lambda_1078 {
    #[inline]
    pub unsafe fn call_ExternMacro_ptr_ref(
        this: *const Self,
        __key: *const *const ExternMacro,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const *const ExternMacro>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__Cr___tree_iterator_0cf1_a0cf1, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_34ed::__find_equal_const_ExternMacro_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<
            __value_type_const_ExternMacro_ptr_string,
            pair_const_ExternMacro_ptr_string,
        > = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_const_ExternMacro_ptr_string, pair_const_ExternMacro_ptr_string>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_b209 =
                __tree_34ed::__construct_node_0997((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_34ed::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<
                        __value_type_const_ExternMacro_ptr_string,
                        pair_const_ExternMacro_ptr_string,
                    >,
                    __tree_node_base_void_ptr,
                >(unique_ptr_b209::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_b209::release(&raw mut h);
            inserted = true;
        }
        pair::<__Cr___tree_iterator_0cf1_a0cf1, bool>::__Cr_new_T_T_155_a811d(
            __Cr___tree_iterator_0cf1_a0cf1::new_T(r),
            inserted,
        )
    }
}

impl __tree_0a60___emplace_unique_0d4b_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_90a8f(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_ec79, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_0a60::__Cr___find_equal_string_ref_1944_fccd9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_2ec0 =
                __tree_0a60::__construct_node_71d6((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_0a60::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_2ec0::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_2ec0::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_ec79, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_ec79::new_T(r), inserted)
    }
}

impl __tree_77e3___emplace_unique_32b5_Lambda_1078 {
    #[inline]
    pub unsafe fn call_string_ref_pair_const_string_ab2a_ref_const(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut pair_const_string_ab2a,
    ) -> pair<__tree_iterator_29fc, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_77e3::__Cr___find_equal_string_ref_1944_fccd9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: __Cr_unique_ptr_5f73_65f73 = __tree_77e3::__construct_node_8a17((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_77e3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_5f73_65f73::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_5f73_65f73::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_29fc, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_29fc::new_T(r), inserted)
    }
}

impl __tree_2d39___emplace_unique_6010_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_6086f(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_af2b, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_2d39::__Cr___find_equal_string_ref_1944_fccd9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: __Cr_unique_ptr_473f_6473f =
                __tree_2d39::__construct_node_d943((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_2d39::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_473f_6473f::get(&raw const h)),
            );
            r = __Cr_unique_ptr_473f_6473f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_af2b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_af2b::new_T(r), inserted)
    }
}

impl __tree_2d39___emplace_unique_10a2_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_32a77(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_af2b, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_2d39::__Cr___find_equal_string_ref_1944_fccd9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: __Cr_unique_ptr_473f_6473f =
                __tree_2d39::__construct_node_8520((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_2d39::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_473f_6473f::get(&raw const h)),
            );
            r = __Cr_unique_ptr_473f_6473f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_af2b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_af2b::new_T(r), inserted)
    }
}

impl __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_pair_const_string_string_ref_const_c3831(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut pair_const_string_const_string,
    ) -> pair<__tree_iterator_af2b, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_2d39::__Cr___find_equal_string_ref_1944_fccd9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: __Cr_unique_ptr_473f_6473f =
                __tree_2d39::__Cr___construct_node_pair_const_string_string_pair_const_string_string_ref_2042_d38a7(
                    (*this).this_,
                    __args2,
                );
            let _h = rt::guard(&raw mut h);
            __tree_2d39::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_473f_6473f::get(&raw const h)),
            );
            r = __Cr_unique_ptr_473f_6473f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_af2b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_af2b::new_T(r), inserted)
    }
}

impl __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078_19849 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_string_ref_const_44646(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut basic_string<i8>,
        __args2_3: *const basic_string<i8>,
    ) -> pair<__tree_iterator_af2b, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_2d39::__Cr___find_equal_string_ref_1944_fccd9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: __Cr_unique_ptr_473f_6473f =
                __tree_2d39::__Cr___construct_node_string_ref_string_ref_string_ref_string_ref_2042_3a78a(
                    (*this).this_,
                    __args2,
                    __args2_3,
                );
            let _h = rt::guard(&raw mut h);
            __tree_2d39::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_473f_6473f::get(&raw const h)),
            );
            r = __Cr_unique_ptr_473f_6473f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_af2b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_af2b::new_T(r), inserted)
    }
}

impl __tree_336d___emplace_unique_9ad6_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_1b50f(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_34c1, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_336d::__Cr___find_equal_string_ref_1944_fccd9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_string_3e33, pair_const_string_7ce9> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_3e33, pair_const_string_7ce9>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_bf15 =
                __tree_336d::__construct_node_cc3c((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_336d::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_3e33, pair_const_string_7ce9>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_bf15::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_bf15::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_34c1, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_34c1::new_T(r), inserted)
    }
}

impl __tree_6eee___emplace_unique_332f_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_49a7b(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_846b, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_6eee::__Cr___find_equal_string_ref_1944_fccd9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_f3c8 =
                __tree_6eee::__construct_node_68b6((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_6eee::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_f3c8::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_f3c8::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_846b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_846b::new_T(r), inserted)
    }
}

impl __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1078 {
    #[inline]
    pub unsafe fn call_string_ref_pair_const_string_LocalValue_ref_con(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut pair_const_string_LocalValue,
    ) -> pair<__tree_iterator_9fe8, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_4121::__Cr___find_equal_string_ref_1944_fccd9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_string_LocalValue, pair_const_string_LocalValue> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_LocalValue, pair_const_string_LocalValue>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: __Cr_unique_ptr_a1da_1a1da =
                __tree_4121::__construct_node_pair_const_string_LocalValue((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_4121::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_LocalValue, pair_const_string_LocalValue>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_a1da_1a1da::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_a1da_1a1da::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_9fe8, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_9fe8::new_T(r), inserted)
    }
}

impl __tree_1524___emplace_unique_859f_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_90f78(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_a6cf, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_1524::__Cr___find_equal_string_ref_1944_fccd9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: __Cr_unique_ptr_8dbc_18dbc =
                __tree_1524::__construct_node_bb4c((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_1524::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_8dbc_18dbc::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_8dbc_18dbc::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_a6cf, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_a6cf::new_T(r), inserted)
    }
}

impl __tree_1b91___emplace_unique_89c7_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_fc370(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_b06b, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_1b91::__Cr___find_equal_string_ref_1944_fccd9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_string_VisitResult, pair_const_string_VisitResult> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_VisitResult, pair_const_string_VisitResult>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_88b4 =
                __tree_1b91::__construct_node_5913((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_1b91::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_VisitResult, pair_const_string_VisitResult>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_88b4::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_88b4::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_b06b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_b06b::new_T(r), inserted)
    }
}

impl __tree_5310___emplace_unique_1ba2_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_2b5b1(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_1821, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_5310::__Cr___find_equal_string_ref_1944_fccd9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: __Cr_unique_ptr_cd7f_7cd7f =
                __tree_5310::__construct_node_c491((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_5310::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_cd7f_7cd7f::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_cd7f_7cd7f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_1821, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_1821::new_T(r), inserted)
    }
}

impl __tree_5310___emplace_unique_e345_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_97d88(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_1821, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_5310::__Cr___find_equal_string_ref_1944_fccd9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: __Cr_unique_ptr_cd7f_7cd7f =
                __tree_5310::__construct_node_eb84((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_5310::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_cd7f_7cd7f::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_cd7f_7cd7f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_1821, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_1821::new_T(r), inserted)
    }
}

impl __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1078 {
    #[inline]
    pub unsafe fn call_string_ref_pair_string_JsonValue_ref_const(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut pair_const_string_JsonValue,
    ) -> pair<__tree_iterator_1821, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_5310::__Cr___find_equal_string_ref_1944_fccd9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: __Cr_unique_ptr_cd7f_7cd7f =
                __tree_5310::__construct_node_pair_string_JsonValue((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_5310::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_cd7f_7cd7f::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_cd7f_7cd7f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_1821, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_1821::new_T(r), inserted)
    }
}

impl __tree_4ebd___emplace_unique_4883_Lambda_1078 {
    #[inline]
    pub unsafe fn call_InstanceTypeTree_ptr_ref(
        this: *const Self,
        __key: *const *mut InstanceTypeTree,
        __args2: *mut pair<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree>,
    ) -> pair<__tree_iterator_3813, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_4ebd::__find_equal_InstanceTypeTree_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __tree_node_087f =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_087f>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_959c = __tree_4ebd::__Cr___construct_node_T_2042_95f89((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_4ebd::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_087f, __tree_node_base_void_ptr>(
                    unique_ptr_959c::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_959c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_3813, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_3813::new_T(r), inserted)
    }
}

impl __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1078 {
    #[inline]
    pub unsafe fn call_DefinitionLocation_ref(
        this: *const Self,
        __key: *const DefinitionLocation,
        __args2: *mut pair_const_DefinitionLocation_string,
    ) -> pair<__Cr___tree_iterator_0cf1_e0cf1, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_07ad::__find_equal_DefinitionLocation((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<
            __value_type_DefinitionLocation_string,
            pair_const_DefinitionLocation_string,
        > = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_DefinitionLocation_string, pair_const_DefinitionLocation_string>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_d980 =
                __tree_07ad::__construct_node_pair_DefinitionLocation_string((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_07ad::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<
                        __value_type_DefinitionLocation_string,
                        pair_const_DefinitionLocation_string,
                    >,
                    __tree_node_base_void_ptr,
                >(unique_ptr_d980::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_d980::release(&raw mut h);
            inserted = true;
        }
        pair::<__Cr___tree_iterator_0cf1_e0cf1, bool>::__Cr_new_T_T_155_a811d(
            __Cr___tree_iterator_0cf1_e0cf1::new_T(r),
            inserted,
        )
    }
}

impl __tree_d7a3___emplace_unique_d99a_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_SourceId_ref_piecewise_construct_t_ref_tuple_So_cd8b8(
        this: *const Self,
        __key: *const SourceId,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const SourceId>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_2608, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_d7a3::__find_equal_SourceId_ref((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __tree_node_ebfa =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_ebfa>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_2e4f =
                __tree_d7a3::__construct_node_ae89((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_d7a3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_ebfa, __tree_node_base_void_ptr>(
                    unique_ptr_2e4f::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_2e4f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_2608, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_2608::new_T(r), inserted)
    }
}

impl __tree_31fe___emplace_unique_38a9_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_SourceId_ref_piecewise_construct_t_ref_tuple_So_5fb28(
        this: *const Self,
        __key: *const SourceId,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const SourceId>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_00c8, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_31fe::__find_equal_SourceId_ref((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __tree_node_327a =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_327a>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_e913 =
                __tree_31fe::__construct_node_d733((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_31fe::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_327a, __tree_node_base_void_ptr>(
                    unique_ptr_e913::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_e913::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_00c8, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_00c8::new_T(r), inserted)
    }
}

impl __tree_1cc0___emplace_unique_dc4f_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_SourceId_ref_piecewise_construct_t_ref_tuple_So_ec58d(
        this: *const Self,
        __key: *const SourceId,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const SourceId>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_da91, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_1cc0::__find_equal_SourceId_ref((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1> =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>,
            >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_5aab =
                __tree_1cc0::__construct_node_23f4((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_1cc0::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_5aab::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_5aab::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_da91, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_da91::new_T(r), inserted)
    }
}

impl __tree_a362___emplace_unique_cdd6_Lambda_1078 {
    #[inline]
    pub unsafe fn call_pair_TorqueMacro_ptr_SourceId_ref(
        this: *const Self,
        __key: *const pair<*mut TorqueMacro, SourceId>,
        __args2: *const pair<*mut TorqueMacro, SourceId>,
    ) -> pair<__tree_iterator_1bd3, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_a362::__find_equal_pair_TorqueMacro_ptr_SourceId((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __tree_node_c5c5 =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_c5c5>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: __Cr_unique_ptr_3252_73252 =
                __tree_a362::__Cr___construct_node_T_2042_46327((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_a362::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_c5c5, __tree_node_base_void_ptr>(
                    __Cr_unique_ptr_3252_73252::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = __Cr_unique_ptr_3252_73252::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_1bd3, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_1bd3::new_T(r), inserted)
    }
}

impl __tree_string_f36e___emplace_unique_string_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_7ed2a(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const basic_string<i8>,
    ) -> pair<__tree_iterator_string_d3f1, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_string_f36e::__Cr___find_equal_string_string_ref_1944_b6e2a((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __tree_node_string_void_ptr = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_string_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_23fa =
                __tree_string_f36e::__construct_node_string_ref_string_ref_2042((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_string_f36e::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_void_ptr, __tree_node_base_void_ptr>(
                    unique_ptr_23fa::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_23fa::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_string_d3f1, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_string_d3f1::new_T(r),
            inserted,
        )
    }
}

impl __tree_string_f36e___emplace_unique_string_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_cf7a2(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut basic_string<i8>,
    ) -> pair<__tree_iterator_string_d3f1, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_string_f36e::__Cr___find_equal_string_string_ref_1944_b6e2a((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __tree_node_string_void_ptr = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_string_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_23fa = __tree_string_f36e::__construct_node_string((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_string_f36e::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_void_ptr, __tree_node_base_void_ptr>(
                    unique_ptr_23fa::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_23fa::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_string_d3f1, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_string_d3f1::new_T(r),
            inserted,
        )
    }
}

impl __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1078 {
    #[inline]
    pub unsafe fn call_CppInclude_ref(
        this: *const Self,
        __key: *const CppInclude,
        __args2: *mut CppInclude,
    ) -> pair<__tree_iterator_CppInclude_d1b0, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_CppInclude_ab2b::__find_equal_CppInclude((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_c55ed<CppInclude, CppInclude> = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<CppInclude, CppInclude>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_eec5 = __tree_CppInclude_ab2b::__construct_node_CppInclude((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_CppInclude_ab2b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<CppInclude, CppInclude>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_eec5::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_eec5::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_CppInclude_d1b0, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_CppInclude_d1b0::new_T(r),
            inserted,
        )
    }
}

impl __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_SourceId_ref_SourceId_ref_const_56fcf(
        this: *const Self,
        __key: *const SourceId,
        __args2: *const SourceId,
    ) -> pair<__tree_iterator_SourceId_d191, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_SourceId_020c::__find_equal_SourceId((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_51565<SourceId> = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<SourceId>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_addd = __tree_SourceId_020c::__construct_node_SourceId_ref((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_SourceId_020c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<SourceId>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_addd::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_addd::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_SourceId_d191, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_SourceId_d191::new_T(r),
            inserted,
        )
    }
}

impl __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_SourceId_ref_SourceId_ref_const_a577a(
        this: *const Self,
        __key: *const SourceId,
        __args2: *mut SourceId,
    ) -> pair<__tree_iterator_SourceId_d191, bool> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_SourceId_020c::__find_equal_SourceId((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let mut r: *mut __Cr___tree_node_51565<SourceId> = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<SourceId>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h: unique_ptr_addd = __tree_SourceId_020c::__construct_node_SourceId_ref((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_SourceId_020c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<SourceId>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_addd::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_addd::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_SourceId_d191, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_SourceId_d191::new_T(r),
            inserted,
        )
    }
}

impl __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1186 {
    #[inline]
    pub unsafe fn call_Type_ptr_ref(this: *const Self, __key: *const *const Type, __val: *const *const Type) {
        if (*__tree_const_Type_ptr_5ef6::__Cr_value_comp_675a7((*this).this_))
            .call(*__Cr___tree_node_c55ed::<*const Type, *const Type>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            let mut nd: unique_ptr_676c =
                __tree_const_Type_ptr_5ef6::__Cr___construct_node_T_2042_46327((*this).this_, *__val);
            let _nd = rt::guard(&raw mut nd);
            __tree_const_Type_ptr_5ef6::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*const Type, *const Type>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*const Type, *const Type>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_676c::__Cr_get_const_01239(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_676c::release(&raw mut nd);
        } else {
            let mut parts: pair<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            > = __tree_const_Type_ptr_5ef6::__find_equal_const_Type_ptr((*this).this_, __key);
            let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2: unique_ptr_676c =
                    __tree_const_Type_ptr_5ef6::__Cr___construct_node_T_2042_46327((*this).this_, *__val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_const_Type_ptr_5ef6::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __Cr___tree_node_c55ed<*const Type, *const Type>,
                        __tree_node_base_void_ptr,
                    >(unique_ptr_676c::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_string_f36e___insert_range_unique_const_string_ptr_eb1e_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_ccd2f(
        this: *const Self,
        __key: *const basic_string<i8>,
        __val: *const basic_string<i8>,
    ) {
        if (*__tree_string_f36e::__Cr_value_comp_675a7((*this).this_)).__Cr_call_string_ref_string_ref_const_50c87(
            __tree_node_string_void_ptr::__get_value(*(*this).__max_node),
            __key,
        ) {
            // __key > __max_node
            let mut nd: unique_ptr_23fa =
                __tree_string_f36e::__construct_node_string_ref_string_ref_2042((*this).this_, __val);
            let _nd = rt::guard(&raw mut nd);
            __tree_string_f36e::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_string_void_ptr,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_void_ptr, __tree_node_base_void_ptr>(
                    unique_ptr_23fa::__Cr_get_const_01239(&raw const nd),
                ),
            );
            *(*this).__max_node = unique_ptr_23fa::release(&raw mut nd);
        } else {
            let mut parts: pair<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            > = __tree_string_f36e::__Cr___find_equal_string_string_ref_1944_b6e2a((*this).this_, __key);
            let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2: unique_ptr_23fa =
                    __tree_string_f36e::__construct_node_string_ref_string_ref_2042((*this).this_, __val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_string_f36e::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_string_void_ptr,
                        __tree_node_base_void_ptr,
                    >(unique_ptr_23fa::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_e16a___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node___value_type_fn_Symbol_void_ptr_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node___value_type_fn_Symbol_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_574c>::destroy_pair_const_fn_Symbol_0(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_fn_Symbol, pair_const_fn_Symbol>::__get_value(__ptr),
        );
        allocator_traits::<allocator_574c>::__Cr_deallocate_T_T_usize_80f13((*this).__alloc_, __ptr, 1);
        Self::call___tree_node___value_type_fn_Symbol_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
            >(right),
        );
    }
}

impl __tree_0a60___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_e12c_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_e12c_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_200e>::destroy_0bad(*(*this).__alloc_, __Cr___tree_node_c55ed::<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a>::__get_value(__ptr));
        allocator_traits::<allocator_200e>::__Cr_deallocate_T_T_usize_80f13((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_e12c_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a>,
            >(right),
        );
    }
}

impl __tree_77e3___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_ef39_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_ef39_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_9929>::destroy_94e0(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_5731, pair_const_string_ab2a>::__get_value(__ptr),
        );
        allocator_traits::<allocator_9929>::__Cr_deallocate_T_T_usize_80f13((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_ef39_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>,
            >(right),
        );
    }
}

impl __tree_336d___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_0a9b_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_3e33, pair_const_string_7ce9>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_0a9b_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_3e33, pair_const_string_7ce9>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_8968>::__Cr_destroy_T_T_372_2f3f3::<*const ExternMacro>(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_3e33, pair_const_string_7ce9>::__get_value(__ptr),
        );
        allocator_traits::<allocator_8968>::__Cr_deallocate_T_T_usize_80f13((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_0a9b_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_3e33, pair_const_string_7ce9>,
            >(right),
        );
    }
}

impl __tree_4121___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_c194_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_LocalValue, pair_const_string_LocalValue>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_c194_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_LocalValue, pair_const_string_LocalValue>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_f9d7>::destroy_pair_const_string_LocalValue_0(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_LocalValue, pair_const_string_LocalValue>::__get_value(__ptr),
        );
        allocator_traits::<allocator_f9d7>::__Cr_deallocate_T_T_usize_80f13((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_c194_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_LocalValue, pair_const_string_LocalValue>,
            >(right),
        );
    }
}

impl __tree_1524___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_a8af_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_a8af_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_e28e>::destroy_pair_const_string_Symbol_0(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_Symbol, pair_const_string_Symbol>::__get_value(__ptr),
        );
        allocator_traits::<allocator_e28e>::__Cr_deallocate_T_T_usize_80f13((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_a8af_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol>,
            >(right),
        );
    }
}

impl __tree_1b91___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_d861_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_VisitResult, pair_const_string_VisitResult>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_d861_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_VisitResult, pair_const_string_VisitResult>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_b8d9>::destroy_pair_const_string_VisitResult_0(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_VisitResult, pair_const_string_VisitResult>::__get_value(
                __ptr,
            ),
        );
        allocator_traits::<allocator_b8d9>::__Cr_deallocate_T_T_usize_80f13((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_d861_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_VisitResult, pair_const_string_VisitResult>,
            >(right),
        );
    }
}

impl __tree_5310___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_c7d7_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_c7d7_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_4e6e>::__Cr_destroy_T_T_372_29a8d(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_JsonValue, pair_const_string_JsonValue>::__get_value(__ptr),
        );
        allocator_traits::<allocator_4e6e>::__Cr_deallocate_T_T_usize_80f13((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_c7d7_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
            >(right),
        );
    }
}

impl __tree_d7a3___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_ebfa_ptr(this: *mut Self, __ptr: *mut __tree_node_ebfa) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_ebfa_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_ebfa>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_ebfa>>::__Cr_destroy_T_T_372_8309b::<SourceId, SourceId>(
            *(*this).__alloc_,
            __tree_node_ebfa::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_ebfa>>::__Cr_deallocate_T_T_usize_80f13((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_ebfa_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_ebfa>(right),
        );
    }
}

impl __tree_31fe___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_327a_ptr(this: *mut Self, __ptr: *mut __tree_node_327a) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_327a_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_327a>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_327a>>::destroy_0166(
            *(*this).__alloc_,
            __tree_node_327a::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_327a>>::__Cr_deallocate_T_T_usize_80f13((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_327a_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_327a>(right),
        );
    }
}

impl __tree_1cc0___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_4225_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_4225_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_3a15>::destroy_fe94(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_SourceId_e699, pair_const_SourceId_4ea1>::__get_value(__ptr),
        );
        allocator_traits::<allocator_3a15>::__Cr_deallocate_T_T_usize_80f13((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_4225_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>,
            >(right),
        );
    }
}

impl __tree_CppInclude_ab2b___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_CppInclude_void_ptr_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<CppInclude, CppInclude>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_CppInclude_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<CppInclude, CppInclude>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator___tree_node_CppInclude_void_ptr>::destroy_CppInclude_0(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<CppInclude, CppInclude>::__get_value(__ptr),
        );
        allocator_traits::<allocator___tree_node_CppInclude_void_ptr>::__Cr_deallocate_T_T_usize_80f13(
            (*this).__alloc_,
            __ptr,
            1,
        );
        Self::call___tree_node_CppInclude_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<CppInclude, CppInclude>,
            >(right),
        );
    }
}

impl __tree_const_Type_ptr_5ef6___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call_Type_ptr_ref(this: *const Self, __val: *const Type) -> unique_ptr_676c {
        __tree_const_Type_ptr_5ef6::__Cr___construct_node_T_2042_46327((*this).this_, __val)
    }
}

impl __tree_2d39___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_pair_const_string_string_ref_const_64e73(
        this: *const Self,
        __val: *const pair_const_string_const_string,
    ) -> __Cr_unique_ptr_473f_6473f {
        __tree_2d39::__Cr___construct_node_pair_const_string_string_ref_pair_const_string_string_ref_2042_d3740(
            (*this).this_,
            __val,
        )
    }
}

impl __tree_ef20 {
    /// Find upper_bound place to insert
    /// Set __parent to parent of null leaf
    /// Return reference to null leaf
    pub unsafe fn __find_leaf_high_pair_const_i32_0c2c_ref(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __v: *const pair<i32, unique_ptr_InstanceTypeTree>,
    ) -> *mut *mut __tree_node_base_void_ptr {
        let mut nd: *mut __tree_node_f607 = Self::__root::<__tree_node_f607>(this);
        if !nd.is_null() {
            loop {
                if (*Self::__Cr_value_comp_675a7(this))
                    .call_pair_const_i32_0c2c_ref(*__v, *__tree_node_f607::__get_value(nd))
                {
                    if !(*nd).base.base.__left_.is_null() {
                        nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_f607>(
                            (*nd).base.base.__left_,
                        );
                    } else {
                        *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_f607,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd);
                        return &raw mut (**__parent).__left_;
                    }
                } else if !(*nd).base.__right_.is_null() {
                    nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_f607>(
                        (*nd).base.__right_,
                    );
                } else {
                    *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_f607,
                        __tree_end_node___tree_node_base_void_ptr_ptr,
                    >(nd);
                    return &raw mut (*nd).base.__right_;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left_
    }

    pub unsafe fn __emplace_multi_6fe4(
        this: *mut Self,
        __args: *mut pair<i32, unique_ptr_InstanceTypeTree>,
    ) -> __tree_iterator_3432 {
        let mut h: unique_ptr_3e87 = Self::__Cr___construct_node_T_2042_95f89(this, __args);
        let _h = rt::guard(&raw mut h);
        let mut parent = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        let child: *mut *mut __tree_node_base_void_ptr = Self::__find_leaf_high_pair_const_i32_0c2c_ref(
            this,
            &raw mut parent,
            __tree_node_f607::__get_value(unique_ptr_3e87::__Cr_op_arrow_const_1ffd7(&raw const h)),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_f607, __tree_node_base_void_ptr>(
                unique_ptr_3e87::__Cr_get_const_01239(&raw const h),
            ),
        );
        __tree_iterator_3432::new_T(__Cr___static_fancy_pointer_cast_T_245_ec713::<__tree_node_f607>(
            unique_ptr_3e87::release(&raw mut h),
        ))
    }
}

impl __tree_b174 {
    pub unsafe fn __Cr___count_unique_string_string_ref_const_2244_a6a47(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> usize {
        let mut rt_: *mut __Cr___tree_node_c55ed<
            __value_type_string_const_ClassType_ptr,
            pair_const_string_const_ClassType_ptr,
        > = Self::__root::<
            __Cr___tree_node_c55ed<__value_type_string_const_ClassType_ptr, pair_const_string_const_ClassType_ptr>,
        >(this);
        let comp: __lazy_synth_three_way_comparator_37fe =
            __lazy_synth_three_way_comparator_37fe::__Cr_new_T_3d827(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res: __eager_compare_result =
                __lazy_synth_three_way_comparator_37fe::__Cr_call_string_ref_T_const_1b853(
                    &raw const comp,
                    __k,
                    __Cr___tree_node_c55ed::<
                        __value_type_string_const_ClassType_ptr,
                        pair_const_string_const_ClassType_ptr,
                    >::__get_value(rt_),
                );
            if comp_res.__Cr___less_const_b941e() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<
                        __value_type_string_const_ClassType_ptr,
                        pair_const_string_const_ClassType_ptr,
                    >,
                >((*rt_).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<
                        __value_type_string_const_ClassType_ptr,
                        pair_const_string_const_ClassType_ptr,
                    >,
                >((*rt_).base.__right_);
            } else {
                return 1;
            }
        }
        0
    }
}
