//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/constexpr_c_functions.h

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::lib::__utility::element_count::__element_count;
use crate::test_::common::copies::lib::variant::variant_WasmValue_PrintSymbol;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{TestEventListener, TestInfo, TestSuite};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;

#[inline]
pub unsafe fn __constexpr_strlen_u8(__str: *const u8) -> usize {
    // GCC currently doesn't support __builtin_strlen for heap-allocated memory during constant evaluation.
    // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=70816
    rt::strlen(__str as *const i8)
}

#[inline]
pub unsafe fn __constexpr_memmove_i8_ptr_i8_ptr(
    __dest: *mut *mut i8,
    __src: *mut *mut i8,
    __n: __element_count,
) -> *mut *mut i8 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut i8>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_59e8(
    __dest: *mut variant_WasmValue_PrintSymbol,
    __src: *const variant_WasmValue_PrintSymbol,
    __n: __element_count,
) -> *mut variant_WasmValue_PrintSymbol {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<variant_WasmValue_PrintSymbol>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_4c89(
    __dest: *mut *mut TestEventListener,
    __src: *mut *mut TestEventListener,
    __n: __element_count,
) -> *mut *mut TestEventListener {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut TestEventListener>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_TestInfo_ptr_TestInfo_ptr(
    __dest: *mut *mut TestInfo,
    __src: *mut *mut TestInfo,
    __n: __element_count,
) -> *mut *mut TestInfo {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut TestInfo>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_TestSuite_ptr_TestSuite_ptr(
    __dest: *mut *mut TestSuite,
    __src: *mut *mut TestSuite,
    __n: __element_count,
) -> *mut *mut TestSuite {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut TestSuite>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_EditType_const_EditType(
    __dest: *mut EditType,
    __src: *const EditType,
    __n: __element_count,
) -> *mut EditType {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<EditType>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_V8URLBreakpoint_6263(
    __dest: *mut V8URLBreakpoint,
    __src: *const V8URLBreakpoint,
    __n: __element_count,
) -> *mut V8URLBreakpoint {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<V8URLBreakpoint>()),
    );
    __dest
}
