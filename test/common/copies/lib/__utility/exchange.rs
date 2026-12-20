//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exchange.h

use crate::src::wasm::wasm_tracing::{GlobalTraceEntry, MemoryTraceEntry};
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_SetupGlobalTask;
use crate::test_::common::copies::lib::variant::variant_i32_string;
use crate::test_::common::copies::src::heap::base::worklist::Worklist_SomeObject_ptr_64_Segment;

#[inline(always)]
pub unsafe fn __exchange_Segment_ptr_mutrtcvoid(
    __obj: *mut *mut Worklist_SomeObject_ptr_64_Segment,
    __new_value: *mut *mut rt::c_void,
) -> *mut Worklist_SomeObject_ptr_64_Segment {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Worklist_SomeObject_ptr_64_Segment>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_1827(
    __obj: *mut *mut unique_ptr_SetupGlobalTask,
    __new_value: *mut *mut rt::c_void,
) -> *mut unique_ptr_SetupGlobalTask {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<unique_ptr_SetupGlobalTask>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_5a10(
    __obj: *mut *mut variant_i32_string,
    __new_value: *mut *mut rt::c_void,
) -> *mut variant_i32_string {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<variant_i32_string>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_u16_ptr_mutrtcvoid(__obj: *mut *mut u16, __new_value: *mut *mut rt::c_void) -> *mut u16 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<u16>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_GlobalTraceEntry_ptr_mutrtcvoid(
    __obj: *mut *mut GlobalTraceEntry,
    __new_value: *mut *mut rt::c_void,
) -> *mut GlobalTraceEntry {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<GlobalTraceEntry>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_MemoryTraceEntry_ptr_mutrtcvoid(
    __obj: *mut *mut MemoryTraceEntry,
    __new_value: *mut *mut rt::c_void,
) -> *mut MemoryTraceEntry {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<MemoryTraceEntry>();
    old_value
}

#[inline]
pub unsafe fn exchange_Segment_ptr_mutrtcvoid(
    __obj: *mut *mut Worklist_SomeObject_ptr_64_Segment,
    __new_value: *mut *mut rt::c_void,
) -> *mut Worklist_SomeObject_ptr_64_Segment {
    __exchange_Segment_ptr_mutrtcvoid(__obj, __new_value)
}
