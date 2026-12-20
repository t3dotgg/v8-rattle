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

use crate::lib::__memory::construct_at::__Cr_construct_at_T_T_35_d9053;
use crate::lib::__utility::in_place::in_place_index_t;
use crate::lib::string::basic_string;
use crate::lib::variant::{__union_1_0_i32_string, variant_i32_string};
use crate::src::execution::isolate::Isolate;
use crate::test_::fuzzer::wasm::async_::{AsyncFuzzerResolver, AsyncFuzzerResolver_vtable};
use crate::test_::fuzzer::wasm::streaming::{TestResolver, TestResolver_vtable};

// construct_at

#[inline]
pub unsafe fn construct_at_5a2b(
    __location: *mut __union_1_0_i32_string,
    p1: in_place_index_t<1>,
    __args: *mut basic_string<i8>,
) -> *mut __union_1_0_i32_string {
    __union_1_0_i32_string::ctor_1_string(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_a5c4(__location: *mut variant_i32_string, __arg: *const i8) -> *mut variant_i32_string {
    variant_i32_string::ctor_const_i8_ptr_0_0_0_string_1_0(__location, __arg);
    __location
}

#[inline]
pub unsafe fn construct_at_TestResolver_TestResolver_ptr(
    __location: *mut TestResolver,
    isolate: *mut Isolate,
) -> *mut TestResolver {
    TestResolver::ctor(__location, isolate);
    __location
}

#[inline]
pub unsafe fn __construct_at_a22f(
    __location: *mut __union_1_0_i32_string,
    __args: in_place_index_t<0>,
    __args_3: i32,
) -> *mut __union_1_0_i32_string {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_i32_string>(
        __location,
        __union_1_0_i32_string::new_i32_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_5e3b(
    __location: *mut __union_1_0_i32_string,
    __args: in_place_index_t<1>,
    __args_3: *mut basic_string<i8>,
) -> *mut __union_1_0_i32_string {
    construct_at_5a2b(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_10e6(__location: *mut variant_i32_string, __args: *const i8) -> *mut variant_i32_string {
    construct_at_a5c4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4f16(__location: *mut variant_i32_string, __args: i32) -> *mut variant_i32_string {
    __Cr_construct_at_T_T_35_d9053::<variant_i32_string>(
        __location,
        variant_i32_string::new_i32_ref_0_0_0_i32_0_0(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_47a5(
    __location: *mut AsyncFuzzerResolver,
    __args: *mut Isolate,
    __args_3: *mut bool,
) -> *mut AsyncFuzzerResolver {
    __Cr_construct_at_T_T_35_d9053::<AsyncFuzzerResolver>(__location, AsyncFuzzerResolver::new(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_TestResolver_b075(
    __location: *mut TestResolver,
    __args: *mut Isolate,
) -> *mut TestResolver {
    construct_at_TestResolver_TestResolver_ptr(__location, __args)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_variant_i32_string(__loc: *mut variant_i32_string) {
    variant_i32_string::__Cr_dtor_2dac4(__loc);
}

#[inline]
pub unsafe fn __destroy_at_AsyncFuzzerResolver(__loc: *mut AsyncFuzzerResolver) {
    ((**(__loc as *const *const AsyncFuzzerResolver_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_TestResolver(__loc: *mut TestResolver) {
    ((**(__loc as *const *const TestResolver_vtable)).destroy)(__loc);
}
