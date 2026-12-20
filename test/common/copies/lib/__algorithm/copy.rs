//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::lib::__algorithm::copy::__copy_impl;
use crate::test_::common::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters___copy_impl_679e, __copy_move_unwrap_iters___copy_impl_aa9c,
    __copy_move_unwrap_iters___copy_impl_cb31, __copy_trivial_impl_11f0, __copy_trivial_impl_2584,
    __copy_trivial_impl_const_EditType_EditType,
};
use crate::test_::common::copies::lib::__algorithm::in_out_result::{
    __in_out_result_0114, __in_out_result_28f4, __in_out_result_const_EditType_ptr_EditType_ptr,
};
use crate::test_::common::copies::lib::variant::variant_WasmValue_PrintSymbol;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;

impl __copy_impl {
    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_55ff(
        self,
        __first: *const variant_WasmValue_PrintSymbol,
        __last: *const variant_WasmValue_PrintSymbol,
        __result: *mut variant_WasmValue_PrintSymbol,
    ) -> __in_out_result_28f4 {
        __copy_trivial_impl_2584(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_EditType_EditType_0(
        self,
        __first: *const EditType,
        __last: *const EditType,
        __result: *mut EditType,
    ) -> __in_out_result_const_EditType_ptr_EditType_ptr {
        __copy_trivial_impl_const_EditType_EditType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_54be(
        self,
        __first: *const V8URLBreakpoint,
        __last: *const V8URLBreakpoint,
        __result: *mut V8URLBreakpoint,
    ) -> __in_out_result_0114 {
        __copy_trivial_impl_11f0(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy_2c2b(
    __first: *const variant_WasmValue_PrintSymbol,
    __last: *const variant_WasmValue_PrintSymbol,
    __result: *mut variant_WasmValue_PrintSymbol,
) -> __in_out_result_28f4 {
    __copy_move_unwrap_iters___copy_impl_679e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4673(
    __first: *const EditType,
    __last: *const EditType,
    __result: *mut EditType,
) -> __in_out_result_const_EditType_ptr_EditType_ptr {
    __copy_move_unwrap_iters___copy_impl_aa9c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_02f7(
    __first: *const V8URLBreakpoint,
    __last: *const V8URLBreakpoint,
    __result: *mut V8URLBreakpoint,
) -> __in_out_result_0114 {
    __copy_move_unwrap_iters___copy_impl_cb31(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_faae(
    __first: *const variant_WasmValue_PrintSymbol,
    __last: *const variant_WasmValue_PrintSymbol,
    __result: *mut variant_WasmValue_PrintSymbol,
) -> *mut variant_WasmValue_PrintSymbol {
    __copy_2c2b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_EditType_ptr_EditType_ptr(
    __first: *const EditType,
    __last: *const EditType,
    __result: *mut EditType,
) -> *mut EditType {
    __copy_4673(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_bc9e(
    __first: *const V8URLBreakpoint,
    __last: *const V8URLBreakpoint,
    __result: *mut V8URLBreakpoint,
) -> *mut V8URLBreakpoint {
    __copy_02f7(__first, __last, __result).__out_
}
