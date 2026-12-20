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
    __libcpp_verbose_abort_87ddb, invalid_argument_VTABLE, length_error_VTABLE, out_of_range_VTABLE, std__ctor_i8_ptr,
    std__dtor_1fd73, std__dtor_78e6b, std__dtor_9f665, std__dtor_ecd49,
};
use crate::lib::__exception::exception::exception;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __libcpp_refstring {
    pub __imp_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct logic_error {
    pub base: exception,
    pub __imp_: __libcpp_refstring,
}

impl rt::Destroy for logic_error {
    #[inline(always)]
    unsafe fn destroy(this: *mut logic_error) { std__dtor_78e6b(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct invalid_argument {
    pub base: logic_error,
}

impl rt::Destroy for invalid_argument {
    #[inline(always)]
    unsafe fn destroy(this: *mut invalid_argument) { std__dtor_9f665(this) }
}

impl invalid_argument {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __s: *const i8) {
        std__ctor_i8_ptr(this as *mut logic_error, __s);
        (*this).base.base.vptr = (invalid_argument_VTABLE.p() as *const usize).add(2) as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct length_error {
    pub base: logic_error,
}

impl rt::Destroy for length_error {
    #[inline(always)]
    unsafe fn destroy(this: *mut length_error) { std__dtor_1fd73(this) }
}

impl length_error {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __s: *const i8) {
        std__ctor_i8_ptr(this as *mut logic_error, __s);
        (*this).base.base.vptr = (length_error_VTABLE.p() as *const usize).add(2) as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct out_of_range {
    pub base: logic_error,
}

impl rt::Destroy for out_of_range {
    #[inline(always)]
    unsafe fn destroy(this: *mut out_of_range) { std__dtor_ecd49(this) }
}

impl out_of_range {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __s: *const i8) {
        std__ctor_i8_ptr(this as *mut logic_error, __s);
        (*this).base.base.vptr = (out_of_range_VTABLE.p() as *const usize).add(2) as *const rt::Table;
    }
}

#[inline]
pub unsafe fn __throw_invalid_argument(__msg: *const i8) {
    let thrown_1 = rt::exception::<invalid_argument>();
    invalid_argument::ctor(thrown_1, __msg);
    rt::throw(
        thrown_1,
        &[rt::Kind(c"St16invalid_argument", 0), rt::Kind(c"St11logic_error", 0), rt::Kind(c"St9exception", 0)],
    );
    return rt::nothing();
}

#[inline]
pub unsafe fn __Cr___throw_length_error_i8_ptr_f58eb(__msg: *const i8) {
    let thrown_1 = rt::exception::<length_error>();
    length_error::ctor(thrown_1, __msg);
    rt::throw(
        thrown_1,
        &[rt::Kind(c"St12length_error", 0), rt::Kind(c"St11logic_error", 0), rt::Kind(c"St9exception", 0)],
    );
    return rt::nothing();
}

#[inline]
pub unsafe fn __Cr___throw_length_error_i8_ptr_ab1ed(__msg: *const i8) -> ! {
    __libcpp_verbose_abort_87ddb(c"length_error was thrown in -fno-exceptions mode with message \"%s\"".as_ptr(), __msg)
}

#[inline]
pub unsafe fn __Cr___throw_out_of_range_i8_ptr_10fbe(__msg: *const i8) {
    let thrown_1 = rt::exception::<out_of_range>();
    out_of_range::ctor(thrown_1, __msg);
    rt::throw(
        thrown_1,
        &[rt::Kind(c"St12out_of_range", 0), rt::Kind(c"St11logic_error", 0), rt::Kind(c"St9exception", 0)],
    );
    return rt::nothing();
}

#[inline]
pub unsafe fn __Cr___throw_out_of_range_i8_ptr_e8486(__msg: *const i8) -> ! {
    __libcpp_verbose_abort_87ddb(c"out_of_range was thrown in -fno-exceptions mode with message \"%s\"".as_ptr(), __msg)
}

#[inline]
pub unsafe fn __throw_overflow_error(__msg: *const i8) -> ! {
    __libcpp_verbose_abort_87ddb(
        c"overflow_error was thrown in -fno-exceptions mode with message \"%s\"".as_ptr(),
        __msg,
    )
}
