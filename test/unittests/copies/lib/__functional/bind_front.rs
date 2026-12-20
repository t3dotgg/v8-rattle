// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/bind_front.h

use crate::lib::__functional::bind_front::{__bind_front_op, __bind_front_t};
use crate::lib::__functional::perfect_forward::__perfect_forward_impl;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::test_::unittests::copies::lib::__functional::invoke::{invoke_member_Watchdog_ptr, invoke_member_ref_3e2b};
use crate::test_::unittests::copies::lib::tuple::{__tuple_impl_4bba, __tuple_impl_ca8d};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTestFuzzerImpl, FuzzTestFuzzerImpl_Input, Runtime_Watchdog,
};

impl __bind_front_op {
    #[inline]
    pub unsafe fn call_member_ref_05dc(
        self,
        __args: *mut rt::MemberFn,
        __args_2: *mut FuzzTestFuzzerImpl,
        __args_3: basic_string_view<i8, char_traits_i8>,
        __args_4: __Cr_optional_15d95<i32>,
        __args_5: *mut FuzzTestFuzzerImpl_Input,
    ) {
        invoke_member_ref_3e2b(__args, __args_2, __args_3, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn call_member_Watchdog_ptr(self, __args: *mut rt::MemberFn, __args_2: *mut Runtime_Watchdog) {
        invoke_member_Watchdog_ptr(__args, __args_2);
    }
}

impl __bind_front_t<*mut FuzzTestFuzzerImpl, __tuple_impl_4bba> {
    #[inline]
    pub unsafe fn new_FuzzTestFuzzerImpl_ptr_ref(p1: *mut rt::MemberFn, p2: *mut FuzzTestFuzzerImpl) -> Self {
        Self {
            base: __perfect_forward_impl::<*mut FuzzTestFuzzerImpl, __tuple_impl_4bba>::new_member_1ea1(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __bind_front_t<*mut Runtime_Watchdog, __tuple_impl_ca8d> {
    #[inline]
    pub unsafe fn new(p1: *mut rt::MemberFn, p2: *mut Runtime_Watchdog) -> Self {
        Self {
            base: __perfect_forward_impl::<*mut Runtime_Watchdog, __tuple_impl_ca8d>::new_member_Watchdog_ptr_void(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

#[inline]
pub unsafe fn bind_front_member_FuzzTestFuzzerImpl_ptr(
    __f: *mut rt::MemberFn,
    __args: *mut FuzzTestFuzzerImpl,
) -> __bind_front_t<*mut FuzzTestFuzzerImpl, __tuple_impl_4bba> {
    __bind_front_t::<*mut FuzzTestFuzzerImpl, __tuple_impl_4bba>::new_FuzzTestFuzzerImpl_ptr_ref(__f, __args)
}

#[inline]
pub unsafe fn bind_front_member_Watchdog_ptr(
    __f: *mut rt::MemberFn,
    __args: *mut Runtime_Watchdog,
) -> __bind_front_t<*mut Runtime_Watchdog, __tuple_impl_ca8d> {
    __bind_front_t::<*mut Runtime_Watchdog, __tuple_impl_ca8d>::new(__f, __args)
}
