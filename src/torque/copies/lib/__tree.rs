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

use crate::lib::__functional::operations::less_string;
use crate::lib::__memory::allocator::{allocator_28b7, allocator_3c13, allocator___tree_node_string_void_ptr};
use crate::lib::__memory::allocator_traits::{allocator_traits_5304, allocator_traits_a5a6, allocator_traits_eb5f};
use crate::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_113c, __static_fancy_pointer_cast_8c8e, __static_fancy_pointer_cast_c36d,
    pointer_traits_ee1e, pointer_traits_pair_const_string_string_ptr, pointer_traits_pair_const_string_usize_ptr,
};
use crate::lib::__memory::unique_ptr::{unique_ptr_23fa, unique_ptr_473f, unique_ptr_adb2, unique_ptr_f3c8};
use crate::lib::__tree::{
    __tree_2d39, __tree_2d39___tree_deleter, __tree_6eee, __tree_const_iterator_4a92,
    __tree_const_iterator_string_3d7e, __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_846b,
    __tree_iterator_98de, __tree_iterator_string_d3f1, __tree_node_2ade, __tree_node_7f6d, __tree_node_base_void_ptr,
    __tree_node_destructor_de30, __tree_node_destructor_ed72, __tree_node_destructor_f96f, __tree_node_string_void_ptr,
    __tree_string_f36e,
};
use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::__utility::lazy_synth_three_way_comparator::__lazy_synth_three_way_comparator_less_string_string;
use crate::lib::__utility::pair::{
    pair_44d5, pair_4f21, pair_552f, pair_const_string_string, pair_const_string_usize, pair_e210,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::map::{
    __lazy_synth_three_way_comparator_8279, __lazy_synth_three_way_comparator_91ce, __map_value_compare_string_5332,
    __map_value_compare_string_a718,
};
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, tuple};
use crate::src::torque::ast::BitFieldStructDeclaration;
use crate::src::torque::copies::lib::__functional::operations::{
    less_CppInclude, less_SourceId, less_const_Item_ptr, less_pair_TorqueMacro_ptr_SourceId,
};
use crate::src::torque::copies::lib::__memory::allocator::{
    allocator_143e, allocator_200e, allocator_293a, allocator_299f, allocator_3112, allocator_3a15, allocator_4721,
    allocator_4b7e, allocator_4da8, allocator_4e6e, allocator_574c, allocator_59ae, allocator_5e07, allocator_6006,
    allocator_8968, allocator_9528, allocator_9929, allocator___tree_node_CppInclude_void_ptr,
    allocator___tree_node_SourceId_void_ptr, allocator_b8d9, allocator_c36b, allocator_cbad, allocator_cbf4,
    allocator_d43d, allocator_e28e, allocator_e41d, allocator_eb67, allocator_f9d7, allocator_fda3,
};
use crate::src::torque::copies::lib::__memory::allocator_traits::{
    allocator_traits_04c6, allocator_traits_09ec, allocator_traits_0a89, allocator_traits_14c6, allocator_traits_1b31,
    allocator_traits_1ed7, allocator_traits_22f4, allocator_traits_2c9e, allocator_traits_3413, allocator_traits_359d,
    allocator_traits_3df7, allocator_traits_428d, allocator_traits_4906, allocator_traits_53d4, allocator_traits_6a5a,
    allocator_traits_6daf, allocator_traits_7c07, allocator_traits_9095, allocator_traits_940a, allocator_traits_ae01,
    allocator_traits_b079, allocator_traits_be25, allocator_traits_c1c6, allocator_traits_c9ca, allocator_traits_e3e8,
    allocator_traits_e922, allocator_traits_ec0f, allocator_traits_f049, allocator_traits_fe48,
};
use crate::src::torque::copies::lib::__memory::construct_at::{
    __construct_at_0001, __construct_at_121e, __construct_at_1fd5, __construct_at_23f0, __construct_at_2452,
    __construct_at_2f8b, __construct_at_328c, __construct_at_33e3, __construct_at_3729, __construct_at_38cf,
    __construct_at_43b0, __construct_at_4d93, __construct_at_536e, __construct_at_5715, __construct_at_5c0c,
    __construct_at_621c, __construct_at_6829, __construct_at_79e3, __construct_at_7dfd, __construct_at_8aaf,
    __construct_at_9096, __construct_at_9101, __construct_at_93be, __construct_at_9482, __construct_at_95d3,
    __construct_at_9b74, __construct_at_9d58, __construct_at_a37e, __construct_at_acb3, __construct_at_af26,
    __construct_at_be97, __construct_at_c2a4, __construct_at_c798, __construct_at_c9df, __construct_at_cbb0,
    __construct_at_ce24, __construct_at_da98, __construct_at_dcb5, __construct_at_e0cf, __construct_at_f716,
    __construct_at_f72b, __construct_at_fc38,
};
use crate::src::torque::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_0016, __static_fancy_pointer_cast_00fe, __static_fancy_pointer_cast_02eb,
    __static_fancy_pointer_cast_0302, __static_fancy_pointer_cast_03ee, __static_fancy_pointer_cast_043c,
    __static_fancy_pointer_cast_044d, __static_fancy_pointer_cast_054e, __static_fancy_pointer_cast_083a,
    __static_fancy_pointer_cast_092b, __static_fancy_pointer_cast_0cd5, __static_fancy_pointer_cast_0d9a,
    __static_fancy_pointer_cast_0fee, __static_fancy_pointer_cast_1188, __static_fancy_pointer_cast_12cb,
    __static_fancy_pointer_cast_131b, __static_fancy_pointer_cast_15ff, __static_fancy_pointer_cast_16bb,
    __static_fancy_pointer_cast_189c, __static_fancy_pointer_cast_1a27, __static_fancy_pointer_cast_1a7b,
    __static_fancy_pointer_cast_1b7a, __static_fancy_pointer_cast_1d37, __static_fancy_pointer_cast_2388,
    __static_fancy_pointer_cast_24de, __static_fancy_pointer_cast_26aa, __static_fancy_pointer_cast_29f0,
    __static_fancy_pointer_cast_29fc, __static_fancy_pointer_cast_2a02, __static_fancy_pointer_cast_2a8d,
    __static_fancy_pointer_cast_2d83, __static_fancy_pointer_cast_306b, __static_fancy_pointer_cast_32c8,
    __static_fancy_pointer_cast_3759, __static_fancy_pointer_cast_37fb, __static_fancy_pointer_cast_389d,
    __static_fancy_pointer_cast_3a8d, __static_fancy_pointer_cast_3b7c, __static_fancy_pointer_cast_3d40,
    __static_fancy_pointer_cast_3d9b, __static_fancy_pointer_cast_43e1, __static_fancy_pointer_cast_4689,
    __static_fancy_pointer_cast_4814, __static_fancy_pointer_cast_49cd, __static_fancy_pointer_cast_4a0a,
    __static_fancy_pointer_cast_4e9d, __static_fancy_pointer_cast_4f06, __static_fancy_pointer_cast_542a,
    __static_fancy_pointer_cast_579d, __static_fancy_pointer_cast_5879, __static_fancy_pointer_cast_5b47,
    __static_fancy_pointer_cast_62c6, __static_fancy_pointer_cast_63c2, __static_fancy_pointer_cast_64cc,
    __static_fancy_pointer_cast_674e, __static_fancy_pointer_cast_6c3a, __static_fancy_pointer_cast_6e01,
    __static_fancy_pointer_cast_6e49, __static_fancy_pointer_cast_6fc3, __static_fancy_pointer_cast_6ff5,
    __static_fancy_pointer_cast_71b5, __static_fancy_pointer_cast_736c, __static_fancy_pointer_cast_73ec,
    __static_fancy_pointer_cast_7480, __static_fancy_pointer_cast_7678, __static_fancy_pointer_cast_76ad,
    __static_fancy_pointer_cast_77e5, __static_fancy_pointer_cast_78f3, __static_fancy_pointer_cast_7a47,
    __static_fancy_pointer_cast_7a7e, __static_fancy_pointer_cast_7c58, __static_fancy_pointer_cast_7d93,
    __static_fancy_pointer_cast_7ec7, __static_fancy_pointer_cast_82ab, __static_fancy_pointer_cast_86e2,
    __static_fancy_pointer_cast_90d0, __static_fancy_pointer_cast_937e, __static_fancy_pointer_cast_9390,
    __static_fancy_pointer_cast_9413, __static_fancy_pointer_cast_94c8, __static_fancy_pointer_cast_959e,
    __static_fancy_pointer_cast_96d9, __static_fancy_pointer_cast_982d, __static_fancy_pointer_cast_9a79,
    __static_fancy_pointer_cast_9ac7, __static_fancy_pointer_cast_9be3, __static_fancy_pointer_cast_a31c,
    __static_fancy_pointer_cast_a832, __static_fancy_pointer_cast_ab37, __static_fancy_pointer_cast_b6c7,
    __static_fancy_pointer_cast_b73c, __static_fancy_pointer_cast_b780, __static_fancy_pointer_cast_b7c4,
    __static_fancy_pointer_cast_b7f2, __static_fancy_pointer_cast_b992, __static_fancy_pointer_cast_bb19,
    __static_fancy_pointer_cast_c1bf, __static_fancy_pointer_cast_c3b2, __static_fancy_pointer_cast_c660,
    __static_fancy_pointer_cast_cc96, __static_fancy_pointer_cast_cd0a, __static_fancy_pointer_cast_cf10,
    __static_fancy_pointer_cast_d4db, __static_fancy_pointer_cast_d854, __static_fancy_pointer_cast_d933,
    __static_fancy_pointer_cast_de0b, __static_fancy_pointer_cast_e204, __static_fancy_pointer_cast_e7f5,
    __static_fancy_pointer_cast_eabc, __static_fancy_pointer_cast_ec1b, __static_fancy_pointer_cast_eddd,
    __static_fancy_pointer_cast_ee32, __static_fancy_pointer_cast_eec9, __static_fancy_pointer_cast_efba,
    __static_fancy_pointer_cast_efdf, __static_fancy_pointer_cast_f0fb, __static_fancy_pointer_cast_f272,
    __static_fancy_pointer_cast_f4de, __static_fancy_pointer_cast_f740, __static_fancy_pointer_cast_fa86,
    __static_fancy_pointer_cast_fb3d, __static_fancy_pointer_cast_fc81, __static_fancy_pointer_cast_fd7a,
    __static_fancy_pointer_cast_fd87, __static_fancy_pointer_cast_fdf5, pointer_traits_3084, pointer_traits_4cbd,
    pointer_traits_60ef, pointer_traits_87c5, pointer_traits_b08f, pointer_traits_c089, pointer_traits_dfa7,
    pointer_traits_e27a, pointer_traits_e354, pointer_traits_e786, pointer_traits_fa34,
    pointer_traits_pair_const_fn_Symbol_ptr, pointer_traits_pair_const_string_JsonValue_ptr,
    pointer_traits_pair_const_string_Symbol_ptr,
};
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    unique_ptr_0b15, unique_ptr_2e4f, unique_ptr_2ec0, unique_ptr_3252, unique_ptr_3e87, unique_ptr_43c3,
    unique_ptr_5400, unique_ptr_5aab, unique_ptr_5f73, unique_ptr_676c, unique_ptr_6a27, unique_ptr_6d76,
    unique_ptr_85cb, unique_ptr_88b4, unique_ptr_8dbc, unique_ptr_94b1, unique_ptr_959c, unique_ptr_985e,
    unique_ptr_a1da, unique_ptr_addd, unique_ptr_b209, unique_ptr_b64e, unique_ptr_bf15, unique_ptr_cc69,
    unique_ptr_cd7f, unique_ptr_d980, unique_ptr_e913, unique_ptr_eec5, unique_ptr_f4d1,
};
use crate::src::torque::copies::lib::__type_traits::make_transparent::{
    __as_transparent_8688, __as_transparent_9c97, __as_transparent_CppInclude_less_CppInclude_0,
    __as_transparent_SourceId_255f, __as_transparent_SourceId_4be6, __as_transparent_SourceId_791f,
    __as_transparent_SourceId_850f, __as_transparent_SourceId_e545, __as_transparent_SourceId_less_SourceId_0,
    __as_transparent_c9bf, __as_transparent_const_Item_ptr_bde2, __as_transparent_const_Type_ptr_TypeLess_0,
    __as_transparent_ed58, __as_transparent_fn_d6e7, __as_transparent_string_09fd, __as_transparent_string_2b69,
    __as_transparent_string_33f3, __as_transparent_string_55d2, __as_transparent_string_69fb,
    __as_transparent_string_7320, __as_transparent_string_8f00, __as_transparent_string_96a3,
    __as_transparent_string_a409, __as_transparent_string_aaab, __as_transparent_string_c394,
    __as_transparent_string_ca28, __as_transparent_string_cf54, __as_transparent_string_cf93,
    __as_transparent_string_d9b5, __as_transparent_string_less_string_0,
};
use crate::src::torque::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __lazy_compare_result_TypeLess_214e, __lazy_compare_result_ebe4, __lazy_compare_result_less_48ef,
    __lazy_compare_result_less_5838, __lazy_compare_result_less_7388, __lazy_compare_result_less_CppInclude_CppInclude,
    __lazy_compare_result_less_SourceId_SourceId, __lazy_compare_result_less_SourceId_SourceId_SourceId,
    __lazy_compare_result_less_fn_fn, __lazy_synth_three_way_comparator_TypeLess_3836,
    __lazy_synth_three_way_comparator_less_251b, __lazy_synth_three_way_comparator_less_CppInclude_CppInclude,
    __lazy_synth_three_way_comparator_less_SourceId_SourceId,
    __lazy_synth_three_way_comparator_less_SourceId_SourceId_SourceId, __lazy_synth_three_way_comparator_less_baf2,
};
use crate::src::torque::copies::lib::__utility::pair::{
    get_0_fbfa, get_1_179b, pair_0490, pair_0de8, pair_121b, pair_1cda, pair_2a40, pair_3131, pair_3732, pair_3c96,
    pair_3d2f, pair_3ef2, pair_42be, pair_4677, pair_4759, pair_6861, pair_83db, pair_9ba9,
    pair_DefinitionLocation_string, pair_TorqueMacro_ptr_SourceId, pair_b503, pair_ba15, pair_bd38, pair_c46d,
    pair_c608, pair_c991, pair_const_DefinitionLocation_string, pair_const_ExternMacro_ptr_string,
    pair_const_SourceId_0463, pair_const_SourceId_10c5, pair_const_SourceId_4ea1, pair_const_SourceId_PerFileStreams,
    pair_const_SourceId_set_SourceId, pair_const_fn_Symbol, pair_const_i32_0c2c, pair_const_string_2a2a,
    pair_const_string_3e97, pair_const_string_61c3, pair_const_string_7ce9, pair_const_string_8989,
    pair_const_string_JsonValue, pair_const_string_LocalValue, pair_const_string_SourceId,
    pair_const_string_SourcePosition, pair_const_string_Symbol, pair_const_string_VisitResult, pair_const_string_ab2a,
    pair_const_string_const_ClassType_ptr, pair_d200, pair_d238, pair_d53f, pair_d9be, pair_e04f, pair_e64d, pair_ebeb,
    pair_i32_unique_ptr_InstanceTypeTree, pair_string_JsonValue,
};
use crate::src::torque::copies::lib::__utility::try_key_extraction::{
    __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_41b6a,
    __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_55f30,
    __try_key_extraction_5f91, __try_key_extraction_6c6d, __try_key_extraction_CppInclude_20ec,
    __try_key_extraction_SourceId_Lambda_2eeb, __try_key_extraction_SourceId_Lambda_36fd,
    __try_key_extraction_SourceId_Lambda_4fa4, __try_key_extraction_SourceId_Lambda_515b,
    __try_key_extraction_SourceId_Lambda_53a5, __try_key_extraction_SourceId_Lambda_7e69,
    __try_key_extraction_SourceId_Lambda_Lambda_SourceId, __try_key_extraction_afda, __try_key_extraction_cd14,
    __try_key_extraction_const_Item_ptr_a0de, __try_key_extraction_const_Type_ptr_1f67,
    __try_key_extraction_const_Type_ptr_8fc7, __try_key_extraction_const_Type_ptr_eea4,
    __try_key_extraction_fn_Lambda_Lambda_d032, __try_key_extraction_string_Lambda_014c,
    __try_key_extraction_string_Lambda_1790, __try_key_extraction_string_Lambda_186e,
    __try_key_extraction_string_Lambda_210f, __try_key_extraction_string_Lambda_2526,
    __try_key_extraction_string_Lambda_442c, __try_key_extraction_string_Lambda_4dd6,
    __try_key_extraction_string_Lambda_4f26, __try_key_extraction_string_Lambda_5c61,
    __try_key_extraction_string_Lambda_5e95, __try_key_extraction_string_Lambda_5e95_piecewise_construct_t_ref,
    __try_key_extraction_string_Lambda_7573, __try_key_extraction_string_Lambda_764e,
    __try_key_extraction_string_Lambda_7b29, __try_key_extraction_string_Lambda_816b,
    __try_key_extraction_string_Lambda_8c92, __try_key_extraction_string_Lambda_9aaf,
    __try_key_extraction_string_Lambda_Lambda_string, __try_key_extraction_string_Lambda_aede,
    __try_key_extraction_string_Lambda_b611, __try_key_extraction_string_Lambda_ba8a,
    __try_key_extraction_string_Lambda_c4fc, __try_key_extraction_string_Lambda_cfee,
};
use crate::src::torque::copies::lib::map::{
    JsonObject, __lazy_synth_three_way_comparator_17bf, __lazy_synth_three_way_comparator_1f98,
    __lazy_synth_three_way_comparator_225d, __lazy_synth_three_way_comparator_239b,
    __lazy_synth_three_way_comparator_2660, __lazy_synth_three_way_comparator_37fe,
    __lazy_synth_three_way_comparator_3f1e, __lazy_synth_three_way_comparator_3fa1,
    __lazy_synth_three_way_comparator_4c00, __lazy_synth_three_way_comparator_4d90,
    __lazy_synth_three_way_comparator_5386, __lazy_synth_three_way_comparator_5bc1,
    __lazy_synth_three_way_comparator_641a, __lazy_synth_three_way_comparator_6551,
    __lazy_synth_three_way_comparator_6ea1, __lazy_synth_three_way_comparator_7831,
    __lazy_synth_three_way_comparator_7947, __lazy_synth_three_way_comparator_849f,
    __lazy_synth_three_way_comparator_8ffb, __lazy_synth_three_way_comparator_9ca1,
    __lazy_synth_three_way_comparator_9ddc, __lazy_synth_three_way_comparator_a800,
    __lazy_synth_three_way_comparator_c1ee, __lazy_synth_three_way_comparator_d0ed,
    __lazy_synth_three_way_comparator_d486, __lazy_synth_three_way_comparator_e59c,
    __lazy_synth_three_way_comparator_f320, __lazy_synth_three_way_comparator_f5d4, __map_value_compare_060f,
    __map_value_compare_4726, __map_value_compare_73dc, __map_value_compare_SourceId_7336,
    __map_value_compare_SourceId_9b0e, __map_value_compare_SourceId_a540, __map_value_compare_SourceId_c94c,
    __map_value_compare_SourceId_ec9d, __map_value_compare_fn_pair_const_fn_Symbol_less_fn,
    __map_value_compare_i32_a760, __map_value_compare_string_00d1, __map_value_compare_string_2702,
    __map_value_compare_string_29c7, __map_value_compare_string_344c, __map_value_compare_string_538b,
    __map_value_compare_string_8353, __map_value_compare_string_8db9, __map_value_compare_string_8ea6,
    __map_value_compare_string_8eef, __map_value_compare_string_b5f7, __map_value_compare_string_e320,
    __map_value_compare_string_ece2, __map_value_compare_string_fdd5,
};
use crate::src::torque::copies::lib::tuple::{tuple_ExternMacro_ptr_ref, tuple_SourceId_ref, tuple_fn_ref};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::earley_parser::Item;
use crate::src::torque::global_context::CppInclude;
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::types::{Type, TypeLess};

// Returns:  true if __x is a left child of its parent, else false
// Precondition:  __x != nullptr.
#[inline]
pub unsafe fn __tree_is_left_child___tree_node_base_void_ptr_ptr(__x: *mut __tree_node_base_void_ptr) -> bool {
    __x == (*(*__x).__parent_).__left_
}

// Returns:  pointer to the left-most node under __x.
#[inline]
pub unsafe fn __tree_min___tree_node_base_void_ptr_ptr(
    mut __x: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    while !(*__x).base.__left_.is_null() {
        __x = (*__x).base.__left_;
    }
    __x
}

// Returns:  pointer to the right-most node under __x.
#[inline]
pub unsafe fn __tree_max___tree_node_base_void_ptr_ptr(
    mut __x: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    while !(*__x).__right_.is_null() {
        __x = (*__x).__right_;
    }
    __x
}

// Returns:  pointer to the next in-order node after __x.
pub unsafe fn __tree_next___tree_node_base_void_ptr_ptr(
    mut __x: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !(*__x).__right_.is_null() {
        return __tree_min___tree_node_base_void_ptr_ptr((*__x).__right_);
    }
    while !__tree_is_left_child___tree_node_base_void_ptr_ptr(__x) {
        __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x);
    }
    __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x)
}

// __tree_next_iter and __tree_prev_iter implement iteration through the tree. The order is as follows:
// left sub-tree -> node -> right sub-tree. When the right-most node of a sub-tree is reached, we walk up the tree until
// we find a node where we were in the left sub-tree. We are _always_ in a left sub-tree, since the __end_node_ points
// to the actual root of the tree through a __left_ pointer. Incrementing the end() pointer is UB, so we can assume that
// never happens.
#[inline]
pub unsafe fn __tree_next_iter_5ad7(
    mut __x: *mut __tree_node_base_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !(*__x).__right_.is_null() {
        return __static_fancy_pointer_cast_3b7c(__tree_min___tree_node_base_void_ptr_ptr((*__x).__right_));
    }
    while !__tree_is_left_child___tree_node_base_void_ptr_ptr(__x) {
        __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x);
    }
    __static_fancy_pointer_cast_de0b((*__x).__parent_)
}

// Returns:  pointer to the previous in-order node before __x.
// Note: __x may be the end node.
#[inline]
pub unsafe fn __tree_prev_iter_93fe(
    __x: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !(*__x).__left_.is_null() {
        return __tree_max___tree_node_base_void_ptr_ptr((*__x).__left_);
    }
    let mut xx = __static_fancy_pointer_cast_9be3(__x);
    while __tree_is_left_child___tree_node_base_void_ptr_ptr(xx) {
        xx = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(xx);
    }
    __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(xx)
}

// Effects:  Makes __x->__right_ the subtree root with __x as its left child
//           while preserving in-order order.
pub unsafe fn __tree_left_rotate___tree_node_base_void_ptr_ptr(__x: *mut __tree_node_base_void_ptr) {
    let y = (*__x).__right_;
    (*__x).__right_ = (*y).base.__left_;
    if !(*__x).__right_.is_null() {
        __tree_node_base_void_ptr::__Cr___set_parent___tree_node_base_void_ptr_ptr_df974((*__x).__right_, __x);
    }
    (*y).__parent_ = (*__x).__parent_;
    if __tree_is_left_child___tree_node_base_void_ptr_ptr(__x) {
        (*(*__x).__parent_).__left_ = y;
    } else {
        (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x)).__right_ = y;
    }
    (*y).base.__left_ = __x;
    __tree_node_base_void_ptr::__Cr___set_parent___tree_node_base_void_ptr_ptr_df974(__x, y);
}

// Effects:  Makes __x->__left_ the subtree root with __x as its right child
//           while preserving in-order order.
pub unsafe fn __tree_right_rotate___tree_node_base_void_ptr_ptr(__x: *mut __tree_node_base_void_ptr) {
    let y = (*__x).base.__left_;
    (*__x).base.__left_ = (*y).__right_;
    if !(*__x).base.__left_.is_null() {
        __tree_node_base_void_ptr::__Cr___set_parent___tree_node_base_void_ptr_ptr_df974((*__x).base.__left_, __x);
    }
    (*y).__parent_ = (*__x).__parent_;
    if __tree_is_left_child___tree_node_base_void_ptr_ptr(__x) {
        (*(*__x).__parent_).__left_ = y;
    } else {
        (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x)).__right_ = y;
    }
    (*y).__right_ = __x;
    __tree_node_base_void_ptr::__Cr___set_parent___tree_node_base_void_ptr_ptr_df974(__x, y);
}

// Effects:  Rebalances __root after attaching __x to a leaf.
// Precondition:  __x has no children.
//                __x == __root or == a direct or indirect child of __root.
//                If __x were to be unlinked from __root (setting __root to
//                  nullptr if __root == __x), __tree_invariant(__root) == true.
// Postcondition: __tree_invariant(end_node->__left_) == true.  end_node->__left_
//                may be different than the value passed in as __root.
pub unsafe fn __tree_balance_after_insert___tree_node_base_void_ptr_ptr(
    __root: *mut __tree_node_base_void_ptr,
    mut __x: *mut __tree_node_base_void_ptr,
) {
    (*__x).__is_black_ = __x == __root;
    while __x != __root && !(*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x)).__is_black_ {
        // __x->__parent_ != __root because __x->__parent_->__is_black == false
        if __tree_is_left_child___tree_node_base_void_ptr_ptr(
            __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x),
        ) {
            let y = (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(
                __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x),
            ))
            .__right_;
            if !y.is_null() && !(*y).__is_black_ {
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x);
                (*__x).__is_black_ = true;
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x);
                (*__x).__is_black_ = __x == __root;
                (*y).__is_black_ = true;
            } else {
                if !__tree_is_left_child___tree_node_base_void_ptr_ptr(__x) {
                    __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x);
                    __tree_left_rotate___tree_node_base_void_ptr_ptr(__x);
                }
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x);
                (*__x).__is_black_ = true;
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x);
                (*__x).__is_black_ = false;
                __tree_right_rotate___tree_node_base_void_ptr_ptr(__x);
                break;
            }
        } else {
            let y_2 = (*(*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x)).__parent_).__left_;
            if !y_2.is_null() && !(*y_2).__is_black_ {
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x);
                (*__x).__is_black_ = true;
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x);
                (*__x).__is_black_ = __x == __root;
                (*y_2).__is_black_ = true;
            } else {
                if __tree_is_left_child___tree_node_base_void_ptr_ptr(__x) {
                    __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x);
                    __tree_right_rotate___tree_node_base_void_ptr_ptr(__x);
                }
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x);
                (*__x).__is_black_ = true;
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(__x);
                (*__x).__is_black_ = false;
                __tree_left_rotate___tree_node_base_void_ptr_ptr(__x);
                break;
            }
        }
    }
}

// Precondition:  __z == __root or == a direct or indirect child of __root.
// Effects:  unlinks __z from the tree rooted at __root, rebalancing as needed.
// Postcondition: __tree_invariant(end_node->__left_) == true && end_node->__left_
//                nor any of its children refer to __z.  end_node->__left_
//                may be different than the value passed in as __root.
pub unsafe fn __tree_remove___tree_node_base_void_ptr_ptr(
    mut __root: *mut __tree_node_base_void_ptr,
    __z: *mut __tree_node_base_void_ptr,
) {
    // __z will be removed from the tree.  Client still needs to destruct/deallocate it
    // __y is either __z, or if __z has two children, __tree_next(__z).
    // __y will have at most one child.
    // __y will be the initial hole in the tree (make the hole at a leaf)
    let y: *mut __tree_node_base_void_ptr = if (*__z).base.__left_.is_null() || (*__z).__right_.is_null() {
        __z
    } else {
        __tree_next___tree_node_base_void_ptr_ptr(__z)
    };
    // __x is __y's possibly null single child
    let mut x: *mut __tree_node_base_void_ptr =
        if !(*y).base.__left_.is_null() { (*y).base.__left_ } else { (*y).__right_ };
    // __w is __x's possibly null uncle (will become __x's sibling)
    let mut w: *mut __tree_node_base_void_ptr = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    // link __x to __y's parent, and find __w
    if !x.is_null() {
        (*x).__parent_ = (*y).__parent_;
    }
    if __tree_is_left_child___tree_node_base_void_ptr_ptr(y) {
        (*(*y).__parent_).__left_ = x;
        if y != __root {
            w = (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(y)).__right_;
        } else {
            __root = x;
        }
    } else {
        (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(y)).__right_ = x;
        // __y can't be root if it is a right child
        w = (*(*y).__parent_).__left_;
    }
    let removed_black = (*y).__is_black_;
    // If we didn't remove __z, do so now by splicing in __y for __z,
    //    but copy __z's color.  This does not impact __x or __w.
    if y != __z {
        // __z->__left_ != nulptr but __z->__right_ might == __x == nullptr
        (*y).__parent_ = (*__z).__parent_;
        if __tree_is_left_child___tree_node_base_void_ptr_ptr(__z) {
            (*(*y).__parent_).__left_ = y;
        } else {
            (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(y)).__right_ = y;
        }
        (*y).base.__left_ = (*__z).base.__left_;
        __tree_node_base_void_ptr::__Cr___set_parent___tree_node_base_void_ptr_ptr_df974((*y).base.__left_, y);
        (*y).__right_ = (*__z).__right_;
        if !(*y).__right_.is_null() {
            __tree_node_base_void_ptr::__Cr___set_parent___tree_node_base_void_ptr_ptr_df974((*y).__right_, y);
        }
        (*y).__is_black_ = (*__z).__is_black_;
        if __root == __z {
            __root = y;
        }
    }
    // There is no need to rebalance if we removed a red, or if we removed
    //     the last node.
    if removed_black && !__root.is_null() {
        // Rebalance:
        // __x has an implicit black color (transferred from the removed __y)
        //    associated with it, no matter what its color is.
        // If __x is __root (in which case it can't be null), it is supposed
        //    to be black anyway, and if it is doubly black, then the double
        //    can just be ignored.
        // If __x is red (in which case it can't be null), then it can absorb
        //    the implicit black just by setting its color to black.
        // Since __y was black and only had one child (which __x points to), __x
        //   is either red with no children, else null, otherwise __y would have
        //   different black heights under left and right pointers.
        // if (__x == __root || __x != nullptr && !__x->__is_black_)
        if !x.is_null() {
            (*x).__is_black_ = true;
        } else {
            //  Else __x isn't root, and is "doubly black", even though it may
            //     be null.  __w can not be null here, else the parent would
            //     see a black height >= 2 on the __x side and a black height
            //     of 1 on the __w side (__w must be a non-null black or a red
            //     with a non-null black child).
            loop {
                if !__tree_is_left_child___tree_node_base_void_ptr_ptr(w) {
                    if !(*w).__is_black_ {
                        (*w).__is_black_ = true;
                        (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(w)).__is_black_ = false;
                        __tree_left_rotate___tree_node_base_void_ptr_ptr(
                            __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(w),
                        );
                        // __x is still valid
                        // reset __root only if necessary
                        if __root == (*w).base.__left_ {
                            __root = w;
                        }
                        // reset sibling, and it still can't be null
                        w = (*(*w).base.__left_).__right_;
                    }
                    // __w->__is_black_ is now true, __w may have null children
                    if ((*w).base.__left_.is_null() || (*(*w).base.__left_).__is_black_)
                        && ((*w).__right_.is_null() || (*(*w).__right_).__is_black_)
                    {
                        (*w).__is_black_ = false;
                        x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(w);
                        // __x can no longer be null
                        if x == __root || !(*x).__is_black_ {
                            (*x).__is_black_ = true;
                            break;
                        }
                        // reset sibling, and it still can't be null
                        w = if __tree_is_left_child___tree_node_base_void_ptr_ptr(x) {
                            (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(x)).__right_
                        } else {
                            (*(*x).__parent_).__left_
                        };
                    } else {
                        if (*w).__right_.is_null() || (*(*w).__right_).__is_black_ {
                            // __w left child is non-null and red
                            (*(*w).base.__left_).__is_black_ = true;
                            (*w).__is_black_ = false;
                            __tree_right_rotate___tree_node_base_void_ptr_ptr(w);
                            // __w is known not to be root, so root hasn't changed
                            // reset sibling, and it still can't be null
                            w = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(w);
                        }
                        // __w has a right red child, left child may be null
                        (*w).__is_black_ =
                            (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(w)).__is_black_;
                        (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(w)).__is_black_ = true;
                        (*(*w).__right_).__is_black_ = true;
                        __tree_left_rotate___tree_node_base_void_ptr_ptr(
                            __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(w),
                        );
                        break;
                    }
                } else {
                    if !(*w).__is_black_ {
                        (*w).__is_black_ = true;
                        (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(w)).__is_black_ = false;
                        __tree_right_rotate___tree_node_base_void_ptr_ptr(
                            __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(w),
                        );
                        // __x is still valid
                        // reset __root only if necessary
                        if __root == (*w).__right_ {
                            __root = w;
                        }
                        // reset sibling, and it still can't be null
                        w = (*(*w).__right_).base.__left_;
                    }
                    // __w->__is_black_ is now true, __w may have null children
                    if ((*w).base.__left_.is_null() || (*(*w).base.__left_).__is_black_)
                        && ((*w).__right_.is_null() || (*(*w).__right_).__is_black_)
                    {
                        (*w).__is_black_ = false;
                        x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(w);
                        // __x can no longer be null
                        if !(*x).__is_black_ || x == __root {
                            (*x).__is_black_ = true;
                            break;
                        }
                        // reset sibling, and it still can't be null
                        w = if __tree_is_left_child___tree_node_base_void_ptr_ptr(x) {
                            (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(x)).__right_
                        } else {
                            (*(*x).__parent_).__left_
                        };
                    } else {
                        if (*w).base.__left_.is_null() || (*(*w).base.__left_).__is_black_ {
                            // __w right child is non-null and red
                            (*(*w).__right_).__is_black_ = true;
                            (*w).__is_black_ = false;
                            __tree_left_rotate___tree_node_base_void_ptr_ptr(w);
                            // __w is known not to be root, so root hasn't changed
                            // reset sibling, and it still can't be null
                            w = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(w);
                        }
                        // __w has a left red child, right child may be null
                        (*w).__is_black_ =
                            (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(w)).__is_black_;
                        (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(w)).__is_black_ = true;
                        (*(*w).base.__left_).__is_black_ = true;
                        __tree_right_rotate___tree_node_base_void_ptr_ptr(
                            __tree_node_base_void_ptr::__Cr___parent_unsafe_const_bec6c(w),
                        );
                        break;
                    }
                }
            }
        }
    }
}

impl __tree_end_node___tree_node_base_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new_b0b76() -> Self { Self { __left_: std::ptr::null_mut::<__tree_node_base_void_ptr>() } }
}

impl __tree_node_base_void_ptr {
    #[inline]
    pub unsafe fn __Cr___parent_unsafe_const_bec6c(this: *const Self) -> *mut Self {
        __static_fancy_pointer_cast_9be3((*this).__parent_)
    }

    #[inline]
    pub unsafe fn __Cr___set_parent___tree_node_base_void_ptr_ptr_df974(this: *mut Self, __p: *mut Self) {
        (*this).__parent_ = __static_fancy_pointer_cast_3b7c(__p);
    }

    #[inline]
    pub unsafe fn __Cr_new_92c63() -> Self {
        Self {
            base: __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76(),
            __right_: std::ptr::null_mut::<Self>(),
            __parent_: std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>(),
            __is_black_: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_const_Item_ptr_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: *const Item,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_const_Type_ptr_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: *const Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node___value_type_fn_Symbol_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_fn_Symbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_626b {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_ExternMacro_ptr_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_f607 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_i32_0c2c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_dac4 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_8989,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_e233 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_61c3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_9539 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_const_ClassType_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_e12c {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_2a2a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_ef39 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_ab2a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_0a9b {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_7ce9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_5506 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_3e97,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_c194 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_LocalValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_0463 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_6fc0 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_SourcePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_a8af {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_Symbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_d861 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_VisitResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_c7d7 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_087f {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_4759,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_154f {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_DefinitionLocation_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_ebfa {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_SourceId_set_SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_db3d {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_SourceId_10c5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_81d5 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_SourceId_0463,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_327a {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_SourceId_PerFileStreams,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_4225 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_SourceId_4ea1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_c5c5 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_TorqueMacro_ptr_SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_CppInclude_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: CppInclude,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_SourceId_void_ptr {
    pub base: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __right_: *mut __tree_node_base_void_ptr,
    pub __parent_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __is_black_: bool,
    pub __value_: SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_SourcePosition_void_ptr {
    pub base: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __right_: *mut __tree_node_base_void_ptr,
    pub __parent_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __is_black_: bool,
    pub __value_: SourcePosition,
}

impl __tree_node_const_Item_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *const Item { &raw mut (*this).__value_ }
}

impl __tree_node_const_Type_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *const Type { &raw mut (*this).__value_ }
}

impl __tree_node___value_type_fn_Symbol_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_fn_Symbol { &raw mut (*this).__value_ }
}

impl __tree_node_626b {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_ExternMacro_ptr_string { &raw mut (*this).__value_ }
}

impl __tree_node_f607 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_i32_0c2c { &raw mut (*this).__value_ }
}

impl __tree_node_dac4 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_8989 { &raw mut (*this).__value_ }
}

impl __tree_node_e233 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_61c3 { &raw mut (*this).__value_ }
}

impl __tree_node_9539 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_const_ClassType_ptr {
        &raw mut (*this).__value_
    }
}

impl __tree_node_e12c {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_2a2a { &raw mut (*this).__value_ }
}

impl __tree_node_ef39 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_ab2a { &raw mut (*this).__value_ }
}

impl __tree_node_0a9b {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_7ce9 { &raw mut (*this).__value_ }
}

impl __tree_node_5506 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_3e97 { &raw mut (*this).__value_ }
}

impl __tree_node_c194 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_LocalValue { &raw mut (*this).__value_ }
}

impl __tree_node_0463 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_SourceId { &raw mut (*this).__value_ }
}

impl __tree_node_6fc0 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_SourcePosition { &raw mut (*this).__value_ }
}

impl __tree_node_a8af {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_Symbol { &raw mut (*this).__value_ }
}

impl __tree_node_d861 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_VisitResult { &raw mut (*this).__value_ }
}

impl __tree_node_c7d7 {
    #[inline]
    pub unsafe fn __Cr___get_value_4c9ba(this: *mut Self) -> *mut pair_const_string_JsonValue {
        &raw mut (*this).__value_
    }
}

impl __tree_node_087f {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_4759 { &raw mut (*this).__value_ }
}

impl __tree_node_154f {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_DefinitionLocation_string {
        &raw mut (*this).__value_
    }
}

impl __tree_node_ebfa {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_SourceId_set_SourceId { &raw mut (*this).__value_ }
}

impl __tree_node_db3d {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_SourceId_10c5 { &raw mut (*this).__value_ }
}

impl __tree_node_81d5 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_SourceId_0463 { &raw mut (*this).__value_ }
}

impl __tree_node_327a {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_SourceId_PerFileStreams { &raw mut (*this).__value_ }
}

impl __tree_node_4225 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_SourceId_4ea1 { &raw mut (*this).__value_ }
}

impl __tree_node_c5c5 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_TorqueMacro_ptr_SourceId { &raw mut (*this).__value_ }
}

impl __tree_node_CppInclude_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut CppInclude { &raw mut (*this).__value_ }
}

impl __tree_node_SourceId_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut SourceId { &raw mut (*this).__value_ }
}

impl __tree_node_const_Item_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_19ef(this: *mut Self, __na: allocator_299f, __args: *const Item) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_22f4::construct_const_Item_ptr_const_Item_ptr_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_const_Type_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_093e(this: *mut Self, __na: allocator_cbad, __args: *const Type) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_9095::construct_const_Type_ptr_const_Type_ptr_0(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_9236(this: *mut Self, __na: allocator_cbad, __args: *const Type) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_9095::construct_const_Type_ptr_Type_ptr_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node___value_type_fn_Symbol_void_ptr {
    #[inline]
    pub unsafe fn ctor_8f42(
        this: *mut Self,
        __na: allocator_574c,
        __args: piecewise_construct_t,
        __args_3: tuple_fn_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_940a::construct_bf9e(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_626b {
    #[inline]
    pub unsafe fn ctor_ddf5(
        this: *mut Self,
        __na: allocator_143e,
        __args: piecewise_construct_t,
        __args_3: tuple_ExternMacro_ptr_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_4906::construct_abc0(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_f607 {
    #[inline]
    pub unsafe fn ctor_8656(this: *mut Self, __na: allocator_59ae, __args: *mut pair_i32_unique_ptr_InstanceTypeTree) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_1b31::construct_0d01(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_dac4 {
    #[inline]
    pub unsafe fn ctor_7e27(
        this: *mut Self,
        __na: allocator_4721,
        __args: *const string,
        __args_3: *mut *const JsonObject,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_be25::construct_4d6d(__na, Self::__get_value(this), __args, __args_3);
    }

    #[inline]
    pub unsafe fn ctor_ff4c(
        this: *mut Self,
        __na: allocator_4721,
        __args: *mut string,
        __args_3: *mut *const JsonObject,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_be25::construct_f161(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_e233 {
    #[inline]
    pub unsafe fn ctor_adbe(
        this: *mut Self,
        __na: allocator_c36b,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_fe48::construct_24db(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_9539 {
    #[inline]
    pub unsafe fn ctor_85e1(
        this: *mut Self,
        __na: allocator_9528,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_3df7::construct_61c0(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_e12c {
    #[inline]
    pub unsafe fn ctor_1c48(
        this: *mut Self,
        __na: allocator_200e,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_3413::construct_eebc(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_ef39 {
    #[inline]
    pub unsafe fn ctor_c565(this: *mut Self, __na: allocator_9929, __args: *mut pair_const_string_ab2a) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_428d::construct_c23a(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_7f6d {
    #[inline]
    pub unsafe fn ctor_f8c0(this: *mut Self, __na: allocator_3c13, __args: *const pair_const_string_string) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_eb5f::construct_6616(__na, Self::__Cr___get_value_b6dfa(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_c5d9(
        this: *mut Self,
        __na: allocator_3c13,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_eb5f::construct_de5c(__na, Self::__Cr___get_value_b6dfa(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_d4f9(
        this: *mut Self,
        __na: allocator_3c13,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_7c4f5,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_eb5f::construct_e132(__na, Self::__Cr___get_value_b6dfa(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_61af(this: *mut Self, __na: allocator_3c13, __args: *mut pair_const_string_string) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_eb5f::construct_b755(__na, Self::__Cr___get_value_b6dfa(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_96d4(this: *mut Self, __na: allocator_3c13, __args: *mut string, __args_3: *const string) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_eb5f::construct_39cb(__na, Self::__Cr___get_value_b6dfa(this), __args, __args_3);
    }
}

impl __tree_node_0a9b {
    #[inline]
    pub unsafe fn ctor_1272(
        this: *mut Self,
        __na: allocator_8968,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_09ec::construct_5d91(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_2ade {
    #[inline]
    pub unsafe fn ctor_d490(
        this: *mut Self,
        __na: allocator_28b7,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_a5a6::construct_6a15(__na, Self::__Cr___get_value_6bcbc(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_5506 {
    #[inline]
    pub unsafe fn ctor_ba4c(
        this: *mut Self,
        __na: allocator_eb67,
        __args: *const string,
        __args_3: *mut *mut BitFieldStructDeclaration,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_0a89::construct_9aaf(__na, Self::__get_value(this), __args, __args_3);
    }

    #[inline]
    pub unsafe fn ctor_72cc(
        this: *mut Self,
        __na: allocator_eb67,
        __args: *mut string,
        __args_3: *mut *mut BitFieldStructDeclaration,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_0a89::construct_db86(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_c194 {
    #[inline]
    pub unsafe fn ctor_10d7(this: *mut Self, __na: allocator_f9d7, __args: *mut pair_const_string_LocalValue) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_53d4::construct_7994(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_0463 {
    #[inline]
    pub unsafe fn ctor_1e86(this: *mut Self, __na: allocator_3112, __args: *mut string, __args_3: *mut SourceId) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_e922::construct_92f2(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_6fc0 {
    #[inline]
    pub unsafe fn ctor_f8ae(
        this: *mut Self,
        __na: allocator_4b7e,
        __args: *const string,
        __args_3: *mut SourcePosition,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_6a5a::construct_8453(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_a8af {
    #[inline]
    pub unsafe fn ctor_b97d(
        this: *mut Self,
        __na: allocator_e28e,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_ae01::construct_f60d(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_d861 {
    #[inline]
    pub unsafe fn ctor_d66f(
        this: *mut Self,
        __na: allocator_b8d9,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_ec0f::construct_f9f3(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_c7d7 {
    #[inline]
    pub unsafe fn ctor_b171(
        this: *mut Self,
        __na: allocator_4e6e,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_04c6::construct_eb5d(__na, Self::__Cr___get_value_4c9ba(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_99c3(
        this: *mut Self,
        __na: allocator_4e6e,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_7c4f5,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_04c6::construct_c4b6(__na, Self::__Cr___get_value_4c9ba(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_2c56(this: *mut Self, __na: allocator_4e6e, __args: *mut pair_string_JsonValue) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_04c6::construct_c6c5(__na, Self::__Cr___get_value_4c9ba(this), __args);
    }
}

impl __tree_node_087f {
    #[inline]
    pub unsafe fn ctor_71d1(this: *mut Self, __na: allocator_fda3, __args: *mut pair_e64d) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_6daf::construct_839e(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_154f {
    #[inline]
    pub unsafe fn ctor_399b(this: *mut Self, __na: allocator_cbf4, __args: *mut pair_DefinitionLocation_string) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_f049::construct_ef23(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_ebfa {
    #[inline]
    pub unsafe fn ctor_71ef(
        this: *mut Self,
        __na: allocator_293a,
        __args: piecewise_construct_t,
        __args_3: tuple_SourceId_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_c1c6::construct_9eba(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_db3d {
    #[inline]
    pub unsafe fn ctor_b59b(
        this: *mut Self,
        __na: allocator_5e07,
        __args: piecewise_construct_t,
        __args_3: tuple_SourceId_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_e3e8::construct_3143(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_81d5 {
    #[inline]
    pub unsafe fn ctor_bb03(
        this: *mut Self,
        __na: allocator_d43d,
        __args: piecewise_construct_t,
        __args_3: tuple_SourceId_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_2c9e::construct_bd7e(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_327a {
    #[inline]
    pub unsafe fn ctor_200f(
        this: *mut Self,
        __na: allocator_4da8,
        __args: piecewise_construct_t,
        __args_3: tuple_SourceId_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_359d::construct_5dd5(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_4225 {
    #[inline]
    pub unsafe fn ctor_599e(
        this: *mut Self,
        __na: allocator_3a15,
        __args: piecewise_construct_t,
        __args_3: tuple_SourceId_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_7c07::construct_d60f(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_c5c5 {
    #[inline]
    pub unsafe fn ctor_97aa(this: *mut Self, __na: allocator_6006, __args: pair_TorqueMacro_ptr_SourceId) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_c9ca::construct_32c5(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_string_void_ptr {
    #[inline]
    pub unsafe fn ctor_e0a2(this: *mut Self, __na: allocator___tree_node_string_void_ptr, __args: *const string) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_5304::__Cr_construct_string_string_ref_0_allocator___tree_node_string_void_ptr_ref_strin_72841(
            __na,
            Self::__Cr___get_value_cbe4f(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_76ab(this: *mut Self, __na: allocator___tree_node_string_void_ptr, __args: *mut string) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_5304::__Cr_construct_string_string_0_allocator___tree_node_string_void_ptr_ref_strin_c85dd(
            __na,
            Self::__Cr___get_value_cbe4f(this),
            __args,
        );
    }
}

impl __tree_node_CppInclude_void_ptr {
    #[inline]
    pub unsafe fn ctor_f385(this: *mut Self, __na: allocator___tree_node_CppInclude_void_ptr, __args: *mut CppInclude) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_14c6::construct_CppInclude_CppInclude_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_SourceId_void_ptr {
    #[inline]
    pub unsafe fn ctor_577e(this: *mut Self, __na: allocator___tree_node_SourceId_void_ptr, __args: SourceId) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_b079::construct_SourceId_SourceId_ref_0(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_9c54(this: *mut Self, __na: allocator___tree_node_SourceId_void_ptr, __args: SourceId) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_92c63();
        allocator_traits_b079::construct_SourceId_SourceId_0(__na, Self::__get_value(this), __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_e750 {
    pub __na_: *mut allocator_299f,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_3025 {
    pub __na_: *mut allocator_cbad,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_a4d1 {
    pub __na_: *mut allocator_574c,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_2f74 {
    pub __na_: *mut allocator_143e,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_53f6 {
    pub __na_: *mut allocator_59ae,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_50d6 {
    pub __na_: *mut allocator_4721,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_35d5 {
    pub __na_: *mut allocator_c36b,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_4358 {
    pub __na_: *mut allocator_9528,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_9f76 {
    pub __na_: *mut allocator_200e,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_699e {
    pub __na_: *mut allocator_9929,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_938c {
    pub __na_: *mut allocator_8968,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_7155 {
    pub __na_: *mut allocator_eb67,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_5247 {
    pub __na_: *mut allocator_f9d7,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_eed5 {
    pub __na_: *mut allocator_3112,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_394a {
    pub __na_: *mut allocator_4b7e,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_64ae {
    pub __na_: *mut allocator_e28e,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_b612 {
    pub __na_: *mut allocator_b8d9,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_3916 {
    pub __na_: *mut allocator_4e6e,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_caea {
    pub __na_: *mut allocator_fda3,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_6ea4 {
    pub __na_: *mut allocator_cbf4,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_e8d5 {
    pub __na_: *mut allocator_293a,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_c8d8 {
    pub __na_: *mut allocator_5e07,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_24ef {
    pub __na_: *mut allocator_d43d,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_d927 {
    pub __na_: *mut allocator_4da8,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_86ad {
    pub __na_: *mut allocator_3a15,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_5419 {
    pub __na_: *mut allocator_6006,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_46a8 {
    pub __na_: *mut allocator___tree_node_CppInclude_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_ee89 {
    pub __na_: *mut allocator___tree_node_SourceId_void_ptr,
    pub __value_constructed: bool,
}

impl __tree_node_destructor_e750 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_299f, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_3025 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_cbad, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_a4d1 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_574c, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_2f74 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_143e, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_53f6 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_59ae, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_50d6 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_4721, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_35d5 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_c36b, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_4358 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_9528, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_9f76 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_200e, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_699e {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_9929, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_de30 {
    #[inline]
    pub unsafe fn __Cr_new_allocator_3c13_ref_bool_372f6(__na: *mut allocator_3c13, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_938c {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_8968, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_f96f {
    #[inline]
    pub unsafe fn __Cr_new_allocator_28b7_ref_bool_05623(__na: *mut allocator_28b7, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_7155 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_eb67, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_5247 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_f9d7, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_eed5 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_3112, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_394a {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_4b7e, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_64ae {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_e28e, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_b612 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_b8d9, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_3916 {
    #[inline]
    pub unsafe fn __Cr_new_allocator_4e6e_ref_bool_90ccd(__na: *mut allocator_4e6e, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_caea {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_fda3, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_6ea4 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_cbf4, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_e8d5 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_293a, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_c8d8 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_5e07, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_24ef {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_d43d, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_d927 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_4da8, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_86ad {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_3a15, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_5419 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_6006, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_ed72 {
    #[inline]
    pub unsafe fn __Cr_new_allocator___tree_node_string_void_ptr_ref_bool_565e8(
        __na: *mut allocator___tree_node_string_void_ptr,
        __val: bool,
    ) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_46a8 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_CppInclude_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_ee89 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_SourceId_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_e750 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_const_Item_ptr_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_22f4::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_3025 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_const_Type_ptr_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_9095::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_a4d1 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node___value_type_fn_Symbol_void_ptr) {
        if (*this).__value_constructed {
            allocator_traits_940a::destroy_pair_const_fn_Symbol_0(
                *(*this).__na_,
                __tree_node___value_type_fn_Symbol_void_ptr::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_940a::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_2f74 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_626b) {
        if (*this).__value_constructed {
            allocator_traits_4906::destroy_b40b(*(*this).__na_, __tree_node_626b::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_4906::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_53f6 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_f607) {
        if (*this).__value_constructed {
            allocator_traits_1b31::destroy_dccf(*(*this).__na_, __tree_node_f607::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_1b31::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_50d6 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_dac4) {
        if (*this).__value_constructed {
            allocator_traits_be25::destroy_731b(*(*this).__na_, __tree_node_dac4::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_be25::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_35d5 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_e233) {
        if (*this).__value_constructed {
            allocator_traits_fe48::destroy_448d(*(*this).__na_, __tree_node_e233::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_fe48::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_4358 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_9539) {
        if (*this).__value_constructed {
            allocator_traits_3df7::destroy_17ea(*(*this).__na_, __tree_node_9539::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_3df7::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_9f76 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_e12c) {
        if (*this).__value_constructed {
            allocator_traits_3413::destroy_0bad(*(*this).__na_, __tree_node_e12c::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_3413::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_699e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_ef39) {
        if (*this).__value_constructed {
            allocator_traits_428d::destroy_94e0(*(*this).__na_, __tree_node_ef39::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_428d::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_938c {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_0a9b) {
        if (*this).__value_constructed {
            allocator_traits_09ec::destroy_ed14(*(*this).__na_, __tree_node_0a9b::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_09ec::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_7155 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_5506) {
        if (*this).__value_constructed {
            allocator_traits_0a89::destroy_9a88(*(*this).__na_, __tree_node_5506::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_0a89::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_5247 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_c194) {
        if (*this).__value_constructed {
            allocator_traits_53d4::destroy_pair_const_string_LocalValue_0(
                *(*this).__na_,
                __tree_node_c194::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_53d4::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_eed5 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_0463) {
        if (*this).__value_constructed {
            allocator_traits_e922::destroy_pair_const_string_SourceId_0(
                *(*this).__na_,
                __tree_node_0463::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_e922::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_394a {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_6fc0) {
        if (*this).__value_constructed {
            allocator_traits_6a5a::destroy_e454(*(*this).__na_, __tree_node_6fc0::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_6a5a::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_64ae {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_a8af) {
        if (*this).__value_constructed {
            allocator_traits_ae01::destroy_pair_const_string_Symbol_0(
                *(*this).__na_,
                __tree_node_a8af::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_ae01::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_b612 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_d861) {
        if (*this).__value_constructed {
            allocator_traits_ec0f::destroy_pair_const_string_VisitResult_0(
                *(*this).__na_,
                __tree_node_d861::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_ec0f::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_3916 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_c7d7) {
        if (*this).__value_constructed {
            allocator_traits_04c6::destroy_pair_const_string_JsonValue_0(
                *(*this).__na_,
                __tree_node_c7d7::__Cr___get_value_4c9ba(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_04c6::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_caea {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_087f) {
        if (*this).__value_constructed {
            allocator_traits_6daf::destroy_8c21(*(*this).__na_, __tree_node_087f::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_6daf::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_6ea4 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_154f) {
        if (*this).__value_constructed {
            allocator_traits_f049::destroy_5012(*(*this).__na_, __tree_node_154f::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_f049::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_e8d5 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_ebfa) {
        if (*this).__value_constructed {
            allocator_traits_c1c6::destroy_e6cf(*(*this).__na_, __tree_node_ebfa::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_c1c6::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_c8d8 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_db3d) {
        if (*this).__value_constructed {
            allocator_traits_e3e8::destroy_c25d(*(*this).__na_, __tree_node_db3d::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_e3e8::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_24ef {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_81d5) {
        if (*this).__value_constructed {
            allocator_traits_2c9e::destroy_b61e(*(*this).__na_, __tree_node_81d5::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_2c9e::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_d927 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_327a) {
        if (*this).__value_constructed {
            allocator_traits_359d::destroy_0166(*(*this).__na_, __tree_node_327a::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_359d::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_86ad {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_4225) {
        if (*this).__value_constructed {
            allocator_traits_7c07::destroy_fe94(*(*this).__na_, __tree_node_4225::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_7c07::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_5419 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_c5c5) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_c9ca::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_46a8 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_CppInclude_void_ptr) {
        if (*this).__value_constructed {
            allocator_traits_14c6::destroy_CppInclude_0(
                *(*this).__na_,
                __tree_node_CppInclude_void_ptr::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_14c6::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_ee89 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_SourceId_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_b079::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_const_Item_ptr_7124 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_const_Type_ptr_52c6 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_b180 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tree_iterator_0cf1_a0cf1 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_3432 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_e890 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_346a {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_40c8 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_ec79 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_29fc {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_34c1 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_9871 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_9fe8 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_f613 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_bffd {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_a6cf {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_b06b {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_1821 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_3813 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tree_iterator_0cf1_e0cf1 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_2608 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_0c0b {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_8cab {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_00c8 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_da91 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_1bd3 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_CppInclude_d1b0 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_SourceId_d191 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_iterator_b180 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_fn_Symbol {
        __tree_node___value_type_fn_Symbol_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_3432 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_0c2c {
        __tree_node_f607::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_e890 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_8989 {
        __tree_node_dac4::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_346a {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_61c3 {
        __tree_node_e233::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_40c8 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_const_ClassType_ptr {
        __tree_node_9539::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_ec79 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_2a2a {
        __tree_node_e12c::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_98de {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_d0431(this: *const Self) -> *mut pair_const_string_string {
        __tree_node_7f6d::__Cr___get_value_b6dfa(Self::__Cr___get_np_const_08f10(this))
    }
}

impl __tree_iterator_34c1 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_7ce9 {
        __tree_node_0a9b::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_9871 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_3e97 {
        __tree_node_5506::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_f613 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_SourceId {
        __tree_node_0463::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_bffd {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_SourcePosition {
        __tree_node_6fc0::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_a6cf {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_Symbol {
        __tree_node_a8af::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_3813 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_4759 { __tree_node_087f::__get_value(Self::__get_np(this)) }
}

impl __Cr___tree_iterator_0cf1_e0cf1 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_DefinitionLocation_string {
        __tree_node_154f::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_0c0b {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_SourceId_10c5 {
        __tree_node_db3d::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_da91 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_SourceId_4ea1 {
        __tree_node_4225::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_b180 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_fn_Symbol {
        pointer_traits_pair_const_fn_Symbol_ptr::pointer_to(__tree_node___value_type_fn_Symbol_void_ptr::__get_value(
            Self::__get_np(this),
        ))
    }
}

impl __Cr___tree_iterator_0cf1_a0cf1 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_ExternMacro_ptr_string {
        pointer_traits_4cbd::pointer_to(__tree_node_626b::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_346a {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_61c3 {
        pointer_traits_60ef::pointer_to(__tree_node_e233::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_40c8 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_const_ClassType_ptr {
        pointer_traits_e354::pointer_to(__tree_node_9539::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_ec79 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_2a2a {
        pointer_traits_b08f::pointer_to(__tree_node_e12c::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_98de {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_1c461(this: *const Self) -> *mut pair_const_string_string {
        pointer_traits_pair_const_string_string_ptr::__Cr_pointer_to_pair_const_string_string_ref_b39e4(
            __tree_node_7f6d::__Cr___get_value_b6dfa(Self::__Cr___get_np_const_08f10(this)),
        )
    }
}

impl __tree_iterator_34c1 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_7ce9 {
        pointer_traits_3084::pointer_to(__tree_node_0a9b::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_846b {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_ac905(this: *const Self) -> *mut pair_const_string_usize {
        pointer_traits_pair_const_string_usize_ptr::__Cr_pointer_to_pair_const_string_usize_ref_c6216(
            __tree_node_2ade::__Cr___get_value_6bcbc(Self::__Cr___get_np_const_c9c9e(this)),
        )
    }
}

impl __tree_iterator_a6cf {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_Symbol {
        pointer_traits_pair_const_string_Symbol_ptr::pointer_to(__tree_node_a8af::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_b06b {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_VisitResult {
        pointer_traits_e27a::pointer_to(__tree_node_d861::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_1821 {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_2cb1c(this: *const Self) -> *mut pair_const_string_JsonValue {
        pointer_traits_pair_const_string_JsonValue_ptr::__Cr_pointer_to_pair_const_string_JsonValue_ref_a30b4(
            __tree_node_c7d7::__Cr___get_value_4c9ba(Self::__Cr___get_np_const_1795c(this)),
        )
    }
}

impl __tree_iterator_2608 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_SourceId_set_SourceId {
        pointer_traits_dfa7::pointer_to(__tree_node_ebfa::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_0c0b {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_SourceId_10c5 {
        pointer_traits_87c5::pointer_to(__tree_node_db3d::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_8cab {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_SourceId_0463 {
        pointer_traits_e786::pointer_to(__tree_node_81d5::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_00c8 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_SourceId_PerFileStreams {
        pointer_traits_c089::pointer_to(__tree_node_327a::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_da91 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_SourceId_4ea1 {
        pointer_traits_fa34::pointer_to(__tree_node_4225::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_const_Type_ptr_52c6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_5ad7(__static_fancy_pointer_cast_9be3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_b180 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_5ad7(__static_fancy_pointer_cast_9be3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_3432 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_5ad7(__static_fancy_pointer_cast_9be3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_e890 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_5ad7(__static_fancy_pointer_cast_9be3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_98de {
    #[inline]
    pub unsafe fn __Cr_op_inc_cfe69(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_5ad7(__static_fancy_pointer_cast_9be3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_34c1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_5ad7(__static_fancy_pointer_cast_9be3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_3813 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_5ad7(__static_fancy_pointer_cast_9be3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_da91 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_5ad7(__static_fancy_pointer_cast_9be3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_a6cf {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __static_fancy_pointer_cast_3b7c(__tree_prev_iter_93fe((*this).__ptr_));
        this
    }
}

#[inline]
pub unsafe fn op_eq___tree_iterator_f613_ref(__x: __tree_iterator_f613, __y: __tree_iterator_f613) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_34c1_ref(__x: __tree_iterator_34c1, __y: __tree_iterator_34c1) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_3432_ref(__x: __tree_iterator_3432, __y: __tree_iterator_3432) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_bffd_ref(__x: __tree_iterator_bffd, __y: __tree_iterator_bffd) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_da91_ref(__x: __tree_iterator_da91, __y: __tree_iterator_da91) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_e890_ref(__x: __tree_iterator_e890, __y: __tree_iterator_e890) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_b180_ref(__x: __tree_iterator_b180, __y: __tree_iterator_b180) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_0cf1_ref(
    __x: __Cr___tree_iterator_0cf1_e0cf1,
    __y: __Cr___tree_iterator_0cf1_e0cf1,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_a6cf_ref(__x: __tree_iterator_a6cf, __y: __tree_iterator_a6cf) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq(__x: __tree_iterator_0c0b, __y: __tree_iterator_0c0b) -> bool { __x.__ptr_ == __y.__ptr_ }

#[inline]
pub unsafe fn op_eq___tree_iterator_ec79_ref(__x: __tree_iterator_ec79, __y: __tree_iterator_ec79) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_3813_ref(__x: __tree_iterator_3813, __y: __tree_iterator_3813) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_9871_ref(__x: __tree_iterator_9871, __y: __tree_iterator_9871) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_40c8_ref(__x: __tree_iterator_40c8, __y: __tree_iterator_40c8) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_346a_ref(__x: __tree_iterator_346a, __y: __tree_iterator_346a) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_98de_ref(__x: __tree_iterator_98de, __y: __tree_iterator_98de) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___tree_iterator_34c1_ref(__x: __tree_iterator_34c1, __y: __tree_iterator_34c1) -> bool {
    !op_eq___tree_iterator_34c1_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne(__x: __tree_iterator_3432, __y: __tree_iterator_3432) -> bool {
    !op_eq___tree_iterator_3432_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_da91_ref(__x: __tree_iterator_da91, __y: __tree_iterator_da91) -> bool {
    !op_eq___tree_iterator_da91_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_e890_ref(__x: __tree_iterator_e890, __y: __tree_iterator_e890) -> bool {
    !op_eq___tree_iterator_e890_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_b180_ref(__x: __tree_iterator_b180, __y: __tree_iterator_b180) -> bool {
    !op_eq___tree_iterator_b180_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_a6cf_ref(__x: __tree_iterator_a6cf, __y: __tree_iterator_a6cf) -> bool {
    !op_eq___tree_iterator_a6cf_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_3813_ref(__x: __tree_iterator_3813, __y: __tree_iterator_3813) -> bool {
    !op_eq___tree_iterator_3813_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_346a_ref(__x: __tree_iterator_346a, __y: __tree_iterator_346a) -> bool {
    !op_eq___tree_iterator_346a_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_98de_ref(__x: __tree_iterator_98de, __y: __tree_iterator_98de) -> bool {
    !op_eq___tree_iterator_98de_ref(__x, __y)
}

impl __tree_iterator_const_Item_ptr_7124 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_const_Item_ptr_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_77e5(__p) }
    }
}

impl __tree_iterator_const_Type_ptr_52c6 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_const_Type_ptr_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_86e2(__p) }
    }
}

impl __tree_iterator_b180 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node___value_type_fn_Symbol_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_b780(__p) }
    }
}

impl __Cr___tree_iterator_0cf1_a0cf1 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_626b) -> Self { Self { __ptr_: __static_fancy_pointer_cast_2a8d(__p) } }
}

impl __tree_iterator_3432 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_f607) -> Self { Self { __ptr_: __static_fancy_pointer_cast_6e49(__p) } }
}

impl __tree_iterator_e890 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_dac4) -> Self { Self { __ptr_: __static_fancy_pointer_cast_0d9a(__p) } }
}

impl __tree_iterator_346a {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_e233) -> Self { Self { __ptr_: __static_fancy_pointer_cast_fc81(__p) } }
}

impl __tree_iterator_40c8 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_9539) -> Self { Self { __ptr_: __static_fancy_pointer_cast_982d(__p) } }
}

impl __tree_iterator_ec79 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_e12c) -> Self { Self { __ptr_: __static_fancy_pointer_cast_b6c7(__p) } }
}

impl __tree_iterator_29fc {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_ef39) -> Self { Self { __ptr_: __static_fancy_pointer_cast_e7f5(__p) } }
}

impl __tree_iterator_98de {
    #[inline]
    pub unsafe fn __Cr_new___tree_node_7f6d_ptr_2b2a8(__p: *mut __tree_node_7f6d) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_6ff5(__p) }
    }
}

impl __tree_iterator_34c1 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_0a9b) -> Self { Self { __ptr_: __static_fancy_pointer_cast_62c6(__p) } }
}

impl __tree_iterator_846b {
    #[inline]
    pub unsafe fn __Cr_new___tree_node_2ade_ptr_9b925(__p: *mut __tree_node_2ade) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_7678(__p) }
    }
}

impl __tree_iterator_9871 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_5506) -> Self { Self { __ptr_: __static_fancy_pointer_cast_d854(__p) } }
}

impl __tree_iterator_9fe8 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_c194) -> Self { Self { __ptr_: __static_fancy_pointer_cast_044d(__p) } }
}

impl __tree_iterator_f613 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_0463) -> Self { Self { __ptr_: __static_fancy_pointer_cast_b7f2(__p) } }
}

impl __tree_iterator_bffd {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_6fc0) -> Self { Self { __ptr_: __static_fancy_pointer_cast_9ac7(__p) } }
}

impl __tree_iterator_a6cf {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_a8af) -> Self { Self { __ptr_: __static_fancy_pointer_cast_37fb(__p) } }
}

impl __tree_iterator_b06b {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_d861) -> Self { Self { __ptr_: __static_fancy_pointer_cast_ee32(__p) } }
}

impl __tree_iterator_1821 {
    #[inline]
    pub unsafe fn __Cr_new___tree_node_c7d7_ptr_f194c(__p: *mut __tree_node_c7d7) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_6e01(__p) }
    }
}

impl __tree_iterator_3813 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_087f) -> Self { Self { __ptr_: __static_fancy_pointer_cast_b992(__p) } }
}

impl __Cr___tree_iterator_0cf1_e0cf1 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_154f) -> Self { Self { __ptr_: __static_fancy_pointer_cast_2388(__p) } }
}

impl __tree_iterator_2608 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_ebfa) -> Self { Self { __ptr_: __static_fancy_pointer_cast_7a47(__p) } }
}

impl __tree_iterator_0c0b {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_db3d) -> Self { Self { __ptr_: __static_fancy_pointer_cast_29f0(__p) } }
}

impl __tree_iterator_8cab {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_81d5) -> Self { Self { __ptr_: __static_fancy_pointer_cast_9a79(__p) } }
}

impl __tree_iterator_00c8 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_327a) -> Self { Self { __ptr_: __static_fancy_pointer_cast_0fee(__p) } }
}

impl __tree_iterator_da91 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_4225) -> Self { Self { __ptr_: __static_fancy_pointer_cast_fd87(__p) } }
}

impl __tree_iterator_1bd3 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_c5c5) -> Self { Self { __ptr_: __static_fancy_pointer_cast_bb19(__p) } }
}

impl __tree_iterator_string_d3f1 {
    #[inline]
    pub unsafe fn __Cr_new___tree_node_string_void_ptr_ptr_f54eb(__p: *mut __tree_node_string_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_736c(__p) }
    }
}

impl __tree_iterator_CppInclude_d1b0 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_CppInclude_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_efdf(__p) }
    }
}

impl __tree_iterator_SourceId_d191 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_SourceId_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_96d9(__p) }
    }
}

impl __tree_iterator_const_Item_ptr_7124 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_const_Type_ptr_52c6 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_b180 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_3432 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_e890 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_346a {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_40c8 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_ec79 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_98de {
    #[inline]
    pub unsafe fn __Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_1c99d(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_34c1 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_9871 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_f613 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_bffd {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_a6cf {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_3813 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __Cr___tree_iterator_0cf1_e0cf1 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_0c0b {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_da91 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_string_d3f1 {
    #[inline]
    pub unsafe fn __Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_4a4ed(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_SourceId_d191 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_b180 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node___value_type_fn_Symbol_void_ptr {
        __static_fancy_pointer_cast_389d((*this).__ptr_)
    }
}

impl __Cr___tree_iterator_0cf1_a0cf1 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_626b {
        __static_fancy_pointer_cast_94c8((*this).__ptr_)
    }
}

impl __tree_iterator_3432 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_f607 {
        __static_fancy_pointer_cast_cf10((*this).__ptr_)
    }
}

impl __tree_iterator_e890 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_dac4 {
        __static_fancy_pointer_cast_131b((*this).__ptr_)
    }
}

impl __tree_iterator_346a {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_e233 {
        __static_fancy_pointer_cast_cc96((*this).__ptr_)
    }
}

impl __tree_iterator_40c8 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_9539 {
        __static_fancy_pointer_cast_937e((*this).__ptr_)
    }
}

impl __tree_iterator_ec79 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_e12c {
        __static_fancy_pointer_cast_b73c((*this).__ptr_)
    }
}

impl __tree_iterator_98de {
    #[inline]
    pub unsafe fn __Cr___get_np_const_08f10(this: *const Self) -> *mut __tree_node_7f6d {
        __static_fancy_pointer_cast_24de((*this).__ptr_)
    }
}

impl __tree_iterator_34c1 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_0a9b {
        __static_fancy_pointer_cast_1a7b((*this).__ptr_)
    }
}

impl __tree_iterator_846b {
    #[inline]
    pub unsafe fn __Cr___get_np_const_c9c9e(this: *const Self) -> *mut __tree_node_2ade {
        __static_fancy_pointer_cast_eec9((*this).__ptr_)
    }
}

impl __tree_iterator_9871 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_5506 {
        __static_fancy_pointer_cast_49cd((*this).__ptr_)
    }
}

impl __tree_iterator_f613 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_0463 {
        __static_fancy_pointer_cast_cd0a((*this).__ptr_)
    }
}

impl __tree_iterator_bffd {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_6fc0 {
        __static_fancy_pointer_cast_73ec((*this).__ptr_)
    }
}

impl __tree_iterator_a6cf {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_a8af {
        __static_fancy_pointer_cast_5879((*this).__ptr_)
    }
}

impl __tree_iterator_b06b {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_d861 {
        __static_fancy_pointer_cast_6fc3((*this).__ptr_)
    }
}

impl __tree_iterator_1821 {
    #[inline]
    pub unsafe fn __Cr___get_np_const_1795c(this: *const Self) -> *mut __tree_node_c7d7 {
        __static_fancy_pointer_cast_ec1b((*this).__ptr_)
    }
}

impl __tree_iterator_3813 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_087f {
        __static_fancy_pointer_cast_6c3a((*this).__ptr_)
    }
}

impl __Cr___tree_iterator_0cf1_e0cf1 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_154f {
        __static_fancy_pointer_cast_4814((*this).__ptr_)
    }
}

impl __tree_iterator_2608 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_ebfa {
        __static_fancy_pointer_cast_1a27((*this).__ptr_)
    }
}

impl __tree_iterator_0c0b {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_db3d {
        __static_fancy_pointer_cast_3d9b((*this).__ptr_)
    }
}

impl __tree_iterator_8cab {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_81d5 {
        __static_fancy_pointer_cast_f740((*this).__ptr_)
    }
}

impl __tree_iterator_00c8 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_327a {
        __static_fancy_pointer_cast_5b47((*this).__ptr_)
    }
}

impl __tree_iterator_da91 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_4225 {
        __static_fancy_pointer_cast_76ad((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_const_Item_ptr_8a12 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_const_Type_ptr_01d5 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_7228 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_723c {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_398a {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_aed7 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_22d6 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_2344 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_78d3 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_CppInclude_d6fb {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_SourceId_0310 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_const_iterator_const_Item_ptr_8a12 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_const_Item_ptr_7124) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_const_Type_ptr_01d5 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_const_Type_ptr_52c6) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_2344 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_3813) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_78d3 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_1bd3) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_string_3d7e {
    #[inline]
    pub unsafe fn __Cr_new___tree_iterator_string_d3f1_49ad2(__p: __tree_iterator_string_d3f1) -> Self {
        Self { __ptr_: __p.__ptr_ }
    }
}

impl __tree_const_iterator_CppInclude_d6fb {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_CppInclude_d1b0) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_SourceId_0310 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_SourceId_d191) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_const_Item_ptr_8a12 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const *const Item {
        __tree_node_const_Item_ptr_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_const_Type_ptr_01d5 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const *const Type {
        __tree_node_const_Type_ptr_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_7228 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_8989 {
        __tree_node_dac4::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_723c {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_ab2a {
        __tree_node_ef39::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_398a {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_LocalValue {
        __tree_node_c194::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_aed7 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_VisitResult {
        __tree_node_d861::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_22d6 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_JsonValue {
        __tree_node_c7d7::__Cr___get_value_4c9ba(Self::__get_np(this))
    }
}

impl __tree_const_iterator_2344 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_4759 {
        __tree_node_087f::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_string_3d7e {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_bf66b(this: *const Self) -> *const string {
        __tree_node_string_void_ptr::__Cr___get_value_cbe4f(Self::__Cr___get_np_const_18fb4(this))
    }
}

impl __tree_const_iterator_CppInclude_d6fb {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const CppInclude {
        __tree_node_CppInclude_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_SourceId_0310 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const SourceId {
        __tree_node_SourceId_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_const_Item_ptr_8a12 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_5ad7(__static_fancy_pointer_cast_9be3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_const_Type_ptr_01d5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_5ad7(__static_fancy_pointer_cast_9be3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_398a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_5ad7(__static_fancy_pointer_cast_9be3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_22d6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_5ad7(__static_fancy_pointer_cast_9be3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_string_3d7e {
    #[inline]
    pub unsafe fn __Cr_op_inc_67b08(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_5ad7(__static_fancy_pointer_cast_9be3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_CppInclude_d6fb {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_5ad7(__static_fancy_pointer_cast_9be3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_SourceId_0310 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_5ad7(__static_fancy_pointer_cast_9be3((*this).__ptr_));
        this
    }
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_398a_ref(
    __x: __tree_const_iterator_398a,
    __y: __tree_const_iterator_398a,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_7228_ref(
    __x: __tree_const_iterator_7228,
    __y: __tree_const_iterator_7228,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_const_Item_ptr_8a12_ref(
    __x: __tree_const_iterator_const_Item_ptr_8a12,
    __y: __tree_const_iterator_const_Item_ptr_8a12,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_22d6_ref(
    __x: __tree_const_iterator_22d6,
    __y: __tree_const_iterator_22d6,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_const_Type_ptr_01d5_ref(
    __x: __tree_const_iterator_const_Type_ptr_01d5,
    __y: __tree_const_iterator_const_Type_ptr_01d5,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_SourceId_0310_ref(
    __x: __tree_const_iterator_SourceId_0310,
    __y: __tree_const_iterator_SourceId_0310,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_CppInclude_d6fb_ref(
    __x: __tree_const_iterator_CppInclude_d6fb,
    __y: __tree_const_iterator_CppInclude_d6fb,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_string_3d7e_ref(
    __x: __tree_const_iterator_string_3d7e,
    __y: __tree_const_iterator_string_3d7e,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_723c_ref(
    __x: __tree_const_iterator_723c,
    __y: __tree_const_iterator_723c,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_aed7_ref(
    __x: __tree_const_iterator_aed7,
    __y: __tree_const_iterator_aed7,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_4a92_ref(
    __x: __tree_const_iterator_4a92,
    __y: __tree_const_iterator_4a92,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_398a_ref(
    __x: __tree_const_iterator_398a,
    __y: __tree_const_iterator_398a,
) -> bool {
    !op_eq___tree_const_iterator_398a_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_const_Item_ptr_8a12_ref(
    __x: __tree_const_iterator_const_Item_ptr_8a12,
    __y: __tree_const_iterator_const_Item_ptr_8a12,
) -> bool {
    !op_eq___tree_const_iterator_const_Item_ptr_8a12_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_22d6_ref(
    __x: __tree_const_iterator_22d6,
    __y: __tree_const_iterator_22d6,
) -> bool {
    !op_eq___tree_const_iterator_22d6_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_const_Type_ptr_01d5_ref(
    __x: __tree_const_iterator_const_Type_ptr_01d5,
    __y: __tree_const_iterator_const_Type_ptr_01d5,
) -> bool {
    !op_eq___tree_const_iterator_const_Type_ptr_01d5_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_SourceId_0310_ref(
    __x: __tree_const_iterator_SourceId_0310,
    __y: __tree_const_iterator_SourceId_0310,
) -> bool {
    !op_eq___tree_const_iterator_SourceId_0310_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_CppInclude_d6fb_ref(
    __x: __tree_const_iterator_CppInclude_d6fb,
    __y: __tree_const_iterator_CppInclude_d6fb,
) -> bool {
    !op_eq___tree_const_iterator_CppInclude_d6fb_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_string_3d7e_ref(
    __x: __tree_const_iterator_string_3d7e,
    __y: __tree_const_iterator_string_3d7e,
) -> bool {
    !op_eq___tree_const_iterator_string_3d7e_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_aed7_ref(
    __x: __tree_const_iterator_aed7,
    __y: __tree_const_iterator_aed7,
) -> bool {
    !op_eq___tree_const_iterator_aed7_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_4a92_ref(
    __x: __tree_const_iterator_4a92,
    __y: __tree_const_iterator_4a92,
) -> bool {
    !op_eq___tree_const_iterator_4a92_ref(__x, __y)
}

impl __tree_const_iterator_7228 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_dac4) -> Self { Self { __ptr_: __static_fancy_pointer_cast_0d9a(__p) } }
}

impl __tree_const_iterator_723c {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_ef39) -> Self { Self { __ptr_: __static_fancy_pointer_cast_e7f5(__p) } }
}

impl __tree_const_iterator_4a92 {
    #[inline]
    pub unsafe fn __Cr_new___tree_node_7f6d_ptr_45ae3(__p: *mut __tree_node_7f6d) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_6ff5(__p) }
    }
}

impl __tree_const_iterator_aed7 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_d861) -> Self { Self { __ptr_: __static_fancy_pointer_cast_ee32(__p) } }
}

impl __tree_const_iterator_22d6 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_c7d7) -> Self { Self { __ptr_: __static_fancy_pointer_cast_6e01(__p) } }
}

impl __tree_const_iterator_string_3d7e {
    #[inline]
    pub unsafe fn __Cr_new___tree_node_string_void_ptr_ptr_bdc51(__p: *mut __tree_node_string_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_736c(__p) }
    }
}

impl __tree_const_iterator_const_Type_ptr_01d5 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_de0b(__p) }
    }
}

impl __tree_const_iterator_7228 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_de0b(__p) }
    }
}

impl __tree_const_iterator_723c {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_de0b(__p) }
    }
}

impl __tree_const_iterator_4a92 {
    #[inline]
    pub unsafe fn __Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_9f381(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_de0b(__p) }
    }
}

impl __tree_const_iterator_398a {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_end_node___tree_node_base_void_ptr_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_de0b(__p) }
    }
}

impl __tree_const_iterator_aed7 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_de0b(__p) }
    }
}

impl __tree_const_iterator_22d6 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_de0b(__p) }
    }
}

impl __tree_const_iterator_string_3d7e {
    #[inline]
    pub unsafe fn __Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_f4e69(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_de0b(__p) }
    }
}

impl __tree_const_iterator_CppInclude_d6fb {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_de0b(__p) }
    }
}

impl __tree_const_iterator_const_Item_ptr_8a12 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_const_Item_ptr_void_ptr {
        __static_fancy_pointer_cast_d4db((*this).__ptr_)
    }
}

impl __tree_const_iterator_const_Type_ptr_01d5 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_const_Type_ptr_void_ptr {
        __static_fancy_pointer_cast_f272((*this).__ptr_)
    }
}

impl __tree_const_iterator_7228 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_dac4 {
        __static_fancy_pointer_cast_131b((*this).__ptr_)
    }
}

impl __tree_const_iterator_723c {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_ef39 {
        __static_fancy_pointer_cast_16bb((*this).__ptr_)
    }
}

impl __tree_const_iterator_398a {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_c194 {
        __static_fancy_pointer_cast_7ec7((*this).__ptr_)
    }
}

impl __tree_const_iterator_aed7 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_d861 {
        __static_fancy_pointer_cast_6fc3((*this).__ptr_)
    }
}

impl __tree_const_iterator_22d6 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_c7d7 {
        __static_fancy_pointer_cast_ec1b((*this).__ptr_)
    }
}

impl __tree_const_iterator_2344 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_087f {
        __static_fancy_pointer_cast_6c3a((*this).__ptr_)
    }
}

impl __tree_const_iterator_string_3d7e {
    #[inline]
    pub unsafe fn __Cr___get_np_const_18fb4(this: *const Self) -> *mut __tree_node_string_void_ptr {
        __static_fancy_pointer_cast_0cd5((*this).__ptr_)
    }
}

impl __tree_const_iterator_CppInclude_d6fb {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_CppInclude_void_ptr {
        __static_fancy_pointer_cast_959e((*this).__ptr_)
    }
}

impl __tree_const_iterator_SourceId_0310 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_SourceId_void_ptr {
        __static_fancy_pointer_cast_02eb((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_Item_ptr_9199 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_const_Item_ptr_9199 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_const_Item_ptr_9199) { __tree_const_Item_ptr_9199::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_Type_ptr_5ef6 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_const_Type_ptr_5ef6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_const_Type_ptr_5ef6) { __tree_const_Type_ptr_5ef6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e16a {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_e16a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_e16a) { __tree_e16a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_34ed {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_34ed {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_34ed) { __tree_34ed::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_ef20 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_ef20 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_ef20) { __tree_ef20::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d4a6 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_d4a6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_d4a6) { __tree_d4a6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d938 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_d938 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_d938) { __tree_d938::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b174 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_b174 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_b174) { __tree_b174::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0a60 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_0a60 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_0a60) { __tree_0a60::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_77e3 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_77e3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_77e3) { __tree_77e3::dtor(this) }
}

impl rt::Destroy for __tree_2d39 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_2d39) { __tree_2d39::__Cr_dtor_569d5(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_336d {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_336d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_336d) { __tree_336d::dtor(this) }
}

impl rt::Destroy for __tree_6eee {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_6eee) { __tree_6eee::__Cr_dtor_a95f6(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d516 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_d516 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_d516) { __tree_d516::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4121 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_4121 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_4121) { __tree_4121::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5261 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_5261 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_5261) { __tree_5261::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_87d0 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_87d0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_87d0) { __tree_87d0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1524 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_1524 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_1524) { __tree_1524::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1b91 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_1b91 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_1b91) { __tree_1b91::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5310 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_5310 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_5310) { __tree_5310::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4ebd {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_4ebd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_4ebd) { __tree_4ebd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_07ad {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_07ad {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_07ad) { __tree_07ad::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d7a3 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_d7a3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_d7a3) { __tree_d7a3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7288 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_7288 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_7288) { __tree_7288::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_789d {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_789d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_789d) { __tree_789d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_31fe {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_31fe {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_31fe) { __tree_31fe::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1cc0 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_1cc0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_1cc0) { __tree_1cc0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_a362 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_a362 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_a362) { __tree_a362::dtor(this) }
}

impl rt::Destroy for __tree_string_f36e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_string_f36e) { __tree_string_f36e::__Cr_dtor_4c8de(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_CppInclude_ab2b {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_CppInclude_ab2b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_CppInclude_ab2b) { __tree_CppInclude_ab2b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_SourceId_020c {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __tree_SourceId_020c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree_SourceId_020c) { __tree_SourceId_020c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_SourcePosition_9a22 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl __tree_const_Item_ptr_9199 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_e16a {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_34ed {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_ef20 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_d938 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_b174 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_0a60 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_77e3 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr___end_node_6c6b1(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_336d {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn __Cr___end_node_c7f63(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_d516 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_4121 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_5261 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_87d0 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_1524 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_1b91 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr___end_node_90d67(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_4ebd {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_07ad {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_d7a3 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_7288 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_789d {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_31fe {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_1cc0 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_a362 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr___end_node_4a7db(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_CppInclude_ab2b {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_SourceId_020c {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_const_Item_ptr_9199 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_e16a {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_34ed {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_ef20 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_d938 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_b174 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_0a60 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_77e3 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_336d {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_d516 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_4121 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_5261 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_87d0 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_1524 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_1b91 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr___end_node_const_5ecae(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_4ebd {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_07ad {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_d7a3 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_7288 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_789d {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_31fe {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_1cc0 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_a362 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_CppInclude_ab2b {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_SourceId_020c {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_SourcePosition_9a22 {
    #[inline]
    pub unsafe fn __end_node(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_const_Item_ptr_9199 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_299f { this as *mut allocator_299f }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_cbad { this as *mut allocator_cbad }
}

impl __tree_e16a {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_574c { this as *mut allocator_574c }
}

impl __tree_34ed {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_143e { this as *mut allocator_143e }
}

impl __tree_ef20 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_59ae { this as *mut allocator_59ae }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_4721 { this as *mut allocator_4721 }
}

impl __tree_d938 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_c36b { this as *mut allocator_c36b }
}

impl __tree_b174 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_9528 { this as *mut allocator_9528 }
}

impl __tree_0a60 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_200e { this as *mut allocator_200e }
}

impl __tree_77e3 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_9929 { this as *mut allocator_9929 }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr___node_alloc_7748c(this: *mut Self) -> *mut allocator_3c13 { this as *mut allocator_3c13 }
}

impl __tree_336d {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_8968 { this as *mut allocator_8968 }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn __Cr___node_alloc_bc0db(this: *mut Self) -> *mut allocator_28b7 { this as *mut allocator_28b7 }
}

impl __tree_d516 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_eb67 { this as *mut allocator_eb67 }
}

impl __tree_4121 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_f9d7 { this as *mut allocator_f9d7 }
}

impl __tree_5261 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_3112 { this as *mut allocator_3112 }
}

impl __tree_87d0 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_4b7e { this as *mut allocator_4b7e }
}

impl __tree_1524 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_e28e { this as *mut allocator_e28e }
}

impl __tree_1b91 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_b8d9 { this as *mut allocator_b8d9 }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr___node_alloc_4f597(this: *mut Self) -> *mut allocator_4e6e { this as *mut allocator_4e6e }
}

impl __tree_4ebd {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_fda3 { this as *mut allocator_fda3 }
}

impl __tree_07ad {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_cbf4 { this as *mut allocator_cbf4 }
}

impl __tree_d7a3 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_293a { this as *mut allocator_293a }
}

impl __tree_7288 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_5e07 { this as *mut allocator_5e07 }
}

impl __tree_789d {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_d43d { this as *mut allocator_d43d }
}

impl __tree_31fe {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_4da8 { this as *mut allocator_4da8 }
}

impl __tree_1cc0 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_3a15 { this as *mut allocator_3a15 }
}

impl __tree_a362 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_6006 { this as *mut allocator_6006 }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr___node_alloc_08309(this: *mut Self) -> *mut allocator___tree_node_string_void_ptr {
        this as *mut allocator___tree_node_string_void_ptr
    }
}

impl __tree_CppInclude_ab2b {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_CppInclude_void_ptr {
        this as *mut allocator___tree_node_CppInclude_void_ptr
    }
}

impl __tree_SourceId_020c {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_SourceId_void_ptr {
        this as *mut allocator___tree_node_SourceId_void_ptr
    }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn __node_alloc_const(this: *const Self) -> *const allocator_cbad { this as *const allocator_cbad }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr___node_alloc_const_58fd7(this: *const Self) -> *const allocator_3c13 {
        this as *const allocator_3c13
    }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_34ed {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr_size_const_b1bb7(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr_size_const_032f5(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr_size_const_33f98(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_const_Item_ptr_9199 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_const_Item_ptr { this as *mut less_const_Item_ptr }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut TypeLess { this as *mut TypeLess }
}

impl __tree_e16a {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_fn_pair_const_fn_Symbol_less_fn {
        this as *mut __map_value_compare_fn_pair_const_fn_Symbol_less_fn
    }
}

impl __tree_34ed {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_060f { this as *mut __map_value_compare_060f }
}

impl __tree_ef20 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_i32_a760 {
        this as *mut __map_value_compare_i32_a760
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_b5f7 {
        this as *mut __map_value_compare_string_b5f7
    }
}

impl __tree_d938 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_538b {
        this as *mut __map_value_compare_string_538b
    }
}

impl __tree_b174 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_29c7 {
        this as *mut __map_value_compare_string_29c7
    }
}

impl __tree_0a60 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_8eef {
        this as *mut __map_value_compare_string_8eef
    }
}

impl __tree_77e3 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_fdd5 {
        this as *mut __map_value_compare_string_fdd5
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr_value_comp_8db23(this: *mut Self) -> *mut __map_value_compare_string_a718 {
        this as *mut __map_value_compare_string_a718
    }
}

impl __tree_336d {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_00d1 {
        this as *mut __map_value_compare_string_00d1
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn __Cr_value_comp_18ef8(this: *mut Self) -> *mut __map_value_compare_string_5332 {
        this as *mut __map_value_compare_string_5332
    }
}

impl __tree_d516 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_344c {
        this as *mut __map_value_compare_string_344c
    }
}

impl __tree_4121 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_8ea6 {
        this as *mut __map_value_compare_string_8ea6
    }
}

impl __tree_5261 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_8353 {
        this as *mut __map_value_compare_string_8353
    }
}

impl __tree_87d0 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_e320 {
        this as *mut __map_value_compare_string_e320
    }
}

impl __tree_1524 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_8db9 {
        this as *mut __map_value_compare_string_8db9
    }
}

impl __tree_1b91 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_2702 {
        this as *mut __map_value_compare_string_2702
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr_value_comp_6b43d(this: *mut Self) -> *mut __map_value_compare_string_ece2 {
        this as *mut __map_value_compare_string_ece2
    }
}

impl __tree_4ebd {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_4726 { this as *mut __map_value_compare_4726 }
}

impl __tree_07ad {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_73dc { this as *mut __map_value_compare_73dc }
}

impl __tree_d7a3 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_SourceId_c94c {
        this as *mut __map_value_compare_SourceId_c94c
    }
}

impl __tree_7288 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_SourceId_a540 {
        this as *mut __map_value_compare_SourceId_a540
    }
}

impl __tree_789d {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_SourceId_7336 {
        this as *mut __map_value_compare_SourceId_7336
    }
}

impl __tree_31fe {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_SourceId_ec9d {
        this as *mut __map_value_compare_SourceId_ec9d
    }
}

impl __tree_1cc0 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_SourceId_9b0e {
        this as *mut __map_value_compare_SourceId_9b0e
    }
}

impl __tree_a362 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_pair_TorqueMacro_ptr_SourceId {
        this as *mut less_pair_TorqueMacro_ptr_SourceId
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr_value_comp_e2231(this: *mut Self) -> *mut less_string { this as *mut less_string }
}

impl __tree_CppInclude_ab2b {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_CppInclude { this as *mut less_CppInclude }
}

impl __tree_SourceId_020c {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_SourceId { this as *mut less_SourceId }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const TypeLess { this as *const TypeLess }
}

impl __tree_b174 {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const __map_value_compare_string_29c7 {
        this as *const __map_value_compare_string_29c7
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr_value_comp_const_4cdf8(this: *const Self) -> *const __map_value_compare_string_a718 {
        this as *const __map_value_compare_string_a718
    }
}

impl __tree_SourceId_020c {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const less_SourceId { this as *const less_SourceId }
}

impl __tree_const_Item_ptr_9199 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_const_Item_ptr_void_ptr {
        __static_fancy_pointer_cast_4e9d((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_const_Type_ptr_void_ptr {
        __static_fancy_pointer_cast_2d83((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_e16a {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node___value_type_fn_Symbol_void_ptr {
        __static_fancy_pointer_cast_ab37((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_34ed {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_626b {
        __static_fancy_pointer_cast_a31c((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_ef20 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_f607 {
        __static_fancy_pointer_cast_579d((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_dac4 {
        __static_fancy_pointer_cast_2a02((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_d938 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_e233 {
        __static_fancy_pointer_cast_e204((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_b174 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_9539 {
        __static_fancy_pointer_cast_a832((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_0a60 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_e12c {
        __static_fancy_pointer_cast_054e((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_77e3 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_ef39 {
        __static_fancy_pointer_cast_0302((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_336d {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_0a9b {
        __static_fancy_pointer_cast_3759((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_d516 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_5506 {
        __static_fancy_pointer_cast_0016((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_4121 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_c194 {
        __static_fancy_pointer_cast_189c((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_5261 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_0463 {
        __static_fancy_pointer_cast_12cb((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_87d0 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_6fc0 {
        __static_fancy_pointer_cast_7a7e((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_1524 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_a8af {
        __static_fancy_pointer_cast_c660((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_1b91 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_d861 {
        __static_fancy_pointer_cast_03ee((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr___root_const_46558(this: *const Self) -> *mut __tree_node_c7d7 {
        __static_fancy_pointer_cast_eddd((*Self::__Cr___end_node_const_5ecae(this)).__left_)
    }
}

impl __tree_4ebd {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_087f {
        __static_fancy_pointer_cast_26aa((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_07ad {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_154f {
        __static_fancy_pointer_cast_1188((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_d7a3 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_ebfa {
        __static_fancy_pointer_cast_4a0a((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_7288 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_db3d {
        __static_fancy_pointer_cast_3a8d((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_789d {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_81d5 {
        __static_fancy_pointer_cast_d933((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_31fe {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_327a {
        __static_fancy_pointer_cast_7c58((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_1cc0 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_4225 {
        __static_fancy_pointer_cast_306b((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_a362 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_c5c5 {
        __static_fancy_pointer_cast_63c2((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_CppInclude_ab2b {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_CppInclude_void_ptr {
        __static_fancy_pointer_cast_043c((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_SourceId_020c {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_SourceId_void_ptr {
        __static_fancy_pointer_cast_083a((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_SourcePosition_9a22 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_SourcePosition_void_ptr {
        __static_fancy_pointer_cast_71b5((*Self::__end_node(this)).__left_)
    }
}

impl __tree_const_Item_ptr_9199 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_e16a {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_34ed {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_d938 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_b174 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_0a60 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_77e3 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr___root_ptr_const_22035(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__Cr___end_node_const_f5cb5(this)).__left_
    }
}

impl __tree_336d {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn __Cr___root_ptr_const_cdbac(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__Cr___end_node_const_196a4(this)).__left_
    }
}

impl __tree_d516 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_4121 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_5261 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_87d0 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_1524 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_1b91 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr___root_ptr_const_1c361(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__Cr___end_node_const_5ecae(this)).__left_
    }
}

impl __tree_4ebd {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_07ad {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_d7a3 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_7288 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_789d {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_31fe {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_1cc0 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_a362 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr___root_ptr_const_7ab65(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__Cr___end_node_const_21a4c(this)).__left_
    }
}

impl __tree_CppInclude_ab2b {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_SourceId_020c {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_const_Item_ptr_9199 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_const_Item_ptr) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: TypeLess) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_e16a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_fn_pair_const_fn_Symbol_less_fn) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_34ed {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_060f) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_ef20 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_i32_a760) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_b5f7) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_d938 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_538b) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_b174 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_29c7) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_0a60 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_8eef) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_77e3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_fdd5) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr_ctor___map_value_compare_string_a718_ref_77f25(
        this: *mut Self,
        __comp: __map_value_compare_string_a718,
    ) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__Cr___end_node_6c6b1(this);
    }
}

impl __tree_336d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_00d1) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn __Cr_ctor___map_value_compare_string_5332_ref_a6c6d(
        this: *mut Self,
        __comp: __map_value_compare_string_5332,
    ) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__Cr___end_node_c7f63(this);
    }
}

impl __tree_d516 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_344c) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_4121 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_8ea6) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_5261 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_8353) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_87d0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_e320) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_1524 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_8db9) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_1b91 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_2702) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn ctor___map_value_compare_string_ece2_ref(this: *mut Self, __comp: __map_value_compare_string_ece2) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__Cr___end_node_90d67(this);
    }
}

impl __tree_4ebd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_4726) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_07ad {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_73dc) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_d7a3 {
    #[inline]
    pub unsafe fn ctor___map_value_compare_SourceId_c94c_ref(
        this: *mut Self,
        __comp: __map_value_compare_SourceId_c94c,
    ) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_7288 {
    #[inline]
    pub unsafe fn ctor___map_value_compare_SourceId_a540_ref(
        this: *mut Self,
        __comp: __map_value_compare_SourceId_a540,
    ) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_789d {
    #[inline]
    pub unsafe fn ctor___map_value_compare_SourceId_7336_ref(
        this: *mut Self,
        __comp: __map_value_compare_SourceId_7336,
    ) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_31fe {
    #[inline]
    pub unsafe fn ctor___map_value_compare_SourceId_ec9d_ref(
        this: *mut Self,
        __comp: __map_value_compare_SourceId_ec9d,
    ) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_1cc0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_SourceId_9b0e) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_a362 {
    #[inline]
    pub unsafe fn ctor_less_pair_TorqueMacro_ptr_SourceId_ref(
        this: *mut Self,
        __comp: less_pair_TorqueMacro_ptr_SourceId,
    ) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr_ctor_less_string_ref_c5c1a(this: *mut Self, __comp: less_string) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__Cr___end_node_4a7db(this);
    }
}

impl __tree_CppInclude_ab2b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_CppInclude) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_SourceId_020c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_SourceId) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign(this, __t, rt::zeroed!(true_type));
        this
    }
}

impl __tree_7288 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign(this, __t, rt::zeroed!(true_type));
        this
    }
}

impl __tree_789d {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign(this, __t, rt::zeroed!(true_type));
        this
    }
}

impl __tree_const_Item_ptr_9199 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_e16a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_34ed {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_ef20 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_d938 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_b174 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_0a60 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_77e3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_336d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_d516 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_4121 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_5261 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_87d0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_1524 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_1b91 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__Cr___root_const_46558(this)); }
}

impl __tree_4ebd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_07ad {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_d7a3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_7288 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_789d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_31fe {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_1cc0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_a362 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_CppInclude_ab2b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_SourceId_020c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_SourcePosition_9a22 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_const_Item_ptr_9199 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_const_Item_ptr_7124 {
        __tree_iterator_const_Item_ptr_7124::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            (*this).__begin_node_,
        )
    }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_const_Type_ptr_52c6 {
        __tree_iterator_const_Type_ptr_52c6::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            (*this).__begin_node_,
        )
    }
}

impl __tree_e16a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_b180 {
        __tree_iterator_b180::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_ef20 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_3432 {
        __tree_iterator_3432::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_e890 {
        __tree_iterator_e890::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr_begin_f7aed(this: *mut Self) -> __tree_iterator_98de {
        __tree_iterator_98de::__Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_1c99d((*this).__begin_node_)
    }
}

impl __tree_336d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_34c1 {
        __tree_iterator_34c1::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_1524 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_a6cf {
        __tree_iterator_a6cf::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_4ebd {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_3813 {
        __tree_iterator_3813::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_1cc0 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_da91 {
        __tree_iterator_da91::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr_begin_a5b9a(this: *mut Self) -> __tree_iterator_string_d3f1 {
        __tree_iterator_string_d3f1::__Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_4a4ed(
            (*this).__begin_node_,
        )
    }
}

impl __tree_SourceId_020c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_SourceId_d191 {
        __tree_iterator_SourceId_d191::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_const_Type_ptr_01d5 {
        __tree_const_iterator_const_Type_ptr_01d5::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            (*this).__begin_node_,
        )
    }
}

impl __tree_4121 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_398a {
        __tree_const_iterator_398a::new((*this).__begin_node_)
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_22d6 {
        __tree_const_iterator_22d6::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_CppInclude_ab2b {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_CppInclude_d6fb {
        __tree_const_iterator_CppInclude_d6fb::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            (*this).__begin_node_,
        )
    }
}

impl __tree_const_Item_ptr_9199 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_const_Item_ptr_7124 {
        __tree_iterator_const_Item_ptr_7124::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(
            this,
        ))
    }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_const_Type_ptr_52c6 {
        __tree_iterator_const_Type_ptr_52c6::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(
            this,
        ))
    }
}

impl __tree_e16a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_b180 {
        __tree_iterator_b180::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_ef20 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_3432 {
        __tree_iterator_3432::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_e890 {
        __tree_iterator_e890::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_d938 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_346a {
        __tree_iterator_346a::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_b174 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_40c8 {
        __tree_iterator_40c8::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_0a60 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_ec79 {
        __tree_iterator_ec79::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr_end_cdb6b(this: *mut Self) -> __tree_iterator_98de {
        __tree_iterator_98de::__Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_1c99d(
            Self::__Cr___end_node_6c6b1(this),
        )
    }
}

impl __tree_336d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_34c1 {
        __tree_iterator_34c1::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_d516 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_9871 {
        __tree_iterator_9871::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_5261 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_f613 {
        __tree_iterator_f613::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_87d0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_bffd {
        __tree_iterator_bffd::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_1524 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_a6cf {
        __tree_iterator_a6cf::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_4ebd {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_3813 {
        __tree_iterator_3813::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_07ad {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __Cr___tree_iterator_0cf1_e0cf1 {
        __Cr___tree_iterator_0cf1_e0cf1::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_7288 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_0c0b {
        __tree_iterator_0c0b::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_1cc0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_da91 {
        __tree_iterator_da91::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr_end_45ed2(this: *mut Self) -> __tree_iterator_string_d3f1 {
        __tree_iterator_string_d3f1::__Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_4a4ed(
            Self::__Cr___end_node_4a7db(this),
        )
    }
}

impl __tree_SourceId_020c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_SourceId_d191 {
        __tree_iterator_SourceId_d191::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_const_Type_ptr_01d5 {
        __tree_const_iterator_const_Type_ptr_01d5::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__end_node_const(this),
        )
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_7228 {
        __tree_const_iterator_7228::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_77e3 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_723c {
        __tree_const_iterator_723c::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_4a92 {
        __tree_const_iterator_4a92::__Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_9f381(
            Self::__Cr___end_node_const_f5cb5(this),
        )
    }
}

impl __tree_4121 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_398a {
        __tree_const_iterator_398a::new(Self::__end_node_const(this))
    }
}

impl __tree_1b91 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_aed7 {
        __tree_const_iterator_aed7::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_22d6 {
        __tree_const_iterator_22d6::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__Cr___end_node_const_5ecae(this),
        )
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr_end_const_76506(this: *const Self) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_f4e69(
            Self::__Cr___end_node_const_21a4c(this),
        )
    }
}

impl __tree_CppInclude_ab2b {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_CppInclude_d6fb {
        __tree_const_iterator_CppInclude_d6fb::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__end_node_const(this),
        )
    }
}

impl __tree_const_Item_ptr_9199 {
    #[inline]
    pub unsafe fn __emplace_unique_const_Item_ptr(this: *mut Self, __args: *mut *const Item) -> pair_3732 {
        __try_key_extraction_const_Item_ptr_a0de(
            __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1078 { this_: this },
            __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn __emplace_unique_const_Type_ptr(this: *mut Self, __args: *mut *const Type) -> pair_4677 {
        __try_key_extraction_const_Type_ptr_8fc7(
            __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1078 { this_: this },
            __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1090 { this_: this },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_Type_ptr_ref(this: *mut Self, __args: *const *const Type) -> pair_4677 {
        __try_key_extraction_const_Type_ptr_eea4(
            __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1078 { this_: this },
            __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_e16a {
    #[inline]
    pub unsafe fn __emplace_unique_65a4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_fn_ref,
        __args_3: *mut tuple,
    ) -> pair_3ef2 {
        __try_key_extraction_fn_Lambda_Lambda_d032(
            __tree_e16a___emplace_unique_65a4_Lambda_1078 { this_: this },
            __tree_e16a___emplace_unique_65a4_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_34ed {
    #[inline]
    pub unsafe fn __emplace_unique_30a0(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_ExternMacro_ptr_ref,
        __args_3: *mut tuple,
    ) -> pair_c991 {
        __try_key_extraction_5f91(
            __tree_34ed___emplace_unique_30a0_Lambda_1078 { this_: this },
            __tree_34ed___emplace_unique_30a0_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn __Cr___emplace_unique_string_ref_const_JsonObject_ptr_string_ref_JsonObject_ptr_ref_1076_97fe5(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut *const JsonObject,
    ) -> pair_c608 {
        __try_key_extraction_string_Lambda_cfee(
            __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1078_6ae8d { this_: this },
            __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1090_a3076 { this_: this },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __Cr___emplace_unique_string_ref_const_JsonObject_ptr_string_ref_JsonObject_ptr_ref_1076_544c1(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut *const JsonObject,
    ) -> pair_c608 {
        __try_key_extraction_string_Lambda_4dd6(
            __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1078_666e6 { this_: this },
            __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1090_eaddc { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_d938 {
    #[inline]
    pub unsafe fn __emplace_unique_e915(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_ebeb {
        __try_key_extraction_string_Lambda_2526(
            __tree_d938___emplace_unique_e915_Lambda_1078 { this_: this },
            __tree_d938___emplace_unique_e915_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_b174 {
    #[inline]
    pub unsafe fn __emplace_unique_93cd(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_121b {
        __try_key_extraction_string_Lambda_b611(
            __tree_b174___emplace_unique_93cd_Lambda_1078 { this_: this },
            __tree_b174___emplace_unique_93cd_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_0a60 {
    #[inline]
    pub unsafe fn __emplace_unique_0d4b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_0490 {
        __try_key_extraction_string_Lambda_8c92(
            __tree_0a60___emplace_unique_0d4b_Lambda_1078 { this_: this },
            __tree_0a60___emplace_unique_0d4b_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_77e3 {
    #[inline]
    pub unsafe fn __emplace_unique_32b5(this: *mut Self, __args: *mut pair_const_string_ab2a) -> pair_3d2f {
        __try_key_extraction_string_Lambda_014c(
            __tree_77e3___emplace_unique_32b5_Lambda_1078 { this_: this },
            __tree_77e3___emplace_unique_32b5_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __emplace_unique_6010(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_4f21 {
        __try_key_extraction_string_Lambda_c4fc(
            __tree_2d39___emplace_unique_6010_Lambda_1078 { this_: this },
            __tree_2d39___emplace_unique_6010_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_10a2(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> pair_4f21 {
        __try_key_extraction_string_Lambda_186e(
            __tree_2d39___emplace_unique_10a2_Lambda_1078 { this_: this },
            __tree_2d39___emplace_unique_10a2_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __Cr___emplace_unique_pair_const_string_string_pair_const_string_string_ref_1076_50d0c(
        this: *mut Self,
        __args: *mut pair_const_string_string,
    ) -> pair_4f21 {
        __try_key_extraction_string_Lambda_5e95(
            __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078 { this_: this },
            __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1090 { this_: this },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __Cr___emplace_unique_string_ref_string_ref_string_ref_string_ref_1076_aff0e(
        this: *mut Self,
        __args: *mut string,
        __args_2: *const string,
    ) -> pair_4f21 {
        __try_key_extraction_string_Lambda_7573(
            __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078 { this_: this },
            __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_336d {
    #[inline]
    pub unsafe fn __emplace_unique_9ad6(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_c46d {
        __try_key_extraction_string_Lambda_816b(
            __tree_336d___emplace_unique_9ad6_Lambda_1078 { this_: this },
            __tree_336d___emplace_unique_9ad6_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn __emplace_unique_332f(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_e210 {
        __try_key_extraction_string_Lambda_aede(
            __tree_6eee___emplace_unique_332f_Lambda_1078 { this_: this },
            __tree_6eee___emplace_unique_332f_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_d516 {
    #[inline]
    pub unsafe fn __emplace_unique_string_ref_c1b3(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut *mut BitFieldStructDeclaration,
    ) -> pair_42be {
        __try_key_extraction_string_Lambda_764e(
            __tree_d516___emplace_unique_string_ref_c1b3_Lambda_1078 { this_: this },
            __tree_d516___emplace_unique_string_ref_c1b3_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_ref_d092(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut *mut BitFieldStructDeclaration,
    ) -> pair_42be {
        __try_key_extraction_string_Lambda_1790(
            __tree_d516___emplace_unique_string_ref_d092_Lambda_1078 { this_: this },
            __tree_d516___emplace_unique_string_ref_d092_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_4121 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_string_LocalValue(
        this: *mut Self,
        __args: *mut pair_const_string_LocalValue,
    ) -> pair_3c96 {
        __try_key_extraction_string_Lambda_5c61(
            __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1078 { this_: this },
            __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_5261 {
    #[inline]
    pub unsafe fn __emplace_unique_string_ref_SourceId(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SourceId,
    ) -> pair_3131 {
        __try_key_extraction_string_Lambda_4f26(
            __tree_5261___emplace_unique_string_ref_SourceId_Lambda_1078 { this_: this },
            __tree_5261___emplace_unique_string_ref_SourceId_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_87d0 {
    #[inline]
    pub unsafe fn __emplace_unique_string_ref_SourcePosition(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut SourcePosition,
    ) -> pair_d200 {
        __try_key_extraction_string_Lambda_442c(
            __tree_87d0___emplace_unique_string_ref_SourcePosition_Lambda_1078 { this_: this },
            __tree_87d0___emplace_unique_string_ref_SourcePosition_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_1524 {
    #[inline]
    pub unsafe fn __emplace_unique_859f(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_83db {
        __try_key_extraction_string_Lambda_ba8a(
            __tree_1524___emplace_unique_859f_Lambda_1078 { this_: this },
            __tree_1524___emplace_unique_859f_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_1b91 {
    #[inline]
    pub unsafe fn __emplace_unique_89c7(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_d53f {
        __try_key_extraction_string_Lambda_5e95_piecewise_construct_t_ref(
            __tree_1b91___emplace_unique_89c7_Lambda_1078 { this_: this },
            __tree_1b91___emplace_unique_89c7_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __emplace_unique_1ba2(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_2a40 {
        __try_key_extraction_string_Lambda_9aaf(
            __tree_5310___emplace_unique_1ba2_Lambda_1078 { this_: this },
            __tree_5310___emplace_unique_1ba2_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_7c25(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> pair_2a40 {
        __try_key_extraction_string_Lambda_7b29(
            __tree_5310___emplace_unique_7c25_Lambda_1078 { this_: this },
            __tree_5310___emplace_unique_7c25_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_string_JsonValue(
        this: *mut Self,
        __args: *mut pair_string_JsonValue,
    ) -> pair_2a40 {
        __try_key_extraction_string_Lambda_210f(
            __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1078 { this_: this },
            __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_4ebd {
    #[inline]
    pub unsafe fn __emplace_unique_4883(this: *mut Self, __args: *mut pair_e64d) -> pair_9ba9 {
        __try_key_extraction_afda(
            __tree_4ebd___emplace_unique_4883_Lambda_1078 { this_: this },
            __tree_4ebd___emplace_unique_4883_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_07ad {
    #[inline]
    pub unsafe fn __emplace_unique_pair_DefinitionLocation_string(
        this: *mut Self,
        __args: *mut pair_DefinitionLocation_string,
    ) -> pair_0de8 {
        __try_key_extraction_6c6d(
            __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1078 { this_: this },
            __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_d7a3 {
    #[inline]
    pub unsafe fn __emplace_unique_d99a(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_SourceId_ref,
        __args_3: *mut tuple,
    ) -> pair_bd38 {
        __try_key_extraction_SourceId_Lambda_53a5(
            __tree_d7a3___emplace_unique_d99a_Lambda_1078 { this_: this },
            __tree_d7a3___emplace_unique_d99a_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_7288 {
    #[inline]
    pub unsafe fn __emplace_unique_e40d(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_SourceId_ref,
        __args_3: *mut tuple,
    ) -> pair_b503 {
        __try_key_extraction_SourceId_Lambda_4fa4(
            __tree_7288___emplace_unique_e40d_Lambda_1078 { this_: this },
            __tree_7288___emplace_unique_e40d_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_789d {
    #[inline]
    pub unsafe fn __emplace_unique_8e99(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_SourceId_ref,
        __args_3: *mut tuple,
    ) -> pair_6861 {
        __try_key_extraction_SourceId_Lambda_7e69(
            __tree_789d___emplace_unique_8e99_Lambda_1078 { this_: this },
            __tree_789d___emplace_unique_8e99_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_31fe {
    #[inline]
    pub unsafe fn __emplace_unique_38a9(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_SourceId_ref,
        __args_3: *mut tuple,
    ) -> pair_ba15 {
        __try_key_extraction_SourceId_Lambda_2eeb(
            __tree_31fe___emplace_unique_38a9_Lambda_1078 { this_: this },
            __tree_31fe___emplace_unique_38a9_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_1cc0 {
    #[inline]
    pub unsafe fn __emplace_unique_dc4f(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_SourceId_ref,
        __args_3: *mut tuple,
    ) -> pair_d9be {
        __try_key_extraction_SourceId_Lambda_515b(
            __tree_1cc0___emplace_unique_dc4f_Lambda_1078 { this_: this },
            __tree_1cc0___emplace_unique_dc4f_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_a362 {
    #[inline]
    pub unsafe fn __emplace_unique_cdd6(this: *mut Self, __args: *const pair_TorqueMacro_ptr_SourceId) -> pair_d238 {
        __try_key_extraction_cd14(
            __tree_a362___emplace_unique_cdd6_Lambda_1078 { this_: this },
            __tree_a362___emplace_unique_cdd6_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr___emplace_unique_string_ref_string_ref_1076_30f2d(
        this: *mut Self,
        __args: *const string,
    ) -> pair_44d5 {
        __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_55f30(
            __tree_string_f36e___emplace_unique_string_ref_Lambda_1078 { this_: this },
            __tree_string_f36e___emplace_unique_string_ref_Lambda_1090 { this_: this },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __Cr___emplace_unique_string_string_ref_1076_7f4bc(
        this: *mut Self,
        __args: *mut string,
    ) -> pair_44d5 {
        __try_key_extraction_string_Lambda_Lambda_string(
            __tree_string_f36e___emplace_unique_string_Lambda_1078 { this_: this },
            __tree_string_f36e___emplace_unique_string_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_CppInclude_ab2b {
    #[inline]
    pub unsafe fn __emplace_unique_CppInclude(this: *mut Self, __args: *mut CppInclude) -> pair_1cda {
        __try_key_extraction_CppInclude_20ec(
            __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1078 { this_: this },
            __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_SourceId_020c {
    #[inline]
    pub unsafe fn __emplace_unique_SourceId_ref(this: *mut Self, __args: *const SourceId) -> pair_e04f {
        __try_key_extraction_SourceId_Lambda_36fd(
            __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1078 { this_: this },
            __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1090 { this_: this },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_SourceId(this: *mut Self, __args: *mut SourceId) -> pair_e04f {
        __try_key_extraction_SourceId_Lambda_Lambda_SourceId(
            __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1078 { this_: this },
            __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1090 { this_: this },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1078 {
    pub this_: *mut __tree_5310,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5310___emplace_unique_7c25_Lambda_1078 {
    pub this_: *mut __tree_5310,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5310___emplace_unique_1ba2_Lambda_1078 {
    pub this_: *mut __tree_5310,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4ebd___emplace_unique_4883_Lambda_1078 {
    pub this_: *mut __tree_4ebd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078 {
    pub this_: *mut __tree_2d39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___emplace_unique_10a2_Lambda_1078 {
    pub this_: *mut __tree_2d39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078 {
    pub this_: *mut __tree_2d39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___emplace_unique_6010_Lambda_1078 {
    pub this_: *mut __tree_2d39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_6eee___emplace_unique_332f_Lambda_1078 {
    pub this_: *mut __tree_6eee,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_31fe___emplace_unique_38a9_Lambda_1078 {
    pub this_: *mut __tree_31fe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d516___emplace_unique_string_ref_d092_Lambda_1078 {
    pub this_: *mut __tree_d516,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d516___emplace_unique_string_ref_c1b3_Lambda_1078 {
    pub this_: *mut __tree_d516,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_f36e___emplace_unique_string_Lambda_1078 {
    pub this_: *mut __tree_string_f36e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_f36e___emplace_unique_string_ref_Lambda_1078 {
    pub this_: *mut __tree_string_f36e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b174___emplace_unique_93cd_Lambda_1078 {
    pub this_: *mut __tree_b174,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1078 {
    pub this_: *mut __tree_const_Item_ptr_9199,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_336d___emplace_unique_9ad6_Lambda_1078 {
    pub this_: *mut __tree_336d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1524___emplace_unique_859f_Lambda_1078 {
    pub this_: *mut __tree_1524,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1cc0___emplace_unique_dc4f_Lambda_1078 {
    pub this_: *mut __tree_1cc0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_a362___emplace_unique_cdd6_Lambda_1078 {
    pub this_: *mut __tree_a362,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1b91___emplace_unique_89c7_Lambda_1078 {
    pub this_: *mut __tree_1b91,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7288___emplace_unique_e40d_Lambda_1078 {
    pub this_: *mut __tree_7288,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_34ed___emplace_unique_30a0_Lambda_1078 {
    pub this_: *mut __tree_34ed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1078 {
    pub this_: *mut __tree_SourceId_020c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1078 {
    pub this_: *mut __tree_SourceId_020c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1078 {
    pub this_: *mut __tree_4121,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_77e3___emplace_unique_32b5_Lambda_1078 {
    pub this_: *mut __tree_77e3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_87d0___emplace_unique_string_ref_SourcePosition_Lambda_1078 {
    pub this_: *mut __tree_87d0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1078_666e6 {
    pub this_: *mut __tree_d4a6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1078_6ae8d {
    pub this_: *mut __tree_d4a6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1078 {
    pub this_: *mut __tree_CppInclude_ab2b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5261___emplace_unique_string_ref_SourceId_Lambda_1078 {
    pub this_: *mut __tree_5261,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e16a___emplace_unique_65a4_Lambda_1078 {
    pub this_: *mut __tree_e16a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1078 {
    pub this_: *mut __tree_07ad,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1078 {
    pub this_: *mut __tree_const_Type_ptr_5ef6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1078 {
    pub this_: *mut __tree_const_Type_ptr_5ef6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d938___emplace_unique_e915_Lambda_1078 {
    pub this_: *mut __tree_d938,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_789d___emplace_unique_8e99_Lambda_1078 {
    pub this_: *mut __tree_789d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0a60___emplace_unique_0d4b_Lambda_1078 {
    pub this_: *mut __tree_0a60,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d7a3___emplace_unique_d99a_Lambda_1078 {
    pub this_: *mut __tree_d7a3,
}

impl __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *const Item, __args2: *mut *const Item) -> pair_3732 {
        let mut parts = __tree_const_Item_ptr_9199::__find_equal_const_Item_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_4e9d(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_const_Item_ptr_9199::__construct_node_const_Item_ptr((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_const_Item_ptr_9199::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_82ab(unique_ptr_0b15::get(&raw const h)),
            );
            r = unique_ptr_0b15::release(&raw mut h);
            inserted = true;
        }
        pair_3732::new_08c6(__tree_iterator_const_Item_ptr_7124::new(r), inserted)
    }
}

impl __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *const Type, __args2: *mut *const Type) -> pair_4677 {
        let mut parts = __tree_const_Type_ptr_5ef6::__find_equal_const_Type_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_2d83(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_const_Type_ptr_5ef6::__construct_node_const_Type_ptr((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_const_Type_ptr_5ef6::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_15ff(unique_ptr_676c::get(&raw const h)),
            );
            r = unique_ptr_676c::release(&raw mut h);
            inserted = true;
        }
        pair_4677::new_4f96(__tree_iterator_const_Type_ptr_52c6::new(r), inserted)
    }
}

impl __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *const Type, __args2: *const *const Type) -> pair_4677 {
        let mut parts = __tree_const_Type_ptr_5ef6::__find_equal_const_Type_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_2d83(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_const_Type_ptr_5ef6::__construct_node_Type_ptr_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_const_Type_ptr_5ef6::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_15ff(unique_ptr_676c::get(&raw const h)),
            );
            r = unique_ptr_676c::release(&raw mut h);
            inserted = true;
        }
        pair_4677::new_4f96(__tree_iterator_const_Type_ptr_52c6::new(r), inserted)
    }
}

impl __tree_e16a___emplace_unique_65a4_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Option<unsafe fn(*mut *const i8) -> bool>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_fn_ref,
        __args2_4: *mut tuple,
    ) -> pair_3ef2 {
        let mut parts = __tree_e16a::__find_equal_fn((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_ab37(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_e16a::__construct_node_3ca3((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_e16a::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_f0fb(unique_ptr_cc69::get(&raw const h)),
            );
            r = unique_ptr_cc69::release(&raw mut h);
            inserted = true;
        }
        pair_3ef2::new_18a0(__tree_iterator_b180::new(r), inserted)
    }
}

impl __tree_34ed___emplace_unique_30a0_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const ExternMacro,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_ExternMacro_ptr_ref,
        __args2_4: *mut tuple,
    ) -> pair_c991 {
        let mut parts = __tree_34ed::__find_equal_const_ExternMacro_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_a31c(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_34ed::__construct_node_0997((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_34ed::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_78f3(unique_ptr_b209::get(&raw const h)),
            );
            r = unique_ptr_b209::release(&raw mut h);
            inserted = true;
        }
        pair_c991::new_f07f(__Cr___tree_iterator_0cf1_a0cf1::new(r), inserted)
    }
}

impl __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1078_6ae8d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const string,
        __args2_3: *mut *const JsonObject,
    ) -> pair_c608 {
        let mut parts = __tree_d4a6::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_2a02(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_d4a6::__Cr___construct_node_string_ref_const_JsonObject_ptr_string_ref_JsonObject_ptr_ref_2042_0cd27((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_d4a6::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_9413(unique_ptr_5400::get(&raw const h)),
            );
            r = unique_ptr_5400::release(&raw mut h);
            inserted = true;
        }
        pair_c608::new_ee5d(__tree_iterator_e890::new(r), inserted)
    }
}

impl __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1078_666e6 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut string,
        __args2_3: *mut *const JsonObject,
    ) -> pair_c608 {
        let mut parts = __tree_d4a6::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_2a02(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_d4a6::__Cr___construct_node_string_ref_const_JsonObject_ptr_string_ref_JsonObject_ptr_ref_2042_540dd((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_d4a6::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_9413(unique_ptr_5400::get(&raw const h)),
            );
            r = unique_ptr_5400::release(&raw mut h);
            inserted = true;
        }
        pair_c608::new_ee5d(__tree_iterator_e890::new(r), inserted)
    }
}

impl __tree_d938___emplace_unique_e915_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_ebeb {
        let mut parts = __tree_d938::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_e204(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_d938::__construct_node_f897((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_d938::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_f4de(unique_ptr_b64e::get(&raw const h)),
            );
            r = unique_ptr_b64e::release(&raw mut h);
            inserted = true;
        }
        pair_ebeb::new_1de6(__tree_iterator_346a::new(r), inserted)
    }
}

impl __tree_b174___emplace_unique_93cd_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_121b {
        let mut parts = __tree_b174::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_a832(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_b174::__construct_node_325f((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_b174::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_7480(unique_ptr_43c3::get(&raw const h)),
            );
            r = unique_ptr_43c3::release(&raw mut h);
            inserted = true;
        }
        pair_121b::new_5e20(__tree_iterator_40c8::new(r), inserted)
    }
}

impl __tree_0a60___emplace_unique_0d4b_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_0490 {
        let mut parts = __tree_0a60::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_054e(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_0a60::__construct_node_71d6((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_0a60::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_c3b2(unique_ptr_2ec0::get(&raw const h)),
            );
            r = unique_ptr_2ec0::release(&raw mut h);
            inserted = true;
        }
        pair_0490::new_80e4(__tree_iterator_ec79::new(r), inserted)
    }
}

impl __tree_77e3___emplace_unique_32b5_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __args2: *mut pair_const_string_ab2a) -> pair_3d2f {
        let mut parts = __tree_77e3::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_0302(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_77e3::__construct_node_8a17((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_77e3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_29fc(unique_ptr_5f73::get(&raw const h)),
            );
            r = unique_ptr_5f73::release(&raw mut h);
            inserted = true;
        }
        pair_3d2f::new_13a7(__tree_iterator_29fc::new(r), inserted)
    }
}

impl __tree_2d39___emplace_unique_6010_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_4f21 {
        let mut parts = __tree_2d39::__Cr___find_equal_string_string_ref_1944_ef6ec((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_113c(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_2d39::__construct_node_d943((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_2d39::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_c373c(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_43e1(unique_ptr_473f::__Cr_get_const_1fe75(&raw const h)),
            );
            r = unique_ptr_473f::__Cr_release_ec84f(&raw mut h);
            inserted = true;
        }
        pair_4f21::new_ecb1(__tree_iterator_98de::__Cr_new___tree_node_7f6d_ptr_2b2a8(r), inserted)
    }
}

impl __tree_2d39___emplace_unique_10a2_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_7c4f5,
        __args2_4: *mut tuple,
    ) -> pair_4f21 {
        let mut parts = __tree_2d39::__Cr___find_equal_string_string_ref_1944_ef6ec((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_113c(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_2d39::__construct_node_8520((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_2d39::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_c373c(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_43e1(unique_ptr_473f::__Cr_get_const_1fe75(&raw const h)),
            );
            r = unique_ptr_473f::__Cr_release_ec84f(&raw mut h);
            inserted = true;
        }
        pair_4f21::new_ecb1(__tree_iterator_98de::__Cr_new___tree_node_7f6d_ptr_2b2a8(r), inserted)
    }
}

impl __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __args2: *mut pair_const_string_string) -> pair_4f21 {
        let mut parts = __tree_2d39::__Cr___find_equal_string_string_ref_1944_ef6ec((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_113c(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h =
                __tree_2d39::__Cr___construct_node_pair_const_string_string_pair_const_string_string_ref_2042_d38a7(
                    (*this).this_,
                    __args2,
                );
            let ___h = rt::guard(&raw mut h);
            __tree_2d39::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_c373c(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_43e1(unique_ptr_473f::__Cr_get_const_1fe75(&raw const h)),
            );
            r = unique_ptr_473f::__Cr_release_ec84f(&raw mut h);
            inserted = true;
        }
        pair_4f21::new_ecb1(__tree_iterator_98de::__Cr_new___tree_node_7f6d_ptr_2b2a8(r), inserted)
    }
}

impl __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut string,
        __args2_3: *const string,
    ) -> pair_4f21 {
        let mut parts = __tree_2d39::__Cr___find_equal_string_string_ref_1944_ef6ec((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_113c(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_2d39::__Cr___construct_node_string_ref_string_ref_string_ref_string_ref_2042_3a78a(
                (*this).this_,
                __args2,
                __args2_3,
            );
            let ___h = rt::guard(&raw mut h);
            __tree_2d39::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_c373c(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_43e1(unique_ptr_473f::__Cr_get_const_1fe75(&raw const h)),
            );
            r = unique_ptr_473f::__Cr_release_ec84f(&raw mut h);
            inserted = true;
        }
        pair_4f21::new_ecb1(__tree_iterator_98de::__Cr_new___tree_node_7f6d_ptr_2b2a8(r), inserted)
    }
}

impl __tree_336d___emplace_unique_9ad6_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_c46d {
        let mut parts = __tree_336d::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_3759(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_336d::__construct_node_cc3c((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_336d::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_4f06(unique_ptr_bf15::get(&raw const h)),
            );
            r = unique_ptr_bf15::release(&raw mut h);
            inserted = true;
        }
        pair_c46d::new_4399(__tree_iterator_34c1::new(r), inserted)
    }
}

impl __tree_6eee___emplace_unique_332f_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_e210 {
        let mut parts = __tree_6eee::__Cr___find_equal_string_string_ref_1944_dec64((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_c36d(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_6eee::__construct_node_68b6((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_6eee::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_10d64(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_64cc(unique_ptr_f3c8::__Cr_get_const_d174e(&raw const h)),
            );
            r = unique_ptr_f3c8::__Cr_release_8111d(&raw mut h);
            inserted = true;
        }
        pair_e210::new_54f0(__tree_iterator_846b::__Cr_new___tree_node_2ade_ptr_9b925(r), inserted)
    }
}

impl __tree_d516___emplace_unique_string_ref_c1b3_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const string,
        __args2_3: *mut *mut BitFieldStructDeclaration,
    ) -> pair_42be {
        let mut parts = __tree_d516::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_0016(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_d516::__construct_node_string_ref_1d87((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_d516::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_fd7a(unique_ptr_985e::get(&raw const h)),
            );
            r = unique_ptr_985e::release(&raw mut h);
            inserted = true;
        }
        pair_42be::new_5334(__tree_iterator_9871::new(r), inserted)
    }
}

impl __tree_d516___emplace_unique_string_ref_d092_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut string,
        __args2_3: *mut *mut BitFieldStructDeclaration,
    ) -> pair_42be {
        let mut parts = __tree_d516::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_0016(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_d516::__construct_node_string_ref_d86b((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_d516::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_fd7a(unique_ptr_985e::get(&raw const h)),
            );
            r = unique_ptr_985e::release(&raw mut h);
            inserted = true;
        }
        pair_42be::new_5334(__tree_iterator_9871::new(r), inserted)
    }
}

impl __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut pair_const_string_LocalValue,
    ) -> pair_3c96 {
        let mut parts = __tree_4121::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_189c(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_4121::__construct_node_pair_const_string_LocalValue((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_4121::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_4689(unique_ptr_a1da::get(&raw const h)),
            );
            r = unique_ptr_a1da::release(&raw mut h);
            inserted = true;
        }
        pair_3c96::new_2e6c(__tree_iterator_9fe8::new(r), inserted)
    }
}

impl __tree_5261___emplace_unique_string_ref_SourceId_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut string,
        __args2_3: *mut SourceId,
    ) -> pair_3131 {
        let mut parts = __tree_5261::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_12cb(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_5261::__construct_node_string_ref_SourceId((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_5261::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_fdf5(unique_ptr_94b1::get(&raw const h)),
            );
            r = unique_ptr_94b1::release(&raw mut h);
            inserted = true;
        }
        pair_3131::new_8402(__tree_iterator_f613::new(r), inserted)
    }
}

impl __tree_87d0___emplace_unique_string_ref_SourcePosition_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const string,
        __args2_3: *mut SourcePosition,
    ) -> pair_d200 {
        let mut parts = __tree_87d0::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_7a7e(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_87d0::__construct_node_string_ref_SourcePosition((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_87d0::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_7d93(unique_ptr_f4d1::get(&raw const h)),
            );
            r = unique_ptr_f4d1::release(&raw mut h);
            inserted = true;
        }
        pair_d200::new_049c(__tree_iterator_bffd::new(r), inserted)
    }
}

impl __tree_1524___emplace_unique_859f_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_83db {
        let mut parts = __tree_1524::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_c660(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_1524::__construct_node_bb4c((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_1524::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_00fe(unique_ptr_8dbc::get(&raw const h)),
            );
            r = unique_ptr_8dbc::release(&raw mut h);
            inserted = true;
        }
        pair_83db::new_c4c8(__tree_iterator_a6cf::new(r), inserted)
    }
}

impl __tree_1b91___emplace_unique_89c7_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_d53f {
        let mut parts = __tree_1b91::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_03ee(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_1b91::__construct_node_5913((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_1b91::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_32c8(unique_ptr_88b4::get(&raw const h)),
            );
            r = unique_ptr_88b4::release(&raw mut h);
            inserted = true;
        }
        pair_d53f::new_e9d6(__tree_iterator_b06b::new(r), inserted)
    }
}

impl __tree_5310___emplace_unique_1ba2_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_2a40 {
        let mut parts = __tree_5310::__Cr___find_equal_string_string_ref_1944_eacf2((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_eddd(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_5310::__construct_node_c491((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_5310::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_f5955(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_b7c4(unique_ptr_cd7f::__Cr_get_const_e4a81(&raw const h)),
            );
            r = unique_ptr_cd7f::__Cr_release_606b8(&raw mut h);
            inserted = true;
        }
        pair_2a40::new_d141(__tree_iterator_1821::__Cr_new___tree_node_c7d7_ptr_f194c(r), inserted)
    }
}

impl __tree_5310___emplace_unique_7c25_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_7c4f5,
        __args2_4: *mut tuple,
    ) -> pair_2a40 {
        let mut parts = __tree_5310::__Cr___find_equal_string_string_ref_1944_eacf2((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_eddd(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_5310::__construct_node_eb84((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_5310::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_f5955(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_b7c4(unique_ptr_cd7f::__Cr_get_const_e4a81(&raw const h)),
            );
            r = unique_ptr_cd7f::__Cr_release_606b8(&raw mut h);
            inserted = true;
        }
        pair_2a40::new_d141(__tree_iterator_1821::__Cr_new___tree_node_c7d7_ptr_f194c(r), inserted)
    }
}

impl __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __args2: *mut pair_string_JsonValue) -> pair_2a40 {
        let mut parts = __tree_5310::__Cr___find_equal_string_string_ref_1944_eacf2((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_eddd(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_5310::__construct_node_pair_string_JsonValue((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_5310::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_f5955(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_b7c4(unique_ptr_cd7f::__Cr_get_const_e4a81(&raw const h)),
            );
            r = unique_ptr_cd7f::__Cr_release_606b8(&raw mut h);
            inserted = true;
        }
        pair_2a40::new_d141(__tree_iterator_1821::__Cr_new___tree_node_c7d7_ptr_f194c(r), inserted)
    }
}

impl __tree_4ebd___emplace_unique_4883_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *mut InstanceTypeTree, __args2: *mut pair_e64d) -> pair_9ba9 {
        let mut parts = __tree_4ebd::__find_equal_InstanceTypeTree_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_26aa(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_4ebd::__construct_node_effa((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_4ebd::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_9390(unique_ptr_959c::get(&raw const h)),
            );
            r = unique_ptr_959c::release(&raw mut h);
            inserted = true;
        }
        pair_9ba9::new_391b(__tree_iterator_3813::new(r), inserted)
    }
}

impl __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const DefinitionLocation,
        __args2: *mut pair_DefinitionLocation_string,
    ) -> pair_0de8 {
        let mut parts = __tree_07ad::__find_equal_DefinitionLocation((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_1188(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_07ad::__construct_node_pair_DefinitionLocation_string((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_07ad::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_542a(unique_ptr_d980::get(&raw const h)),
            );
            r = unique_ptr_d980::release(&raw mut h);
            inserted = true;
        }
        pair_0de8::new_9d0e(__Cr___tree_iterator_0cf1_e0cf1::new(r), inserted)
    }
}

impl __tree_d7a3___emplace_unique_d99a_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const SourceId,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_SourceId_ref,
        __args2_4: *mut tuple,
    ) -> pair_bd38 {
        let mut parts = __tree_d7a3::__find_equal_SourceId((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_4a0a(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_d7a3::__construct_node_ae89((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_d7a3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_c1bf(unique_ptr_2e4f::get(&raw const h)),
            );
            r = unique_ptr_2e4f::release(&raw mut h);
            inserted = true;
        }
        pair_bd38::new_bd80(__tree_iterator_2608::new(r), inserted)
    }
}

impl __tree_7288___emplace_unique_e40d_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const SourceId,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_SourceId_ref,
        __args2_4: *mut tuple,
    ) -> pair_b503 {
        let mut parts = __tree_7288::__find_equal_SourceId((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_3a8d(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_7288::__construct_node_b579((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_7288::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_90d0(unique_ptr_6a27::get(&raw const h)),
            );
            r = unique_ptr_6a27::release(&raw mut h);
            inserted = true;
        }
        pair_b503::new_49d1(__tree_iterator_0c0b::new(r), inserted)
    }
}

impl __tree_789d___emplace_unique_8e99_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const SourceId,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_SourceId_ref,
        __args2_4: *mut tuple,
    ) -> pair_6861 {
        let mut parts = __tree_789d::__find_equal_SourceId((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_d933(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_789d::__construct_node_f683((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_789d::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_fb3d(unique_ptr_6d76::get(&raw const h)),
            );
            r = unique_ptr_6d76::release(&raw mut h);
            inserted = true;
        }
        pair_6861::new_12cb(__tree_iterator_8cab::new(r), inserted)
    }
}

impl __tree_31fe___emplace_unique_38a9_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const SourceId,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_SourceId_ref,
        __args2_4: *mut tuple,
    ) -> pair_ba15 {
        let mut parts = __tree_31fe::__find_equal_SourceId((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_7c58(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_31fe::__construct_node_d733((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_31fe::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_1d37(unique_ptr_e913::get(&raw const h)),
            );
            r = unique_ptr_e913::release(&raw mut h);
            inserted = true;
        }
        pair_ba15::new_d113(__tree_iterator_00c8::new(r), inserted)
    }
}

impl __tree_1cc0___emplace_unique_dc4f_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const SourceId,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_SourceId_ref,
        __args2_4: *mut tuple,
    ) -> pair_d9be {
        let mut parts = __tree_1cc0::__find_equal_SourceId((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_306b(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_1cc0::__construct_node_23f4((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_1cc0::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_1b7a(unique_ptr_5aab::get(&raw const h)),
            );
            r = unique_ptr_5aab::release(&raw mut h);
            inserted = true;
        }
        pair_d9be::new_3cf3(__tree_iterator_da91::new(r), inserted)
    }
}

impl __tree_a362___emplace_unique_cdd6_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const pair_TorqueMacro_ptr_SourceId,
        __args2: *const pair_TorqueMacro_ptr_SourceId,
    ) -> pair_d238 {
        let mut parts = __tree_a362::__find_equal_pair_TorqueMacro_ptr_SourceId((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_63c2(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_a362::__construct_node_f7cb((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_a362::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_fa86(unique_ptr_3252::get(&raw const h)),
            );
            r = unique_ptr_3252::release(&raw mut h);
            inserted = true;
        }
        pair_d238::new_fd11(__tree_iterator_1bd3::new(r), inserted)
    }
}

impl __tree_string_f36e___emplace_unique_string_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __args2: *const string) -> pair_44d5 {
        let mut parts = __tree_string_f36e::__Cr___find_equal_string_string_ref_1944_b6e2a((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_8c8e(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h =
                __tree_string_f36e::__Cr___construct_node_string_ref_string_ref_2042_8cfe5((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_string_f36e::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_5fb23(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_674e(unique_ptr_23fa::__Cr_get_const_ce38a(&raw const h)),
            );
            r = unique_ptr_23fa::__Cr_release_1ba78(&raw mut h);
            inserted = true;
        }
        pair_44d5::new_aa00(__tree_iterator_string_d3f1::__Cr_new___tree_node_string_void_ptr_ptr_f54eb(r), inserted)
    }
}

impl __tree_string_f36e___emplace_unique_string_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __args2: *mut string) -> pair_44d5 {
        let mut parts = __tree_string_f36e::__Cr___find_equal_string_string_ref_1944_b6e2a((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_8c8e(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_string_f36e::__Cr___construct_node_string_string_ref_2042_9bb81((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_string_f36e::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_5fb23(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_674e(unique_ptr_23fa::__Cr_get_const_ce38a(&raw const h)),
            );
            r = unique_ptr_23fa::__Cr_release_1ba78(&raw mut h);
            inserted = true;
        }
        pair_44d5::new_aa00(__tree_iterator_string_d3f1::__Cr_new___tree_node_string_void_ptr_ptr_f54eb(r), inserted)
    }
}

impl __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const CppInclude, __args2: *mut CppInclude) -> pair_1cda {
        let mut parts = __tree_CppInclude_ab2b::__find_equal_CppInclude((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_043c(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_CppInclude_ab2b::__construct_node_CppInclude((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_CppInclude_ab2b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_efba(unique_ptr_eec5::get(&raw const h)),
            );
            r = unique_ptr_eec5::release(&raw mut h);
            inserted = true;
        }
        pair_1cda::new_d6ff(__tree_iterator_CppInclude_d1b0::new(r), inserted)
    }
}

impl __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const SourceId, __args2: *const SourceId) -> pair_e04f {
        let mut parts = __tree_SourceId_020c::__find_equal_SourceId((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_083a(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_SourceId_020c::__construct_node_SourceId_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_SourceId_020c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_eabc(unique_ptr_addd::get(&raw const h)),
            );
            r = unique_ptr_addd::release(&raw mut h);
            inserted = true;
        }
        pair_e04f::new_8969(__tree_iterator_SourceId_d191::new(r), inserted)
    }
}

impl __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const SourceId, __args2: *mut SourceId) -> pair_e04f {
        let mut parts = __tree_SourceId_020c::__find_equal_SourceId((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_083a(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_SourceId_020c::__construct_node_SourceId((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_SourceId_020c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_eabc(unique_ptr_addd::get(&raw const h)),
            );
            r = unique_ptr_addd::release(&raw mut h);
            inserted = true;
        }
        pair_e04f::new_8969(__tree_iterator_SourceId_d191::new(r), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5310___emplace_unique_7c25_Lambda_1090 {
    pub this_: *mut __tree_5310,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5310___emplace_unique_pair_string_JsonValue_Lambda_1090 {
    pub this_: *mut __tree_5310,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5310___emplace_unique_1ba2_Lambda_1090 {
    pub this_: *mut __tree_5310,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4ebd___emplace_unique_4883_Lambda_1090 {
    pub this_: *mut __tree_4ebd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1090 {
    pub this_: *mut __tree_2d39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___emplace_unique_6010_Lambda_1090 {
    pub this_: *mut __tree_2d39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090 {
    pub this_: *mut __tree_2d39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___emplace_unique_10a2_Lambda_1090 {
    pub this_: *mut __tree_2d39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_6eee___emplace_unique_332f_Lambda_1090 {
    pub this_: *mut __tree_6eee,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_31fe___emplace_unique_38a9_Lambda_1090 {
    pub this_: *mut __tree_31fe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d516___emplace_unique_string_ref_d092_Lambda_1090 {
    pub this_: *mut __tree_d516,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d516___emplace_unique_string_ref_c1b3_Lambda_1090 {
    pub this_: *mut __tree_d516,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_f36e___emplace_unique_string_Lambda_1090 {
    pub this_: *mut __tree_string_f36e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_f36e___emplace_unique_string_ref_Lambda_1090 {
    pub this_: *mut __tree_string_f36e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b174___emplace_unique_93cd_Lambda_1090 {
    pub this_: *mut __tree_b174,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_Item_ptr_9199___emplace_unique_const_Item_ptr_Lambda_1090 {
    pub this_: *mut __tree_const_Item_ptr_9199,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_336d___emplace_unique_9ad6_Lambda_1090 {
    pub this_: *mut __tree_336d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1524___emplace_unique_859f_Lambda_1090 {
    pub this_: *mut __tree_1524,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1cc0___emplace_unique_dc4f_Lambda_1090 {
    pub this_: *mut __tree_1cc0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_a362___emplace_unique_cdd6_Lambda_1090 {
    pub this_: *mut __tree_a362,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1b91___emplace_unique_89c7_Lambda_1090 {
    pub this_: *mut __tree_1b91,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7288___emplace_unique_e40d_Lambda_1090 {
    pub this_: *mut __tree_7288,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_34ed___emplace_unique_30a0_Lambda_1090 {
    pub this_: *mut __tree_34ed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_SourceId_020c___emplace_unique_SourceId_Lambda_1090 {
    pub this_: *mut __tree_SourceId_020c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_SourceId_020c___emplace_unique_SourceId_ref_Lambda_1090 {
    pub this_: *mut __tree_SourceId_020c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4121___emplace_unique_pair_const_string_LocalValue_Lambda_1090 {
    pub this_: *mut __tree_4121,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_77e3___emplace_unique_32b5_Lambda_1090 {
    pub this_: *mut __tree_77e3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_87d0___emplace_unique_string_ref_SourcePosition_Lambda_1090 {
    pub this_: *mut __tree_87d0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1090_eaddc {
    pub this_: *mut __tree_d4a6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tree_d4a6___emplace_unique_string_ref_const_JsonObject_ptr_Lambda_1090_a3076 {
    pub this_: *mut __tree_d4a6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_CppInclude_ab2b___emplace_unique_CppInclude_Lambda_1090 {
    pub this_: *mut __tree_CppInclude_ab2b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5261___emplace_unique_string_ref_SourceId_Lambda_1090 {
    pub this_: *mut __tree_5261,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e16a___emplace_unique_65a4_Lambda_1090 {
    pub this_: *mut __tree_e16a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_07ad___emplace_unique_pair_DefinitionLocation_string_Lambda_1090 {
    pub this_: *mut __tree_07ad,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_Type_ptr_5ef6___emplace_unique_const_Type_ptr_Lambda_1090 {
    pub this_: *mut __tree_const_Type_ptr_5ef6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_Type_ptr_5ef6___emplace_unique_Type_ptr_ref_Lambda_1090 {
    pub this_: *mut __tree_const_Type_ptr_5ef6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d938___emplace_unique_e915_Lambda_1090 {
    pub this_: *mut __tree_d938,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_789d___emplace_unique_8e99_Lambda_1090 {
    pub this_: *mut __tree_789d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0a60___emplace_unique_0d4b_Lambda_1090 {
    pub this_: *mut __tree_0a60,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d7a3___emplace_unique_d99a_Lambda_1090 {
    pub this_: *mut __tree_d7a3,
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn __insert_range_unique_9b15(
        this: *mut Self,
        mut __first: *const *const Type,
        __last: *const *const Type,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __static_fancy_pointer_cast_15ff(unique_ptr_676c::release(
                    &mut rt::scoped(Self::__construct_node_Type_ptr_ref(this, __first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast_2d83(__tree_max___tree_node_base_void_ptr_ptr(
            __static_fancy_pointer_cast_15ff(Self::__root(this)),
        ));
        while __first != __last {
            __try_key_extraction_const_Type_ptr_1f67(
                __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                },
                __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __insert_range_unique_const_string_ptr_2494(
        this: *mut Self,
        mut __first: *const string,
        __last: *const string,
    ) {
        if __first == __last {
            return;
        }
        if Self::__Cr___root_const_54f0e(this).is_null() {
            Self::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_5fb23(
                this,
                Self::__Cr___end_node_4a7db(this),
                &raw mut (*Self::__Cr___end_node_4a7db(this)).__left_,
                __static_fancy_pointer_cast_674e(unique_ptr_23fa::__Cr_release_1ba78(
                    &mut rt::scoped(Self::__Cr___construct_node_string_ref_string_ref_2042_8cfe5(this, __first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast_8c8e(__tree_max___tree_node_base_void_ptr_ptr(
            __static_fancy_pointer_cast_674e(Self::__Cr___root_const_54f0e(this)),
        ));
        while __first != __last {
            __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_41b6a(
                __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                },
                __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda_1186 {
    pub this_: *mut __tree_string_f36e,
    pub __max_node: *mut *mut __tree_node_string_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1186 {
    pub this_: *mut __tree_const_Type_ptr_5ef6,
    pub __max_node: *mut *mut __tree_node_const_Type_ptr_void_ptr,
}

impl __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1186 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *const Type, __val: *const *const Type) {
        if (*__tree_const_Type_ptr_5ef6::value_comp((*this).this_))
            .call(*__tree_node_const_Type_ptr_void_ptr::__get_value(*(*this).__max_node), *__key)
        {
            let mut nd = __tree_const_Type_ptr_5ef6::__construct_node_Type_ptr_ref((*this).this_, __val);
            let ___nd = rt::guard(&raw mut nd);
            __tree_const_Type_ptr_5ef6::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast_86e2(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __static_fancy_pointer_cast_15ff(unique_ptr_676c::get(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_676c::release(&raw mut nd);
        } else {
            let mut parts = __tree_const_Type_ptr_5ef6::__find_equal_const_Type_ptr((*this).this_, __key);
            let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
            let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_const_Type_ptr_5ef6::__construct_node_Type_ptr_ref((*this).this_, __val);
                let ___nd_2 = rt::guard(&raw mut nd_2);
                __tree_const_Type_ptr_5ef6::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __static_fancy_pointer_cast_15ff(unique_ptr_676c::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda_1186 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __val: *const string) {
        if (*__tree_string_f36e::__Cr_value_comp_e2231((*this).this_)).__Cr_call_string_ref_string_ref_const_50c87(
            __tree_node_string_void_ptr::__Cr___get_value_cbe4f(*(*this).__max_node),
            __key,
        ) {
            let mut nd =
                __tree_string_f36e::__Cr___construct_node_string_ref_string_ref_2042_8cfe5((*this).this_, __val);
            let ___nd = rt::guard(&raw mut nd);
            __tree_string_f36e::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_5fb23(
                (*this).this_,
                __static_fancy_pointer_cast_736c(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __static_fancy_pointer_cast_674e(unique_ptr_23fa::__Cr_get_const_ce38a(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_23fa::__Cr_release_1ba78(&raw mut nd);
        } else {
            let mut parts = __tree_string_f36e::__Cr___find_equal_string_string_ref_1944_b6e2a((*this).this_, __key);
            let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
            let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 =
                    __tree_string_f36e::__Cr___construct_node_string_ref_string_ref_2042_8cfe5((*this).this_, __val);
                let ___nd_2 = rt::guard(&raw mut nd_2);
                __tree_string_f36e::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_5fb23(
                    (*this).this_,
                    *parent,
                    child,
                    __static_fancy_pointer_cast_674e(unique_ptr_23fa::__Cr_release_1ba78(&raw mut nd_2)),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda_1202 {
    pub this_: *mut __tree_string_f36e,
    pub __max_node: *mut *mut __tree_node_string_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_Type_ptr_5ef6___insert_range_unique_9b15_Lambda_1202 {
    pub this_: *mut __tree_const_Type_ptr_5ef6,
    pub __max_node: *mut *mut __tree_node_const_Type_ptr_void_ptr,
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_e890 {
        let mut parts = Self::__find_equal_string(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_e890::new(__static_fancy_pointer_cast_2a02(*match_))
    }
}

impl __tree_d938 {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_346a {
        let mut parts = Self::__find_equal_string(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_346a::new(__static_fancy_pointer_cast_e204(*match_))
    }
}

impl __tree_b174 {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_40c8 {
        let mut parts = Self::__find_equal_string(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_40c8::new(__static_fancy_pointer_cast_a832(*match_))
    }
}

impl __tree_0a60 {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_ec79 {
        let mut parts = Self::__find_equal_string(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_ec79::new(__static_fancy_pointer_cast_054e(*match_))
    }
}

impl __tree_d516 {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_9871 {
        let mut parts = Self::__find_equal_string(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_9871::new(__static_fancy_pointer_cast_0016(*match_))
    }
}

impl __tree_5261 {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_f613 {
        let mut parts = Self::__find_equal_string(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_f613::new(__static_fancy_pointer_cast_12cb(*match_))
    }
}

impl __tree_87d0 {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_bffd {
        let mut parts = Self::__find_equal_string(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_bffd::new(__static_fancy_pointer_cast_7a7e(*match_))
    }
}

impl __tree_07ad {
    #[inline]
    pub unsafe fn find_DefinitionLocation(
        this: *mut Self,
        __key: *const DefinitionLocation,
    ) -> __Cr___tree_iterator_0cf1_e0cf1 {
        let mut parts = Self::__find_equal_DefinitionLocation(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __Cr___tree_iterator_0cf1_e0cf1::new(__static_fancy_pointer_cast_1188(*match_))
    }
}

impl __tree_7288 {
    #[inline]
    pub unsafe fn find_SourceId(this: *mut Self, __key: *const SourceId) -> __tree_iterator_0c0b {
        let mut parts = Self::__find_equal_SourceId(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_0c0b::new(__static_fancy_pointer_cast_3a8d(*match_))
    }
}

impl __tree_1cc0 {
    #[inline]
    pub unsafe fn find_SourceId(this: *mut Self, __key: *const SourceId) -> __tree_iterator_da91 {
        let mut parts = Self::__find_equal_SourceId(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_da91::new(__static_fancy_pointer_cast_306b(*match_))
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn find_string_const(this: *const Self, __key: *const string) -> __tree_const_iterator_7228 {
        let mut parts = Self::__find_equal_string_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_7228::new(__static_fancy_pointer_cast_2a02(*match_))
    }
}

impl __tree_77e3 {
    #[inline]
    pub unsafe fn find_string(this: *const Self, __key: *const string) -> __tree_const_iterator_723c {
        let mut parts = Self::__find_equal_string_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_const_iterator_723c::new(__static_fancy_pointer_cast_0302(*match_))
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn find_string_const(this: *const Self, __key: *const string) -> __tree_const_iterator_4a92 {
        let mut parts = Self::__find_equal_string_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_4a92::__Cr_new___tree_node_7f6d_ptr_45ae3(__static_fancy_pointer_cast_113c(*match_))
    }
}

impl __tree_1b91 {
    #[inline]
    pub unsafe fn find_string(this: *const Self, __key: *const string) -> __tree_const_iterator_aed7 {
        let mut parts = Self::__find_equal_string_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_const_iterator_aed7::new(__static_fancy_pointer_cast_03ee(*match_))
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn find_i8_array(this: *const Self, __key: *const [i8; 7]) -> __tree_const_iterator_22d6 {
        let mut parts = Self::__Cr___find_equal_i8_array_i8_array_ref_const_1437_88628(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_const_iterator_22d6::new(__static_fancy_pointer_cast_eddd(*match_))
    }

    #[inline]
    pub unsafe fn find_string(this: *const Self, __key: *const string) -> __tree_const_iterator_22d6 {
        let mut parts = Self::__Cr___find_equal_string_string_ref_const_1437_c9c14(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_const_iterator_22d6::new(__static_fancy_pointer_cast_eddd(*match_))
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr_find_string_string_ref_const_1267_a05b9(
        this: *const Self,
        __key: *const string,
    ) -> __tree_const_iterator_string_3d7e {
        let mut parts = Self::__Cr___find_equal_string_string_ref_const_1437_16da1(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*match_).is_null() {
            return Self::__Cr_end_const_76506(this);
        }
        __tree_const_iterator_string_3d7e::__Cr_new___tree_node_string_void_ptr_ptr_bdc51(
            __static_fancy_pointer_cast_8c8e(*match_),
        )
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn __find_equal_string_const(this: *const Self, __v: *const string) -> pair_552f {
        Self::__find_equal_string(this as *mut Self, __v)
    }
}

impl __tree_77e3 {
    #[inline]
    pub unsafe fn __find_equal_string_const(this: *const Self, __v: *const string) -> pair_552f {
        Self::__find_equal_string(this as *mut Self, __v)
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __find_equal_string_const(this: *const Self, __v: *const string) -> pair_552f {
        Self::__Cr___find_equal_string_string_ref_1944_ef6ec(this as *mut Self, __v)
    }
}

impl __tree_1b91 {
    #[inline]
    pub unsafe fn __find_equal_string_const(this: *const Self, __v: *const string) -> pair_552f {
        Self::__find_equal_string(this as *mut Self, __v)
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_const_1437_b29bf(
        this: *const Self,
        __v: *const [i8; 10],
    ) -> pair_552f {
        Self::__Cr___find_equal_i8_array_i8_array_ref_1944_423d8(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_const_1437_c2552(
        this: *const Self,
        __v: *const [i8; 3],
    ) -> pair_552f {
        Self::__Cr___find_equal_i8_array_i8_array_ref_1944_4c443(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_const_1437_1b880(
        this: *const Self,
        __v: *const [i8; 4],
    ) -> pair_552f {
        Self::__Cr___find_equal_i8_array_i8_array_ref_1944_50912(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_const_1437_1472b(
        this: *const Self,
        __v: *const [i8; 5],
    ) -> pair_552f {
        Self::__Cr___find_equal_i8_array_i8_array_ref_1944_3fb00(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_const_1437_88628(
        this: *const Self,
        __v: *const [i8; 7],
    ) -> pair_552f {
        Self::__Cr___find_equal_i8_array_i8_array_ref_1944_5f144(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_string_string_ref_const_1437_c9c14(
        this: *const Self,
        __v: *const string,
    ) -> pair_552f {
        Self::__Cr___find_equal_string_string_ref_1944_eacf2(this as *mut Self, __v)
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr___find_equal_string_string_ref_const_1437_16da1(
        this: *const Self,
        __v: *const string,
    ) -> pair_552f {
        Self::__Cr___find_equal_string_string_ref_1944_b6e2a(this as *mut Self, __v)
    }
}

impl __tree_const_Item_ptr_9199 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_const_Item_ptr_void_ptr) {
        __tree_const_Item_ptr_9199___tree_deleter::call(
            &mut __tree_const_Item_ptr_9199___tree_deleter::new(this as *mut allocator_299f),
            __nd,
        );
    }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_const_Type_ptr_void_ptr) {
        __tree_const_Type_ptr_5ef6___tree_deleter::call(
            &mut __tree_const_Type_ptr_5ef6___tree_deleter::new(this as *mut allocator_cbad),
            __nd,
        );
    }
}

impl __tree_e16a {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node___value_type_fn_Symbol_void_ptr) {
        __tree_e16a___tree_deleter::call(&mut __tree_e16a___tree_deleter::new(this as *mut allocator_574c), __nd);
    }
}

impl __tree_34ed {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_626b) {
        __tree_34ed___tree_deleter::call(&mut __tree_34ed___tree_deleter::new(this as *mut allocator_143e), __nd);
    }
}

impl __tree_ef20 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_f607) {
        __tree_ef20___tree_deleter::call(&mut __tree_ef20___tree_deleter::new(this as *mut allocator_59ae), __nd);
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_dac4) {
        __tree_d4a6___tree_deleter::call(&mut __tree_d4a6___tree_deleter::new(this as *mut allocator_4721), __nd);
    }
}

impl __tree_d938 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_e233) {
        __tree_d938___tree_deleter::call(&mut __tree_d938___tree_deleter::new(this as *mut allocator_c36b), __nd);
    }
}

impl __tree_b174 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_9539) {
        __tree_b174___tree_deleter::call(&mut __tree_b174___tree_deleter::new(this as *mut allocator_9528), __nd);
    }
}

impl __tree_0a60 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_e12c) {
        __tree_0a60___tree_deleter::call(&mut __tree_0a60___tree_deleter::new(this as *mut allocator_200e), __nd);
    }
}

impl __tree_77e3 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_ef39) {
        __tree_77e3___tree_deleter::call(&mut __tree_77e3___tree_deleter::new(this as *mut allocator_9929), __nd);
    }
}

impl __tree_336d {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_0a9b) {
        __tree_336d___tree_deleter::call(&mut __tree_336d___tree_deleter::new(this as *mut allocator_8968), __nd);
    }
}

impl __tree_d516 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_5506) {
        __tree_d516___tree_deleter::call(&mut __tree_d516___tree_deleter::new(this as *mut allocator_eb67), __nd);
    }
}

impl __tree_4121 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_c194) {
        __tree_4121___tree_deleter::call(&mut __tree_4121___tree_deleter::new(this as *mut allocator_f9d7), __nd);
    }
}

impl __tree_5261 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_0463) {
        __tree_5261___tree_deleter::call(&mut __tree_5261___tree_deleter::new(this as *mut allocator_3112), __nd);
    }
}

impl __tree_87d0 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_6fc0) {
        __tree_87d0___tree_deleter::call(&mut __tree_87d0___tree_deleter::new(this as *mut allocator_4b7e), __nd);
    }
}

impl __tree_1524 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_a8af) {
        __tree_1524___tree_deleter::call(&mut __tree_1524___tree_deleter::new(this as *mut allocator_e28e), __nd);
    }
}

impl __tree_1b91 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_d861) {
        __tree_1b91___tree_deleter::call(&mut __tree_1b91___tree_deleter::new(this as *mut allocator_b8d9), __nd);
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_c7d7) {
        __tree_5310___tree_deleter::call(&mut __tree_5310___tree_deleter::new(this as *mut allocator_4e6e), __nd);
    }
}

impl __tree_4ebd {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_087f) {
        __tree_4ebd___tree_deleter::call(&mut __tree_4ebd___tree_deleter::new(this as *mut allocator_fda3), __nd);
    }
}

impl __tree_07ad {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_154f) {
        __tree_07ad___tree_deleter::call(&mut __tree_07ad___tree_deleter::new(this as *mut allocator_cbf4), __nd);
    }
}

impl __tree_d7a3 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_ebfa) {
        __tree_d7a3___tree_deleter::call(&mut __tree_d7a3___tree_deleter::new(this as *mut allocator_293a), __nd);
    }
}

impl __tree_7288 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_db3d) {
        __tree_7288___tree_deleter::call(&mut __tree_7288___tree_deleter::new(this as *mut allocator_5e07), __nd);
    }
}

impl __tree_789d {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_81d5) {
        __tree_789d___tree_deleter::call(&mut __tree_789d___tree_deleter::new(this as *mut allocator_d43d), __nd);
    }
}

impl __tree_31fe {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_327a) {
        __tree_31fe___tree_deleter::call(&mut __tree_31fe___tree_deleter::new(this as *mut allocator_4da8), __nd);
    }
}

impl __tree_1cc0 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_4225) {
        __tree_1cc0___tree_deleter::call(&mut __tree_1cc0___tree_deleter::new(this as *mut allocator_3a15), __nd);
    }
}

impl __tree_a362 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_c5c5) {
        __tree_a362___tree_deleter::call(&mut __tree_a362___tree_deleter::new(this as *mut allocator_6006), __nd);
    }
}

impl __tree_CppInclude_ab2b {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_CppInclude_void_ptr) {
        __tree_CppInclude_ab2b___tree_deleter::call(
            &mut __tree_CppInclude_ab2b___tree_deleter::new(this as *mut allocator___tree_node_CppInclude_void_ptr),
            __nd,
        );
    }
}

impl __tree_SourceId_020c {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_SourceId_void_ptr) {
        __tree_SourceId_020c___tree_deleter::call(
            &mut __tree_SourceId_020c___tree_deleter::new(this as *mut allocator___tree_node_SourceId_void_ptr),
            __nd,
        );
    }
}

impl __tree_SourcePosition_9a22 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_SourcePosition_void_ptr) {
        __tree_SourcePosition_9a22___tree_deleter::call(
            &mut __tree_SourcePosition_9a22___tree_deleter::new(this as *mut allocator_e41d),
            __nd,
        );
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __t: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __t, rt::zeroed!(true_type));
    }
}

impl __tree_7288 {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __t: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __t, rt::zeroed!(true_type));
    }
}

impl __tree_789d {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __t: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __t, rt::zeroed!(true_type));
    }
}

impl __tree_d4a6 {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __t: *mut Self, p2: true_type) {}
}

impl __tree_7288 {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __t: *mut Self, p2: true_type) {}
}

impl __tree_789d {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __t: *mut Self, p2: true_type) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_Item_ptr_9199___tree_deleter {
    pub __alloc_: *mut allocator_299f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_Type_ptr_5ef6___tree_deleter {
    pub __alloc_: *mut allocator_cbad,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e16a___tree_deleter {
    pub __alloc_: *mut allocator_574c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_34ed___tree_deleter {
    pub __alloc_: *mut allocator_143e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_ef20___tree_deleter {
    pub __alloc_: *mut allocator_59ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d4a6___tree_deleter {
    pub __alloc_: *mut allocator_4721,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d938___tree_deleter {
    pub __alloc_: *mut allocator_c36b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b174___tree_deleter {
    pub __alloc_: *mut allocator_9528,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0a60___tree_deleter {
    pub __alloc_: *mut allocator_200e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_77e3___tree_deleter {
    pub __alloc_: *mut allocator_9929,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_336d___tree_deleter {
    pub __alloc_: *mut allocator_8968,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d516___tree_deleter {
    pub __alloc_: *mut allocator_eb67,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4121___tree_deleter {
    pub __alloc_: *mut allocator_f9d7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5261___tree_deleter {
    pub __alloc_: *mut allocator_3112,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_87d0___tree_deleter {
    pub __alloc_: *mut allocator_4b7e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1524___tree_deleter {
    pub __alloc_: *mut allocator_e28e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1b91___tree_deleter {
    pub __alloc_: *mut allocator_b8d9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5310___tree_deleter {
    pub __alloc_: *mut allocator_4e6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4ebd___tree_deleter {
    pub __alloc_: *mut allocator_fda3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_07ad___tree_deleter {
    pub __alloc_: *mut allocator_cbf4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d7a3___tree_deleter {
    pub __alloc_: *mut allocator_293a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7288___tree_deleter {
    pub __alloc_: *mut allocator_5e07,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_789d___tree_deleter {
    pub __alloc_: *mut allocator_d43d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_31fe___tree_deleter {
    pub __alloc_: *mut allocator_4da8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1cc0___tree_deleter {
    pub __alloc_: *mut allocator_3a15,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_a362___tree_deleter {
    pub __alloc_: *mut allocator_6006,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_CppInclude_ab2b___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_CppInclude_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_SourceId_020c___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_SourceId_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_SourcePosition_9a22___tree_deleter {
    pub __alloc_: *mut allocator_e41d,
}

impl __tree_const_Item_ptr_9199___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_299f) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_const_Type_ptr_5ef6___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_cbad) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_e16a___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_574c) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_34ed___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_143e) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_ef20___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_59ae) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_d4a6___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_4721) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_d938___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_c36b) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_b174___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_9528) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_0a60___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_200e) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_77e3___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_9929) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_336d___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_8968) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_d516___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_eb67) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_4121___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_f9d7) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_5261___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_3112) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_87d0___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_4b7e) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_1524___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_e28e) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_1b91___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_b8d9) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_5310___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_4e6e) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_4ebd___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_fda3) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_07ad___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_cbf4) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_d7a3___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_293a) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_7288___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_5e07) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_789d___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_d43d) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_31fe___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_4da8) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_1cc0___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_3a15) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_a362___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_6006) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_CppInclude_ab2b___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_CppInclude_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_SourceId_020c___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_SourceId_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_SourcePosition_9a22___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_e41d) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_const_Item_ptr_9199___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_const_Item_ptr_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_4e9d((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_22f4::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_4e9d(right));
    }
}

impl __tree_const_Type_ptr_5ef6___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_const_Type_ptr_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_2d83((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_9095::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_2d83(right));
    }
}

impl __tree_e16a___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node___value_type_fn_Symbol_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_ab37((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_940a::destroy_pair_const_fn_Symbol_0(
            *(*this).__alloc_,
            __tree_node___value_type_fn_Symbol_void_ptr::__get_value(__ptr),
        );
        allocator_traits_940a::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_ab37(right));
    }
}

impl __tree_34ed___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_626b) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_a31c((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_4906::destroy_b40b(*(*this).__alloc_, __tree_node_626b::__get_value(__ptr));
        allocator_traits_4906::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_a31c(right));
    }
}

impl __tree_ef20___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_f607) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_579d((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_1b31::destroy_dccf(*(*this).__alloc_, __tree_node_f607::__get_value(__ptr));
        allocator_traits_1b31::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_579d(right));
    }
}

impl __tree_d4a6___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_dac4) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_2a02((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_be25::destroy_731b(*(*this).__alloc_, __tree_node_dac4::__get_value(__ptr));
        allocator_traits_be25::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_2a02(right));
    }
}

impl __tree_d938___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_e233) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_e204((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_fe48::destroy_448d(*(*this).__alloc_, __tree_node_e233::__get_value(__ptr));
        allocator_traits_fe48::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_e204(right));
    }
}

impl __tree_b174___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_9539) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_a832((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_3df7::destroy_17ea(*(*this).__alloc_, __tree_node_9539::__get_value(__ptr));
        allocator_traits_3df7::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_a832(right));
    }
}

impl __tree_0a60___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_e12c) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_054e((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_3413::destroy_0bad(*(*this).__alloc_, __tree_node_e12c::__get_value(__ptr));
        allocator_traits_3413::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_054e(right));
    }
}

impl __tree_77e3___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_ef39) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_0302((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_428d::destroy_94e0(*(*this).__alloc_, __tree_node_ef39::__get_value(__ptr));
        allocator_traits_428d::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_0302(right));
    }
}

impl __tree_336d___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_0a9b) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_3759((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_09ec::destroy_ed14(*(*this).__alloc_, __tree_node_0a9b::__get_value(__ptr));
        allocator_traits_09ec::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_3759(right));
    }
}

impl __tree_d516___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_5506) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_0016((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_0a89::destroy_9a88(*(*this).__alloc_, __tree_node_5506::__get_value(__ptr));
        allocator_traits_0a89::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_0016(right));
    }
}

impl __tree_4121___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_c194) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_189c((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_53d4::destroy_pair_const_string_LocalValue_0(
            *(*this).__alloc_,
            __tree_node_c194::__get_value(__ptr),
        );
        allocator_traits_53d4::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_189c(right));
    }
}

impl __tree_5261___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_0463) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_12cb((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_e922::destroy_pair_const_string_SourceId_0(
            *(*this).__alloc_,
            __tree_node_0463::__get_value(__ptr),
        );
        allocator_traits_e922::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_12cb(right));
    }
}

impl __tree_87d0___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_6fc0) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_7a7e((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_6a5a::destroy_e454(*(*this).__alloc_, __tree_node_6fc0::__get_value(__ptr));
        allocator_traits_6a5a::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_7a7e(right));
    }
}

impl __tree_1524___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_a8af) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_c660((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_ae01::destroy_pair_const_string_Symbol_0(
            *(*this).__alloc_,
            __tree_node_a8af::__get_value(__ptr),
        );
        allocator_traits_ae01::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_c660(right));
    }
}

impl __tree_1b91___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_d861) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_03ee((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_ec0f::destroy_pair_const_string_VisitResult_0(
            *(*this).__alloc_,
            __tree_node_d861::__get_value(__ptr),
        );
        allocator_traits_ec0f::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_03ee(right));
    }
}

impl __tree_5310___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_c7d7) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_eddd((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_04c6::destroy_pair_const_string_JsonValue_0(
            *(*this).__alloc_,
            __tree_node_c7d7::__Cr___get_value_4c9ba(__ptr),
        );
        allocator_traits_04c6::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_eddd(right));
    }
}

impl __tree_4ebd___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_087f) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_26aa((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_6daf::destroy_8c21(*(*this).__alloc_, __tree_node_087f::__get_value(__ptr));
        allocator_traits_6daf::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_26aa(right));
    }
}

impl __tree_07ad___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_154f) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_1188((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_f049::destroy_5012(*(*this).__alloc_, __tree_node_154f::__get_value(__ptr));
        allocator_traits_f049::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_1188(right));
    }
}

impl __tree_d7a3___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_ebfa) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_4a0a((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_c1c6::destroy_e6cf(*(*this).__alloc_, __tree_node_ebfa::__get_value(__ptr));
        allocator_traits_c1c6::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_4a0a(right));
    }
}

impl __tree_7288___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_db3d) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_3a8d((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_e3e8::destroy_c25d(*(*this).__alloc_, __tree_node_db3d::__get_value(__ptr));
        allocator_traits_e3e8::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_3a8d(right));
    }
}

impl __tree_789d___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_81d5) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_d933((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_2c9e::destroy_b61e(*(*this).__alloc_, __tree_node_81d5::__get_value(__ptr));
        allocator_traits_2c9e::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_d933(right));
    }
}

impl __tree_31fe___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_327a) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_7c58((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_359d::destroy_0166(*(*this).__alloc_, __tree_node_327a::__get_value(__ptr));
        allocator_traits_359d::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_7c58(right));
    }
}

impl __tree_1cc0___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_4225) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_306b((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_7c07::destroy_fe94(*(*this).__alloc_, __tree_node_4225::__get_value(__ptr));
        allocator_traits_7c07::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_306b(right));
    }
}

impl __tree_a362___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_c5c5) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_63c2((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_c9ca::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_63c2(right));
    }
}

impl __tree_CppInclude_ab2b___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_CppInclude_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_043c((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_14c6::destroy_CppInclude_0(
            *(*this).__alloc_,
            __tree_node_CppInclude_void_ptr::__get_value(__ptr),
        );
        allocator_traits_14c6::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_043c(right));
    }
}

impl __tree_SourceId_020c___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_SourceId_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_083a((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_b079::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_083a(right));
    }
}

impl __tree_SourcePosition_9a22___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_SourcePosition_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_71b5((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_1ed7::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_71b5(right));
    }
}

impl __tree_const_Type_ptr_5ef6 {
    // This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    // copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    // didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    // balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_Lambda(
        this: *mut Self,
        __src: *mut __tree_node_const_Type_ptr_void_ptr,
        __construct: __tree_const_Type_ptr_5ef6___copy_construct_tree_Lambda,
    ) -> *mut __tree_node_const_Type_ptr_void_ptr {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node_const_Type_ptr_void_ptr>();
        }
        let mut new_node = __tree_const_Type_ptr_5ef6___copy_construct_tree_Lambda::call(
            &raw const __construct,
            __tree_node_const_Type_ptr_void_ptr::__get_value(__src),
        );
        let ___new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_85cb::new___tree_deleter_0(
            Self::__construct_from_tree_Lambda(
                this,
                __static_fancy_pointer_cast_2d83((*__src).base.base.__left_),
                __construct,
            ),
            __tree_const_Type_ptr_5ef6___tree_deleter::new(this as *mut allocator_cbad),
        );
        let ___left = rt::guard(&raw mut left);
        let right = Self::__construct_from_tree_Lambda(
            this,
            __static_fancy_pointer_cast_2d83((*__src).base.__right_),
            __construct,
        );
        let new_node_ptr = unique_ptr_676c::release(&raw mut new_node);
        (*new_node_ptr).base.__is_black_ = (*__src).base.__is_black_;
        (*new_node_ptr).base.base.__left_ = __static_fancy_pointer_cast_15ff(unique_ptr_85cb::release(&raw mut left));
        (*new_node_ptr).base.__right_ = __static_fancy_pointer_cast_15ff(right);
        if !(*new_node_ptr).base.base.__left_.is_null() {
            (*(*new_node_ptr).base.base.__left_).__parent_ = __static_fancy_pointer_cast_86e2(new_node_ptr);
        }
        if !(*new_node_ptr).base.__right_.is_null() {
            (*(*new_node_ptr).base.__right_).__parent_ = __static_fancy_pointer_cast_86e2(new_node_ptr);
        }
        new_node_ptr
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr___construct_from_tree_Lambda___tree_node_7f6d_ptr_Lambda_1553_63ec0(
        this: *mut Self,
        __src: *mut __tree_node_7f6d,
        __construct: __tree_2d39___copy_construct_tree_Lambda,
    ) -> *mut __tree_node_7f6d {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node_7f6d>();
        }
        let mut new_node = __tree_2d39___copy_construct_tree_Lambda::call(
            &raw const __construct,
            __tree_node_7f6d::__Cr___get_value_b6dfa(__src),
        );
        let ___new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_adb2::__Cr_new___tree_deleter_0___tree_node_7f6d_ptr___tree_deleter_ref_176_1f9a8(
            Self::__Cr___construct_from_tree_Lambda___tree_node_7f6d_ptr_Lambda_1553_63ec0(
                this,
                __static_fancy_pointer_cast_113c((*__src).base.base.__left_),
                __construct,
            ),
            __tree_2d39___tree_deleter::__Cr_new_allocator_3c13_ref_f24ca(this as *mut allocator_3c13),
        );
        let ___left = rt::guard(&raw mut left);
        let right = Self::__Cr___construct_from_tree_Lambda___tree_node_7f6d_ptr_Lambda_1553_63ec0(
            this,
            __static_fancy_pointer_cast_113c((*__src).base.__right_),
            __construct,
        );
        let new_node_ptr = unique_ptr_473f::__Cr_release_ec84f(&raw mut new_node);
        (*new_node_ptr).base.__is_black_ = (*__src).base.__is_black_;
        (*new_node_ptr).base.base.__left_ =
            __static_fancy_pointer_cast_43e1(unique_ptr_adb2::__Cr_release_32f48(&raw mut left));
        (*new_node_ptr).base.__right_ = __static_fancy_pointer_cast_43e1(right);
        if !(*new_node_ptr).base.base.__left_.is_null() {
            (*(*new_node_ptr).base.base.__left_).__parent_ = __static_fancy_pointer_cast_6ff5(new_node_ptr);
        }
        if !(*new_node_ptr).base.__right_.is_null() {
            (*(*new_node_ptr).base.__right_).__parent_ = __static_fancy_pointer_cast_6ff5(new_node_ptr);
        }
        new_node_ptr
    }
}

impl __tree_const_Type_ptr_5ef6 {
    #[inline]
    pub unsafe fn __copy_construct_tree(
        this: *mut Self,
        __src: *mut __tree_node_const_Type_ptr_void_ptr,
    ) -> *mut __tree_node_const_Type_ptr_void_ptr {
        Self::__construct_from_tree_Lambda(
            this,
            __src,
            __tree_const_Type_ptr_5ef6___copy_construct_tree_Lambda { this_: this },
        )
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr___copy_construct_tree___tree_node_7f6d_ptr_b4280(
        this: *mut Self,
        __src: *mut __tree_node_7f6d,
    ) -> *mut __tree_node_7f6d {
        Self::__Cr___construct_from_tree_Lambda___tree_node_7f6d_ptr_Lambda_1553_63ec0(
            this,
            __src,
            __tree_2d39___copy_construct_tree_Lambda { this_: this },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___copy_construct_tree_Lambda {
    pub this_: *mut __tree_2d39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_Type_ptr_5ef6___copy_construct_tree_Lambda {
    pub this_: *mut __tree_const_Type_ptr_5ef6,
}

impl __tree_const_Type_ptr_5ef6___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *const *const Type) -> unique_ptr_676c {
        __tree_const_Type_ptr_5ef6::__construct_node_Type_ptr_ref((*this).this_, __val)
    }
}

impl __tree_2d39___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *const pair_const_string_string) -> unique_ptr_473f {
        __tree_2d39::__Cr___construct_node_pair_const_string_string_ref_pair_const_string_string_ref_2042_d3740(
            (*this).this_,
            __val,
        )
    }
}

impl __tree_const_Type_ptr_5ef6 {
    pub unsafe fn __Cr_ctor___tree_const_Type_ptr_5ef6_ref_2a1a9(this: *mut Self, __t: *const Self) {
        (*this).__begin_node_ = Self::__end_node(this);
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        _ = allocator_traits_9095::select_on_container_copy_construction_dc46(*Self::__node_alloc_const(__t));
        (*this).__size_ = 0;
        _ = *Self::value_comp_const(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) =
            __static_fancy_pointer_cast_15ff(Self::__copy_construct_tree(this, Self::__root(__t)));
        (*Self::__root(this)).base.__parent_ = Self::__end_node(this);
        (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c(__tree_min___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
        ));
        (*this).__size_ = Self::size(__t);
    }
}

impl __tree_2d39 {
    pub unsafe fn __Cr_ctor___tree_2d39_ref_156f5(this: *mut Self, __t: *const Self) {
        (*this).__begin_node_ = Self::__Cr___end_node_6c6b1(this);
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_b0b76();
        _ = allocator_traits_eb5f::select_on_container_copy_construction_b4e3(*Self::__Cr___node_alloc_const_58fd7(
            __t,
        ));
        (*this).__size_ = 0;
        _ = *Self::__Cr_value_comp_const_4cdf8(__t);
        if Self::__Cr_size_const_b1bb7(__t) == 0 {
            return;
        }
        *Self::__Cr___root_ptr_const_22035(this) = __static_fancy_pointer_cast_43e1(
            Self::__Cr___copy_construct_tree___tree_node_7f6d_ptr_b4280(this, Self::__Cr___root_const_8eb17(__t)),
        );
        (*Self::__Cr___root_const_8eb17(this)).base.__parent_ = Self::__Cr___end_node_6c6b1(this);
        (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c(__tree_min___tree_node_base_void_ptr_ptr(
            (*Self::__Cr___end_node_6c6b1(this)).__left_,
        ));
        (*this).__size_ = Self::__Cr_size_const_b1bb7(__t);
    }
}

impl __tree_const_Type_ptr_5ef6 {
    pub unsafe fn __Cr_ctor___tree_const_Type_ptr_5ef6_ref_43b33(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_de0b(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_6eee {
    pub unsafe fn ctor(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__Cr___end_node_c7f63(this);
        } else {
            (*(*Self::__Cr___end_node_c7f63(this)).__left_).__parent_ =
                __static_fancy_pointer_cast_de0b(Self::__Cr___end_node_c7f63(this));
            (*__t).__begin_node_ = Self::__Cr___end_node_c7f63(__t);
            (*Self::__Cr___end_node_c7f63(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_5310 {
    pub unsafe fn ctor(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__Cr___end_node_90d67(this);
        } else {
            (*(*Self::__Cr___end_node_90d67(this)).__left_).__parent_ =
                __static_fancy_pointer_cast_de0b(Self::__Cr___end_node_90d67(this));
            (*__t).__begin_node_ = Self::__Cr___end_node_90d67(__t);
            (*Self::__Cr___end_node_90d67(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_d7a3 {
    pub unsafe fn ctor(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_de0b(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_7288 {
    pub unsafe fn ctor(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_de0b(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_789d {
    pub unsafe fn ctor(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_de0b(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_31fe {
    pub unsafe fn ctor(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_de0b(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_a362 {
    pub unsafe fn ctor(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_de0b(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_CppInclude_ab2b {
    pub unsafe fn ctor___tree_CppInclude_ab2b_ref(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_de0b(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_d4a6 {
    pub unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: true_type) {
        Self::destroy(this, __static_fancy_pointer_cast_2a02((*Self::__end_node(this)).__left_));
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        __map_value_compare_string_b5f7::op_assign(
            this as *mut __map_value_compare_string_b5f7,
            *(__t as *mut __map_value_compare_string_b5f7),
        );
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_de0b(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_7288 {
    pub unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: true_type) {
        Self::destroy(this, __static_fancy_pointer_cast_3a8d((*Self::__end_node(this)).__left_));
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        __map_value_compare_SourceId_a540::op_assign(
            this as *mut __map_value_compare_SourceId_a540,
            *(__t as *mut __map_value_compare_SourceId_a540),
        );
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_de0b(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_789d {
    pub unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: true_type) {
        Self::destroy(this, __static_fancy_pointer_cast_d933((*Self::__end_node(this)).__left_));
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        __map_value_compare_SourceId_7336::op_assign(
            this as *mut __map_value_compare_SourceId_7336,
            *(__t as *mut __map_value_compare_SourceId_7336),
        );
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_de0b(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_ef20 {
    // Find upper_bound place to insert
    // Set __parent to parent of null leaf
    // Return reference to null leaf
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __v: *const pair_const_i32_0c2c,
    ) -> *mut *mut __tree_node_base_void_ptr {
        let mut nd = Self::__root(this);
        if !nd.is_null() {
            loop {
                if (*Self::value_comp(this)).call(*__v, *__tree_node_f607::__get_value(nd)) {
                    if !(*nd).base.base.__left_.is_null() {
                        nd = __static_fancy_pointer_cast_579d((*nd).base.base.__left_);
                    } else {
                        *__parent = __static_fancy_pointer_cast_6e49(nd);
                        return &raw mut (**__parent).__left_;
                    }
                } else if !(*nd).base.__right_.is_null() {
                    nd = __static_fancy_pointer_cast_579d((*nd).base.__right_);
                } else {
                    *__parent = __static_fancy_pointer_cast_6e49(nd);
                    return &raw mut (*nd).base.__right_;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left_
    }
}

impl __tree_const_Item_ptr_9199 {
    pub unsafe fn __find_equal_const_Item_ptr(this: *mut Self, __v: *const *const Item) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_const_Item_ptr_bde2(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_baf2::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_baf2::call(
                &raw const comp,
                __v,
                __tree_node_const_Item_ptr_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_less_5838::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_77e5(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_4e9d((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_5838::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_77e5(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_4e9d((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_77e5(nd), node_ptr);
            }
        }
    }
}

impl __tree_const_Type_ptr_5ef6 {
    pub unsafe fn __find_equal_const_Type_ptr(this: *mut Self, __v: *const *const Type) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent: *mut TypeLess = __as_transparent_const_Type_ptr_TypeLess_0(Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_TypeLess_3836::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_TypeLess_3836::call(
                &raw const comp,
                __v,
                __tree_node_const_Type_ptr_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_TypeLess_214e::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_86e2(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_2d83((*nd).base.base.__left_);
            } else if __lazy_compare_result_TypeLess_214e::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_86e2(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_2d83((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_86e2(nd), node_ptr);
            }
        }
    }
}

impl __tree_e16a {
    pub unsafe fn __find_equal_fn(this: *mut Self, __v: *const Option<unsafe fn(*mut *const i8) -> bool>) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_fn_d6e7(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_2660::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_2660::call(
                &raw const comp,
                __v,
                __tree_node___value_type_fn_Symbol_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_less_fn_fn::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_b780(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_ab37((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_fn_fn::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_b780(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_ab37((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_b780(nd), node_ptr);
            }
        }
    }
}

impl __tree_34ed {
    pub unsafe fn __find_equal_const_ExternMacro_ptr(this: *mut Self, __v: *const *const ExternMacro) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_c9bf(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_7831::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_7831::call(&raw const comp, __v, __tree_node_626b::__get_value(nd));
            if __lazy_compare_result_less_7388::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_2a8d(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_a31c((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_7388::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_2a8d(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_a31c((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_2a8d(nd), node_ptr);
            }
        }
    }
}

impl __tree_d4a6 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_96a3(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_7947::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_7947::call(&raw const comp, __v, __tree_node_dac4::__get_value(nd));
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_0d9a(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_2a02((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_0d9a(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_2a02((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_0d9a(nd), node_ptr);
            }
        }
    }
}

impl __tree_d938 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_09fd(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_4d90::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_4d90::call(&raw const comp, __v, __tree_node_e233::__get_value(nd));
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_fc81(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_e204((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_fc81(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_e204((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_fc81(nd), node_ptr);
            }
        }
    }
}

impl __tree_b174 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_2b69(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_9ddc::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_9ddc::call(&raw const comp, __v, __tree_node_9539::__get_value(nd));
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_982d(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_a832((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_982d(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_a832((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_982d(nd), node_ptr);
            }
        }
    }
}

impl __tree_0a60 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_8f00(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_8ffb::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_8ffb::call(&raw const comp, __v, __tree_node_e12c::__get_value(nd));
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_b6c7(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_054e((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_b6c7(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_054e((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_b6c7(nd), node_ptr);
            }
        }
    }
}

impl __tree_77e3 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_69fb(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_239b::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_239b::call(&raw const comp, __v, __tree_node_ef39::__get_value(nd));
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_e7f5(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_0302((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_e7f5(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_0302((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_e7f5(nd), node_ptr);
            }
        }
    }
}

impl __tree_2d39 {
    pub unsafe fn __Cr___find_equal_string_string_ref_1944_ef6ec(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__Cr___root_const_8eb17(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_6c6b1(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_22035(this);
        let transparent = __as_transparent_string_33f3(*Self::__Cr_value_comp_8db23(this));
        let comp = __lazy_synth_three_way_comparator_91ce::__Cr_new___map_value_compare_string_d2b3_ref_34176(
            &raw const transparent,
        );
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_91ce::__Cr_call_string_ref_pair_const_string_string_ref_const_a9f4c(
                    &raw const comp,
                    __v,
                    __tree_node_7f6d::__Cr___get_value_b6dfa(nd),
                );
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_6ff5(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_113c((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_6ff5(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_113c((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_6ff5(nd), node_ptr);
            }
        }
    }
}

impl __tree_336d {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_aaab(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_9ca1::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_9ca1::call(&raw const comp, __v, __tree_node_0a9b::__get_value(nd));
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_62c6(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_3759((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_62c6(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_3759((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_62c6(nd), node_ptr);
            }
        }
    }
}

impl __tree_6eee {
    pub unsafe fn __Cr___find_equal_string_string_ref_1944_dec64(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__Cr___root_const_39448(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_c7f63(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_cdbac(this);
        let transparent = __as_transparent_string_a409(*Self::__Cr_value_comp_18ef8(this));
        let comp = __lazy_synth_three_way_comparator_8279::__Cr_new___map_value_compare_string_2888_ref_54ab4(
            &raw const transparent,
        );
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_8279::__Cr_call_string_ref_pair_const_string_usize_ref_const_86ad6(
                    &raw const comp,
                    __v,
                    __tree_node_2ade::__Cr___get_value_6bcbc(nd),
                );
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_7678(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_c36d((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_7678(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_c36d((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_7678(nd), node_ptr);
            }
        }
    }
}

impl __tree_d516 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_ca28(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_849f::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_849f::call(&raw const comp, __v, __tree_node_5506::__get_value(nd));
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_d854(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_0016((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_d854(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_0016((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_d854(nd), node_ptr);
            }
        }
    }
}

impl __tree_4121 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_55d2(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_3f1e::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_3f1e::call(&raw const comp, __v, __tree_node_c194::__get_value(nd));
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_044d(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_189c((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_044d(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_189c((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_044d(nd), node_ptr);
            }
        }
    }
}

impl __tree_5261 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_cf93(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_f320::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_f320::call(&raw const comp, __v, __tree_node_0463::__get_value(nd));
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_b7f2(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_12cb((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_b7f2(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_12cb((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_b7f2(nd), node_ptr);
            }
        }
    }
}

impl __tree_87d0 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_c394(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_c1ee::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_c1ee::call(&raw const comp, __v, __tree_node_6fc0::__get_value(nd));
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_9ac7(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_7a7e((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_9ac7(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_7a7e((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_9ac7(nd), node_ptr);
            }
        }
    }
}

impl __tree_1524 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_7320(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_641a::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_641a::call(&raw const comp, __v, __tree_node_a8af::__get_value(nd));
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_37fb(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_c660((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_37fb(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_c660((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_37fb(nd), node_ptr);
            }
        }
    }
}

impl __tree_1b91 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_d9b5(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_5bc1::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_5bc1::call(&raw const comp, __v, __tree_node_d861::__get_value(nd));
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_ee32(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_03ee((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_ee32(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_03ee((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_ee32(nd), node_ptr);
            }
        }
    }
}

impl __tree_5310 {
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_1944_423d8(
        this: *mut Self,
        __v: *const [i8; 10],
    ) -> pair_552f {
        let mut nd = Self::__Cr___root_const_46558(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_90d67(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_1c361(this);
        let transparent = __as_transparent_string_cf54(*Self::__Cr_value_comp_6b43d(this));
        let comp = __lazy_synth_three_way_comparator_3fa1::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_3fa1::call(
                &raw const comp,
                __v,
                __tree_node_c7d7::__Cr___get_value_4c9ba(nd),
            );
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_eddd((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_eddd((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_1944_4c443(
        this: *mut Self,
        __v: *const [i8; 3],
    ) -> pair_552f {
        let mut nd = Self::__Cr___root_const_46558(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_90d67(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_1c361(this);
        let transparent = __as_transparent_string_cf54(*Self::__Cr_value_comp_6b43d(this));
        let comp = __lazy_synth_three_way_comparator_6551::__Cr_new___map_value_compare_string_5280_ref_bf9fb(
            &raw const transparent,
        );
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_6551::__Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_c1a20(
                    &raw const comp,
                    __v,
                    __tree_node_c7d7::__Cr___get_value_4c9ba(nd),
                );
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_eddd((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_eddd((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_1944_50912(
        this: *mut Self,
        __v: *const [i8; 4],
    ) -> pair_552f {
        let mut nd = Self::__Cr___root_const_46558(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_90d67(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_1c361(this);
        let transparent = __as_transparent_string_cf54(*Self::__Cr_value_comp_6b43d(this));
        let comp = __lazy_synth_three_way_comparator_a800::__Cr_new___map_value_compare_string_5280_ref_3b030(
            &raw const transparent,
        );
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_a800::__Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_6e925(
                    &raw const comp,
                    __v,
                    __tree_node_c7d7::__Cr___get_value_4c9ba(nd),
                );
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_eddd((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_eddd((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_1944_3fb00(
        this: *mut Self,
        __v: *const [i8; 5],
    ) -> pair_552f {
        let mut nd = Self::__Cr___root_const_46558(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_90d67(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_1c361(this);
        let transparent = __as_transparent_string_cf54(*Self::__Cr_value_comp_6b43d(this));
        let comp = __lazy_synth_three_way_comparator_225d::__Cr_new___map_value_compare_string_5280_ref_c7821(
            &raw const transparent,
        );
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_225d::__Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_2ff40(
                    &raw const comp,
                    __v,
                    __tree_node_c7d7::__Cr___get_value_4c9ba(nd),
                );
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_eddd((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_eddd((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_1944_5f144(
        this: *mut Self,
        __v: *const [i8; 7],
    ) -> pair_552f {
        let mut nd = Self::__Cr___root_const_46558(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_90d67(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_1c361(this);
        let transparent = __as_transparent_string_cf54(*Self::__Cr_value_comp_6b43d(this));
        let comp = __lazy_synth_three_way_comparator_17bf::__Cr_new___map_value_compare_string_5280_ref_e3ddf(
            &raw const transparent,
        );
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_17bf::__Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_bedcf(
                    &raw const comp,
                    __v,
                    __tree_node_c7d7::__Cr___get_value_4c9ba(nd),
                );
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_eddd((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_eddd((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___find_equal_string_string_ref_1944_eacf2(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__Cr___root_const_46558(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_90d67(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_1c361(this);
        let transparent = __as_transparent_string_cf54(*Self::__Cr_value_comp_6b43d(this));
        let comp = __lazy_synth_three_way_comparator_6ea1::__Cr_new___map_value_compare_string_5280_ref_b3fd3(
            &raw const transparent,
        );
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_6ea1::__Cr_call_string_ref_pair_const_string_JsonValue_ref_cons_a8c61(
                    &raw const comp,
                    __v,
                    __tree_node_c7d7::__Cr___get_value_4c9ba(nd),
                );
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_eddd((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_eddd((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_6e01(nd), node_ptr);
            }
        }
    }
}

impl __tree_4ebd {
    pub unsafe fn __find_equal_InstanceTypeTree_ptr(this: *mut Self, __v: *const *mut InstanceTypeTree) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent: *mut __map_value_compare_4726 = __as_transparent_8688(Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_d486::new(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_d486::call(&raw const comp, __v, __tree_node_087f::__get_value(nd));
            if __lazy_compare_result_ebe4::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_b992(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_26aa((*nd).base.base.__left_);
            } else if __lazy_compare_result_ebe4::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_b992(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_26aa((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_b992(nd), node_ptr);
            }
        }
    }
}

impl __tree_07ad {
    pub unsafe fn __find_equal_DefinitionLocation(this: *mut Self, __v: *const DefinitionLocation) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_ed58(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_1f98::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_1f98::call(&raw const comp, __v, __tree_node_154f::__get_value(nd));
            if __lazy_compare_result_less_48ef::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_2388(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_1188((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_48ef::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_2388(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_1188((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_2388(nd), node_ptr);
            }
        }
    }
}

impl __tree_d7a3 {
    pub unsafe fn __find_equal_SourceId(this: *mut Self, __v: *const SourceId) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_SourceId_255f(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_4c00::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_4c00::call(&raw const comp, __v, __tree_node_ebfa::__get_value(nd));
            if __lazy_compare_result_less_SourceId_SourceId::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_7a47(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_4a0a((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_SourceId_SourceId::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_7a47(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_4a0a((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_7a47(nd), node_ptr);
            }
        }
    }
}

impl __tree_7288 {
    pub unsafe fn __find_equal_SourceId(this: *mut Self, __v: *const SourceId) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_SourceId_791f(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_5386::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_5386::call(&raw const comp, __v, __tree_node_db3d::__get_value(nd));
            if __lazy_compare_result_less_SourceId_SourceId::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_29f0(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_3a8d((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_SourceId_SourceId::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_29f0(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_3a8d((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_29f0(nd), node_ptr);
            }
        }
    }
}

impl __tree_789d {
    pub unsafe fn __find_equal_SourceId(this: *mut Self, __v: *const SourceId) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_SourceId_e545(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_f5d4::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_f5d4::call(&raw const comp, __v, __tree_node_81d5::__get_value(nd));
            if __lazy_compare_result_less_SourceId_SourceId::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_9a79(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_d933((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_SourceId_SourceId::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_9a79(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_d933((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_9a79(nd), node_ptr);
            }
        }
    }
}

impl __tree_31fe {
    pub unsafe fn __find_equal_SourceId(this: *mut Self, __v: *const SourceId) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_SourceId_850f(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_d0ed::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_d0ed::call(&raw const comp, __v, __tree_node_327a::__get_value(nd));
            if __lazy_compare_result_less_SourceId_SourceId::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_0fee(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_7c58((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_SourceId_SourceId::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_0fee(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_7c58((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_0fee(nd), node_ptr);
            }
        }
    }
}

impl __tree_1cc0 {
    pub unsafe fn __find_equal_SourceId(this: *mut Self, __v: *const SourceId) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_SourceId_4be6(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_e59c::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_e59c::call(&raw const comp, __v, __tree_node_4225::__get_value(nd));
            if __lazy_compare_result_less_SourceId_SourceId::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_fd87(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_306b((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_SourceId_SourceId::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_fd87(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_306b((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_fd87(nd), node_ptr);
            }
        }
    }
}

impl __tree_a362 {
    pub unsafe fn __find_equal_pair_TorqueMacro_ptr_SourceId(
        this: *mut Self,
        __v: *const pair_TorqueMacro_ptr_SourceId,
    ) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_9c97(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_251b::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_251b::call(*__v, *__tree_node_c5c5::__get_value(nd));
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_bb19(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_63c2((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_bb19(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_63c2((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_bb19(nd), node_ptr);
            }
        }
    }
}

impl __tree_string_f36e {
    pub unsafe fn __Cr___find_equal_string_string_ref_1944_b6e2a(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__Cr___root_const_54f0e(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_4a7db(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_7ab65(this);
        let transparent = __as_transparent_string_less_string_0(*Self::__Cr_value_comp_e2231(this));
        let comp = __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
                __v,
                __tree_node_string_void_ptr::__Cr___get_value_cbe4f(nd),
            );
            if comp_res.__Cr___less_const_b941e() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_736c(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_8c8e((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_736c(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_8c8e((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_736c(nd), node_ptr);
            }
        }
    }
}

impl __tree_CppInclude_ab2b {
    pub unsafe fn __find_equal_CppInclude(this: *mut Self, __v: *const CppInclude) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_CppInclude_less_CppInclude_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_CppInclude_CppInclude::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_CppInclude_CppInclude::call(
                &raw const comp,
                __v,
                __tree_node_CppInclude_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_less_CppInclude_CppInclude::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_efdf(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_043c((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_CppInclude_CppInclude::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_efdf(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_043c((*nd).base.__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_efdf(nd), node_ptr);
            }
        }
    }
}

impl __tree_SourceId_020c {
    pub unsafe fn __find_equal_SourceId(this: *mut Self, __v: *const SourceId) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_542c(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_SourceId_less_SourceId_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_SourceId_SourceId::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_SourceId_SourceId::call(
                &raw const comp,
                __v,
                __tree_node_SourceId_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_less_SourceId_SourceId::__less(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_96d9(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_083a((*nd).base.__left_);
            } else if __lazy_compare_result_less_SourceId_SourceId::__greater(&raw const comp_res) {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_d702(__static_fancy_pointer_cast_96d9(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_083a((*nd).__right_);
            } else {
                return pair_552f::new_d702(__static_fancy_pointer_cast_96d9(nd), node_ptr);
            }
        }
    }
}

impl __tree_const_Item_ptr_9199 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_const_Type_ptr_5ef6 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_e16a {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_34ed {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_ef20 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_d4a6 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_d938 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_b174 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_0a60 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_77e3 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_2d39 {
    pub unsafe fn __Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_c373c(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr(
            (*Self::__Cr___end_node_6c6b1(this)).__left_,
            *__child,
        );
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_336d {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_6eee {
    pub unsafe fn __Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_10d64(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr(
            (*Self::__Cr___end_node_c7f63(this)).__left_,
            *__child,
        );
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_d516 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_4121 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_5261 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_87d0 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_1524 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_1b91 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_5310 {
    pub unsafe fn __Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_f5955(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr(
            (*Self::__Cr___end_node_90d67(this)).__left_,
            *__child,
        );
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_4ebd {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_07ad {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_d7a3 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_7288 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_789d {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_31fe {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_1cc0 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_a362 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_string_f36e {
    pub unsafe fn __Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_5fb23(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr(
            (*Self::__Cr___end_node_4a7db(this)).__left_,
            *__child,
        );
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_CppInclude_ab2b {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_SourceId_020c {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_3b7c((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_const_Item_ptr_9199 {
    pub unsafe fn __construct_node_const_Item_ptr(this: *mut Self, __args: *mut *const Item) -> unique_ptr_0b15 {
        let na: *mut allocator_299f = Self::__node_alloc(this);
        let mut h = unique_ptr_0b15::new_5e9d(
            allocator_traits_22f4::allocate(na, 1),
            __tree_node_destructor_e750::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_da98(unique_ptr_0b15::op_deref_5cf2(&raw const h), *na, *__args);
        (*unique_ptr_0b15::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_const_Type_ptr_5ef6 {
    pub unsafe fn __construct_node_const_Type_ptr(this: *mut Self, __args: *mut *const Type) -> unique_ptr_676c {
        let na: *mut allocator_cbad = Self::__node_alloc(this);
        let mut h = unique_ptr_676c::new_471a(
            allocator_traits_9095::allocate(na, 1),
            __tree_node_destructor_3025::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9482(unique_ptr_676c::op_deref_8515(&raw const h), *na, *__args);
        (*unique_ptr_676c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_Type_ptr_ref(this: *mut Self, __args: *const *const Type) -> unique_ptr_676c {
        let na: *mut allocator_cbad = Self::__node_alloc(this);
        let mut h = unique_ptr_676c::new_471a(
            allocator_traits_9095::allocate(na, 1),
            __tree_node_destructor_3025::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_4d93(unique_ptr_676c::op_deref_8515(&raw const h), *na, *__args);
        (*unique_ptr_676c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_e16a {
    pub unsafe fn __construct_node_3ca3(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_fn_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_cc69 {
        let na: *mut allocator_574c = Self::__node_alloc(this);
        let mut h = unique_ptr_cc69::new_117f(
            allocator_traits_940a::allocate(na, 1),
            __tree_node_destructor_a4d1::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_7dfd(unique_ptr_cc69::op_deref_83bd(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_cc69::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_34ed {
    pub unsafe fn __construct_node_0997(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_ExternMacro_ptr_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_b209 {
        let na: *mut allocator_143e = Self::__node_alloc(this);
        let mut h = unique_ptr_b209::new_fd62(
            allocator_traits_4906::allocate(na, 1),
            __tree_node_destructor_2f74::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_c798(unique_ptr_b209::op_deref_aced(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_b209::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_ef20 {
    pub unsafe fn __construct_node_5618(
        this: *mut Self,
        __args: *mut pair_i32_unique_ptr_InstanceTypeTree,
    ) -> unique_ptr_3e87 {
        let na: *mut allocator_59ae = Self::__node_alloc(this);
        let mut h = unique_ptr_3e87::new_bffe(
            allocator_traits_1b31::allocate(na, 1),
            __tree_node_destructor_53f6::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_93be(unique_ptr_3e87::op_deref_6930(&raw const h), *na, __args);
        (*unique_ptr_3e87::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_d4a6 {
    pub unsafe fn __Cr___construct_node_string_ref_const_JsonObject_ptr_string_ref_JsonObject_ptr_ref_2042_0cd27(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut *const JsonObject,
    ) -> unique_ptr_5400 {
        let na: *mut allocator_4721 = Self::__node_alloc(this);
        let mut h = unique_ptr_5400::new_d39b(
            allocator_traits_be25::allocate(na, 1),
            __tree_node_destructor_50d6::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_33e3(unique_ptr_5400::op_deref_c812(&raw const h), *na, __args, __args_2);
        (*unique_ptr_5400::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __Cr___construct_node_string_ref_const_JsonObject_ptr_string_ref_JsonObject_ptr_ref_2042_540dd(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut *const JsonObject,
    ) -> unique_ptr_5400 {
        let na: *mut allocator_4721 = Self::__node_alloc(this);
        let mut h = unique_ptr_5400::new_d39b(
            allocator_traits_be25::allocate(na, 1),
            __tree_node_destructor_50d6::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_3729(unique_ptr_5400::op_deref_c812(&raw const h), *na, __args, __args_2);
        (*unique_ptr_5400::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_d938 {
    pub unsafe fn __construct_node_f897(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> unique_ptr_b64e {
        let na: *mut allocator_c36b = Self::__node_alloc(this);
        let mut h = unique_ptr_b64e::new_c824(
            allocator_traits_fe48::allocate(na, 1),
            __tree_node_destructor_35d5::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_121e(unique_ptr_b64e::op_deref_8745(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_b64e::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_b174 {
    pub unsafe fn __construct_node_325f(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> unique_ptr_43c3 {
        let na: *mut allocator_9528 = Self::__node_alloc(this);
        let mut h = unique_ptr_43c3::new_2ab4(
            allocator_traits_3df7::allocate(na, 1),
            __tree_node_destructor_4358::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_be97(unique_ptr_43c3::op_deref_71e2(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_43c3::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_0a60 {
    pub unsafe fn __construct_node_71d6(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> unique_ptr_2ec0 {
        let na: *mut allocator_200e = Self::__node_alloc(this);
        let mut h = unique_ptr_2ec0::new_464e(
            allocator_traits_3413::allocate(na, 1),
            __tree_node_destructor_9f76::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_c9df(unique_ptr_2ec0::op_deref_8edb(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2ec0::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_77e3 {
    pub unsafe fn __construct_node_8a17(this: *mut Self, __args: *mut pair_const_string_ab2a) -> unique_ptr_5f73 {
        let na: *mut allocator_9929 = Self::__node_alloc(this);
        let mut h = unique_ptr_5f73::new_9716(
            allocator_traits_428d::allocate(na, 1),
            __tree_node_destructor_699e::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9101(unique_ptr_5f73::op_deref_444f(&raw const h), *na, __args);
        (*unique_ptr_5f73::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_2d39 {
    pub unsafe fn __Cr___construct_node_pair_const_string_string_ref_pair_const_string_string_ref_2042_d3740(
        this: *mut Self,
        __args: *const pair_const_string_string,
    ) -> unique_ptr_473f {
        let na: *mut allocator_3c13 = Self::__Cr___node_alloc_7748c(this);
        let mut h = unique_ptr_473f::new_ad25(
            allocator_traits_eb5f::__Cr_allocate_allocator_3c13_ref_usize_a6322(na, 1),
            __tree_node_destructor_de30::__Cr_new_allocator_3c13_ref_bool_372f6(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_e0cf(unique_ptr_473f::op_deref_b7fb(&raw const h), *na, __args);
        (*unique_ptr_473f::__Cr_get_deleter_9c00d(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_d943(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> unique_ptr_473f {
        let na: *mut allocator_3c13 = Self::__Cr___node_alloc_7748c(this);
        let mut h = unique_ptr_473f::new_ad25(
            allocator_traits_eb5f::__Cr_allocate_allocator_3c13_ref_usize_a6322(na, 1),
            __tree_node_destructor_de30::__Cr_new_allocator_3c13_ref_bool_372f6(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9d58(unique_ptr_473f::op_deref_b7fb(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_473f::__Cr_get_deleter_9c00d(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_8520(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> unique_ptr_473f {
        let na: *mut allocator_3c13 = Self::__Cr___node_alloc_7748c(this);
        let mut h = unique_ptr_473f::new_ad25(
            allocator_traits_eb5f::__Cr_allocate_allocator_3c13_ref_usize_a6322(na, 1),
            __tree_node_destructor_de30::__Cr_new_allocator_3c13_ref_bool_372f6(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_c2a4(unique_ptr_473f::op_deref_b7fb(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_473f::__Cr_get_deleter_9c00d(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __Cr___construct_node_pair_const_string_string_pair_const_string_string_ref_2042_d38a7(
        this: *mut Self,
        __args: *mut pair_const_string_string,
    ) -> unique_ptr_473f {
        let na: *mut allocator_3c13 = Self::__Cr___node_alloc_7748c(this);
        let mut h = unique_ptr_473f::new_ad25(
            allocator_traits_eb5f::__Cr_allocate_allocator_3c13_ref_usize_a6322(na, 1),
            __tree_node_destructor_de30::__Cr_new_allocator_3c13_ref_bool_372f6(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_acb3(unique_ptr_473f::op_deref_b7fb(&raw const h), *na, __args);
        (*unique_ptr_473f::__Cr_get_deleter_9c00d(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __Cr___construct_node_string_ref_string_ref_string_ref_string_ref_2042_3a78a(
        this: *mut Self,
        __args: *mut string,
        __args_2: *const string,
    ) -> unique_ptr_473f {
        let na: *mut allocator_3c13 = Self::__Cr___node_alloc_7748c(this);
        let mut h = unique_ptr_473f::new_ad25(
            allocator_traits_eb5f::__Cr_allocate_allocator_3c13_ref_usize_a6322(na, 1),
            __tree_node_destructor_de30::__Cr_new_allocator_3c13_ref_bool_372f6(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_621c(unique_ptr_473f::op_deref_b7fb(&raw const h), *na, __args, __args_2);
        (*unique_ptr_473f::__Cr_get_deleter_9c00d(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_336d {
    pub unsafe fn __construct_node_cc3c(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> unique_ptr_bf15 {
        let na: *mut allocator_8968 = Self::__node_alloc(this);
        let mut h = unique_ptr_bf15::new_9efb(
            allocator_traits_09ec::allocate(na, 1),
            __tree_node_destructor_938c::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1fd5(unique_ptr_bf15::op_deref_50ab(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_bf15::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_6eee {
    pub unsafe fn __construct_node_68b6(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> unique_ptr_f3c8 {
        let na: *mut allocator_28b7 = Self::__Cr___node_alloc_bc0db(this);
        let mut h = unique_ptr_f3c8::new_5f65(
            allocator_traits_a5a6::__Cr_allocate_allocator_28b7_ref_usize_341fa(na, 1),
            __tree_node_destructor_f96f::__Cr_new_allocator_28b7_ref_bool_05623(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_95d3(unique_ptr_f3c8::op_deref_f4e2(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_f3c8::__Cr_get_deleter_86178(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_d516 {
    pub unsafe fn __construct_node_string_ref_1d87(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut *mut BitFieldStructDeclaration,
    ) -> unique_ptr_985e {
        let na: *mut allocator_eb67 = Self::__node_alloc(this);
        let mut h = unique_ptr_985e::new_8a3f(
            allocator_traits_0a89::allocate(na, 1),
            __tree_node_destructor_7155::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_328c(unique_ptr_985e::op_deref_33ce(&raw const h), *na, __args, __args_2);
        (*unique_ptr_985e::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_string_ref_d86b(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut *mut BitFieldStructDeclaration,
    ) -> unique_ptr_985e {
        let na: *mut allocator_eb67 = Self::__node_alloc(this);
        let mut h = unique_ptr_985e::new_8a3f(
            allocator_traits_0a89::allocate(na, 1),
            __tree_node_destructor_7155::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_8aaf(unique_ptr_985e::op_deref_33ce(&raw const h), *na, __args, __args_2);
        (*unique_ptr_985e::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_4121 {
    pub unsafe fn __construct_node_pair_const_string_LocalValue(
        this: *mut Self,
        __args: *mut pair_const_string_LocalValue,
    ) -> unique_ptr_a1da {
        let na: *mut allocator_f9d7 = Self::__node_alloc(this);
        let mut h = unique_ptr_a1da::new_730d(
            allocator_traits_53d4::allocate(na, 1),
            __tree_node_destructor_5247::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_0001(unique_ptr_a1da::op_deref_c37c(&raw const h), *na, __args);
        (*unique_ptr_a1da::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_5261 {
    pub unsafe fn __construct_node_string_ref_SourceId(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SourceId,
    ) -> unique_ptr_94b1 {
        let na: *mut allocator_3112 = Self::__node_alloc(this);
        let mut h = unique_ptr_94b1::new_2151(
            allocator_traits_e922::allocate(na, 1),
            __tree_node_destructor_eed5::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_79e3(unique_ptr_94b1::op_deref_fc5c(&raw const h), *na, __args, __args_2);
        (*unique_ptr_94b1::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_87d0 {
    pub unsafe fn __construct_node_string_ref_SourcePosition(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut SourcePosition,
    ) -> unique_ptr_f4d1 {
        let na: *mut allocator_4b7e = Self::__node_alloc(this);
        let mut h = unique_ptr_f4d1::new_1293(
            allocator_traits_6a5a::allocate(na, 1),
            __tree_node_destructor_394a::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_43b0(unique_ptr_f4d1::op_deref_ae09(&raw const h), *na, __args, __args_2);
        (*unique_ptr_f4d1::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_1524 {
    pub unsafe fn __construct_node_bb4c(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> unique_ptr_8dbc {
        let na: *mut allocator_e28e = Self::__node_alloc(this);
        let mut h = unique_ptr_8dbc::new_b11e(
            allocator_traits_ae01::allocate(na, 1),
            __tree_node_destructor_64ae::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_38cf(unique_ptr_8dbc::op_deref_c763(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_8dbc::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_1b91 {
    pub unsafe fn __construct_node_5913(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> unique_ptr_88b4 {
        let na: *mut allocator_b8d9 = Self::__node_alloc(this);
        let mut h = unique_ptr_88b4::new_4067(
            allocator_traits_ec0f::allocate(na, 1),
            __tree_node_destructor_b612::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_cbb0(unique_ptr_88b4::op_deref_61b5(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_88b4::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_5310 {
    pub unsafe fn __construct_node_c491(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> unique_ptr_cd7f {
        let na: *mut allocator_4e6e = Self::__Cr___node_alloc_4f597(this);
        let mut h = unique_ptr_cd7f::new_1818(
            allocator_traits_04c6::__Cr_allocate_allocator_4e6e_ref_usize_0ff32(na, 1),
            __tree_node_destructor_3916::__Cr_new_allocator_4e6e_ref_bool_90ccd(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_f716(unique_ptr_cd7f::op_deref_dfbf(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_cd7f::__Cr_get_deleter_aa61b(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_eb84(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> unique_ptr_cd7f {
        let na: *mut allocator_4e6e = Self::__Cr___node_alloc_4f597(this);
        let mut h = unique_ptr_cd7f::new_1818(
            allocator_traits_04c6::__Cr_allocate_allocator_4e6e_ref_usize_0ff32(na, 1),
            __tree_node_destructor_3916::__Cr_new_allocator_4e6e_ref_bool_90ccd(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9b74(unique_ptr_cd7f::op_deref_dfbf(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_cd7f::__Cr_get_deleter_aa61b(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_pair_string_JsonValue(
        this: *mut Self,
        __args: *mut pair_string_JsonValue,
    ) -> unique_ptr_cd7f {
        let na: *mut allocator_4e6e = Self::__Cr___node_alloc_4f597(this);
        let mut h = unique_ptr_cd7f::new_1818(
            allocator_traits_04c6::__Cr_allocate_allocator_4e6e_ref_usize_0ff32(na, 1),
            __tree_node_destructor_3916::__Cr_new_allocator_4e6e_ref_bool_90ccd(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_6829(unique_ptr_cd7f::op_deref_dfbf(&raw const h), *na, __args);
        (*unique_ptr_cd7f::__Cr_get_deleter_aa61b(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_4ebd {
    pub unsafe fn __construct_node_effa(this: *mut Self, __args: *mut pair_e64d) -> unique_ptr_959c {
        let na: *mut allocator_fda3 = Self::__node_alloc(this);
        let mut h = unique_ptr_959c::new_e0cc(
            allocator_traits_6daf::allocate(na, 1),
            __tree_node_destructor_caea::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_23f0(unique_ptr_959c::op_deref_0a6e(&raw const h), *na, __args);
        (*unique_ptr_959c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_07ad {
    pub unsafe fn __construct_node_pair_DefinitionLocation_string(
        this: *mut Self,
        __args: *mut pair_DefinitionLocation_string,
    ) -> unique_ptr_d980 {
        let na: *mut allocator_cbf4 = Self::__node_alloc(this);
        let mut h = unique_ptr_d980::new_2e0f(
            allocator_traits_f049::allocate(na, 1),
            __tree_node_destructor_6ea4::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_2452(unique_ptr_d980::op_deref_08b1(&raw const h), *na, __args);
        (*unique_ptr_d980::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_d7a3 {
    pub unsafe fn __construct_node_ae89(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_SourceId_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_2e4f {
        let na: *mut allocator_293a = Self::__node_alloc(this);
        let mut h = unique_ptr_2e4f::new_4e75(
            allocator_traits_c1c6::allocate(na, 1),
            __tree_node_destructor_e8d5::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_af26(unique_ptr_2e4f::op_deref_3338(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2e4f::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_7288 {
    pub unsafe fn __construct_node_b579(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_SourceId_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_6a27 {
        let na: *mut allocator_5e07 = Self::__node_alloc(this);
        let mut h = unique_ptr_6a27::new_13a2(
            allocator_traits_e3e8::allocate(na, 1),
            __tree_node_destructor_c8d8::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_5c0c(unique_ptr_6a27::op_deref_853b(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_6a27::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_789d {
    pub unsafe fn __construct_node_f683(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_SourceId_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_6d76 {
        let na: *mut allocator_d43d = Self::__node_alloc(this);
        let mut h = unique_ptr_6d76::new_1df0(
            allocator_traits_2c9e::allocate(na, 1),
            __tree_node_destructor_24ef::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_f72b(unique_ptr_6d76::op_deref_2204(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_6d76::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_31fe {
    pub unsafe fn __construct_node_d733(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_SourceId_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_e913 {
        let na: *mut allocator_4da8 = Self::__node_alloc(this);
        let mut h = unique_ptr_e913::new_99f5(
            allocator_traits_359d::allocate(na, 1),
            __tree_node_destructor_d927::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_fc38(unique_ptr_e913::op_deref_2b01(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_e913::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_1cc0 {
    pub unsafe fn __construct_node_23f4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_SourceId_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_5aab {
        let na: *mut allocator_3a15 = Self::__node_alloc(this);
        let mut h = unique_ptr_5aab::new_0a03(
            allocator_traits_7c07::allocate(na, 1),
            __tree_node_destructor_86ad::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_2f8b(unique_ptr_5aab::op_deref_334c(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_5aab::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_a362 {
    pub unsafe fn __construct_node_f7cb(
        this: *mut Self,
        __args: *const pair_TorqueMacro_ptr_SourceId,
    ) -> unique_ptr_3252 {
        let na: *mut allocator_6006 = Self::__node_alloc(this);
        let mut h = unique_ptr_3252::new_a8bf(
            allocator_traits_c9ca::allocate(na, 1),
            __tree_node_destructor_5419::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_5715(unique_ptr_3252::op_deref_5c92(&raw const h), *na, *__args);
        (*unique_ptr_3252::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_string_f36e {
    pub unsafe fn __Cr___construct_node_string_ref_string_ref_2042_8cfe5(
        this: *mut Self,
        __args: *const string,
    ) -> unique_ptr_23fa {
        let na: *mut allocator___tree_node_string_void_ptr = Self::__Cr___node_alloc_08309(this);
        let mut h = unique_ptr_23fa::new_4f93(
            allocator_traits_5304::__Cr_allocate_allocator___tree_node_string_void_ptr_ref_usize_6f23f(na, 1),
            __tree_node_destructor_ed72::__Cr_new_allocator___tree_node_string_void_ptr_ref_bool_565e8(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_536e(unique_ptr_23fa::op_deref_8394(&raw const h), *na, __args);
        (*unique_ptr_23fa::__Cr_get_deleter_95d1d(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __Cr___construct_node_string_string_ref_2042_9bb81(
        this: *mut Self,
        __args: *mut string,
    ) -> unique_ptr_23fa {
        let na: *mut allocator___tree_node_string_void_ptr = Self::__Cr___node_alloc_08309(this);
        let mut h = unique_ptr_23fa::new_4f93(
            allocator_traits_5304::__Cr_allocate_allocator___tree_node_string_void_ptr_ref_usize_6f23f(na, 1),
            __tree_node_destructor_ed72::__Cr_new_allocator___tree_node_string_void_ptr_ref_bool_565e8(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_dcb5(unique_ptr_23fa::op_deref_8394(&raw const h), *na, __args);
        (*unique_ptr_23fa::__Cr_get_deleter_95d1d(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_CppInclude_ab2b {
    pub unsafe fn __construct_node_CppInclude(this: *mut Self, __args: *mut CppInclude) -> unique_ptr_eec5 {
        let na: *mut allocator___tree_node_CppInclude_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_eec5::new_3f32(
            allocator_traits_14c6::allocate(na, 1),
            __tree_node_destructor_46a8::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_ce24(unique_ptr_eec5::op_deref_1108(&raw const h), *na, __args);
        (*unique_ptr_eec5::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_SourceId_020c {
    pub unsafe fn __construct_node_SourceId_ref(this: *mut Self, __args: *const SourceId) -> unique_ptr_addd {
        let na: *mut allocator___tree_node_SourceId_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_addd::new_793a(
            allocator_traits_b079::allocate(na, 1),
            __tree_node_destructor_ee89::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9096(unique_ptr_addd::op_deref_6bd8(&raw const h), *na, *__args);
        (*unique_ptr_addd::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_SourceId(this: *mut Self, __args: *mut SourceId) -> unique_ptr_addd {
        let na: *mut allocator___tree_node_SourceId_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_addd::new_793a(
            allocator_traits_b079::allocate(na, 1),
            __tree_node_destructor_ee89::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_a37e(unique_ptr_addd::op_deref_6bd8(&raw const h), *na, *__args);
        (*unique_ptr_addd::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_ef20 {
    pub unsafe fn __emplace_multi_6fe4(
        this: *mut Self,
        __args: *mut pair_i32_unique_ptr_InstanceTypeTree,
    ) -> __tree_iterator_3432 {
        let mut h = Self::__construct_node_5618(this, __args);
        let ___h = rt::guard(&raw mut h);
        let mut parent = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        let child: *mut *mut __tree_node_base_void_ptr = Self::__find_leaf_high(
            this,
            &raw mut parent,
            __tree_node_f607::__get_value(unique_ptr_3e87::op_arrow(&raw const h)),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __static_fancy_pointer_cast_3d40(unique_ptr_3e87::get(&raw const h)),
        );
        __tree_iterator_3432::new(__static_fancy_pointer_cast_092b(unique_ptr_3e87::release(&raw mut h)))
    }
}

impl __tree_const_Type_ptr_5ef6 {
    pub unsafe fn __remove_node_pointer(
        this: *mut Self,
        __ptr: *mut __tree_node_const_Type_ptr_void_ptr,
    ) -> __tree_iterator_const_Type_ptr_52c6 {
        let mut r = __tree_iterator_const_Type_ptr_52c6::new(__ptr);
        __tree_iterator_const_Type_ptr_52c6::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_15ff(__ptr),
        );
        r
    }
}

impl __tree_4ebd {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_087f) -> __tree_iterator_3813 {
        let mut r = __tree_iterator_3813::new(__ptr);
        __tree_iterator_3813::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_9390(__ptr),
        );
        r
    }
}

impl __tree_const_Type_ptr_5ef6 {
    pub unsafe fn erase(
        this: *mut Self,
        __p: __tree_const_iterator_const_Type_ptr_01d5,
    ) -> __tree_iterator_const_Type_ptr_52c6 {
        let np = __tree_const_iterator_const_Type_ptr_01d5::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_cbad = Self::__node_alloc(this);
        allocator_traits_9095::deallocate(na, np, 1);
        r
    }
}

impl __tree_4ebd {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_2344) -> __tree_iterator_3813 {
        let np = __tree_const_iterator_2344::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_fda3 = Self::__node_alloc(this);
        allocator_traits_6daf::destroy_8c21(
            *na,
            __tree_const_iterator_2344::op_deref(&raw const __p) as *mut pair_4759,
        );
        allocator_traits_6daf::deallocate(na, np, 1);
        r
    }
}

impl __tree_b174 {
    pub unsafe fn __count_unique_string(this: *const Self, __k: *const string) -> usize {
        let mut rt_ = Self::__root(this);
        let comp = __lazy_synth_three_way_comparator_37fe::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res =
                __lazy_synth_three_way_comparator_37fe::call(&raw const comp, __k, __tree_node_9539::__get_value(rt_));
            if comp_res.__Cr___less_const_b941e() {
                rt_ = __static_fancy_pointer_cast_a832((*rt_).base.base.__left_);
            } else if comp_res.__Cr___greater_const_e12fc() {
                rt_ = __static_fancy_pointer_cast_a832((*rt_).base.__right_);
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_SourceId_020c {
    pub unsafe fn __count_unique_SourceId(this: *const Self, __k: *const SourceId) -> usize {
        let mut rt_ = Self::__root(this);
        let comp = __lazy_synth_three_way_comparator_less_SourceId_SourceId_SourceId::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_less_SourceId_SourceId_SourceId::call(
                &raw const comp,
                __k,
                __tree_node_SourceId_void_ptr::__get_value(rt_),
            );
            if __lazy_compare_result_less_SourceId_SourceId_SourceId::__less(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast_083a((*rt_).base.__left_);
            } else if __lazy_compare_result_less_SourceId_SourceId_SourceId::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast_083a((*rt_).__right_);
            } else {
                return 1;
            }
        }
        0
    }
}
