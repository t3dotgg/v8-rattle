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

use crate::imports::ctor_locale_ref;
use crate::lib::__locale_dir::locale::locale;
use crate::lib::__memory::construct_at::__Cr_construct_at_T_T_35_d9053;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_TracingController_f7ec3, unique_ptr_WasmFunctionCompiler};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandleVector;
use crate::src::objects::js_function::JSFunction;
use crate::test_::unittests::heap::cppgc::test_platform::{TestPlatform, TestPlatform_vtable};

// construct_at

#[inline]
pub unsafe fn construct_at_TestPlatform_TestPlatform_ptr(__location: *mut TestPlatform) -> *mut TestPlatform {
    TestPlatform::ctor(
        __location,
        __Cr_unique_ptr_TracingController_f7ec3::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_locale_locale_locale_ptr(__location: *mut locale, __args: *mut locale) -> *mut locale {
    ctor_locale_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn __construct_at_TestPlatform_TestPlatform_ptr(__location: *mut TestPlatform) -> *mut TestPlatform {
    construct_at_TestPlatform_TestPlatform_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_locale_locale_locale_ptr(__location: *mut locale, __args: *mut locale) -> *mut locale {
    construct_at_locale_locale_locale_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_04fd(
    __location: *mut DirectHandleVector<JSFunction>,
    __args: *mut Isolate,
) -> *mut DirectHandleVector<JSFunction> {
    __Cr_construct_at_T_T_35_d9053::<DirectHandleVector<JSFunction>>(
        __location,
        DirectHandleVector::<JSFunction>::new_T::<Isolate>(__args),
    )
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_TestPlatform(__loc: *mut TestPlatform) {
    ((**(__loc as *const *const TestPlatform_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_WasmFunctionCompiler(__loc: *mut unique_ptr_WasmFunctionCompiler) {
    unique_ptr_WasmFunctionCompiler::__Cr_dtor_96087(__loc);
}
