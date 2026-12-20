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
use crate::lib::__memory::allocator::allocator_37d1;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_TracingController_f7ec3;
use crate::lib::__tree::__Cr___tree_node_c55ed;
use crate::lib::__utility::pair::pair_const_string_const_string;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::__value_type_const_string_const_string;

// construct_at

#[inline]
pub unsafe fn construct_at_DefaultPlatform_0bd6(__location: *mut DefaultPlatform) -> *mut DefaultPlatform {
    rt::new_at(
        __location,
        DefaultPlatform::new(0, idle_task_support::kDisabled, __Cr_unique_ptr_TracingController_f7ec3::new_157()),
    )
}

#[inline]
pub unsafe fn construct_at_ba17(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __na: allocator_37d1,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::ctor_3dff(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_d261(
    __location: *mut pair_const_string_const_string,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_1b98c(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn __construct_at_DefaultPlatform_42f1(__location: *mut DefaultPlatform) -> *mut DefaultPlatform {
    construct_at_DefaultPlatform_0bd6(__location)
}

#[inline]
pub unsafe fn __construct_at_b044(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    construct_at_ba17(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_414c(
    __location: *mut pair_const_string_const_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_const_string {
    construct_at_d261(__location, __args, __args_3, __args_4)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_DefaultPlatform(__loc: *mut DefaultPlatform) {
    ((**(__loc as *const *const DefaultPlatform_vtable)).destroy)(__loc);
}
