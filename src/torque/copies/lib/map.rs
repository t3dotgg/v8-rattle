// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::lib::__functional::operations::{less, less_i32, less_string};
use crate::lib::__memory::pointer_traits::pointer_traits_pair_const_string_string_ptr;
use crate::lib::__tree::{
    __tree_2d39, __tree_6eee, __tree_const_iterator_4a92, __tree_end_node___tree_node_base_void_ptr_ptr,
    __tree_iterator_846b, __tree_iterator_98de, __tree_node_base_void_ptr,
};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_i8_array_string,
    __lazy_synth_three_way_comparator_less_string_string, __lazy_synth_three_way_comparator_less_string_string_string,
};
use crate::lib::__utility::pair::{pair_36a0, pair_const_string_string, pair_const_string_usize};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::map::{
    __lazy_synth_three_way_comparator_8279, __lazy_synth_three_way_comparator_91ce, __map_const_iterator_4d8f,
    __map_iterator_5ad6, __map_value_compare_string_2888, __map_value_compare_string_5332,
    __map_value_compare_string_a718, __map_value_compare_string_d2b3, map_string_string, map_string_usize,
};
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_10fbe;
use crate::lib::string::string;
use crate::src::torque::ast::BitFieldStructDeclaration;
use crate::src::torque::copies::lib::__functional::operations::{
    less_DefinitionLocation, less_SourceId, less_const_ExternMacro_ptr, less_fn,
};
use crate::src::torque::copies::lib::__iterator::reverse_iterator::reverse_iterator_b9e7;
use crate::src::torque::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_03ee, __static_fancy_pointer_cast_a31c, __static_fancy_pointer_cast_eddd,
    pointer_traits_0d6c, pointer_traits_28f5, pointer_traits_3259, pointer_traits_3e43, pointer_traits_4e57,
    pointer_traits_60ef, pointer_traits_87c5, pointer_traits_9534, pointer_traits_b08f, pointer_traits_d5df,
    pointer_traits_d62c, pointer_traits_e354, pointer_traits_fa34, pointer_traits_ff87,
    pointer_traits_pair_const_string_SourceId_ptr,
};
use crate::src::torque::copies::lib::__tree::{
    __Cr___tree_iterator_0cf1_a0cf1, __Cr___tree_iterator_0cf1_e0cf1, __tree_07ad, __tree_0a60, __tree_1524,
    __tree_1b91, __tree_1cc0, __tree_31fe, __tree_336d, __tree_34ed, __tree_4121, __tree_4ebd, __tree_5261,
    __tree_5310, __tree_7288, __tree_77e3, __tree_789d, __tree_87d0, __tree_b174, __tree_const_iterator_22d6,
    __tree_const_iterator_2344, __tree_const_iterator_398a, __tree_const_iterator_7228, __tree_const_iterator_723c,
    __tree_const_iterator_aed7, __tree_d4a6, __tree_d516, __tree_d7a3, __tree_d938, __tree_e16a, __tree_ef20,
    __tree_iterator_00c8, __tree_iterator_0c0b, __tree_iterator_1821, __tree_iterator_2608, __tree_iterator_29fc,
    __tree_iterator_3432, __tree_iterator_346a, __tree_iterator_34c1, __tree_iterator_3813, __tree_iterator_40c8,
    __tree_iterator_8cab, __tree_iterator_9871, __tree_iterator_9fe8, __tree_iterator_a6cf, __tree_iterator_b06b,
    __tree_iterator_b180, __tree_iterator_bffd, __tree_iterator_da91, __tree_iterator_e890, __tree_iterator_ec79,
    __tree_iterator_f613, __tree_node_626b, __tree_node_c7d7, __tree_node_d861, op_eq___tree_const_iterator_22d6_ref,
    op_eq___tree_const_iterator_7228_ref, op_eq___tree_const_iterator_723c_ref, op_eq___tree_const_iterator_aed7_ref,
    op_eq___tree_iterator_0cf1_ref, op_eq___tree_iterator_40c8_ref, op_eq___tree_iterator_9871_ref,
    op_eq___tree_iterator_bffd_ref, op_eq___tree_iterator_e890_ref, op_eq___tree_iterator_ec79_ref,
    op_eq___tree_iterator_f613_ref, op_ne___tree_const_iterator_22d6_ref, op_ne___tree_const_iterator_398a_ref,
    op_ne___tree_const_iterator_4a92_ref, op_ne___tree_const_iterator_aed7_ref, op_ne___tree_iterator_346a_ref,
    op_ne___tree_iterator_34c1_ref, op_ne___tree_iterator_3813_ref, op_ne___tree_iterator_98de_ref,
    op_ne___tree_iterator_a6cf_ref, op_ne___tree_iterator_b180_ref, op_ne___tree_iterator_da91_ref,
    op_ne___tree_iterator_e890_ref,
};
use crate::src::torque::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_84591, __lazy_compare_result_ebe4,
    __lazy_compare_result_less_48ef, __lazy_compare_result_less_7388, __lazy_compare_result_less_SourceId_SourceId,
    __lazy_compare_result_less_fn_fn, __lazy_synth_three_way_comparator_a2de,
    __lazy_synth_three_way_comparator_less_SourceId_SourceId, __lazy_synth_three_way_comparator_less_a57c,
    __lazy_synth_three_way_comparator_less_d6fd, __lazy_synth_three_way_comparator_less_fn_fn,
};
use crate::src::torque::copies::lib::__utility::pair::{
    get_0_fbfa, get_1_179b, pair_13c7, pair_26ba, pair_4759, pair_5042, pair_99d0, pair_DefinitionLocation_string,
    pair_c128, pair_const_DefinitionLocation_string, pair_const_ExternMacro_ptr_string, pair_const_SourceId_0463,
    pair_const_SourceId_10c5, pair_const_SourceId_4ea1, pair_const_SourceId_PerFileStreams,
    pair_const_SourceId_set_SourceId, pair_const_fn_Symbol, pair_const_i32_0c2c, pair_const_string_2a2a,
    pair_const_string_3e97, pair_const_string_61c3, pair_const_string_7ce9, pair_const_string_8989,
    pair_const_string_JsonValue, pair_const_string_LocalValue, pair_const_string_SourceId,
    pair_const_string_SourcePosition, pair_const_string_Symbol, pair_const_string_VisitResult, pair_const_string_ab2a,
    pair_const_string_const_ClassType_ptr, pair_d6d5, pair_ddf2, pair_e64d, pair_fcb5, pair_fe2e,
    pair_i32_unique_ptr_InstanceTypeTree, pair_string_JsonValue,
};
use crate::src::torque::copies::lib::__vector::vector::{vector_Declarable_ptr, vector_c912, vector_const_ExternMacro_ptr};
use crate::src::torque::copies::lib::set::set_SourceId;
use crate::src::torque::copies::lib::tuple::{
    forward_as_tuple, forward_as_tuple_ExternMacro_ptr_ref, forward_as_tuple_SourceId_ref, forward_as_tuple_fn_ref,
    forward_as_tuple_string, forward_as_tuple_string_ref,
};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::global_context::GlobalContext_PerFileStreams;
use crate::src::torque::instance_type_generator::{CompareUnconstrainedTypes, InstanceTypeTree};
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message::PublishDiagnosticsNotification;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::types::{AggregateType, ClassType, VisitResult};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_fn_pair_const_fn_Symbol_less_fn {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_fn_pair_const_fn_Symbol_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_060f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_9c07 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_a760 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_b5f7 {
    pub _empty: u8,
}

impl __map_value_compare_string_b5f7 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_string::__Cr_op_assign_less_string_ref_d7e1e(this as *mut less_string, *(&raw mut p1 as *mut less_string));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_cc81 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_538b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_6aaa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_29c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_761a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_8eef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_23c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_fdd5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_2995 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_00d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_5588 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_344c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_498f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_8ea6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_9c77 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_8353 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_b321 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_e320 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_05f4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_8db9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_1cdc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_2702 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_b011 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_ece2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_5280 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_4726 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_73dc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_9683 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_SourceId_c94c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_SourceId_621f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_SourceId_a540 {
    pub _empty: u8,
}

impl __map_value_compare_SourceId_a540 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_SourceId::op_assign(this as *mut less_SourceId, *(&raw mut p1 as *mut less_SourceId));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_SourceId_11ea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_SourceId_7336 {
    pub _empty: u8,
}

impl __map_value_compare_SourceId_7336 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_SourceId::op_assign(this as *mut less_SourceId, *(&raw mut p1 as *mut less_SourceId));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_SourceId_e507 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_SourceId_ec9d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_SourceId_2240 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_SourceId_9b0e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_SourceId_89a7 {
    pub _empty: u8,
}

impl __map_value_compare_fn_pair_const_fn_Symbol_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_9c07 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_cc81 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_6aaa {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_761a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_23c1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_2995 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_d2b3 {
    #[inline]
    pub unsafe fn __Cr_new_f6c7d() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_5588 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_2888 {
    #[inline]
    pub unsafe fn __Cr_new_6db0c() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_498f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_9c77 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_b321 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_05f4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_1cdc {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_b011 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_5280 {
    #[inline]
    pub unsafe fn __Cr_new_672dd() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_9683 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_SourceId_621f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_SourceId_11ea {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_SourceId_e507 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_SourceId_2240 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_SourceId_89a7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_fn_pair_const_fn_Symbol_less_fn {
    #[inline]
    pub unsafe fn new(__c: less_fn) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_060f {
    #[inline]
    pub unsafe fn new(__c: less_const_ExternMacro_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_a760 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_b5f7 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_538b {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_29c7 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_8eef {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_fdd5 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_a718 {
    #[inline]
    pub unsafe fn __Cr_new_less_string_32c72(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_00d1 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_5332 {
    #[inline]
    pub unsafe fn __Cr_new_less_string_a5055(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_344c {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_8ea6 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_8353 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_e320 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_8db9 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_2702 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_ece2 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_4726 {
    #[inline]
    pub unsafe fn new(__c: CompareUnconstrainedTypes) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_73dc {
    #[inline]
    pub unsafe fn new(__c: less_DefinitionLocation) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_SourceId_c94c {
    #[inline]
    pub unsafe fn new(__c: less_SourceId) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_SourceId_a540 {
    #[inline]
    pub unsafe fn new(__c: less_SourceId) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_SourceId_7336 {
    #[inline]
    pub unsafe fn new(__c: less_SourceId) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_SourceId_ec9d {
    #[inline]
    pub unsafe fn new(__c: less_SourceId) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_SourceId_9b0e {
    #[inline]
    pub unsafe fn new(__c: less_SourceId) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_fn_pair_const_fn_Symbol_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_9c07 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_cc81 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_6aaa {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_29c7 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_string { this as *const less_string }
}

impl __map_value_compare_string_761a {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_23c1 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_2995 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_d2b3 {
    #[inline]
    pub unsafe fn __Cr_key_comp_const_7b7f2(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_5588 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_2888 {
    #[inline]
    pub unsafe fn __Cr_key_comp_const_e4c65(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_498f {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_9c77 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_b321 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_05f4 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_1cdc {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_b011 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_5280 {
    #[inline]
    pub unsafe fn __Cr_key_comp_const_4ce98(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_4726 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const CompareUnconstrainedTypes {
        this as *const CompareUnconstrainedTypes
    }
}

impl __map_value_compare_9683 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_SourceId_621f {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_SourceId_11ea {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_SourceId_e507 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_SourceId_2240 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_SourceId_89a7 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_a760 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_i32_0c2c, __y: pair_const_i32_0c2c) -> bool {
        (*(&raw mut self as *const less_i32)).__Cr_call_i32_ref_i32_ref_const_97593(__x.first, __y.first)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_2660 {
    pub __comp_: __lazy_synth_three_way_comparator_less_fn_fn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_7831 {
    pub __comp_: __lazy_synth_three_way_comparator_less_d6fd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_7947 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_4d90 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_37fe {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_9ddc {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_8ffb {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_239b {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_9ca1 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_849f {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_3f1e {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_f320 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_c1ee {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_641a {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_5bc1 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_3fa1 {
    pub __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_84591,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_6551 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i8_array_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_a800 {
    pub __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_225d {
    pub __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_17bf {
    pub __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_6ea1 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_d486 {
    pub __comp_: __lazy_synth_three_way_comparator_a2de,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_1f98 {
    pub __comp_: __lazy_synth_three_way_comparator_less_a57c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_4c00 {
    pub __comp_: __lazy_synth_three_way_comparator_less_SourceId_SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_5386 {
    pub __comp_: __lazy_synth_three_way_comparator_less_SourceId_SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_f5d4 {
    pub __comp_: __lazy_synth_three_way_comparator_less_SourceId_SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_d0ed {
    pub __comp_: __lazy_synth_three_way_comparator_less_SourceId_SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_e59c {
    pub __comp_: __lazy_synth_three_way_comparator_less_SourceId_SourceId,
}

impl __lazy_synth_three_way_comparator_2660 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_fn_pair_const_fn_Symbol_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_fn_fn::new(
                __map_value_compare_fn_pair_const_fn_Symbol_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_7831 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_9c07) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_d6fd::new(__map_value_compare_9c07::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_7947 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_cc81) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(
                *__map_value_compare_string_cc81::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_4d90 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_6aaa) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(
                *__map_value_compare_string_6aaa::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_37fe {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_29c7) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string_string::__Cr_new_less_string_ref_fa6d3(
                *__map_value_compare_string_29c7::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_9ddc {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_761a) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(
                *__map_value_compare_string_761a::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_8ffb {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_23c1) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(
                *__map_value_compare_string_23c1::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_239b {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_2995) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(
                *__map_value_compare_string_2995::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_91ce {
    #[inline]
    pub unsafe fn __Cr_new___map_value_compare_string_d2b3_ref_34176(
        __comp: *const __map_value_compare_string_d2b3,
    ) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(
                *__map_value_compare_string_d2b3::__Cr_key_comp_const_7b7f2(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_9ca1 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_5588) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(
                *__map_value_compare_string_5588::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_8279 {
    #[inline]
    pub unsafe fn __Cr_new___map_value_compare_string_2888_ref_54ab4(
        __comp: *const __map_value_compare_string_2888,
    ) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(
                *__map_value_compare_string_2888::__Cr_key_comp_const_e4c65(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_849f {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_498f) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(
                *__map_value_compare_string_498f::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_3f1e {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_9c77) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(
                *__map_value_compare_string_9c77::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_f320 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_b321) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(
                *__map_value_compare_string_b321::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_c1ee {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_05f4) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(
                *__map_value_compare_string_05f4::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_641a {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_1cdc) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(
                *__map_value_compare_string_1cdc::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_5bc1 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_b011) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(
                *__map_value_compare_string_b011::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_3fa1 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_5280) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_84591::new(
                *__map_value_compare_string_5280::__Cr_key_comp_const_4ce98(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_6551 {
    #[inline]
    pub unsafe fn __Cr_new___map_value_compare_string_5280_ref_bf9fb(
        __comp: *const __map_value_compare_string_5280,
    ) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i8_array_string::__Cr_new_less_ref_7db70(
                *__map_value_compare_string_5280::__Cr_key_comp_const_4ce98(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_a800 {
    #[inline]
    pub unsafe fn __Cr_new___map_value_compare_string_5280_ref_3b030(
        __comp: *const __map_value_compare_string_5280,
    ) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a::__Cr_new_less_ref_93535(
                *__map_value_compare_string_5280::__Cr_key_comp_const_4ce98(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_225d {
    #[inline]
    pub unsafe fn __Cr_new___map_value_compare_string_5280_ref_c7821(
        __comp: *const __map_value_compare_string_5280,
    ) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8::__Cr_new_less_ref_33ce3(
                *__map_value_compare_string_5280::__Cr_key_comp_const_4ce98(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_17bf {
    #[inline]
    pub unsafe fn __Cr_new___map_value_compare_string_5280_ref_e3ddf(
        __comp: *const __map_value_compare_string_5280,
    ) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60::__Cr_new_less_ref_34e86(
                *__map_value_compare_string_5280::__Cr_key_comp_const_4ce98(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_6ea1 {
    #[inline]
    pub unsafe fn __Cr_new___map_value_compare_string_5280_ref_b3fd3(
        __comp: *const __map_value_compare_string_5280,
    ) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_d5727(
                *__map_value_compare_string_5280::__Cr_key_comp_const_4ce98(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_d486 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_4726) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_a2de::new(__map_value_compare_4726::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_1f98 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_9683) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_a57c::new(__map_value_compare_9683::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_4c00 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_SourceId_621f) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_SourceId_SourceId::new(
                __map_value_compare_SourceId_621f::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_5386 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_SourceId_11ea) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_SourceId_SourceId::new(
                __map_value_compare_SourceId_11ea::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_f5d4 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_SourceId_e507) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_SourceId_SourceId::new(
                __map_value_compare_SourceId_e507::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_d0ed {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_SourceId_2240) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_SourceId_SourceId::new(
                __map_value_compare_SourceId_2240::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_e59c {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_SourceId_89a7) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_SourceId_SourceId::new(
                __map_value_compare_SourceId_89a7::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_2660 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const Option<unsafe fn(*mut *const i8) -> bool>,
        __rhs: *const pair_const_fn_Symbol,
    ) -> __lazy_compare_result_less_fn_fn {
        __lazy_synth_three_way_comparator_less_fn_fn::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_7831 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const ExternMacro,
        __rhs: *const pair_const_ExternMacro_ptr_string,
    ) -> __lazy_compare_result_less_7388 {
        __lazy_synth_three_way_comparator_less_d6fd::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_7947 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_8989,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_4d90 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_61c3,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_37fe {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_const_ClassType_ptr,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string_string::__Cr_call_string_ref_string_ref_d7329(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_9ddc {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_const_ClassType_ptr,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_8ffb {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_2a2a,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_239b {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_ab2a,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_91ce {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_pair_const_string_string_ref_const_a9f4c(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_string,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_9ca1 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_7ce9,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_8279 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_pair_const_string_usize_ref_const_86ad6(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_usize,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_849f {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_3e97,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_3f1e {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_LocalValue,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_f320 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_SourceId,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_c1ee {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_SourcePosition,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_641a {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_Symbol,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_5bc1 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_VisitResult,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_3fa1 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const [i8; 10],
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_less_i8_array_string_84591::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_6551 {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_c1a20(
        this: *const Self,
        __lhs: *const [i8; 3],
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i8_array_string::__Cr_call_i8_array_ref_string_ref_9dac1(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_a800 {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_6e925(
        this: *const Self,
        __lhs: *const [i8; 4],
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a::__Cr_call_i8_array_ref_string_ref_d888c(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_225d {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_2ff40(
        this: *const Self,
        __lhs: *const [i8; 5],
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8::__Cr_call_i8_array_ref_string_ref_839e7(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_17bf {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_bedcf(
        this: *const Self,
        __lhs: *const [i8; 7],
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60::__Cr_call_i8_array_ref_string_ref_9db12(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_6ea1 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_pair_const_string_JsonValue_ref_cons_a8c61(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_f3111(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_d486 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut InstanceTypeTree,
        __rhs: *const pair_4759,
    ) -> __lazy_compare_result_ebe4 {
        __lazy_synth_three_way_comparator_a2de::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_1f98 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const DefinitionLocation,
        __rhs: *const pair_const_DefinitionLocation_string,
    ) -> __lazy_compare_result_less_48ef {
        __lazy_synth_three_way_comparator_less_a57c::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_4c00 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const SourceId,
        __rhs: *const pair_const_SourceId_set_SourceId,
    ) -> __lazy_compare_result_less_SourceId_SourceId {
        __lazy_synth_three_way_comparator_less_SourceId_SourceId::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_5386 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const SourceId,
        __rhs: *const pair_const_SourceId_10c5,
    ) -> __lazy_compare_result_less_SourceId_SourceId {
        __lazy_synth_three_way_comparator_less_SourceId_SourceId::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_f5d4 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const SourceId,
        __rhs: *const pair_const_SourceId_0463,
    ) -> __lazy_compare_result_less_SourceId_SourceId {
        __lazy_synth_three_way_comparator_less_SourceId_SourceId::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_d0ed {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const SourceId,
        __rhs: *const pair_const_SourceId_PerFileStreams,
    ) -> __lazy_compare_result_less_SourceId_SourceId {
        __lazy_synth_three_way_comparator_less_SourceId_SourceId::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_e59c {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const SourceId,
        __rhs: *const pair_const_SourceId_4ea1,
    ) -> __lazy_compare_result_less_SourceId_SourceId {
        __lazy_synth_three_way_comparator_less_SourceId_SourceId::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_05fe {
    pub __i_: __tree_iterator_b180,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_f5f6 {
    pub __i_: __tree_iterator_3432,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_34e9 {
    pub __i_: __tree_iterator_e890,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_b450 {
    pub __i_: __tree_iterator_346a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_e026 {
    pub __i_: __tree_iterator_40c8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_a4ba {
    pub __i_: __tree_iterator_ec79,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_1ac8 {
    pub __i_: __tree_iterator_29fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_f29f {
    pub __i_: __tree_iterator_34c1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_12ae {
    pub __i_: __tree_iterator_9871,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_a78b {
    pub __i_: __tree_iterator_9fe8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_866e {
    pub __i_: __tree_iterator_f613,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_0624 {
    pub __i_: __tree_iterator_bffd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_7ed0 {
    pub __i_: __tree_iterator_a6cf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_264a {
    pub __i_: __tree_iterator_1821,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_2a5f {
    pub __i_: __tree_iterator_3813,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_3929 {
    pub __i_: __Cr___tree_iterator_0cf1_e0cf1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_6413 {
    pub __i_: __tree_iterator_0c0b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_ca5e {
    pub __i_: __tree_iterator_da91,
}

impl __map_iterator_05fe {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_b180) -> Self { Self { __i_: __i } }
}

impl __map_iterator_f5f6 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_3432) -> Self { Self { __i_: __i } }
}

impl __map_iterator_34e9 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_e890) -> Self { Self { __i_: __i } }
}

impl __map_iterator_b450 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_346a) -> Self { Self { __i_: __i } }
}

impl __map_iterator_e026 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_40c8) -> Self { Self { __i_: __i } }
}

impl __map_iterator_a4ba {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_ec79) -> Self { Self { __i_: __i } }
}

impl __map_iterator_1ac8 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_29fc) -> Self { Self { __i_: __i } }
}

impl __map_iterator_5ad6 {
    #[inline]
    pub unsafe fn __Cr_new___tree_iterator_98de_b53b4(__i: __tree_iterator_98de) -> Self { Self { __i_: __i } }
}

impl __map_iterator_f29f {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_34c1) -> Self { Self { __i_: __i } }
}

impl __map_iterator_12ae {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_9871) -> Self { Self { __i_: __i } }
}

impl __map_iterator_a78b {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_9fe8) -> Self { Self { __i_: __i } }
}

impl __map_iterator_866e {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_f613) -> Self { Self { __i_: __i } }
}

impl __map_iterator_0624 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_bffd) -> Self { Self { __i_: __i } }
}

impl __map_iterator_7ed0 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_a6cf) -> Self { Self { __i_: __i } }
}

impl __map_iterator_264a {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_1821) -> Self { Self { __i_: __i } }
}

impl __map_iterator_2a5f {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_3813) -> Self { Self { __i_: __i } }
}

impl __map_iterator_3929 {
    #[inline]
    pub unsafe fn new(__i: __Cr___tree_iterator_0cf1_e0cf1) -> Self { Self { __i_: __i } }
}

impl __map_iterator_6413 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_0c0b) -> Self { Self { __i_: __i } }
}

impl __map_iterator_ca5e {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_da91) -> Self { Self { __i_: __i } }
}

impl __map_iterator_05fe {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_fn_Symbol {
        __tree_iterator_b180::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_f5f6 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_0c2c {
        __tree_iterator_3432::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_34e9 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_8989 {
        __tree_iterator_e890::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_5ad6 {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_e2603(this: *const Self) -> *mut pair_const_string_string {
        __tree_iterator_98de::__Cr_op_deref_const_d0431(&raw const (*this).__i_)
    }
}

impl __map_iterator_f29f {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_7ce9 {
        __tree_iterator_34c1::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_7ed0 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_Symbol {
        __tree_iterator_a6cf::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_2a5f {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_4759 {
        __tree_iterator_3813::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_ca5e {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_SourceId_4ea1 {
        __tree_iterator_da91::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_34e9 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_8989 {
        pointer_traits_9534::pointer_to(__tree_iterator_e890::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_b450 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_61c3 {
        pointer_traits_60ef::pointer_to(__tree_iterator_346a::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_e026 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_const_ClassType_ptr {
        pointer_traits_e354::pointer_to(__tree_iterator_40c8::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_a4ba {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_2a2a {
        pointer_traits_b08f::pointer_to(__tree_iterator_ec79::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_5ad6 {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_aa0b3(this: *const Self) -> *mut pair_const_string_string {
        pointer_traits_pair_const_string_string_ptr::__Cr_pointer_to_pair_const_string_string_ref_b39e4(
            __tree_iterator_98de::__Cr_op_deref_const_d0431(&raw const (*this).__i_),
        )
    }
}

impl __map_iterator_12ae {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_3e97 {
        pointer_traits_4e57::pointer_to(__tree_iterator_9871::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_866e {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_SourceId {
        pointer_traits_pair_const_string_SourceId_ptr::pointer_to(__tree_iterator_f613::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_iterator_0624 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_SourcePosition {
        pointer_traits_3e43::pointer_to(__tree_iterator_bffd::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_2a5f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_4759 {
        pointer_traits_d62c::pointer_to(__tree_iterator_3813::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_3929 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_DefinitionLocation_string {
        pointer_traits_d5df::pointer_to(__Cr___tree_iterator_0cf1_e0cf1::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_6413 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_SourceId_10c5 {
        pointer_traits_87c5::pointer_to(__tree_iterator_0c0b::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_ca5e {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_SourceId_4ea1 {
        pointer_traits_fa34::pointer_to(__tree_iterator_da91::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_05fe {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_b180::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_f5f6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_3432::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_34e9 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_e890::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_5ad6 {
    #[inline]
    pub unsafe fn __Cr_op_inc_90a14(this: *mut Self) -> *mut Self {
        __tree_iterator_98de::__Cr_op_inc_cfe69(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_f29f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_34c1::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_2a5f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_3813::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_ca5e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_da91::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_7ed0 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_iterator_a6cf::op_dec(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq___map_iterator_a4ba_ref(__x: __map_iterator_a4ba, __y: __map_iterator_a4ba) -> bool {
    op_eq___tree_iterator_ec79_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq(__x: __map_iterator_0624, __y: __map_iterator_0624) -> bool {
    op_eq___tree_iterator_bffd_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_6413_ref(__x: __map_iterator_6413, __y: __map_iterator_6413) -> bool {
    crate::src::torque::copies::lib::__tree::op_eq(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_12ae_ref(__x: __map_iterator_12ae, __y: __map_iterator_12ae) -> bool {
    op_eq___tree_iterator_9871_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_866e_ref(__x: __map_iterator_866e, __y: __map_iterator_866e) -> bool {
    op_eq___tree_iterator_f613_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_e026_ref(__x: __map_iterator_e026, __y: __map_iterator_e026) -> bool {
    op_eq___tree_iterator_40c8_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_3929_ref(__x: __map_iterator_3929, __y: __map_iterator_3929) -> bool {
    op_eq___tree_iterator_0cf1_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_34e9_ref(__x: __map_iterator_34e9, __y: __map_iterator_34e9) -> bool {
    op_eq___tree_iterator_e890_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_5ad6_ref(__x: __map_iterator_5ad6, __y: __map_iterator_5ad6) -> bool {
    op_ne___tree_iterator_98de_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_7ed0_ref(__x: __map_iterator_7ed0, __y: __map_iterator_7ed0) -> bool {
    op_ne___tree_iterator_a6cf_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_f5f6_ref(__x: __map_iterator_f5f6, __y: __map_iterator_f5f6) -> bool {
    crate::src::torque::copies::lib::__tree::op_ne(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne(__x: __map_iterator_05fe, __y: __map_iterator_05fe) -> bool {
    op_ne___tree_iterator_b180_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_ca5e_ref(__x: __map_iterator_ca5e, __y: __map_iterator_ca5e) -> bool {
    op_ne___tree_iterator_da91_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_b450_ref(__x: __map_iterator_b450, __y: __map_iterator_b450) -> bool {
    op_ne___tree_iterator_346a_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_f29f_ref(__x: __map_iterator_f29f, __y: __map_iterator_f29f) -> bool {
    op_ne___tree_iterator_34c1_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_2a5f_ref(__x: __map_iterator_2a5f, __y: __map_iterator_2a5f) -> bool {
    op_ne___tree_iterator_3813_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_34e9_ref(__x: __map_iterator_34e9, __y: __map_iterator_34e9) -> bool {
    op_ne___tree_iterator_e890_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_52f6 {
    pub __i_: __tree_const_iterator_7228,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_3d5e {
    pub __i_: __tree_const_iterator_723c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_12b0 {
    pub __i_: __tree_const_iterator_398a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_40ab {
    pub __i_: __tree_const_iterator_aed7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_6acf {
    pub __i_: __tree_const_iterator_22d6,
}

impl __map_const_iterator_52f6 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_7228) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_3d5e {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_723c) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_4d8f {
    #[inline]
    pub unsafe fn __Cr_new___tree_const_iterator_4a92_a9056(__i: __tree_const_iterator_4a92) -> Self {
        Self { __i_: __i }
    }
}

impl __map_const_iterator_12b0 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_398a) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_40ab {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_aed7) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_6acf {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_22d6) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_12b0 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_LocalValue {
        __tree_const_iterator_398a::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_6acf {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_JsonValue {
        __tree_const_iterator_22d6::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_52f6 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_string_8989 {
        pointer_traits_0d6c::pointer_to(__tree_const_iterator_7228::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_3d5e {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_string_ab2a {
        pointer_traits_ff87::pointer_to(__tree_const_iterator_723c::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_40ab {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_string_VisitResult {
        pointer_traits_28f5::pointer_to(__tree_const_iterator_aed7::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_6acf {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_string_JsonValue {
        pointer_traits_3259::pointer_to(__tree_const_iterator_22d6::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_12b0 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_398a::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_6acf {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_22d6::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_40ab_ref(
    __x: __map_const_iterator_40ab,
    __y: __map_const_iterator_40ab,
) -> bool {
    op_eq___tree_const_iterator_aed7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_3d5e_ref(
    __x: __map_const_iterator_3d5e,
    __y: __map_const_iterator_3d5e,
) -> bool {
    op_eq___tree_const_iterator_723c_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_52f6_ref(
    __x: __map_const_iterator_52f6,
    __y: __map_const_iterator_52f6,
) -> bool {
    op_eq___tree_const_iterator_7228_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_6acf_ref(
    __x: __map_const_iterator_6acf,
    __y: __map_const_iterator_6acf,
) -> bool {
    op_eq___tree_const_iterator_22d6_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_40ab_ref(
    __x: __map_const_iterator_40ab,
    __y: __map_const_iterator_40ab,
) -> bool {
    op_ne___tree_const_iterator_aed7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_4d8f_ref(
    __x: __map_const_iterator_4d8f,
    __y: __map_const_iterator_4d8f,
) -> bool {
    op_ne___tree_const_iterator_4a92_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_12b0_ref(
    __x: __map_const_iterator_12b0,
    __y: __map_const_iterator_12b0,
) -> bool {
    op_ne___tree_const_iterator_398a_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_6acf_ref(
    __x: __map_const_iterator_6acf,
    __y: __map_const_iterator_6acf,
) -> bool {
    op_ne___tree_const_iterator_22d6_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_fn_Symbol {
    pub __tree_: __tree_e16a,
}

impl rt::Destroy for map_fn_Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_fn_Symbol) { map_fn_Symbol::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_const_ExternMacro_ptr_string {
    pub __tree_: __tree_34ed,
}

impl rt::Destroy for map_const_ExternMacro_ptr_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_const_ExternMacro_ptr_string) { map_const_ExternMacro_ptr_string::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_const_JsonObject_ptr {
    pub __tree_: __tree_d4a6,
}

impl rt::Destroy for map_string_const_JsonObject_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_const_JsonObject_ptr) { map_string_const_JsonObject_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_const_AggregateType_ptr {
    pub __tree_: __tree_d938,
}

impl rt::Destroy for map_string_const_AggregateType_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_const_AggregateType_ptr) { map_string_const_AggregateType_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_const_ClassType_ptr {
    pub __tree_: __tree_b174,
}

impl rt::Destroy for map_string_const_ClassType_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_const_ClassType_ptr) { map_string_const_ClassType_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_map_string_SourcePosition {
    pub __tree_: __tree_0a60,
}

impl rt::Destroy for map_string_map_string_SourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_map_string_SourcePosition) {
        map_string_map_string_SourcePosition::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_adf1 {
    pub __tree_: __tree_77e3,
}

impl rt::Destroy for map_string_adf1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_adf1) { map_string_adf1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_a747 {
    pub __tree_: __tree_336d,
}

impl rt::Destroy for map_string_a747 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_a747) { map_string_a747::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_4467 {
    pub __tree_: __tree_d516,
}

impl rt::Destroy for map_string_4467 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_4467) { map_string_4467::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_LocalValue {
    pub __tree_: __tree_4121,
}

impl rt::Destroy for map_string_LocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_LocalValue) { map_string_LocalValue::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_SourceId {
    pub __tree_: __tree_5261,
}

impl rt::Destroy for map_string_SourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_SourceId) { map_string_SourceId::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_SourcePosition {
    pub __tree_: __tree_87d0,
}

impl rt::Destroy for map_string_SourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_SourcePosition) { map_string_SourcePosition::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_Symbol {
    pub __tree_: __tree_1524,
}

impl rt::Destroy for map_string_Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_Symbol) { map_string_Symbol::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_VisitResult {
    pub __tree_: __tree_1b91,
}

impl rt::Destroy for map_string_VisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_VisitResult) { map_string_VisitResult::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonObject {
    pub __tree_: __tree_5310,
}

impl rt::Destroy for JsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonObject) { JsonObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_3afa {
    pub __tree_: __tree_4ebd,
}

impl rt::Destroy for map_3afa {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_3afa) { map_3afa::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_DefinitionLocation_string {
    pub __tree_: __tree_07ad,
}

impl rt::Destroy for map_DefinitionLocation_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_DefinitionLocation_string) { map_DefinitionLocation_string::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_SourceId_set_SourceId {
    pub __tree_: __tree_d7a3,
}

impl rt::Destroy for map_SourceId_set_SourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_SourceId_set_SourceId) { map_SourceId_set_SourceId::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_SourceId_918b {
    pub __tree_: __tree_7288,
}

impl rt::Destroy for map_SourceId_918b {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_SourceId_918b) { map_SourceId_918b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_SourceId_vector_Declarable_ptr {
    pub __tree_: __tree_789d,
}

impl rt::Destroy for map_SourceId_vector_Declarable_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_SourceId_vector_Declarable_ptr) { map_SourceId_vector_Declarable_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_SourceId_PerFileStreams {
    pub __tree_: __tree_31fe,
}

impl rt::Destroy for map_SourceId_PerFileStreams {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_SourceId_PerFileStreams) { map_SourceId_PerFileStreams::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_SourceId_5811 {
    pub __tree_: __tree_1cc0,
}

impl rt::Destroy for map_SourceId_5811 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_SourceId_5811) { map_SourceId_5811::dtor(this) }
}

impl map_fn_Symbol {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_e16a::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_fn_pair_const_fn_Symbol_less_fn::new(rt::zeroed!(less_fn)),
        );
    }
}

impl map_const_ExternMacro_ptr_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_34ed::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_060f::new(rt::zeroed!(less_const_ExternMacro_ptr)),
        );
    }
}

impl map_string_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_d4a6::ctor(&raw mut (*this).__tree_, __map_value_compare_string_b5f7::new(rt::zeroed!(less_string)));
    }
}

impl map_string_const_AggregateType_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_d938::ctor(&raw mut (*this).__tree_, __map_value_compare_string_538b::new(rt::zeroed!(less_string)));
    }
}

impl map_string_const_ClassType_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_b174::ctor(&raw mut (*this).__tree_, __map_value_compare_string_29c7::new(rt::zeroed!(less_string)));
    }
}

impl map_string_map_string_SourcePosition {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_0a60::ctor(&raw mut (*this).__tree_, __map_value_compare_string_8eef::new(rt::zeroed!(less_string)));
    }
}

impl map_string_adf1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_77e3::ctor(&raw mut (*this).__tree_, __map_value_compare_string_fdd5::new(rt::zeroed!(less_string)));
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_a92e4(this: *mut Self) {
        __tree_2d39::__Cr_ctor___map_value_compare_string_a718_ref_77f25(
            &raw mut (*this).__tree_,
            __map_value_compare_string_a718::__Cr_new_less_string_32c72(rt::zeroed!(less_string)),
        );
    }
}

impl map_string_a747 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_336d::ctor(&raw mut (*this).__tree_, __map_value_compare_string_00d1::new(rt::zeroed!(less_string)));
    }
}

impl map_string_usize {
    #[inline]
    pub unsafe fn __Cr_ctor_24ca9(this: *mut Self) {
        __tree_6eee::__Cr_ctor___map_value_compare_string_5332_ref_a6c6d(
            &raw mut (*this).__tree_,
            __map_value_compare_string_5332::__Cr_new_less_string_a5055(rt::zeroed!(less_string)),
        );
    }
}

impl map_string_4467 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_d516::ctor(&raw mut (*this).__tree_, __map_value_compare_string_344c::new(rt::zeroed!(less_string)));
    }
}

impl map_string_LocalValue {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_4121::ctor(&raw mut (*this).__tree_, __map_value_compare_string_8ea6::new(rt::zeroed!(less_string)));
    }
}

impl map_string_SourceId {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_5261::ctor(&raw mut (*this).__tree_, __map_value_compare_string_8353::new(rt::zeroed!(less_string)));
    }
}

impl map_string_SourcePosition {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_87d0::ctor(&raw mut (*this).__tree_, __map_value_compare_string_e320::new(rt::zeroed!(less_string)));
    }
}

impl map_string_Symbol {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_1524::ctor(&raw mut (*this).__tree_, __map_value_compare_string_8db9::new(rt::zeroed!(less_string)));
    }
}

impl map_string_VisitResult {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_1b91::ctor(&raw mut (*this).__tree_, __map_value_compare_string_2702::new(rt::zeroed!(less_string)));
    }
}

impl JsonObject {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_5310::ctor___map_value_compare_string_ece2_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_string_ece2::new(rt::zeroed!(less_string)),
        );
    }
}

impl map_3afa {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_4ebd::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_4726::new(rt::zeroed!(CompareUnconstrainedTypes)),
        );
    }
}

impl map_DefinitionLocation_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_07ad::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_73dc::new(rt::zeroed!(less_DefinitionLocation)),
        );
    }
}

impl map_SourceId_set_SourceId {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_d7a3::ctor___map_value_compare_SourceId_c94c_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_SourceId_c94c::new(rt::zeroed!(less_SourceId)),
        );
    }
}

impl map_SourceId_918b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_7288::ctor___map_value_compare_SourceId_a540_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_SourceId_a540::new(rt::zeroed!(less_SourceId)),
        );
    }
}

impl map_SourceId_vector_Declarable_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_789d::ctor___map_value_compare_SourceId_7336_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_SourceId_7336::new(rt::zeroed!(less_SourceId)),
        );
    }
}

impl map_SourceId_PerFileStreams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_31fe::ctor___map_value_compare_SourceId_ec9d_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_SourceId_ec9d::new(rt::zeroed!(less_SourceId)),
        );
    }
}

impl map_SourceId_5811 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_1cc0::ctor(&raw mut (*this).__tree_, __map_value_compare_SourceId_9b0e::new(rt::zeroed!(less_SourceId)));
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_map_string_string_ref_9729a(this: *mut Self, __m: *const Self) {
        __tree_2d39::__Cr_ctor___tree_2d39_ref_156f5(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }
}

impl map_string_usize {
    #[inline]
    pub unsafe fn ctor_map_string_usize_ref(this: *mut Self, __m: *mut Self) {
        __tree_6eee::ctor(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

impl JsonObject {
    #[inline]
    pub unsafe fn ctor_JsonObject_ref(this: *mut Self, __m: *mut Self) {
        __tree_5310::ctor(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

impl map_SourceId_set_SourceId {
    #[inline]
    pub unsafe fn ctor_map_SourceId_set_SourceId_ref(this: *mut Self, __m: *mut Self) {
        __tree_d7a3::ctor(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

impl map_SourceId_918b {
    #[inline]
    pub unsafe fn ctor_map_SourceId_918b_ref(this: *mut Self, __m: *mut Self) {
        __tree_7288::ctor(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

impl map_SourceId_vector_Declarable_ptr {
    #[inline]
    pub unsafe fn ctor_map_SourceId_vector_Declarable_ptr_ref(this: *mut Self, __m: *mut Self) {
        __tree_789d::ctor(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

impl map_SourceId_PerFileStreams {
    #[inline]
    pub unsafe fn ctor_map_SourceId_PerFileStreams_ref(this: *mut Self, __m: *mut Self) {
        __tree_31fe::ctor(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

impl map_string_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *mut Self) -> *mut Self {
        __tree_d4a6::op_assign(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }
}

impl map_SourceId_918b {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *mut Self) -> *mut Self {
        __tree_7288::op_assign(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }
}

impl map_SourceId_vector_Declarable_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *mut Self) -> *mut Self {
        __tree_789d::op_assign(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }
}

impl map_fn_Symbol {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_e16a::dtor(&raw mut (*this).__tree_); }
}

impl map_const_ExternMacro_ptr_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_34ed::dtor(&raw mut (*this).__tree_); }
}

impl map_string_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_d4a6::dtor(&raw mut (*this).__tree_); }
}

impl map_string_const_AggregateType_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_d938::dtor(&raw mut (*this).__tree_); }
}

impl map_string_const_ClassType_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_b174::dtor(&raw mut (*this).__tree_); }
}

impl map_string_map_string_SourcePosition {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_0a60::dtor(&raw mut (*this).__tree_); }
}

impl map_string_adf1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_77e3::dtor(&raw mut (*this).__tree_); }
}

impl map_string_a747 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_336d::dtor(&raw mut (*this).__tree_); }
}

impl map_string_4467 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_d516::dtor(&raw mut (*this).__tree_); }
}

impl map_string_LocalValue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_4121::dtor(&raw mut (*this).__tree_); }
}

impl map_string_SourceId {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_5261::dtor(&raw mut (*this).__tree_); }
}

impl map_string_SourcePosition {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_87d0::dtor(&raw mut (*this).__tree_); }
}

impl map_string_Symbol {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_1524::dtor(&raw mut (*this).__tree_); }
}

impl map_string_VisitResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_1b91::dtor(&raw mut (*this).__tree_); }
}

impl JsonObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_5310::dtor(&raw mut (*this).__tree_); }
}

impl map_3afa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_4ebd::dtor(&raw mut (*this).__tree_); }
}

impl map_DefinitionLocation_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_07ad::dtor(&raw mut (*this).__tree_); }
}

impl map_SourceId_set_SourceId {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_d7a3::dtor(&raw mut (*this).__tree_); }
}

impl map_SourceId_918b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_7288::dtor(&raw mut (*this).__tree_); }
}

impl map_SourceId_vector_Declarable_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_789d::dtor(&raw mut (*this).__tree_); }
}

impl map_SourceId_PerFileStreams {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_31fe::dtor(&raw mut (*this).__tree_); }
}

impl map_SourceId_5811 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_1cc0::dtor(&raw mut (*this).__tree_); }
}

impl map_fn_Symbol {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_05fe {
        __map_iterator_05fe::new(__tree_e16a::begin(&raw mut (*this).__tree_))
    }
}

impl map_string_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_34e9 {
        __map_iterator_34e9::new(__tree_d4a6::begin(&raw mut (*this).__tree_))
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_begin_9e3db(this: *mut Self) -> __map_iterator_5ad6 {
        __map_iterator_5ad6::__Cr_new___tree_iterator_98de_b53b4(__tree_2d39::__Cr_begin_f7aed(
            &raw mut (*this).__tree_,
        ))
    }
}

impl map_string_a747 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_f29f {
        __map_iterator_f29f::new(__tree_336d::begin(&raw mut (*this).__tree_))
    }
}

impl map_string_Symbol {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_7ed0 {
        __map_iterator_7ed0::new(__tree_1524::begin(&raw mut (*this).__tree_))
    }
}

impl map_3afa {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_2a5f {
        __map_iterator_2a5f::new(__tree_4ebd::begin(&raw mut (*this).__tree_))
    }
}

impl map_SourceId_5811 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_ca5e {
        __map_iterator_ca5e::new(__tree_1cc0::begin(&raw mut (*this).__tree_))
    }
}

impl map_string_LocalValue {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_12b0 {
        __map_const_iterator_12b0::new(__tree_4121::begin(&raw const (*this).__tree_))
    }
}

impl JsonObject {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_6acf {
        __map_const_iterator_6acf::new(__tree_5310::begin(&raw const (*this).__tree_))
    }
}

impl map_fn_Symbol {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_05fe {
        __map_iterator_05fe::new(__tree_e16a::end(&raw mut (*this).__tree_))
    }
}

impl map_string_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_34e9 {
        __map_iterator_34e9::new(__tree_d4a6::end(&raw mut (*this).__tree_))
    }
}

impl map_string_const_AggregateType_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_b450 {
        __map_iterator_b450::new(__tree_d938::end(&raw mut (*this).__tree_))
    }
}

impl map_string_const_ClassType_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_e026 {
        __map_iterator_e026::new(__tree_b174::end(&raw mut (*this).__tree_))
    }
}

impl map_string_map_string_SourcePosition {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_a4ba {
        __map_iterator_a4ba::new(__tree_0a60::end(&raw mut (*this).__tree_))
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_end_16cc6(this: *mut Self) -> __map_iterator_5ad6 {
        __map_iterator_5ad6::__Cr_new___tree_iterator_98de_b53b4(__tree_2d39::__Cr_end_cdb6b(&raw mut (*this).__tree_))
    }
}

impl map_string_a747 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f29f {
        __map_iterator_f29f::new(__tree_336d::end(&raw mut (*this).__tree_))
    }
}

impl map_string_4467 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_12ae {
        __map_iterator_12ae::new(__tree_d516::end(&raw mut (*this).__tree_))
    }
}

impl map_string_SourceId {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_866e {
        __map_iterator_866e::new(__tree_5261::end(&raw mut (*this).__tree_))
    }
}

impl map_string_SourcePosition {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_0624 {
        __map_iterator_0624::new(__tree_87d0::end(&raw mut (*this).__tree_))
    }
}

impl map_string_Symbol {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_7ed0 {
        __map_iterator_7ed0::new(__tree_1524::end(&raw mut (*this).__tree_))
    }
}

impl map_3afa {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_2a5f {
        __map_iterator_2a5f::new(__tree_4ebd::end(&raw mut (*this).__tree_))
    }
}

impl map_DefinitionLocation_string {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_3929 {
        __map_iterator_3929::new(__tree_07ad::end(&raw mut (*this).__tree_))
    }
}

impl map_SourceId_918b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_6413 {
        __map_iterator_6413::new(__tree_7288::end(&raw mut (*this).__tree_))
    }
}

impl map_SourceId_5811 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_ca5e {
        __map_iterator_ca5e::new(__tree_1cc0::end(&raw mut (*this).__tree_))
    }
}

impl map_string_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_52f6 {
        __map_const_iterator_52f6::new(__tree_d4a6::end_const(&raw const (*this).__tree_))
    }
}

impl map_string_adf1 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_3d5e {
        __map_const_iterator_3d5e::new(__tree_77e3::end(&raw const (*this).__tree_))
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_4d8f {
        __map_const_iterator_4d8f::__Cr_new___tree_const_iterator_4a92_a9056(__tree_2d39::end_const(
            &raw const (*this).__tree_,
        ))
    }
}

impl map_string_LocalValue {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_12b0 {
        __map_const_iterator_12b0::new(__tree_4121::end(&raw const (*this).__tree_))
    }
}

impl map_string_VisitResult {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_40ab {
        __map_const_iterator_40ab::new(__tree_1b91::end(&raw const (*this).__tree_))
    }
}

impl JsonObject {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_6acf {
        __map_const_iterator_6acf::new(__tree_5310::end(&raw const (*this).__tree_))
    }
}

impl map_string_Symbol {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator_b9e7 { reverse_iterator_b9e7::new(Self::end(this)) }

    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator_b9e7 { reverse_iterator_b9e7::new(Self::begin(this)) }
}

impl map_const_ExternMacro_ptr_string {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_34ed::size(&raw const (*this).__tree_) == 0 }
}

impl JsonObject {
    #[inline]
    pub unsafe fn __Cr_size_const_b23b0(this: *const Self) -> usize {
        __tree_5310::__Cr_size_const_032f5(&raw const (*this).__tree_)
    }

    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_0_i8_array_ref_const_1162_f30e8(
        this: *const Self,
        __arg: *const [i8; 10],
    ) -> *const JsonValue {
        let mut parts =
            __tree_5310::__Cr___find_equal_i8_array_i8_array_ref_const_1437_b29bf(&raw const (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*child).is_null() {
            {
                __Cr___throw_out_of_range_i8_ptr_10fbe(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw const (*__tree_node_c7d7::__Cr___get_value_4c9ba(__static_fancy_pointer_cast_eddd(*child))).second
    }

    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_0_i8_array_ref_const_1162_731ee(
        this: *const Self,
        __arg: *const [i8; 3],
    ) -> *const JsonValue {
        let mut parts =
            __tree_5310::__Cr___find_equal_i8_array_i8_array_ref_const_1437_c2552(&raw const (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*child).is_null() {
            {
                __Cr___throw_out_of_range_i8_ptr_10fbe(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw const (*__tree_node_c7d7::__Cr___get_value_4c9ba(__static_fancy_pointer_cast_eddd(*child))).second
    }

    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_0_i8_array_ref_const_1162_7817b(
        this: *const Self,
        __arg: *const [i8; 4],
    ) -> *const JsonValue {
        let mut parts =
            __tree_5310::__Cr___find_equal_i8_array_i8_array_ref_const_1437_1b880(&raw const (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*child).is_null() {
            {
                __Cr___throw_out_of_range_i8_ptr_10fbe(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw const (*__tree_node_c7d7::__Cr___get_value_4c9ba(__static_fancy_pointer_cast_eddd(*child))).second
    }

    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_0_i8_array_ref_const_1162_5778e(
        this: *const Self,
        __arg: *const [i8; 5],
    ) -> *const JsonValue {
        let mut parts =
            __tree_5310::__Cr___find_equal_i8_array_i8_array_ref_const_1437_1472b(&raw const (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*child).is_null() {
            {
                __Cr___throw_out_of_range_i8_ptr_10fbe(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw const (*__tree_node_c7d7::__Cr___get_value_4c9ba(__static_fancy_pointer_cast_eddd(*child))).second
    }

    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_0_i8_array_ref_const_1162_b35cd(
        this: *const Self,
        __arg: *const [i8; 7],
    ) -> *const JsonValue {
        let mut parts =
            __tree_5310::__Cr___find_equal_i8_array_i8_array_ref_const_1437_88628(&raw const (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*child).is_null() {
            {
                __Cr___throw_out_of_range_i8_ptr_10fbe(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw const (*__tree_node_c7d7::__Cr___get_value_4c9ba(__static_fancy_pointer_cast_eddd(*child))).second
    }
}

impl map_string_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn __Cr_emplace_string_ref_const_JsonObject_ptr_string_ref_JsonObject_ptr_ref_1185_76250(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut *const JsonObject,
    ) -> pair_99d0 {
        pair_99d0::new_af0c(
            __tree_d4a6::__Cr___emplace_unique_string_ref_const_JsonObject_ptr_string_ref_JsonObject_ptr_ref_1076_97fe5(
                &raw mut (*this).__tree_,
                __args,
                __args_2,
            ),
        )
    }

    #[inline]
    pub unsafe fn __Cr_emplace_string_ref_const_JsonObject_ptr_string_ref_JsonObject_ptr_ref_1185_220c0(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut *const JsonObject,
    ) -> pair_99d0 {
        pair_99d0::new_af0c(
            __tree_d4a6::__Cr___emplace_unique_string_ref_const_JsonObject_ptr_string_ref_JsonObject_ptr_ref_1076_544c1(
                &raw mut (*this).__tree_,
                __args,
                __args_2,
            ),
        )
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_emplace_string_ref_string_ref_string_ref_string_ref_1185_31b63(
        this: *mut Self,
        __args: *mut string,
        __args_2: *const string,
    ) -> pair_36a0 {
        pair_36a0::new_1039(__tree_2d39::__Cr___emplace_unique_string_ref_string_ref_string_ref_string_ref_1076_aff0e(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_string_4467 {
    #[inline]
    pub unsafe fn emplace_string_ref_8fda(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut *mut BitFieldStructDeclaration,
    ) -> pair_5042 {
        pair_5042::new_5adb(__tree_d516::__emplace_unique_string_ref_c1b3(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_string_ref_95aa(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut *mut BitFieldStructDeclaration,
    ) -> pair_5042 {
        pair_5042::new_5adb(__tree_d516::__emplace_unique_string_ref_d092(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_string_SourceId {
    #[inline]
    pub unsafe fn emplace_string_ref_SourceId(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SourceId,
    ) -> pair_c128 {
        pair_c128::new_9af6(__tree_5261::__emplace_unique_string_ref_SourceId(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_string_SourcePosition {
    #[inline]
    pub unsafe fn emplace_string_ref_SourcePosition(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut SourcePosition,
    ) -> pair_26ba {
        pair_26ba::new_2c9f(__tree_87d0::__emplace_unique_string_ref_SourcePosition(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl JsonObject {
    #[inline]
    pub unsafe fn insert_pair_string_JsonValue_0(this: *mut Self, __p: *mut pair_string_JsonValue) -> pair_d6d5 {
        pair_d6d5::new_4d57(__tree_5310::__emplace_unique_pair_string_JsonValue(&raw mut (*this).__tree_, __p))
    }
}

impl map_3afa {
    #[inline]
    pub unsafe fn insert_9d6e(this: *mut Self, __p: *mut pair_e64d) -> pair_13c7 {
        pair_13c7::new_5499(__tree_4ebd::__emplace_unique_4883(&raw mut (*this).__tree_, __p))
    }
}

impl map_DefinitionLocation_string {
    #[inline]
    pub unsafe fn insert_pair_DefinitionLocation_string_0(
        this: *mut Self,
        __p: *mut pair_DefinitionLocation_string,
    ) -> pair_fe2e {
        pair_fe2e::new_8aac(__tree_07ad::__emplace_unique_pair_DefinitionLocation_string(&raw mut (*this).__tree_, __p))
    }
}

impl map_string_adf1 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_string_ab2a) -> pair_ddf2 {
        pair_ddf2::new_4280(__tree_77e3::__emplace_unique_32b5(&raw mut (*this).__tree_, __v))
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_insert_pair_const_string_string_ref_54ac8(
        this: *mut Self,
        __v: *mut pair_const_string_string,
    ) -> pair_36a0 {
        pair_36a0::new_1039(
            __tree_2d39::__Cr___emplace_unique_pair_const_string_string_pair_const_string_string_ref_1076_50d0c(
                &raw mut (*this).__tree_,
                __v,
            ),
        )
    }
}

impl map_string_LocalValue {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_string_LocalValue) -> pair_fcb5 {
        pair_fcb5::new_b660(__tree_4121::__emplace_unique_pair_const_string_LocalValue(&raw mut (*this).__tree_, __v))
    }
}

impl map_3afa {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_2a5f) -> __map_iterator_2a5f {
        __map_iterator_2a5f::new(__tree_4ebd::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_2344::new(__p.__i_),
        ))
    }
}

impl map_string_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_34e9 {
        __map_iterator_34e9::new(__tree_d4a6::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_const_AggregateType_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_b450 {
        __map_iterator_b450::new(__tree_d938::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_const_ClassType_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_e026 {
        __map_iterator_e026::new(__tree_b174::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_map_string_SourcePosition {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_a4ba {
        __map_iterator_a4ba::new(__tree_0a60::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_4467 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_12ae {
        __map_iterator_12ae::new(__tree_d516::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_SourceId {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_866e {
        __map_iterator_866e::new(__tree_5261::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_SourcePosition {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_0624 {
        __map_iterator_0624::new(__tree_87d0::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_DefinitionLocation_string {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const DefinitionLocation) -> __map_iterator_3929 {
        __map_iterator_3929::new(__tree_07ad::find_DefinitionLocation(&raw mut (*this).__tree_, __k))
    }
}

impl map_SourceId_918b {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const SourceId) -> __map_iterator_6413 {
        __map_iterator_6413::new(__tree_7288::find_SourceId(&raw mut (*this).__tree_, __k))
    }
}

impl map_SourceId_5811 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const SourceId) -> __map_iterator_ca5e {
        __map_iterator_ca5e::new(__tree_1cc0::find_SourceId(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const string) -> __map_const_iterator_52f6 {
        __map_const_iterator_52f6::new(__tree_d4a6::find_string_const(&raw const (*this).__tree_, __k))
    }
}

impl map_string_adf1 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const string) -> __map_const_iterator_3d5e {
        __map_const_iterator_3d5e::new(__tree_77e3::find_string(&raw const (*this).__tree_, __k))
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const string) -> __map_const_iterator_4d8f {
        __map_const_iterator_4d8f::__Cr_new___tree_const_iterator_4a92_a9056(__tree_2d39::find_string_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_string_VisitResult {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const string) -> __map_const_iterator_40ab {
        __map_const_iterator_40ab::new(__tree_1b91::find_string(&raw const (*this).__tree_, __k))
    }
}

impl JsonObject {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const string) -> __map_const_iterator_6acf {
        __map_const_iterator_6acf::new(__tree_5310::find_string(&raw const (*this).__tree_, __k))
    }

    #[inline]
    pub unsafe fn find_i8_array_less_string_0(this: *const Self, __k: *const [i8; 7]) -> __map_const_iterator_6acf {
        __map_const_iterator_6acf::new(__tree_5310::find_i8_array(&raw const (*this).__tree_, __k))
    }
}

impl map_string_const_ClassType_ptr {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const string) -> usize {
        __tree_b174::__count_unique_string(&raw const (*this).__tree_, __k)
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const string) -> bool {
        op_ne___map_const_iterator_4d8f_ref(Self::find_const(this, __k), Self::end_const(this))
    }
}

impl map_fn_Symbol {
    pub unsafe fn op_index(this: *mut Self, __k: *const Option<unsafe fn(*mut *const i8) -> bool>) -> *mut Symbol {
        &raw mut (*__tree_iterator_b180::op_arrow(
            &__tree_e16a::__emplace_unique_65a4(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_fn_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_const_ExternMacro_ptr_string {
    pub unsafe fn op_index(this: *mut Self, __k: *const *const ExternMacro) -> *mut string {
        &raw mut (*__Cr___tree_iterator_0cf1_a0cf1::op_arrow(
            &__tree_34ed::__emplace_unique_30a0(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_ExternMacro_ptr_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_const_AggregateType_ptr {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut *const AggregateType {
        &raw mut (*__tree_iterator_346a::op_arrow(
            &__tree_d938::__emplace_unique_e915(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_const_ClassType_ptr {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut *const ClassType {
        &raw mut (*__tree_iterator_40c8::op_arrow(
            &__tree_b174::__emplace_unique_93cd(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_map_string_SourcePosition {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut map_string_SourcePosition {
        &raw mut (*__tree_iterator_ec79::op_arrow(
            &__tree_0a60::__emplace_unique_0d4b(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_string {
    pub unsafe fn __Cr_op_index_string_ref_a1574(this: *mut Self, __k: *const string) -> *mut string {
        &raw mut (*__tree_iterator_98de::__Cr_op_arrow_const_1c461(
            &__tree_2d39::__emplace_unique_6010(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_a747 {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut vector_const_ExternMacro_ptr {
        &raw mut (*__tree_iterator_34c1::op_arrow(
            &__tree_336d::__emplace_unique_9ad6(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_usize {
    pub unsafe fn __Cr_op_index_string_ref_96505(this: *mut Self, __k: *const string) -> *mut usize {
        &raw mut (*__tree_iterator_846b::__Cr_op_arrow_const_ac905(
            &__tree_6eee::__emplace_unique_332f(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_Symbol {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut Symbol {
        &raw mut (*__tree_iterator_a6cf::op_arrow(
            &__tree_1524::__emplace_unique_859f(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_VisitResult {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut VisitResult {
        &raw mut (*__tree_iterator_b06b::op_arrow(
            &__tree_1b91::__emplace_unique_89c7(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl JsonObject {
    pub unsafe fn __Cr_op_index_string_ref_4071e(this: *mut Self, __k: *const string) -> *mut JsonValue {
        &raw mut (*__tree_iterator_1821::__Cr_op_arrow_const_2cb1c(
            &__tree_5310::__emplace_unique_1ba2(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_SourceId_set_SourceId {
    pub unsafe fn op_index(this: *mut Self, __k: *const SourceId) -> *mut set_SourceId {
        &raw mut (*__tree_iterator_2608::op_arrow(
            &__tree_d7a3::__emplace_unique_d99a(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_SourceId_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_SourceId_918b {
    pub unsafe fn op_index(this: *mut Self, __k: *const SourceId) -> *mut vector_c912 {
        &raw mut (*__tree_iterator_0c0b::op_arrow(
            &__tree_7288::__emplace_unique_e40d(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_SourceId_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_SourceId_vector_Declarable_ptr {
    pub unsafe fn op_index(this: *mut Self, __k: *const SourceId) -> *mut vector_Declarable_ptr {
        &raw mut (*__tree_iterator_8cab::op_arrow(
            &__tree_789d::__emplace_unique_8e99(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_SourceId_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_SourceId_PerFileStreams {
    pub unsafe fn op_index(this: *mut Self, __k: *const SourceId) -> *mut GlobalContext_PerFileStreams {
        &raw mut (*__tree_iterator_00c8::op_arrow(
            &__tree_31fe::__emplace_unique_38a9(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_SourceId_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_SourceId_5811 {
    pub unsafe fn op_index(this: *mut Self, __k: *const SourceId) -> *mut PublishDiagnosticsNotification {
        &raw mut (*__tree_iterator_da91::op_arrow(
            &__tree_1cc0::__emplace_unique_dc4f(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_SourceId_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_string {
    pub unsafe fn __Cr_op_index_string_ref_5a9b9(this: *mut Self, __k: *mut string) -> *mut string {
        &raw mut (*__tree_iterator_98de::__Cr_op_arrow_const_1c461(
            &__tree_2d39::__emplace_unique_10a2(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl JsonObject {
    pub unsafe fn __Cr_op_index_string_ref_b3dc1(this: *mut Self, __k: *mut string) -> *mut JsonValue {
        &raw mut (*__tree_iterator_1821::__Cr_op_arrow_const_2cb1c(
            &__tree_5310::__emplace_unique_7c25(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_const_ExternMacro_ptr_string {
    pub unsafe fn at(this: *mut Self, __k: *const *const ExternMacro) -> *mut string {
        let mut parts = __tree_34ed::__find_equal_const_ExternMacro_ptr(&raw mut (*this).__tree_, __k);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*child).is_null() {
            {
                __Cr___throw_out_of_range_i8_ptr_10fbe(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw mut (*__tree_node_626b::__get_value(__static_fancy_pointer_cast_a31c(*child))).second
    }
}

impl map_string_VisitResult {
    pub unsafe fn at(this: *const Self, __k: *const string) -> *const VisitResult {
        let mut parts = __tree_1b91::__find_equal_string_const(&raw const (*this).__tree_, __k);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_fbfa(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_179b(&raw mut parts);
        if (*child).is_null() {
            {
                __Cr___throw_out_of_range_i8_ptr_10fbe(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw const (*__tree_node_d861::__get_value(__static_fancy_pointer_cast_03ee(*child))).second
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multimap_i32_unique_ptr_InstanceTypeTree {
    pub __tree_: __tree_ef20,
}

impl rt::Destroy for multimap_i32_unique_ptr_InstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut multimap_i32_unique_ptr_InstanceTypeTree) {
        multimap_i32_unique_ptr_InstanceTypeTree::dtor(this)
    }
}

impl multimap_i32_unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_ef20::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_a760::new(rt::zeroed!(less_i32)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_ef20::dtor(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_f5f6 {
        __map_iterator_f5f6::new(__tree_ef20::begin(&raw mut (*this).__tree_))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f5f6 {
        __map_iterator_f5f6::new(__tree_ef20::end(&raw mut (*this).__tree_))
    }

    #[inline]
    pub unsafe fn insert_b50b(this: *mut Self, __p: *mut pair_i32_unique_ptr_InstanceTypeTree) -> __map_iterator_f5f6 {
        __map_iterator_f5f6::new(__tree_ef20::__emplace_multi_6fe4(&raw mut (*this).__tree_, __p))
    }
}
