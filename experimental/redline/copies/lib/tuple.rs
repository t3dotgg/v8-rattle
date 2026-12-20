// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::experimental::redline::commands::roundtrip_command::Harness_Run_Lambda;
use crate::experimental::redline::core_::builder::BindingInfo;
use crate::experimental::redline::core_::program::Program_scopes_Lambda;
use crate::experimental::redline::engine::fuzzer::Worker_Launch_Lambda;
use crate::experimental::redline::exec::reprl::InitializeProcessOnce_Lambda;
use crate::experimental::redline::fast::scope::Scope;
use crate::lib::string_view::string_view;
use crate::lib::tuple::__forward_args;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr___thread_struct;
use crate::src::copies::lib::tuple::__tuple_leaf_0_unique_ptr___thread_struct_0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_leaf_0_Lambda_ref_0_e658f {
    pub __value_: *mut Program_scopes_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_leaf_0_Lambda_ref_0_3d081 {
    pub __value_: *mut InitializeProcessOnce_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_string_view_ref_0 {
    pub __value_: *const string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_BindingInfo_ref_0 {
    pub __value_: *mut BindingInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_Scope_ptr_ref_0 {
    pub __value_: *const *mut Scope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_leaf_1_Lambda_0_50b81 {
    pub __value_: Harness_Run_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_leaf_1_Lambda_0_416b3 {
    pub __value_: Worker_Launch_Lambda,
}

impl __Cr___tuple_leaf_0_Lambda_ref_0_e658f {
    #[inline]
    pub unsafe fn new_Lambda_0(__t: *mut Program_scopes_Lambda) -> Self { Self { __value_: __t } }
}

impl __Cr___tuple_leaf_0_Lambda_ref_0_3d081 {
    #[inline]
    pub unsafe fn new_Lambda_0(__t: *mut InitializeProcessOnce_Lambda) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_string_view_ref_0 {
    #[inline]
    pub unsafe fn new_string_view_ref_0(__t: *const string_view) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_BindingInfo_ref_0 {
    #[inline]
    pub unsafe fn new_BindingInfo_0(__t: *mut BindingInfo) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_Scope_ptr_ref_0 {
    #[inline]
    pub unsafe fn new_Scope_ptr_ref_0(__t: *const *mut Scope) -> Self { Self { __value_: __t } }
}

impl __Cr___tuple_leaf_1_Lambda_0_50b81 {
    #[inline]
    pub unsafe fn new_Lambda_0(__t: *mut Harness_Run_Lambda) -> Self { Self { __value_: *__t } }
}

impl __Cr___tuple_leaf_1_Lambda_0_416b3 {
    #[inline]
    pub unsafe fn new_Lambda_0(__t: *mut Worker_Launch_Lambda) -> Self { Self { __value_: *__t } }
}

impl __Cr___tuple_leaf_0_Lambda_ref_0_e658f {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Program_scopes_Lambda { (*this).__value_ }
}

impl __Cr___tuple_leaf_0_Lambda_ref_0_3d081 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut InitializeProcessOnce_Lambda { (*this).__value_ }
}

impl __tuple_leaf_0_string_view_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *const string_view { (*this).__value_ }
}

impl __tuple_leaf_0_BindingInfo_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut BindingInfo { (*this).__value_ }
}

impl __tuple_leaf_0_Scope_ptr_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *const *mut Scope { (*this).__value_ }
}

impl __Cr___tuple_leaf_1_Lambda_0_50b81 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Harness_Run_Lambda { &raw mut (*this).__value_ }
}

impl __Cr___tuple_leaf_1_Lambda_0_416b3 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Worker_Launch_Lambda { &raw mut (*this).__value_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_4a75 {
    pub base___tuple_leaf_0_unique_ptr___thread_struct_0: __tuple_leaf_0_unique_ptr___thread_struct_0,
    pub base___tuple_leaf_1_Lambda_0: __Cr___tuple_leaf_1_Lambda_0_50b81,
}

impl __tuple_impl_4a75 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __tuple_leaf_0_unique_ptr___thread_struct_0::dtor(this as *mut __tuple_leaf_0_unique_ptr___thread_struct_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_ee8d {
    pub base___tuple_leaf_0_unique_ptr___thread_struct_0: __tuple_leaf_0_unique_ptr___thread_struct_0,
    pub base___tuple_leaf_1_Lambda_0: __Cr___tuple_leaf_1_Lambda_0_416b3,
}

impl __tuple_impl_ee8d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __tuple_leaf_0_unique_ptr___thread_struct_0::dtor(this as *mut __tuple_leaf_0_unique_ptr___thread_struct_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_7094 {
    pub base: __Cr___tuple_leaf_0_Lambda_ref_0_e658f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_9a25 {
    pub base: __Cr___tuple_leaf_0_Lambda_ref_0_3d081,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_2ced {
    pub base: __tuple_leaf_0_string_view_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_1c8c {
    pub base: __tuple_leaf_0_BindingInfo_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_d38e {
    pub base: __tuple_leaf_0_Scope_ptr_ref_0,
}

impl __tuple_impl_4a75 {
    #[inline]
    pub unsafe fn new_7837(
        p1: __forward_args,
        __args: *mut unique_ptr___thread_struct,
        __args_3: *mut Harness_Run_Lambda,
    ) -> Self {
        Self {
            base___tuple_leaf_0_unique_ptr___thread_struct_0:
                __tuple_leaf_0_unique_ptr___thread_struct_0::new_unique_ptr___thread_struct_0(__args),
            base___tuple_leaf_1_Lambda_0: __Cr___tuple_leaf_1_Lambda_0_50b81::new_Lambda_0(__args_3),
        }
    }
}

impl __tuple_impl_ee8d {
    #[inline]
    pub unsafe fn new_22d2(
        p1: __forward_args,
        __args: *mut unique_ptr___thread_struct,
        __args_3: *mut Worker_Launch_Lambda,
    ) -> Self {
        Self {
            base___tuple_leaf_0_unique_ptr___thread_struct_0:
                __tuple_leaf_0_unique_ptr___thread_struct_0::new_unique_ptr___thread_struct_0(__args),
            base___tuple_leaf_1_Lambda_0: __Cr___tuple_leaf_1_Lambda_0_416b3::new_Lambda_0(__args_3),
        }
    }
}

impl __tuple_impl_7094 {
    #[inline]
    pub unsafe fn new_Lambda(p1: __forward_args, __args: *mut Program_scopes_Lambda) -> Self {
        Self { base: __Cr___tuple_leaf_0_Lambda_ref_0_e658f::new_Lambda_0(__args) }
    }
}

impl __tuple_impl_9a25 {
    #[inline]
    pub unsafe fn new_Lambda(p1: __forward_args, __args: *mut InitializeProcessOnce_Lambda) -> Self {
        Self { base: __Cr___tuple_leaf_0_Lambda_ref_0_3d081::new_Lambda_0(__args) }
    }
}

impl __tuple_impl_2ced {
    #[inline]
    pub unsafe fn new_string_view_ref(p1: __forward_args, __args: *const string_view) -> Self {
        Self { base: __tuple_leaf_0_string_view_ref_0::new_string_view_ref_0(__args) }
    }
}

impl __tuple_impl_1c8c {
    #[inline]
    pub unsafe fn new_BindingInfo(p1: __forward_args, __args: *mut BindingInfo) -> Self {
        Self { base: __tuple_leaf_0_BindingInfo_ref_0::new_BindingInfo_0(__args) }
    }
}

impl __tuple_impl_d38e {
    #[inline]
    pub unsafe fn new_Scope_ptr_ref(p1: __forward_args, __args: *const *mut Scope) -> Self {
        Self { base: __tuple_leaf_0_Scope_ptr_ref_0::new_Scope_ptr_ref_0(__args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_Lambda_ref_6da3b {
    pub __base_: __tuple_impl_7094,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_Lambda_ref_73d99 {
    pub __base_: __tuple_impl_9a25,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_string_view_ref {
    pub __base_: __tuple_impl_2ced,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_BindingInfo_ref {
    pub __base_: __tuple_impl_1c8c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_Scope_ptr_ref {
    pub __base_: __tuple_impl_d38e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_b298 {
    pub __base_: __tuple_impl_4a75,
}

impl tuple_b298 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tuple_impl_4a75::dtor(&raw mut (*this).__base_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_96ed {
    pub __base_: __tuple_impl_ee8d,
}

impl tuple_96ed {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tuple_impl_ee8d::dtor(&raw mut (*this).__base_); }
}

impl tuple_string_view_ref {
    // tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new__And_0(__t: *const string_view) -> Self {
        Self { __base_: __tuple_impl_2ced::new_string_view_ref(__forward_args { _empty: 0 }, __t) }
    }
}

impl tuple_Scope_ptr_ref {
    #[inline]
    pub unsafe fn new__And_0(__t: *const *mut Scope) -> Self {
        Self { __base_: __tuple_impl_d38e::new_Scope_ptr_ref(__forward_args { _empty: 0 }, __t) }
    }
}

impl __Cr_tuple_Lambda_ref_6da3b {
    #[inline]
    pub unsafe fn new_Lambda_0(__u: *mut Program_scopes_Lambda) -> Self {
        Self { __base_: __tuple_impl_7094::new_Lambda(__forward_args { _empty: 0 }, __u) }
    }
}

impl __Cr_tuple_Lambda_ref_73d99 {
    #[inline]
    pub unsafe fn new_Lambda_0(__u: *mut InitializeProcessOnce_Lambda) -> Self {
        Self { __base_: __tuple_impl_9a25::new_Lambda(__forward_args { _empty: 0 }, __u) }
    }
}

impl tuple_BindingInfo_ref {
    #[inline]
    pub unsafe fn new_BindingInfo_0(__u: *mut BindingInfo) -> Self {
        Self { __base_: __tuple_impl_1c8c::new_BindingInfo(__forward_args { _empty: 0 }, __u) }
    }
}

impl tuple_b298 {
    #[inline]
    pub unsafe fn new_cc08(__u: *mut unique_ptr___thread_struct, __u_2: *mut Harness_Run_Lambda) -> Self {
        Self { __base_: __tuple_impl_4a75::new_7837(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl tuple_96ed {
    #[inline]
    pub unsafe fn new_7820(__u: *mut unique_ptr___thread_struct, __u_2: *mut Worker_Launch_Lambda) -> Self {
        Self { __base_: __tuple_impl_ee8d::new_22d2(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[inline]
pub unsafe fn get_0_string_view_ref(__t: *mut tuple_string_view_ref) -> *const string_view {
    __tuple_leaf_0_string_view_ref_0::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_0_BindingInfo_ref(__t: *mut tuple_BindingInfo_ref) -> *mut BindingInfo {
    __tuple_leaf_0_BindingInfo_ref_0::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_0_Scope_ptr_ref(__t: *mut tuple_Scope_ptr_ref) -> *const *mut Scope {
    __tuple_leaf_0_Scope_ptr_ref_0::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_0_2566(__t: *mut tuple_b298) -> *mut unique_ptr___thread_struct {
    __tuple_leaf_0_unique_ptr___thread_struct_0::get(
        &raw mut (*__t).__base_.base___tuple_leaf_0_unique_ptr___thread_struct_0,
    )
}

#[inline]
pub unsafe fn get_0_7657(__t: *mut tuple_96ed) -> *mut unique_ptr___thread_struct {
    __tuple_leaf_0_unique_ptr___thread_struct_0::get(
        &raw mut (*__t).__base_.base___tuple_leaf_0_unique_ptr___thread_struct_0,
    )
}

#[inline]
pub unsafe fn get_1_79b1(__t: *mut tuple_b298) -> *mut Harness_Run_Lambda {
    __Cr___tuple_leaf_1_Lambda_0_50b81::get(&raw mut (*__t).__base_.base___tuple_leaf_1_Lambda_0)
}

#[inline]
pub unsafe fn get_1_13a6(__t: *mut tuple_96ed) -> *mut Worker_Launch_Lambda {
    __Cr___tuple_leaf_1_Lambda_0_416b3::get(&raw mut (*__t).__base_.base___tuple_leaf_1_Lambda_0)
}

#[inline]
pub unsafe fn __Cr_get_0_Lambda_ref_tuple_Lambda_ref_ref_1102_dcaa3(
    __t: *mut __Cr_tuple_Lambda_ref_6da3b,
) -> *mut Program_scopes_Lambda {
    __Cr___tuple_leaf_0_Lambda_ref_0_e658f::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn __Cr_get_0_Lambda_ref_tuple_Lambda_ref_ref_1102_8fcf8(
    __t: *mut __Cr_tuple_Lambda_ref_73d99,
) -> *mut InitializeProcessOnce_Lambda {
    __Cr___tuple_leaf_0_Lambda_ref_0_3d081::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn forward_as_tuple_string_view_ref(__t: *const string_view) -> tuple_string_view_ref {
    tuple_string_view_ref::new__And_0(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_BindingInfo(__t: *mut BindingInfo) -> tuple_BindingInfo_ref {
    tuple_BindingInfo_ref::new_BindingInfo_0(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_Scope_ptr_ref(__t: *const *mut Scope) -> tuple_Scope_ptr_ref {
    tuple_Scope_ptr_ref::new__And_0(__t)
}
