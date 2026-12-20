// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::variant::variant_i32_string;
use crate::src::execution::isolate::Isolate;
use crate::test_::fuzzer::copies::lib::__memory::construct_at::{
    __construct_at_10e6, __construct_at_47a5, __construct_at_4f16, __construct_at_TestResolver_b075,
    __destroy_at_AsyncFuzzerResolver, __destroy_at_TestResolver, __destroy_at_variant_i32_string,
};
use crate::test_::fuzzer::wasm::async_::AsyncFuzzerResolver;
use crate::test_::fuzzer::wasm::streaming::TestResolver;

impl allocator_traits<allocator<variant_i32_string>> {
    #[inline]
    pub unsafe fn construct_8124(p1: allocator<variant_i32_string>, __p: *mut variant_i32_string, __args: *const i8) {
        __construct_at_10e6(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_variant_i32_string_i32_ref_0(
        p1: allocator<variant_i32_string>,
        __p: *mut variant_i32_string,
        __args: i32,
    ) {
        __construct_at_4f16(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_variant_i32_string_0(p1: allocator<variant_i32_string>, __p: *mut variant_i32_string) {
        __destroy_at_variant_i32_string(__p);
    }
}

impl allocator_traits<allocator<AsyncFuzzerResolver>> {
    #[inline]
    pub unsafe fn construct_51a3(
        p1: allocator<AsyncFuzzerResolver>,
        __p: *mut AsyncFuzzerResolver,
        __args: *mut Isolate,
        __args_4: *mut bool,
    ) {
        __construct_at_47a5(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_AsyncFuzzerResolver_0(p1: allocator<AsyncFuzzerResolver>, __p: *mut AsyncFuzzerResolver) {
        __destroy_at_AsyncFuzzerResolver(__p);
    }
}

impl allocator_traits<allocator<TestResolver>> {
    #[inline]
    pub unsafe fn construct_TestResolver_Isolate_ptr_ref_0(
        p1: allocator<TestResolver>,
        __p: *mut TestResolver,
        __args: *mut Isolate,
    ) {
        __construct_at_TestResolver_b075(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_TestResolver_0_allocator_TestResolver_ref_TestResolver_ptr_372_d933d(
        p1: allocator<TestResolver>,
        __p: *mut TestResolver,
    ) {
        __destroy_at_TestResolver(__p);
    }
}
