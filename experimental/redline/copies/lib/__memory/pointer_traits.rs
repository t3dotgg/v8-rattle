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

use crate::experimental::redline::copies::lib::__hash_table::{
    __hash_node_base_022f, __hash_node_base_04d4, __hash_node_base_7f0f, __hash_node_base_95dd, __hash_node_base_b30a,
    __hash_node_base_da79,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_Tunable_ptr_ptr_cd559, __wrap_iter_Binding_ptr_ptr, __wrap_iter_BuiltinFunction_ptr,
    __wrap_iter_Expression_ptr_ptr, __wrap_iter_Generator_ptr_ptr, __wrap_iter_Identifier_ptr_ptr,
    __wrap_iter_JsType_ptr, __wrap_iter_KnownKey_ptr, __wrap_iter_Node_ptr_ptr, __wrap_iter_PrivateName_ptr,
    __wrap_iter_Statement_ptr_ptr, __wrap_iter_SwitchCase_ptr_ptr, __wrap_iter_VariableDeclarator_ptr_ptr,
    __wrap_iter_Variable_ptr, __wrap_iter_WasmType_ptr, __wrap_iter_const_Member_ptr, __wrap_iter_const_ParamSpec_ptr,
    __wrap_iter_const_PrivateName_ptr, __wrap_iter_const_Statement_ptr_ptr, __wrap_iter_const_Tunable_ptr_ptr,
    __wrap_iter_pair_Slot_Statement_ptr_ptr, __wrap_iter_vector_usize_ptr,
};
use crate::experimental::redline::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_RarityState_a663, __shared_ptr_pointer_Program_ptr_214f,
};
use crate::experimental::redline::copies::lib::__tree::{
    __tree_node_2050, __tree_node_2f8d, __tree_node_39d4, __tree_node_3dba, __tree_node_87f1, __tree_node_a8e6,
    __tree_node_baff, __tree_node_f73e,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    __Cr_pair_const_string_Entry_2a43b, __Cr_pair_const_string_Entry_90ce0, __Cr_pair_const_string_Entry_cdd78,
    pair_Slot_Statement_ptr, pair_const_string_Action, pair_const_string_map_string_usize,
    pair_const_string_vector_Hit, pair_const_string_view_BindingInfo, pair_const_string_view_i32,
    pair_const_u32_vector_usize, pair_const_usize_SignatureInfo,
};
use crate::experimental::redline::core_::builder::{JsType, KnownKey, PrivateName, Variable};
use crate::experimental::redline::core_::environment::BuiltinFunction;
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{Expression, Identifier, Node, Statement, SwitchCase, VariableDeclarator};
use crate::experimental::redline::fast::scope::Binding;
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::generators::members::ClassMemberPlan_Member;
use crate::experimental::redline::generators::wasm_module::WasmType;
use crate::lib::__memory::pointer_traits::{
    pointer_traits_1a38, pointer_traits___tree_node_base_void_ptr_ptr, pointer_traits_ee1e,
};
use crate::lib::__tree::{__tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_base_void_ptr};
use crate::lib::__utility::pair::{pair_const_string_string, pair_const_string_usize};
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_string_view_ptr;
use crate::src::copies::lib::__utility::pair::pair_const_u32_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_65e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_beea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dbb2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8bf8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0102 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e0a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fb33 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e6ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d162 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0355 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_56c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a5e7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_24f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2a4d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f5e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a7cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7861 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_df28 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c034 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1a83 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e6c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_Action_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_17cc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_vector_Hit_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_view_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4fdc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_vector_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5248 {
    pub _empty: u8,
}

impl pointer_traits_65e8 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const __Cr_pair_const_string_Entry_2a43b,
    ) -> *const __Cr_pair_const_string_Entry_2a43b {
        __r
    }
}

impl pointer_traits_beea {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const __Cr_pair_const_string_Entry_cdd78,
    ) -> *const __Cr_pair_const_string_Entry_cdd78 {
        __r
    }
}

impl pointer_traits_dbb2 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const __Cr_pair_const_string_Entry_90ce0,
    ) -> *const __Cr_pair_const_string_Entry_90ce0 {
        __r
    }
}

impl pointer_traits_1a38 {
    #[inline]
    pub unsafe fn __Cr_pointer_to_pair_const_string_string_ref_90b26(
        __r: *const pair_const_string_string,
    ) -> *const pair_const_string_string {
        __r
    }
}

impl pointer_traits_8bf8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_usize) -> *const pair_const_string_usize { __r }
}

impl pointer_traits_0102 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_vector_usize) -> *const pair_const_u32_vector_usize { __r }
}

impl pointer_traits_e0a1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_022f) -> *mut __hash_node_base_022f { __r }
}

impl pointer_traits_fb33 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_04d4) -> *mut __hash_node_base_04d4 { __r }
}

impl pointer_traits_e6ec {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_7f0f) -> *mut __hash_node_base_7f0f { __r }
}

impl pointer_traits_d162 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_95dd) -> *mut __hash_node_base_95dd { __r }
}

impl pointer_traits_0355 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_da79) -> *mut __hash_node_base_da79 { __r }
}

impl pointer_traits_56c4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b30a) -> *mut __hash_node_base_b30a { __r }
}

impl pointer_traits_a5e7 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_RarityState_a663,
    ) -> *mut __shared_ptr_emplace_RarityState_a663 {
        __r
    }
}

impl pointer_traits_24f2 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_Program_ptr_214f,
    ) -> *mut __shared_ptr_pointer_Program_ptr_214f {
        __r
    }
}

impl pointer_traits_2a4d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3dba) -> *mut __tree_node_3dba { __r }
}

impl pointer_traits_f5e3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a8e6) -> *mut __tree_node_a8e6 { __r }
}

impl pointer_traits_a7cf {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_39d4) -> *mut __tree_node_39d4 { __r }
}

impl pointer_traits_7861 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_baff) -> *mut __tree_node_baff { __r }
}

impl pointer_traits_df28 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_2050) -> *mut __tree_node_2050 { __r }
}

impl pointer_traits_c034 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_f73e) -> *mut __tree_node_f73e { __r }
}

impl pointer_traits_1a83 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_87f1) -> *mut __tree_node_87f1 { __r }
}

impl pointer_traits_e6c7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_2f8d) -> *mut __tree_node_2f8d { __r }
}

impl pointer_traits_pair_const_string_Action_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_Action) -> *mut pair_const_string_Action { __r }
}

impl pointer_traits_17cc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_map_string_usize) -> *mut pair_const_string_map_string_usize {
        __r
    }
}

impl pointer_traits_pair_const_string_vector_Hit_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_vector_Hit) -> *mut pair_const_string_vector_Hit { __r }
}

impl pointer_traits_pair_const_string_view_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_view_i32) -> *mut pair_const_string_view_i32 { __r }
}

impl pointer_traits_4fdc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_view_BindingInfo) -> *mut pair_const_string_view_BindingInfo {
        __r
    }
}

impl pointer_traits_pair_const_u32_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_i32) -> *mut pair_const_u32_i32 { __r }
}

impl pointer_traits_pair_const_u32_vector_usize_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_vector_usize) -> *mut pair_const_u32_vector_usize { __r }
}

impl pointer_traits_5248 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_SignatureInfo) -> *mut pair_const_usize_SignatureInfo { __r }
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_Member_ptr_0(
    __p: __wrap_iter_const_Member_ptr,
) -> *const ClassMemberPlan_Member {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_d24b(__p: __wrap_iter_const_ParamSpec_ptr) -> *const ParamSpec { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_9f15(__p: __wrap_iter_const_PrivateName_ptr) -> *const PrivateName { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_Tunable_ptr_ptr_0(
    __p: __Cr___wrap_iter_Tunable_ptr_ptr_cd559,
) -> *mut *const Tunable {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_2408(__p: __wrap_iter_BuiltinFunction_ptr) -> *mut BuiltinFunction { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_Generator_ptr_ptr_0(__p: __wrap_iter_Generator_ptr_ptr) -> *mut *mut Generator {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_JsType_ptr_0(__p: __wrap_iter_JsType_ptr) -> *mut JsType { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_KnownKey_ptr_0(__p: __wrap_iter_KnownKey_ptr) -> *mut KnownKey { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_PrivateName_ptr_0(__p: __wrap_iter_PrivateName_ptr) -> *mut PrivateName {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_faca(__p: __wrap_iter_const_Tunable_ptr_ptr) -> *const *mut Tunable { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_Variable_ptr_0(__p: __wrap_iter_Variable_ptr) -> *mut Variable { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_WasmType_ptr_0(__p: __wrap_iter_WasmType_ptr) -> *mut WasmType { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_Binding_ptr_ptr_0(__p: __wrap_iter_Binding_ptr_ptr) -> *mut *mut Binding {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Expression_ptr_ptr_0(
    __p: __wrap_iter_Expression_ptr_ptr,
) -> *mut *mut Expression {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Identifier_ptr_ptr_0(
    __p: __wrap_iter_Identifier_ptr_ptr,
) -> *mut *mut Identifier {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Node_ptr_ptr_0(__p: __wrap_iter_Node_ptr_ptr) -> *mut *mut Node {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Statement_ptr_ptr_0(__p: __wrap_iter_Statement_ptr_ptr) -> *mut *mut Statement {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_3742(__p: __wrap_iter_const_Statement_ptr_ptr) -> *const *mut Statement { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_SwitchCase_ptr_ptr_0(
    __p: __wrap_iter_SwitchCase_ptr_ptr,
) -> *mut *mut SwitchCase {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_c8ff(__p: __wrap_iter_VariableDeclarator_ptr_ptr) -> *mut *mut VariableDeclarator {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_be3d(__p: __wrap_iter_pair_Slot_Statement_ptr_ptr) -> *mut pair_Slot_Statement_ptr {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_string_view_ptr_0(__p: __wrap_iter_string_view_ptr) -> *mut string_view {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_vector_usize_ptr_0(__p: __wrap_iter_vector_usize_ptr) -> *mut vector_usize {
    __p.op_arrow()
}

// This function ensures safe conversions between fancy pointers at compile-time, where we avoid casts from/to
// `__void_pointer` by obtaining the underlying raw pointer from the fancy pointer using `std::to_address`,
// then dereferencing it to retrieve the pointed-to object, and finally constructing the target fancy pointer
// to that object using the `std::pointer_traits<>::pointer_to` function.
#[inline]
pub unsafe fn __static_fancy_pointer_cast_8965(
    __p: *mut __tree_node_3dba,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_94b0(
    __p: *mut __tree_node_a8e6,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8db5(
    __p: *mut __tree_node_39d4,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5b9a(
    __p: *mut __tree_node_baff,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_92c5(
    __p: *mut __tree_node_2050,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_74b6(
    __p: *mut __tree_node_f73e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d677(
    __p: *mut __tree_node_87f1,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_91cb(
    __p: *mut __tree_node_2f8d,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aa36(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3dba {
    if !__p.is_null() {
        pointer_traits_2a4d::pointer_to(__p as *mut __tree_node_3dba)
    } else {
        std::ptr::null_mut::<__tree_node_3dba>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_474f(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3dba {
    if !__p.is_null() {
        pointer_traits_2a4d::pointer_to(__p as *mut __tree_node_3dba)
    } else {
        std::ptr::null_mut::<__tree_node_3dba>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_099b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a8e6 {
    if !__p.is_null() {
        pointer_traits_f5e3::pointer_to(__p as *mut __tree_node_a8e6)
    } else {
        std::ptr::null_mut::<__tree_node_a8e6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9252(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a8e6 {
    if !__p.is_null() {
        pointer_traits_f5e3::pointer_to(__p as *mut __tree_node_a8e6)
    } else {
        std::ptr::null_mut::<__tree_node_a8e6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3221(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_39d4 {
    if !__p.is_null() {
        pointer_traits_a7cf::pointer_to(__p as *mut __tree_node_39d4)
    } else {
        std::ptr::null_mut::<__tree_node_39d4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8985(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_39d4 {
    if !__p.is_null() {
        pointer_traits_a7cf::pointer_to(__p as *mut __tree_node_39d4)
    } else {
        std::ptr::null_mut::<__tree_node_39d4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a9da(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_baff {
    if !__p.is_null() {
        pointer_traits_7861::pointer_to(__p as *mut __tree_node_baff)
    } else {
        std::ptr::null_mut::<__tree_node_baff>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d463(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_baff {
    if !__p.is_null() {
        pointer_traits_7861::pointer_to(__p as *mut __tree_node_baff)
    } else {
        std::ptr::null_mut::<__tree_node_baff>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_77ae(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_2050 {
    if !__p.is_null() {
        pointer_traits_df28::pointer_to(__p as *mut __tree_node_2050)
    } else {
        std::ptr::null_mut::<__tree_node_2050>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4dd7(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_2050 {
    if !__p.is_null() {
        pointer_traits_df28::pointer_to(__p as *mut __tree_node_2050)
    } else {
        std::ptr::null_mut::<__tree_node_2050>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_dc8b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_f73e {
    if !__p.is_null() {
        pointer_traits_c034::pointer_to(__p as *mut __tree_node_f73e)
    } else {
        std::ptr::null_mut::<__tree_node_f73e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ac2b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_f73e {
    if !__p.is_null() {
        pointer_traits_c034::pointer_to(__p as *mut __tree_node_f73e)
    } else {
        std::ptr::null_mut::<__tree_node_f73e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9b84(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_87f1 {
    if !__p.is_null() {
        pointer_traits_1a83::pointer_to(__p as *mut __tree_node_87f1)
    } else {
        std::ptr::null_mut::<__tree_node_87f1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ed39(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_87f1 {
    if !__p.is_null() {
        pointer_traits_1a83::pointer_to(__p as *mut __tree_node_87f1)
    } else {
        std::ptr::null_mut::<__tree_node_87f1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b919(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_2f8d {
    if !__p.is_null() {
        pointer_traits_e6c7::pointer_to(__p as *mut __tree_node_2f8d)
    } else {
        std::ptr::null_mut::<__tree_node_2f8d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fa24(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_2f8d {
    if !__p.is_null() {
        pointer_traits_e6c7::pointer_to(__p as *mut __tree_node_2f8d)
    } else {
        std::ptr::null_mut::<__tree_node_2f8d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fca6(__p: *mut __tree_node_3dba) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8e24(__p: *mut __tree_node_a8e6) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6b6c(__p: *mut __tree_node_39d4) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_58e9(__p: *mut __tree_node_baff) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_dfcc(__p: *mut __tree_node_2050) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1bd5(__p: *mut __tree_node_f73e) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_68f7(__p: *mut __tree_node_87f1) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4166(__p: *mut __tree_node_2f8d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}
