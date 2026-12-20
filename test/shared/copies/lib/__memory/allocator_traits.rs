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
use crate::lib::__memory::unique_ptr::unique_ptr_WasmFunctionCompiler;
use crate::test_::shared::copies::lib::__memory::construct_at::{
    __construct_at_TestPlatform_TestPlatform_ptr, __destroy_at_TestPlatform,
    __destroy_at_unique_ptr_WasmFunctionCompiler,
};
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;

impl allocator_traits<allocator<TestPlatform>> {
    #[inline]
    pub unsafe fn construct_TestPlatform_0(p1: allocator<TestPlatform>, __p: *mut TestPlatform) {
        __construct_at_TestPlatform_TestPlatform_ptr(__p);
    }

    #[inline]
    pub unsafe fn destroy_TestPlatform_0(p1: allocator<TestPlatform>, __p: *mut TestPlatform) {
        __destroy_at_TestPlatform(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_WasmFunctionCompiler>> {
    #[inline]
    pub unsafe fn destroy_1f8d(
        p1: allocator<unique_ptr_WasmFunctionCompiler>,
        __p: *mut unique_ptr_WasmFunctionCompiler,
    ) {
        __destroy_at_unique_ptr_WasmFunctionCompiler(__p);
    }
}
