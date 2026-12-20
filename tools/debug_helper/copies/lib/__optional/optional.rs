//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::lib::__optional::optional::{
    __Cr___optional_copy_assign_base_bbc01, __Cr___optional_move_assign_base_a32dd, __Cr_optional_695cf,
    __optional_copy_base_string_0, __optional_move_base_string_0, __optional_storage_base_string,
};
use crate::lib::string::string;
use crate::src::copies::lib::__memory::construct_at::__Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_fdae7;

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr___construct_string_ref_string_ref_163_bf46c(this: *mut Self, __args: *const string) {
        __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_fdae7(
            &raw mut (*this).base.__val_,
            __args,
        );
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_090f(this: *mut Self, __opt: *const __optional_copy_base_string_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_string_ref_string_ref_163_bf46c(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }
}

impl __optional_copy_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_string_0_ref_36e0f(this: *mut Self, __opt: *const Self) {
        let made_1 = __optional_storage_base_string::__Cr_new_0e901();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __optional_storage_base_string::__construct_from_090f(this as *mut __optional_storage_base_string, __opt);
    }
}

impl __optional_move_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_string_0_ref_374e0(this: *mut Self, p1: *const Self) {
        __optional_copy_base_string_0::__Cr_ctor___optional_copy_base_string_0_ref_36e0f(
            this as *mut __optional_copy_base_string_0,
            p1 as *const __optional_copy_base_string_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<string, __optional_move_base_string_0> {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_string_0_ref_9d7bf(this: *mut Self, p1: *const Self) {
        __optional_move_base_string_0::__Cr_ctor___optional_move_base_string_0_ref_374e0(
            this as *mut __optional_move_base_string_0,
            p1 as *const __optional_move_base_string_0,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<string, __optional_move_base_string_0> {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_string_0_ref_5129f(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_bbc01::<string, __optional_move_base_string_0>::__Cr_ctor___optional_copy_assign_base_string_0_ref_9d7bf(this as *mut __Cr___optional_copy_assign_base_bbc01<string, __optional_move_base_string_0>, __opt as *const __Cr___optional_copy_assign_base_bbc01<string, __optional_move_base_string_0>);
    }
}

impl __Cr_optional_695cf<string, __optional_move_base_string_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_optional_string_ref_430f6(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_a32dd::<string, __optional_move_base_string_0>::__Cr_ctor___optional_move_assign_base_string_0_ref_5129f(this as *mut __Cr___optional_move_assign_base_a32dd<string, __optional_move_base_string_0>, p1 as *const __Cr___optional_move_assign_base_a32dd<string, __optional_move_base_string_0>);
    }
}
