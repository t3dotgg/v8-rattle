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

use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__memory::unique_ptr::unique_ptr___thread_struct;
use crate::lib::tuple::{__Cr___tuple_leaf_ee905, __forward_args, __tuple_leaf_1_function_fn_0, tuple_1a69};

impl __tuple_leaf_1_function_fn_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_fa290(this: *mut Self) {
        __Cr_function_703b7::<*const __policy_storage, i32>::__Cr_dtor_bed0f(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn new_function_fn_ref_0(__t: *const __Cr_function_703b7<*const __policy_storage, i32>) -> Self {
        Self { __value_: __Cr_function_703b7::<*const __policy_storage, i32>::__Cr_new_function_fn_ref_247f0(__t) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_5f96 {
    pub base___tuple_leaf_0_unique_ptr___thread_struct_0: __Cr___tuple_leaf_ee905<0, unique_ptr___thread_struct>,
    pub base___tuple_leaf_1_function_fn_0: __tuple_leaf_1_function_fn_0,
    pub base___tuple_leaf_2_i32_0: __Cr___tuple_leaf_ee905<2, i32>,
}

impl __tuple_impl_5f96 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __tuple_leaf_1_function_fn_0::__Cr_dtor_fa290(&raw mut (*this).base___tuple_leaf_1_function_fn_0);
        __Cr___tuple_leaf_ee905::<0, unique_ptr___thread_struct>::__Cr_dtor_005ec(
            this as *mut __Cr___tuple_leaf_ee905<0, unique_ptr___thread_struct>,
        );
    }

    #[inline]
    pub unsafe fn new_c40c(
        p1: __forward_args,
        __args: *mut unique_ptr___thread_struct,
        __args_3: *const __Cr_function_703b7<*const __policy_storage, i32>,
        __args_4: *mut i32,
    ) -> Self {
        Self {
            base___tuple_leaf_0_unique_ptr___thread_struct_0:
                __Cr___tuple_leaf_ee905::<0, unique_ptr___thread_struct>::__Cr_new_T_373_64b31(__args),
            base___tuple_leaf_1_function_fn_0: __tuple_leaf_1_function_fn_0::new_function_fn_ref_0(__args_3),
            base___tuple_leaf_2_i32_0: __Cr___tuple_leaf_ee905::<2, i32>::__Cr_new_T_373_ff57d(*__args_4),
        }
    }
}

impl tuple_1a69 {
    #[inline]
    pub unsafe fn __Cr_dtor_60f67(this: *mut Self) { __tuple_impl_5f96::dtor(&raw mut (*this).__base_); }

    #[inline]
    pub unsafe fn new_70e8(
        __u: *mut unique_ptr___thread_struct,
        __u_2: *const __Cr_function_703b7<*const __policy_storage, i32>,
        __u_3: *mut i32,
    ) -> Self {
        Self {
            __base_: __tuple_impl_5f96::new_c40c(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

// get

#[inline]
pub unsafe fn get_0_6cbe(__t: *mut tuple_1a69) -> *mut unique_ptr___thread_struct {
    __Cr___tuple_leaf_ee905::<0, unique_ptr___thread_struct>::__Cr_get_de6a9(
        &raw mut (*__t).__base_.base___tuple_leaf_0_unique_ptr___thread_struct_0,
    )
}

#[inline]
pub unsafe fn get_1_54fc(__t: *mut tuple_1a69) -> *mut __Cr_function_703b7<*const __policy_storage, i32> {
    __tuple_leaf_1_function_fn_0::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_function_fn_0)
}

#[inline]
pub unsafe fn get_2_329c(__t: *mut tuple_1a69) -> *mut i32 {
    __Cr___tuple_leaf_ee905::<2, i32>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_i32_0)
}
