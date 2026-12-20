// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::lib::algorithm::__equal_to;
use crate::lib::string::basic_string;
use crate::lib::type_traits::{__invoke_3, __invoke_void_return_wrapper};
use crate::test_::cctest::test_api::{
    TestFastApiCallsStringClosure, TestFastApiCallsStringClosure_2, TestFastApiCallsStringClosure_3,
};

#[inline]
pub unsafe fn __invoke(__args: __equal_to, __args_2: *mut basic_string<i8>, __args_3: *const basic_string<i8>) -> bool {
    __args.call_string(__args_2, __args_3)
}

impl __invoke_void_return_wrapper<f64> {
    #[inline]
    pub unsafe fn __call_f64(__args: *mut TestFastApiCallsStringClosure_3) -> f64 {
        __invoke_3::<TestFastApiCallsStringClosure_3, i32, 0>(__args) as f64
    }
}

impl __invoke_void_return_wrapper<f32> {
    #[inline]
    pub unsafe fn __call_f32(__args: *mut TestFastApiCallsStringClosure_2) -> f32 {
        __invoke_3::<TestFastApiCallsStringClosure_2, i32, 0>(__args) as f32
    }
}

impl __invoke_void_return_wrapper<u32> {
    #[inline]
    pub unsafe fn __call_u32(__args: *mut TestFastApiCallsStringClosure) -> u32 {
        __invoke_3::<TestFastApiCallsStringClosure, i32, 0>(__args) as u32
    }
}

#[inline]
pub unsafe fn __invoke_r_f64(__args: *mut TestFastApiCallsStringClosure_3) -> f64 {
    __invoke_void_return_wrapper::<f64>::__call_f64(__args)
}

#[inline]
pub unsafe fn __invoke_r_f32(__args: *mut TestFastApiCallsStringClosure_2) -> f32 {
    __invoke_void_return_wrapper::<f32>::__call_f32(__args)
}

#[inline]
pub unsafe fn __invoke_r_u32(__args: *mut TestFastApiCallsStringClosure) -> u32 {
    __invoke_void_return_wrapper::<u32>::__call_u32(__args)
}
