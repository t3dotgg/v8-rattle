// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-sandbox.h

use crate::include::v8_internal::{
    Internals, kCppHeapPointerPayloadShift, kCppHeapPointerTagShift, kExternalPointerIndexShift,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_sandbox::GetCppHeapPointerTableBase;
use crate::lib::__atomic::atomic::atomic_usize;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::copies::include::v8_internal::CppHeapPointerTagRange;
use crate::src::copies::lib::__atomic::atomic::atomic_load_explicit_usize;
use crate::test_::cctest::test_api::TestGarbagedCollectedData;
use crate::test_::cctest::test_api_array_buffer::TestArrayBuffer_DetachCallback_Wrapped_Wrapper;

#[inline(always)]
pub unsafe fn ReadCppHeapPointerField_TestGarbagedCollectedData(
    isolate: *mut Isolate,
    heap_object_ptr: usize,
    offset: i32,
    tag_range: CppHeapPointerTagRange,
) -> *mut TestGarbagedCollectedData {
    let handle = Internals::ReadRawField_u32(heap_object_ptr, offset);
    let index: u32 = handle.wrapping_shr(kExternalPointerIndexShift);
    let table = GetCppHeapPointerTableBase(isolate) as *const usize;
    let ptr = table.offset(index as isize) as *const atomic_usize;
    let entry = atomic_load_explicit_usize(ptr, memory_order_relaxed);
    // Note: the cast to uint32_t is important here. Otherwise, the uint16_t's
    // would be promoted to int in the range check below, which would result in
    // undefined behavior (signed integer underflow) if the actual value is less
    // than the lower bound. Then, the compiler would take advantage of the
    // undefined behavior and turn the range check into a simple
    // `actual_tag <= last_tag` comparison, which is incorrect.
    let actual_tag = entry as u16 as u32;
    // The actual_tag is shifted to the left by one and contains the marking
    // bit in the LSB. To ignore that during the type check, simply add one to
    // the (shifted) range.
    let kTagShift = kCppHeapPointerTagShift as i32;
    let first_tag: u32 = (tag_range.first as u32).wrapping_shl(kTagShift as u32);
    let last_tag: u32 = (tag_range.last as u32).wrapping_shl(kTagShift as u32).wrapping_add(1);
    // Avoid DCE of the entry logic using volatile.
    let mut safe_entry: usize = 0;
    if actual_tag >= first_tag && actual_tag <= last_tag {
        rt::store_volatile(&raw mut safe_entry, entry.wrapping_shr(kCppHeapPointerPayloadShift as u32));
    } else {
        // If the type check failed, we simply return nullptr here. That way:
        //  1. The null handle always results in nullptr being returned here, which
        //     is a desired property. Otherwise, we would need an explicit check for
        //     the null handle above, and therefore an additional branch. This
        //     works because the 0th entry of the table always contains nullptr
        //     tagged with the null tag (i.e. an all-zeros entry). As such,
        //     regardless of whether the type check succeeds, the result will
        //     always be nullptr.
        //  2. The returned pointer is guaranteed to crash even on platforms with
        //     top byte ignore (TBI), such as Arm64. The alternative would be to
        //     simply return the original entry with the left-shifted payload.
        //     However, due to TBI, an access to that may not always result in a
        //     crash (specifically, if the second most significant byte happens to
        //     be zero). In addition, there shouldn't be a difference on Arm64
        //     between returning nullptr or the original entry, since it will
        //     simply compile to a `csel x0, x8, xzr, lo` instead of a
        //     `csel x0, x10, x8, lo` instruction.
        //  3. The machine code sequence ends up being pretty short, which is
        //     important here as this code will be inlined into a lot of functions.
        rt::store_volatile(&raw mut safe_entry, 0usize);
    }
    rt::load_volatile(&raw mut safe_entry) as *mut TestGarbagedCollectedData
}

#[inline(always)]
pub unsafe fn ReadCppHeapPointerField_Wrapper(
    isolate: *mut Isolate,
    heap_object_ptr: usize,
    offset: i32,
    tag_range: CppHeapPointerTagRange,
) -> *mut TestArrayBuffer_DetachCallback_Wrapped_Wrapper {
    let handle = Internals::ReadRawField_u32(heap_object_ptr, offset);
    let index: u32 = handle.wrapping_shr(kExternalPointerIndexShift);
    let table = GetCppHeapPointerTableBase(isolate) as *const usize;
    let ptr = table.offset(index as isize) as *const atomic_usize;
    let entry = atomic_load_explicit_usize(ptr, memory_order_relaxed);
    // Note: the cast to uint32_t is important here. Otherwise, the uint16_t's
    // would be promoted to int in the range check below, which would result in
    // undefined behavior (signed integer underflow) if the actual value is less
    // than the lower bound. Then, the compiler would take advantage of the
    // undefined behavior and turn the range check into a simple
    // `actual_tag <= last_tag` comparison, which is incorrect.
    let actual_tag = entry as u16 as u32;
    // The actual_tag is shifted to the left by one and contains the marking
    // bit in the LSB. To ignore that during the type check, simply add one to
    // the (shifted) range.
    let kTagShift = kCppHeapPointerTagShift as i32;
    let first_tag: u32 = (tag_range.first as u32).wrapping_shl(kTagShift as u32);
    let last_tag: u32 = (tag_range.last as u32).wrapping_shl(kTagShift as u32).wrapping_add(1);
    // Avoid DCE of the entry logic using volatile.
    let mut safe_entry: usize = 0;
    if actual_tag >= first_tag && actual_tag <= last_tag {
        rt::store_volatile(&raw mut safe_entry, entry.wrapping_shr(kCppHeapPointerPayloadShift as u32));
    } else {
        // If the type check failed, we simply return nullptr here. That way:
        //  1. The null handle always results in nullptr being returned here, which
        //     is a desired property. Otherwise, we would need an explicit check for
        //     the null handle above, and therefore an additional branch. This
        //     works because the 0th entry of the table always contains nullptr
        //     tagged with the null tag (i.e. an all-zeros entry). As such,
        //     regardless of whether the type check succeeds, the result will
        //     always be nullptr.
        //  2. The returned pointer is guaranteed to crash even on platforms with
        //     top byte ignore (TBI), such as Arm64. The alternative would be to
        //     simply return the original entry with the left-shifted payload.
        //     However, due to TBI, an access to that may not always result in a
        //     crash (specifically, if the second most significant byte happens to
        //     be zero). In addition, there shouldn't be a difference on Arm64
        //     between returning nullptr or the original entry, since it will
        //     simply compile to a `csel x0, x8, xzr, lo` instead of a
        //     `csel x0, x10, x8, lo` instruction.
        //  3. The machine code sequence ends up being pretty short, which is
        //     important here as this code will be inlined into a lot of functions.
        rt::store_volatile(&raw mut safe_entry, 0usize);
    }
    rt::load_volatile(&raw mut safe_entry) as *mut TestArrayBuffer_DetachCallback_Wrapped_Wrapper
}
