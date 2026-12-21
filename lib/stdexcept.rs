// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/stdexcept

use crate::imports::{
    __libcpp_verbose_abort, construct_with_c_str, dispose_50, dispose_51, dispose_52, dispose_53,
    invalid_argument_vtable, length_error_vtable, out_of_range_vtable,
};
use crate::lib::exception::exception;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __libcpp_refstring {
    pub __imp: Ptr<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct logic_error {
    pub base: exception,
    pub __imp: __libcpp_refstring,
}

rt::derives!(logic_error, base: exception);

impl rt::Destroy for logic_error {
    #[inline(always)]
    unsafe fn destroy(this: *mut logic_error) { dispose_50(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct invalid_argument {
    pub base: logic_error,
}

rt::derives!(invalid_argument, base: logic_error);

impl invalid_argument {
    #[inline]
    pub unsafe fn construct(&self, __s: Ptr<i8>) {
        construct_with_c_str(self.p().raw() as *mut logic_error, __s.raw());
        self.m().vptr = invalid_argument_vtable.p().cast::<usize>().add(2).cast();
    }
}

impl rt::Destroy for invalid_argument {
    #[inline(always)]
    unsafe fn destroy(this: *mut invalid_argument) { dispose_51(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct length_error {
    pub base: logic_error,
}

rt::derives!(length_error, base: logic_error);

impl length_error {
    #[inline]
    pub unsafe fn construct(&self, __s: Ptr<i8>) {
        construct_with_c_str(self.p().raw() as *mut logic_error, __s.raw());
        self.m().vptr = length_error_vtable.p().cast::<usize>().add(2).cast();
    }
}

impl rt::Destroy for length_error {
    #[inline(always)]
    unsafe fn destroy(this: *mut length_error) { dispose_52(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct out_of_range {
    pub base: logic_error,
}

rt::derives!(out_of_range, base: logic_error);

impl out_of_range {
    #[inline]
    pub unsafe fn construct(&self, __s: Ptr<i8>) {
        construct_with_c_str(self.p().raw() as *mut logic_error, __s.raw());
        self.m().vptr = out_of_range_vtable.p().cast::<usize>().add(2).cast();
    }
}

impl rt::Destroy for out_of_range {
    #[inline(always)]
    unsafe fn destroy(this: *mut out_of_range) { dispose_53(this) }
}

#[inline]
pub unsafe fn __throw_invalid_argument(__msg: Ptr<i8>) {
    let thrown = rt::exception::<invalid_argument>();
    thrown.construct(__msg);
    rt::throw(
        thrown,
        &[rt::Kind(c"St16invalid_argument", 0), rt::Kind(c"St11logic_error", 0), rt::Kind(c"St9exception", 0)],
    );
    return rt::nothing();
}

#[inline]
pub unsafe fn __throw_length_error(__msg: Ptr<i8>) {
    let thrown = rt::exception::<length_error>();
    thrown.construct(__msg);
    rt::throw(
        thrown,
        &[rt::Kind(c"St12length_error", 0), rt::Kind(c"St11logic_error", 0), rt::Kind(c"St9exception", 0)],
    );
    return rt::nothing();
}

#[inline]
pub unsafe fn __throw_length_error_2(__msg: Ptr<i8>) -> ! {
    __libcpp_verbose_abort(c"length_error was thrown in -fno-exceptions mode with message \"%s\"".as_ptr(), __msg.raw())
}

#[inline]
pub unsafe fn __throw_out_of_range(__msg: Ptr<i8>) {
    let thrown = rt::exception::<out_of_range>();
    thrown.construct(__msg);
    rt::throw(
        thrown,
        &[rt::Kind(c"St12out_of_range", 0), rt::Kind(c"St11logic_error", 0), rt::Kind(c"St9exception", 0)],
    );
    return rt::nothing();
}

#[inline]
pub unsafe fn __throw_out_of_range_2(__msg: Ptr<i8>) -> ! {
    __libcpp_verbose_abort(c"out_of_range was thrown in -fno-exceptions mode with message \"%s\"".as_ptr(), __msg.raw())
}

#[inline]
pub unsafe fn __throw_overflow_error(__msg: Ptr<i8>) -> ! {
    __libcpp_verbose_abort(
        c"overflow_error was thrown in -fno-exceptions mode with message \"%s\"".as_ptr(),
        __msg.raw(),
    )
}
