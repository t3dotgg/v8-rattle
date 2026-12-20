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

use crate::lib::tuple::__forward_args;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr___thread_struct;
use crate::src::copies::lib::tuple::{__tuple_leaf_0_unique_ptr___thread_struct_0, __tuple_leaf_2_i32_0};
use crate::test_::benchmarks::cpp::copies::lib::__functional::function::__Cr_function_fn_25211;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_function_fn_0 {
    pub __value_: __Cr_function_fn_25211,
}

impl __tuple_leaf_1_function_fn_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_25211::dtor(&raw mut (*this).__value_); }

    #[inline]
    pub unsafe fn new_function_fn_ref_0(__t: *const __Cr_function_fn_25211) -> Self {
        Self { __value_: __Cr_function_fn_25211::new(__t) }
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut __Cr_function_fn_25211 { &raw mut (*this).__value_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_5f96 {
    pub base___tuple_leaf_0_unique_ptr___thread_struct_0: __tuple_leaf_0_unique_ptr___thread_struct_0,
    pub base___tuple_leaf_1_function_fn_0: __tuple_leaf_1_function_fn_0,
    pub base___tuple_leaf_2_i32_0: __tuple_leaf_2_i32_0,
}

impl __tuple_impl_5f96 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __tuple_leaf_1_function_fn_0::dtor(&raw mut (*this).base___tuple_leaf_1_function_fn_0);
        __tuple_leaf_0_unique_ptr___thread_struct_0::dtor(this as *mut __tuple_leaf_0_unique_ptr___thread_struct_0);
    }

    #[inline]
    pub unsafe fn new_c40c(
        p1: __forward_args,
        __args: *mut unique_ptr___thread_struct,
        __args_3: *const __Cr_function_fn_25211,
        __args_4: *mut i32,
    ) -> Self {
        Self {
            base___tuple_leaf_0_unique_ptr___thread_struct_0:
                __tuple_leaf_0_unique_ptr___thread_struct_0::new_unique_ptr___thread_struct_0(__args),
            base___tuple_leaf_1_function_fn_0: __tuple_leaf_1_function_fn_0::new_function_fn_ref_0(__args_3),
            base___tuple_leaf_2_i32_0: __tuple_leaf_2_i32_0::new_i32_0(*__args_4),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_1a69 {
    pub __base_: __tuple_impl_5f96,
}

impl tuple_1a69 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tuple_impl_5f96::dtor(&raw mut (*this).__base_); }

    #[inline]
    pub unsafe fn new_70e8(
        __u: *mut unique_ptr___thread_struct,
        __u_2: *const __Cr_function_fn_25211,
        __u_3: *mut i32,
    ) -> Self {
        Self { __base_: __tuple_impl_5f96::new_c40c(__forward_args { _empty: 0 }, __u, __u_2, __u_3) }
    }
}

#[inline]
pub unsafe fn get_0_6cbe(__t: *mut tuple_1a69) -> *mut unique_ptr___thread_struct {
    __tuple_leaf_0_unique_ptr___thread_struct_0::get(
        &raw mut (*__t).__base_.base___tuple_leaf_0_unique_ptr___thread_struct_0,
    )
}

#[inline]
pub unsafe fn get_1_54fc(__t: *mut tuple_1a69) -> *mut __Cr_function_fn_25211 {
    __tuple_leaf_1_function_fn_0::get(&raw mut (*__t).__base_.base___tuple_leaf_1_function_fn_0)
}

#[inline]
pub unsafe fn get_2_329c(__t: *mut tuple_1a69) -> *mut i32 {
    __tuple_leaf_2_i32_0::get(&raw mut (*__t).__base_.base___tuple_leaf_2_i32_0)
}
