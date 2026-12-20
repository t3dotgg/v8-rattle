// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/pointer_traits.h

use crate::lib::__hash_table::__hash_node_base_5e66;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_const_string_ptr, __wrap_iter_string_ptr};
use crate::lib::__memory::pointer_traits::{
    pointer_traits_1a38, pointer_traits_69d0, pointer_traits_7a08, pointer_traits___tree_node_base_void_ptr_ptr,
    pointer_traits___tree_node_string_void_ptr_ptr, pointer_traits_caf2, pointer_traits_ee1e,
    pointer_traits_pair_const_string_string_ptr, pointer_traits_pair_const_string_usize_ptr,
    pointer_traits_pair_const_usize_usize_ptr,
};
use crate::lib::__tree::{
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_2ade, __tree_node_7f6d, __tree_node_base_void_ptr,
    __tree_node_string_void_ptr,
};
use crate::lib::__utility::pair::{pair_const_string_string, pair_const_string_usize, pair_const_usize_usize};
use crate::lib::string::string;
use crate::src::torque::ast::Declaration;
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__hash_table::{
    __hash_node_base_0385, __hash_node_base_1db0, __hash_node_base_3f9f, __hash_node_base_57c6, __hash_node_base_5ed9,
    __hash_node_base_6e6e, __hash_node_base_889a, __hash_node_base_8b6f, __hash_node_base_92e5, __hash_node_base_9947,
    __hash_node_base_afdb, __hash_node_base_b6af, __hash_node_base_c57a, __hash_node_base_d0b8, __hash_node_base_d60a,
    __hash_node_base_deba, __hash_node_base_e817, __hash_node_base_f157,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Block_ptr_ptr, __wrap_iter_Declaration_ptr_ptr, __wrap_iter_ExternMacro_ptr_ptr,
    __wrap_iter_Instruction_ptr, __wrap_iter_ObjectSlotKind_ptr, __wrap_iter_TypeChecker_ptr, __wrap_iter_Type_ptr_ptr,
    __wrap_iter_VisitResult_ptr, __wrap_iter_const_Field_ptr, __wrap_iter_const_Type_ptr_ptr,
};
use crate::src::torque::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_ca6a;
use crate::src::torque::copies::lib::__tree::{
    __tree_node_0463, __tree_node_087f, __tree_node_0a9b, __tree_node_154f, __tree_node_327a, __tree_node_4225,
    __tree_node_5506, __tree_node_626b, __tree_node_6fc0, __tree_node_81d5, __tree_node_9539,
    __tree_node_CppInclude_void_ptr, __tree_node_SourceId_void_ptr, __tree_node_SourcePosition_void_ptr,
    __tree_node___value_type_fn_Symbol_void_ptr, __tree_node_a8af, __tree_node_c194, __tree_node_c5c5,
    __tree_node_c7d7, __tree_node_const_Item_ptr_void_ptr, __tree_node_const_Type_ptr_void_ptr, __tree_node_d861,
    __tree_node_dac4, __tree_node_db3d, __tree_node_e12c, __tree_node_e233, __tree_node_ebfa, __tree_node_ef39,
    __tree_node_f607,
};
use crate::src::torque::copies::lib::__utility::pair::{
    __Cr_pair_const_Declarable_ptr_usize_3b261, __Cr_pair_const_Field_ptr_usize_6cb85,
    __Cr_pair_const_Value_ptr_usize_c6b82, pair_0c4a, pair_4759, pair_a1ab, pair_b889, pair_const_Callable_ptr_usize,
    pair_const_DefinitionLocation_string, pair_const_ExternMacro_ptr_string, pair_const_SourceId_0463,
    pair_const_SourceId_10c5, pair_const_SourceId_4ea1, pair_const_SourceId_PerFileStreams,
    pair_const_SourceId_set_SourceId, pair_const_fn_Symbol, pair_const_string_0af9, pair_const_string_2a2a,
    pair_const_string_3e97, pair_const_string_5287, pair_const_string_61c3, pair_const_string_7ce9,
    pair_const_string_8989, pair_const_string_JsonValue, pair_const_string_SourceId, pair_const_string_SourcePosition,
    pair_const_string_Symbol, pair_const_string_VisitResult, pair_const_string_ab2a, pair_const_string_b4f6,
    pair_const_string_bool, pair_const_string_const_ClassType_ptr, pair_f69b,
};
use crate::src::torque::copies::lib::list::{__list_node_Block_void_ptr, __list_node_base_Block_void_ptr};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::instructions::Instruction;
use crate::src::torque::types::{Field, ObjectSlotKind, Type, TypeChecker, VisitResult};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0d6c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ff87 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_28f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3259 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a4c3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_47b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4d51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1520 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bdb1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0c7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_67b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b78c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_94b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6fd8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9302 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d414 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_03a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_56d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_077e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bb3c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ce0b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_aff2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0aa2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a269 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8492 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___list_node_Block_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3024 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_67ed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b7fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_adae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a55b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_030e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4e33 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1625 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4fdf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_032f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1ca6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1e13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1749 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3a18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8f5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a67b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ac48 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a8cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7f45 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_de4d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3b2c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e16a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7155 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e286 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7e19 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9cb5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4ce1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a159 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5f65 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_666e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bdc6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_fn_Symbol_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_bool_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9534 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_60ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e354 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b08f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0a55 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4f2a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3084 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_03db {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4e57 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_SourceId_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3e43 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_Symbol_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e27a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_JsonValue_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f1a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_201e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d248 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1109 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d5df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bd81 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4cbd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Field_ptr_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dfa7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_87c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e786 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c089 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fa34 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Value_ptr_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d62c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_59fd {
    pub _empty: u8,
}

impl pointer_traits_0d6c {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_8989) -> *const pair_const_string_8989 { __r }
}

impl pointer_traits_ff87 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_ab2a) -> *const pair_const_string_ab2a { __r }
}

impl pointer_traits_1a38 {
    #[inline]
    pub unsafe fn __Cr_pointer_to_pair_const_string_string_ref_524c0(
        __r: *const pair_const_string_string,
    ) -> *const pair_const_string_string {
        __r
    }
}

impl pointer_traits_28f5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_VisitResult) -> *const pair_const_string_VisitResult { __r }
}

impl pointer_traits_3259 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_JsonValue) -> *const pair_const_string_JsonValue { __r }
}

impl pointer_traits_a4c3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_b889) -> *const pair_b889 { __r }
}

impl pointer_traits_47b4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_f69b) -> *const pair_f69b { __r }
}

impl pointer_traits_4d51 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_a1ab) -> *const pair_a1ab { __r }
}

impl pointer_traits_1520 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e817) -> *mut __hash_node_base_e817 { __r }
}

impl pointer_traits_bdb1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_6e6e) -> *mut __hash_node_base_6e6e { __r }
}

impl pointer_traits_0c7d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_deba) -> *mut __hash_node_base_deba { __r }
}

impl pointer_traits_67b0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_afdb) -> *mut __hash_node_base_afdb { __r }
}

impl pointer_traits_b78c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_3f9f) -> *mut __hash_node_base_3f9f { __r }
}

impl pointer_traits_94b0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d0b8) -> *mut __hash_node_base_d0b8 { __r }
}

impl pointer_traits_6fd8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_92e5) -> *mut __hash_node_base_92e5 { __r }
}

impl pointer_traits_9302 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8b6f) -> *mut __hash_node_base_8b6f { __r }
}

impl pointer_traits_d414 {
    #[inline]
    pub unsafe fn __Cr_pointer_to___hash_node_base_5ed9_ref_37eb2(
        __r: *mut __hash_node_base_5ed9,
    ) -> *mut __hash_node_base_5ed9 {
        __r
    }
}

impl pointer_traits_03a8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_0385) -> *mut __hash_node_base_0385 { __r }
}

impl pointer_traits_56d1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_57c6) -> *mut __hash_node_base_57c6 { __r }
}

impl pointer_traits_077e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1db0) -> *mut __hash_node_base_1db0 { __r }
}

impl pointer_traits_69d0 {
    #[inline]
    pub unsafe fn __Cr_pointer_to___hash_node_base_5e66_ref_8cfd9(
        __r: *mut __hash_node_base_5e66,
    ) -> *mut __hash_node_base_5e66 {
        __r
    }
}

impl pointer_traits_bb3c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b6af) -> *mut __hash_node_base_b6af { __r }
}

impl pointer_traits_ce0b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c57a) -> *mut __hash_node_base_c57a { __r }
}

impl pointer_traits_aff2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_f157) -> *mut __hash_node_base_f157 { __r }
}

impl pointer_traits_0aa2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_9947) -> *mut __hash_node_base_9947 { __r }
}

impl pointer_traits_a269 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_889a) -> *mut __hash_node_base_889a { __r }
}

impl pointer_traits_8492 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d60a) -> *mut __hash_node_base_d60a { __r }
}

impl pointer_traits___list_node_Block_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_Block_void_ptr) -> *mut __list_node_Block_void_ptr { __r }
}

impl pointer_traits_3024 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_Block_void_ptr) -> *mut __list_node_base_Block_void_ptr { __r }
}

impl pointer_traits_67ed {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_ca6a) -> *mut __shared_ptr_emplace_ca6a { __r }
}

impl pointer_traits_b7fa {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_const_Item_ptr_void_ptr,
    ) -> *mut __tree_node_const_Item_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_adae {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_const_Type_ptr_void_ptr,
    ) -> *mut __tree_node_const_Type_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_a55b {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_fn_Symbol_void_ptr,
    ) -> *mut __tree_node___value_type_fn_Symbol_void_ptr {
        __r
    }
}

impl pointer_traits_030e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_626b) -> *mut __tree_node_626b { __r }
}

impl pointer_traits_4e33 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_f607) -> *mut __tree_node_f607 { __r }
}

impl pointer_traits_1625 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_dac4) -> *mut __tree_node_dac4 { __r }
}

impl pointer_traits_4fdf {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_e233) -> *mut __tree_node_e233 { __r }
}

impl pointer_traits_032f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_9539) -> *mut __tree_node_9539 { __r }
}

impl pointer_traits_1ca6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_e12c) -> *mut __tree_node_e12c { __r }
}

impl pointer_traits_1e13 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_ef39) -> *mut __tree_node_ef39 { __r }
}

impl pointer_traits_1749 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_0a9b) -> *mut __tree_node_0a9b { __r }
}

impl pointer_traits_3a18 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_5506) -> *mut __tree_node_5506 { __r }
}

impl pointer_traits_8f5c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_c194) -> *mut __tree_node_c194 { __r }
}

impl pointer_traits_a67b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_0463) -> *mut __tree_node_0463 { __r }
}

impl pointer_traits_ac48 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_6fc0) -> *mut __tree_node_6fc0 { __r }
}

impl pointer_traits_a8cd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a8af) -> *mut __tree_node_a8af { __r }
}

impl pointer_traits_7f45 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d861) -> *mut __tree_node_d861 { __r }
}

impl pointer_traits_de4d {
    #[inline]
    pub unsafe fn __Cr_pointer_to___tree_node_c7d7_ref_839e7(__r: *mut __tree_node_c7d7) -> *mut __tree_node_c7d7 {
        __r
    }
}

impl pointer_traits_3b2c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_087f) -> *mut __tree_node_087f { __r }
}

impl pointer_traits_e16a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_154f) -> *mut __tree_node_154f { __r }
}

impl pointer_traits_7155 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_ebfa) -> *mut __tree_node_ebfa { __r }
}

impl pointer_traits_e286 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_db3d) -> *mut __tree_node_db3d { __r }
}

impl pointer_traits_7e19 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_81d5) -> *mut __tree_node_81d5 { __r }
}

impl pointer_traits_9cb5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_327a) -> *mut __tree_node_327a { __r }
}

impl pointer_traits_4ce1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_4225) -> *mut __tree_node_4225 { __r }
}

impl pointer_traits_a159 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_c5c5) -> *mut __tree_node_c5c5 { __r }
}

impl pointer_traits_5f65 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_CppInclude_void_ptr) -> *mut __tree_node_CppInclude_void_ptr { __r }
}

impl pointer_traits_666e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_SourceId_void_ptr) -> *mut __tree_node_SourceId_void_ptr { __r }
}

impl pointer_traits_bdc6 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_SourcePosition_void_ptr,
    ) -> *mut __tree_node_SourcePosition_void_ptr {
        __r
    }
}

impl pointer_traits___tree_node_base_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
        __r: *mut __tree_node_base_void_ptr,
    ) -> *mut __tree_node_base_void_ptr {
        __r
    }
}

impl pointer_traits_pair_const_fn_Symbol_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_fn_Symbol) -> *mut pair_const_fn_Symbol { __r }
}

impl pointer_traits_pair_const_string_bool_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_bool) -> *mut pair_const_string_bool { __r }
}

impl pointer_traits_9534 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_8989) -> *mut pair_const_string_8989 { __r }
}

impl pointer_traits_60ef {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_61c3) -> *mut pair_const_string_61c3 { __r }
}

impl pointer_traits_e354 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_string_const_ClassType_ptr,
    ) -> *mut pair_const_string_const_ClassType_ptr {
        __r
    }
}

impl pointer_traits_b08f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_2a2a) -> *mut pair_const_string_2a2a { __r }
}

impl pointer_traits_0a55 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_5287) -> *mut pair_const_string_5287 { __r }
}

impl pointer_traits_4f2a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_0af9) -> *mut pair_const_string_0af9 { __r }
}

impl pointer_traits_pair_const_string_string_ptr {
    #[inline]
    pub unsafe fn __Cr_pointer_to_pair_const_string_string_ref_b39e4(
        __r: *mut pair_const_string_string,
    ) -> *mut pair_const_string_string {
        __r
    }
}

impl pointer_traits_3084 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_7ce9) -> *mut pair_const_string_7ce9 { __r }
}

impl pointer_traits_03db {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_b4f6) -> *mut pair_const_string_b4f6 { __r }
}

impl pointer_traits_pair_const_string_usize_ptr {
    #[inline]
    pub unsafe fn __Cr_pointer_to_pair_const_string_usize_ref_c6216(
        __r: *mut pair_const_string_usize,
    ) -> *mut pair_const_string_usize {
        __r
    }
}

impl pointer_traits_4e57 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_3e97) -> *mut pair_const_string_3e97 { __r }
}

impl pointer_traits_pair_const_string_SourceId_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_SourceId) -> *mut pair_const_string_SourceId { __r }
}

impl pointer_traits_3e43 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_SourcePosition) -> *mut pair_const_string_SourcePosition {
        __r
    }
}

impl pointer_traits_pair_const_string_Symbol_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_Symbol) -> *mut pair_const_string_Symbol { __r }
}

impl pointer_traits_e27a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_VisitResult) -> *mut pair_const_string_VisitResult { __r }
}

impl pointer_traits_pair_const_string_JsonValue_ptr {
    #[inline]
    pub unsafe fn __Cr_pointer_to_pair_const_string_JsonValue_ref_a30b4(
        __r: *mut pair_const_string_JsonValue,
    ) -> *mut pair_const_string_JsonValue {
        __r
    }
}

impl pointer_traits_f1a9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_b889) -> *mut pair_b889 { __r }
}

impl pointer_traits_201e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_f69b) -> *mut pair_f69b { __r }
}

impl pointer_traits_pair_const_usize_usize_ptr {
    #[inline]
    pub unsafe fn __Cr_pointer_to_pair_const_usize_usize_ref_9bceb(
        __r: *mut pair_const_usize_usize,
    ) -> *mut pair_const_usize_usize {
        __r
    }
}

impl pointer_traits_d248 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_0c4a) -> *mut pair_0c4a { __r }
}

impl pointer_traits_1109 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr_pair_const_Declarable_ptr_usize_3b261,
    ) -> *mut __Cr_pair_const_Declarable_ptr_usize_3b261 {
        __r
    }
}

impl pointer_traits_d5df {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_DefinitionLocation_string,
    ) -> *mut pair_const_DefinitionLocation_string {
        __r
    }
}

impl pointer_traits_bd81 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_a1ab) -> *mut pair_a1ab { __r }
}

impl pointer_traits_4cbd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_ExternMacro_ptr_string) -> *mut pair_const_ExternMacro_ptr_string {
        __r
    }
}

impl pointer_traits_pair_const_Field_ptr_usize_ptr {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr_pair_const_Field_ptr_usize_6cb85,
    ) -> *mut __Cr_pair_const_Field_ptr_usize_6cb85 {
        __r
    }
}

impl pointer_traits_dfa7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_SourceId_set_SourceId) -> *mut pair_const_SourceId_set_SourceId {
        __r
    }
}

impl pointer_traits_87c5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_SourceId_10c5) -> *mut pair_const_SourceId_10c5 { __r }
}

impl pointer_traits_e786 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_SourceId_0463) -> *mut pair_const_SourceId_0463 { __r }
}

impl pointer_traits_c089 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_SourceId_PerFileStreams) -> *mut pair_const_SourceId_PerFileStreams {
        __r
    }
}

impl pointer_traits_fa34 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_SourceId_4ea1) -> *mut pair_const_SourceId_4ea1 { __r }
}

impl pointer_traits_pair_const_Value_ptr_usize_ptr {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr_pair_const_Value_ptr_usize_c6b82,
    ) -> *mut __Cr_pair_const_Value_ptr_usize_c6b82 {
        __r
    }
}

impl pointer_traits_d62c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_4759) -> *mut pair_4759 { __r }
}

impl pointer_traits_59fd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Callable_ptr_usize) -> *mut pair_const_Callable_ptr_usize { __r }
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_i8_ptr_0(__p: __wrap_iter_const_i8_ptr) -> *const i8 {
    __p.__Cr_op_arrow_const_d51d3()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_string_ptr_0(__p: __wrap_iter_const_string_ptr) -> *const string {
    __p.__Cr_op_arrow_const_fc04d()
}

#[inline]
pub unsafe fn __to_address_2869(__p: __wrap_iter_ExternMacro_ptr_ptr) -> *mut *const ExternMacro { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_const_Field_ptr_0(__p: __wrap_iter_const_Field_ptr) -> *const Field {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Type_ptr_ptr_0(__p: __wrap_iter_Type_ptr_ptr) -> *mut *const Type {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_Type_ptr_ptr_0(__p: __wrap_iter_const_Type_ptr_ptr) -> *const *const Type {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_string_ptr_0(__p: __wrap_iter_string_ptr) -> *mut string {
    __p.__Cr_op_arrow_const_19990()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Block_ptr_ptr_0(__p: __wrap_iter_Block_ptr_ptr) -> *mut *mut Block {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_52c8(__p: __wrap_iter_Declaration_ptr_ptr) -> *mut *mut Declaration { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_Instruction_ptr_0(__p: __wrap_iter_Instruction_ptr) -> *mut Instruction {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_ObjectSlotKind_ptr_0(
    __p: __wrap_iter_ObjectSlotKind_ptr,
) -> *mut ObjectSlotKind {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_TypeChecker_ptr_0(__p: __wrap_iter_TypeChecker_ptr) -> *mut TypeChecker {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_VisitResult_ptr_0(__p: __wrap_iter_VisitResult_ptr) -> *mut VisitResult {
    __p.op_arrow()
}

// This function ensures safe conversions between fancy pointers at compile-time, where we avoid casts from/to
// `__void_pointer` by obtaining the underlying raw pointer from the fancy pointer using `std::to_address`,
// then dereferencing it to retrieve the pointed-to object, and finally constructing the target fancy pointer
// to that object using the `std::pointer_traits<>::pointer_to` function.
#[inline]
pub unsafe fn __static_fancy_pointer_cast_de0b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(__p)
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_77e5(
    __p: *mut __tree_node_const_Item_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_86e2(
    __p: *mut __tree_node_const_Type_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b780(
    __p: *mut __tree_node___value_type_fn_Symbol_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2a8d(
    __p: *mut __tree_node_626b,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6e49(
    __p: *mut __tree_node_f607,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0d9a(
    __p: *mut __tree_node_dac4,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fc81(
    __p: *mut __tree_node_e233,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_982d(
    __p: *mut __tree_node_9539,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b6c7(
    __p: *mut __tree_node_e12c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e7f5(
    __p: *mut __tree_node_ef39,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6ff5(
    __p: *mut __tree_node_7f6d,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_62c6(
    __p: *mut __tree_node_0a9b,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7678(
    __p: *mut __tree_node_2ade,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d854(
    __p: *mut __tree_node_5506,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_044d(
    __p: *mut __tree_node_c194,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b7f2(
    __p: *mut __tree_node_0463,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9ac7(
    __p: *mut __tree_node_6fc0,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_37fb(
    __p: *mut __tree_node_a8af,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ee32(
    __p: *mut __tree_node_d861,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6e01(
    __p: *mut __tree_node_c7d7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b992(
    __p: *mut __tree_node_087f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2388(
    __p: *mut __tree_node_154f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7a47(
    __p: *mut __tree_node_ebfa,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_29f0(
    __p: *mut __tree_node_db3d,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9a79(
    __p: *mut __tree_node_81d5,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0fee(
    __p: *mut __tree_node_327a,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fd87(
    __p: *mut __tree_node_4225,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bb19(
    __p: *mut __tree_node_c5c5,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_736c(
    __p: *mut __tree_node_string_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_efdf(
    __p: *mut __tree_node_CppInclude_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_96d9(
    __p: *mut __tree_node_SourceId_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3b7c(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d4db(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_const_Item_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_b7fa::pointer_to(__p as *mut __tree_node_const_Item_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_const_Item_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4e9d(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_const_Item_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_b7fa::pointer_to(__p as *mut __tree_node_const_Item_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_const_Item_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f272(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_const_Type_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_adae::pointer_to(__p as *mut __tree_node_const_Type_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_const_Type_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2d83(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_const_Type_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_adae::pointer_to(__p as *mut __tree_node_const_Type_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_const_Type_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_389d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_fn_Symbol_void_ptr {
    if !__p.is_null() {
        pointer_traits_a55b::pointer_to(__p as *mut __tree_node___value_type_fn_Symbol_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_fn_Symbol_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ab37(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_fn_Symbol_void_ptr {
    if !__p.is_null() {
        pointer_traits_a55b::pointer_to(__p as *mut __tree_node___value_type_fn_Symbol_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_fn_Symbol_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_94c8(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_626b {
    if !__p.is_null() {
        pointer_traits_030e::pointer_to(__p as *mut __tree_node_626b)
    } else {
        std::ptr::null_mut::<__tree_node_626b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a31c(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_626b {
    if !__p.is_null() {
        pointer_traits_030e::pointer_to(__p as *mut __tree_node_626b)
    } else {
        std::ptr::null_mut::<__tree_node_626b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cf10(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_f607 {
    if !__p.is_null() {
        pointer_traits_4e33::pointer_to(__p as *mut __tree_node_f607)
    } else {
        std::ptr::null_mut::<__tree_node_f607>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_092b(__p: *mut __tree_node_f607) -> *mut __tree_node_f607 {
    if !__p.is_null() { pointer_traits_4e33::pointer_to(__p) } else { std::ptr::null_mut::<__tree_node_f607>() }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_579d(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_f607 {
    if !__p.is_null() {
        pointer_traits_4e33::pointer_to(__p as *mut __tree_node_f607)
    } else {
        std::ptr::null_mut::<__tree_node_f607>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_131b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_dac4 {
    if !__p.is_null() {
        pointer_traits_1625::pointer_to(__p as *mut __tree_node_dac4)
    } else {
        std::ptr::null_mut::<__tree_node_dac4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2a02(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_dac4 {
    if !__p.is_null() {
        pointer_traits_1625::pointer_to(__p as *mut __tree_node_dac4)
    } else {
        std::ptr::null_mut::<__tree_node_dac4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cc96(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_e233 {
    if !__p.is_null() {
        pointer_traits_4fdf::pointer_to(__p as *mut __tree_node_e233)
    } else {
        std::ptr::null_mut::<__tree_node_e233>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e204(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_e233 {
    if !__p.is_null() {
        pointer_traits_4fdf::pointer_to(__p as *mut __tree_node_e233)
    } else {
        std::ptr::null_mut::<__tree_node_e233>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_937e(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_9539 {
    if !__p.is_null() {
        pointer_traits_032f::pointer_to(__p as *mut __tree_node_9539)
    } else {
        std::ptr::null_mut::<__tree_node_9539>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a832(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_9539 {
    if !__p.is_null() {
        pointer_traits_032f::pointer_to(__p as *mut __tree_node_9539)
    } else {
        std::ptr::null_mut::<__tree_node_9539>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b73c(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_e12c {
    if !__p.is_null() {
        pointer_traits_1ca6::pointer_to(__p as *mut __tree_node_e12c)
    } else {
        std::ptr::null_mut::<__tree_node_e12c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_054e(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_e12c {
    if !__p.is_null() {
        pointer_traits_1ca6::pointer_to(__p as *mut __tree_node_e12c)
    } else {
        std::ptr::null_mut::<__tree_node_e12c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_16bb(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_ef39 {
    if !__p.is_null() {
        pointer_traits_1e13::pointer_to(__p as *mut __tree_node_ef39)
    } else {
        std::ptr::null_mut::<__tree_node_ef39>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0302(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_ef39 {
    if !__p.is_null() {
        pointer_traits_1e13::pointer_to(__p as *mut __tree_node_ef39)
    } else {
        std::ptr::null_mut::<__tree_node_ef39>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_24de(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_7f6d {
    if !__p.is_null() {
        pointer_traits_7a08::__Cr_pointer_to___tree_node_7f6d_ref_abba4(__p as *mut __tree_node_7f6d)
    } else {
        std::ptr::null_mut::<__tree_node_7f6d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1a7b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_0a9b {
    if !__p.is_null() {
        pointer_traits_1749::pointer_to(__p as *mut __tree_node_0a9b)
    } else {
        std::ptr::null_mut::<__tree_node_0a9b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3759(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_0a9b {
    if !__p.is_null() {
        pointer_traits_1749::pointer_to(__p as *mut __tree_node_0a9b)
    } else {
        std::ptr::null_mut::<__tree_node_0a9b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_eec9(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_2ade {
    if !__p.is_null() {
        pointer_traits_caf2::__Cr_pointer_to___tree_node_2ade_ref_20c04(__p as *mut __tree_node_2ade)
    } else {
        std::ptr::null_mut::<__tree_node_2ade>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_49cd(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_5506 {
    if !__p.is_null() {
        pointer_traits_3a18::pointer_to(__p as *mut __tree_node_5506)
    } else {
        std::ptr::null_mut::<__tree_node_5506>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0016(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_5506 {
    if !__p.is_null() {
        pointer_traits_3a18::pointer_to(__p as *mut __tree_node_5506)
    } else {
        std::ptr::null_mut::<__tree_node_5506>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7ec7(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_c194 {
    if !__p.is_null() {
        pointer_traits_8f5c::pointer_to(__p as *mut __tree_node_c194)
    } else {
        std::ptr::null_mut::<__tree_node_c194>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_189c(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_c194 {
    if !__p.is_null() {
        pointer_traits_8f5c::pointer_to(__p as *mut __tree_node_c194)
    } else {
        std::ptr::null_mut::<__tree_node_c194>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cd0a(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_0463 {
    if !__p.is_null() {
        pointer_traits_a67b::pointer_to(__p as *mut __tree_node_0463)
    } else {
        std::ptr::null_mut::<__tree_node_0463>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_12cb(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_0463 {
    if !__p.is_null() {
        pointer_traits_a67b::pointer_to(__p as *mut __tree_node_0463)
    } else {
        std::ptr::null_mut::<__tree_node_0463>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_73ec(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_6fc0 {
    if !__p.is_null() {
        pointer_traits_ac48::pointer_to(__p as *mut __tree_node_6fc0)
    } else {
        std::ptr::null_mut::<__tree_node_6fc0>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7a7e(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_6fc0 {
    if !__p.is_null() {
        pointer_traits_ac48::pointer_to(__p as *mut __tree_node_6fc0)
    } else {
        std::ptr::null_mut::<__tree_node_6fc0>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5879(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a8af {
    if !__p.is_null() {
        pointer_traits_a8cd::pointer_to(__p as *mut __tree_node_a8af)
    } else {
        std::ptr::null_mut::<__tree_node_a8af>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c660(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a8af {
    if !__p.is_null() {
        pointer_traits_a8cd::pointer_to(__p as *mut __tree_node_a8af)
    } else {
        std::ptr::null_mut::<__tree_node_a8af>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6fc3(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d861 {
    if !__p.is_null() {
        pointer_traits_7f45::pointer_to(__p as *mut __tree_node_d861)
    } else {
        std::ptr::null_mut::<__tree_node_d861>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_03ee(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d861 {
    if !__p.is_null() {
        pointer_traits_7f45::pointer_to(__p as *mut __tree_node_d861)
    } else {
        std::ptr::null_mut::<__tree_node_d861>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ec1b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_c7d7 {
    if !__p.is_null() {
        pointer_traits_de4d::__Cr_pointer_to___tree_node_c7d7_ref_839e7(__p as *mut __tree_node_c7d7)
    } else {
        std::ptr::null_mut::<__tree_node_c7d7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_eddd(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_c7d7 {
    if !__p.is_null() {
        pointer_traits_de4d::__Cr_pointer_to___tree_node_c7d7_ref_839e7(__p as *mut __tree_node_c7d7)
    } else {
        std::ptr::null_mut::<__tree_node_c7d7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6c3a(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_087f {
    if !__p.is_null() {
        pointer_traits_3b2c::pointer_to(__p as *mut __tree_node_087f)
    } else {
        std::ptr::null_mut::<__tree_node_087f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_26aa(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_087f {
    if !__p.is_null() {
        pointer_traits_3b2c::pointer_to(__p as *mut __tree_node_087f)
    } else {
        std::ptr::null_mut::<__tree_node_087f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4814(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_154f {
    if !__p.is_null() {
        pointer_traits_e16a::pointer_to(__p as *mut __tree_node_154f)
    } else {
        std::ptr::null_mut::<__tree_node_154f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1188(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_154f {
    if !__p.is_null() {
        pointer_traits_e16a::pointer_to(__p as *mut __tree_node_154f)
    } else {
        std::ptr::null_mut::<__tree_node_154f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1a27(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_ebfa {
    if !__p.is_null() {
        pointer_traits_7155::pointer_to(__p as *mut __tree_node_ebfa)
    } else {
        std::ptr::null_mut::<__tree_node_ebfa>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4a0a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_ebfa {
    if !__p.is_null() {
        pointer_traits_7155::pointer_to(__p as *mut __tree_node_ebfa)
    } else {
        std::ptr::null_mut::<__tree_node_ebfa>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3d9b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_db3d {
    if !__p.is_null() {
        pointer_traits_e286::pointer_to(__p as *mut __tree_node_db3d)
    } else {
        std::ptr::null_mut::<__tree_node_db3d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3a8d(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_db3d {
    if !__p.is_null() {
        pointer_traits_e286::pointer_to(__p as *mut __tree_node_db3d)
    } else {
        std::ptr::null_mut::<__tree_node_db3d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f740(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_81d5 {
    if !__p.is_null() {
        pointer_traits_7e19::pointer_to(__p as *mut __tree_node_81d5)
    } else {
        std::ptr::null_mut::<__tree_node_81d5>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d933(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_81d5 {
    if !__p.is_null() {
        pointer_traits_7e19::pointer_to(__p as *mut __tree_node_81d5)
    } else {
        std::ptr::null_mut::<__tree_node_81d5>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5b47(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_327a {
    if !__p.is_null() {
        pointer_traits_9cb5::pointer_to(__p as *mut __tree_node_327a)
    } else {
        std::ptr::null_mut::<__tree_node_327a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7c58(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_327a {
    if !__p.is_null() {
        pointer_traits_9cb5::pointer_to(__p as *mut __tree_node_327a)
    } else {
        std::ptr::null_mut::<__tree_node_327a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_76ad(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_4225 {
    if !__p.is_null() {
        pointer_traits_4ce1::pointer_to(__p as *mut __tree_node_4225)
    } else {
        std::ptr::null_mut::<__tree_node_4225>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_306b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_4225 {
    if !__p.is_null() {
        pointer_traits_4ce1::pointer_to(__p as *mut __tree_node_4225)
    } else {
        std::ptr::null_mut::<__tree_node_4225>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_63c2(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_c5c5 {
    if !__p.is_null() {
        pointer_traits_a159::pointer_to(__p as *mut __tree_node_c5c5)
    } else {
        std::ptr::null_mut::<__tree_node_c5c5>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0cd5(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_string_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_string_void_ptr_ptr::__Cr_pointer_to___tree_node_string_void_ptr_ref_5fe70(
            __p as *mut __tree_node_string_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_string_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_959e(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_CppInclude_void_ptr {
    if !__p.is_null() {
        pointer_traits_5f65::pointer_to(__p as *mut __tree_node_CppInclude_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_CppInclude_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_043c(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_CppInclude_void_ptr {
    if !__p.is_null() {
        pointer_traits_5f65::pointer_to(__p as *mut __tree_node_CppInclude_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_CppInclude_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_02eb(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_SourceId_void_ptr {
    if !__p.is_null() {
        pointer_traits_666e::pointer_to(__p as *mut __tree_node_SourceId_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_SourceId_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_083a(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_SourceId_void_ptr {
    if !__p.is_null() {
        pointer_traits_666e::pointer_to(__p as *mut __tree_node_SourceId_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_SourceId_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_71b5(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_SourcePosition_void_ptr {
    if !__p.is_null() {
        pointer_traits_bdc6::pointer_to(__p as *mut __tree_node_SourcePosition_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_SourcePosition_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9be3(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_82ab(
    __p: *mut __tree_node_const_Item_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_15ff(
    __p: *mut __tree_node_const_Type_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f0fb(
    __p: *mut __tree_node___value_type_fn_Symbol_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_78f3(__p: *mut __tree_node_626b) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3d40(__p: *mut __tree_node_f607) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9413(__p: *mut __tree_node_dac4) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f4de(__p: *mut __tree_node_e233) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7480(__p: *mut __tree_node_9539) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c3b2(__p: *mut __tree_node_e12c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_29fc(__p: *mut __tree_node_ef39) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_43e1(__p: *mut __tree_node_7f6d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4f06(__p: *mut __tree_node_0a9b) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_64cc(__p: *mut __tree_node_2ade) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fd7a(__p: *mut __tree_node_5506) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4689(__p: *mut __tree_node_c194) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fdf5(__p: *mut __tree_node_0463) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7d93(__p: *mut __tree_node_6fc0) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_00fe(__p: *mut __tree_node_a8af) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_32c8(__p: *mut __tree_node_d861) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b7c4(__p: *mut __tree_node_c7d7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9390(__p: *mut __tree_node_087f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_542a(__p: *mut __tree_node_154f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c1bf(__p: *mut __tree_node_ebfa) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_90d0(__p: *mut __tree_node_db3d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fb3d(__p: *mut __tree_node_81d5) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1d37(__p: *mut __tree_node_327a) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1b7a(__p: *mut __tree_node_4225) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fa86(__p: *mut __tree_node_c5c5) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_674e(
    __p: *mut __tree_node_string_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_efba(
    __p: *mut __tree_node_CppInclude_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_eabc(
    __p: *mut __tree_node_SourceId_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_f4344(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}
