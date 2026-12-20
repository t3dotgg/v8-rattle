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
use crate::lib::__optional::optional::optional_i32;
use crate::lib::string_view::string_view;
use crate::test_::unittests::copies::lib::tuple::{
    get_0_member_FuzzTestFuzzerImpl_ptr, get_0_member_Watchdog_ptr, get_1_member_FuzzTestFuzzerImpl_ptr,
    get_1_member_Watchdog_ptr, tuple_member_FuzzTestFuzzerImpl_ptr, tuple_member_Watchdog_ptr,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTestFuzzerImpl, FuzzTestFuzzerImpl_Input, Runtime_Watchdog,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __perfect_forward_impl___bind_front_op_9930 {
    pub __bound_args_: tuple_member_FuzzTestFuzzerImpl_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __perfect_forward_impl___bind_front_op_95fb {
    pub __bound_args_: tuple_member_Watchdog_ptr,
}

impl __perfect_forward_impl___bind_front_op_9930 {
    #[inline]
    pub unsafe fn new_member_1ea1(__bound_args: *mut rt::MemberFn, __bound_args_2: *mut FuzzTestFuzzerImpl) -> Self {
        Self {
            __bound_args_: tuple_member_FuzzTestFuzzerImpl_ptr::new_member_FuzzTestFuzzerImpl_ptr_0(
                __bound_args,
                __bound_args_2,
            ),
        }
    }
}

impl __perfect_forward_impl___bind_front_op_95fb {
    #[inline]
    pub unsafe fn new_member_Watchdog_ptr_void(
        __bound_args: *mut rt::MemberFn,
        __bound_args_2: *mut Runtime_Watchdog,
    ) -> Self {
        Self { __bound_args_: tuple_member_Watchdog_ptr::new_member_Watchdog_ptr_0(__bound_args, __bound_args_2) }
    }
}

impl __perfect_forward_impl___bind_front_op_9930 {
    #[inline]
    pub unsafe fn call_string_view_ec29(
        this: *mut Self,
        __args: string_view,
        __args_2: optional_i32,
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

impl __perfect_forward_impl___bind_front_op_95fb {
    #[inline]
    pub unsafe fn call_void(this: *mut Self) {
        rt::zeroed!(__bind_front_op).call_member_Watchdog_ptr(
            get_0_member_Watchdog_ptr(&raw mut (*this).__bound_args_),
            *get_1_member_Watchdog_ptr(&raw mut (*this).__bound_args_),
        );
    }
}
