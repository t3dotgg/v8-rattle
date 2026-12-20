// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/perfect_forward.h

use crate::lib::__functional::bind_front::__bind_front_op;
use crate::lib::__functional::perfect_forward::__perfect_forward_impl;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{tuple_member_FuzzTestFuzzerImpl_ptr, tuple_member_Watchdog_ptr};
use crate::test_::unittests::copies::lib::tuple::{
    __tuple_impl_4bba, __tuple_impl_ca8d, get_0_member_FuzzTestFuzzerImpl_ptr, get_0_member_Watchdog_ptr,
    get_1_member_FuzzTestFuzzerImpl_ptr, get_1_member_Watchdog_ptr,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTestFuzzerImpl, FuzzTestFuzzerImpl_Input, Runtime_Watchdog,
};

impl __perfect_forward_impl<*mut FuzzTestFuzzerImpl, __tuple_impl_4bba> {
    #[inline]
    pub unsafe fn new_member_1ea1(__bound_args: *mut rt::MemberFn, __bound_args_2: *mut FuzzTestFuzzerImpl) -> Self {
        Self {
            __bound_args_: tuple_member_FuzzTestFuzzerImpl_ptr::new_member_FuzzTestFuzzerImpl_ptr_0(
                __bound_args,
                __bound_args_2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn call_string_view_ec29(
        this: *mut Self,
        __args: basic_string_view<i8, char_traits_i8>,
        __args_2: __Cr_optional_15d95<i32>,
        __args_3: *mut FuzzTestFuzzerImpl_Input,
    ) {
        rt::zeroed!(__bind_front_op).call_member_ref_05dc(
            get_0_member_FuzzTestFuzzerImpl_ptr(&raw mut (*this).__bound_args_),
            *get_1_member_FuzzTestFuzzerImpl_ptr(&raw mut (*this).__bound_args_),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __perfect_forward_impl<*mut Runtime_Watchdog, __tuple_impl_ca8d> {
    #[inline]
    pub unsafe fn new_member_Watchdog_ptr_void(
        __bound_args: *mut rt::MemberFn,
        __bound_args_2: *mut Runtime_Watchdog,
    ) -> Self {
        Self {
            __bound_args_: tuple_member_Watchdog_ptr::new_member_Watchdog_ptr_0(__bound_args, __bound_args_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn call_void(this: *mut Self) {
        rt::zeroed!(__bind_front_op).call_member_Watchdog_ptr(
            get_0_member_Watchdog_ptr(&raw mut (*this).__bound_args_),
            *get_1_member_Watchdog_ptr(&raw mut (*this).__bound_args_),
        );
    }
}
