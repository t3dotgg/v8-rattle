//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::handles::handles::Handle_Name;
use crate::test_::common::collector::Collector_i8_Chunk;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_WasmFunctionCompiler;
use crate::test_::common::copies::src::handles::handles::DirectHandleUnchecked_JSFunction;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;

#[inline]
pub unsafe fn swap_i8(__x: *mut i8, __y: *mut i8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TestPlatform_ptr(__x: *mut *mut TestPlatform, __y: *mut *mut TestPlatform) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_e758(
    __x: *mut *mut unique_ptr_WasmFunctionCompiler,
    __y: *mut *mut unique_ptr_WasmFunctionCompiler,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_vector_i32_ptr(__x: *mut *mut vector_i32, __y: *mut *mut vector_i32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Chunk_ptr(__x: *mut *mut Collector_i8_Chunk, __y: *mut *mut Collector_i8_Chunk) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_b45d(
    __x: *mut *mut DirectHandleUnchecked_JSFunction,
    __y: *mut *mut DirectHandleUnchecked_JSFunction,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_Name_ptr(__x: *mut *mut Handle_Name, __y: *mut *mut Handle_Name) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}
