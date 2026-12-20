// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/construct_at.h

use crate::include::cppgc::default_platform::{DefaultPlatform, DefaultPlatform_vtable};
use crate::include::libplatform::libplatform::idle_task_support;
use crate::lib::__memory::allocator::allocator_3c13;
use crate::lib::__tree::__tree_node_7f6d;
use crate::lib::__utility::pair::pair_const_string_string;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_TracingController_f7ec3;

#[inline]
pub unsafe fn construct_at_DefaultPlatform_0bd6(__location: *mut DefaultPlatform) -> *mut DefaultPlatform {
    rt::new_at(
        __location,
        DefaultPlatform::new(0, idle_task_support::kDisabled, __Cr_unique_ptr_TracingController_f7ec3::new_a289()),
    )
}

#[inline]
pub unsafe fn construct_at_8bb3(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_7f6d {
    __tree_node_7f6d::ctor_3dff(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_afe2(
    __location: *mut pair_const_string_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_string {
    pair_const_string_string::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_1b98c(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn __construct_at_DefaultPlatform_42f1(__location: *mut DefaultPlatform) -> *mut DefaultPlatform {
    construct_at_DefaultPlatform_0bd6(__location)
}

#[inline]
pub unsafe fn __construct_at_b044(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_7f6d {
    construct_at_8bb3(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_414c(
    __location: *mut pair_const_string_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_string {
    construct_at_afe2(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __destroy_at_DefaultPlatform(__loc: *mut DefaultPlatform) {
    ((**(__loc as *const *const DefaultPlatform_vtable)).destroy)(__loc);
}
