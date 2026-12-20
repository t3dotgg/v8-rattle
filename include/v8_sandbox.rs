// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-sandbox.h

use crate::include::v8_internal::{
    Internals, kCppHeapPointerPayloadShift, kCppHeapPointerTagShift, kExternalPointerIndexShift,
};
use crate::include::v8_isolate::Isolate;
use crate::lib::__atomic::atomic::atomic_usize;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::copies::include::v8_internal::CppHeapPointerTagRange;
use crate::src::copies::lib::__atomic::atomic::atomic_load_explicit_usize;
use crate::src::inspector::v8_console::TaskInfo;
use crate::src::wasm::wasm_memory_map_descriptor::WasmMemoryMapDescriptor;

// *
// A pointer tag used for wrapping and unwrapping `CppHeap` pointers as used
// with JS API wrapper objects that rely on `v8::Object::Wrap()` and
// `v8::Object::Unwrap()`.
//
// The CppHeapPointers use a range-based type checking scheme, where on access
// to a pointer, the actual type of the pointer is checked to be within a
// specified range of types. This allows supporting type hierarchies, where a
// type check for a supertype must succeed for any subtype.
//
// The tag is currently in practice limited to 15 bits since it needs to fit
// together with a marking bit into the unused parts of a pointer.
pub type CppHeapPointerTag = u16;
pub mod cpp_heap_pointer_tag {
    pub const kFirstTag: u16 = 0;
    pub const kNullTag: u16 = 0;
    pub const kFirstObjectWrappableTag: u16 = 1;
    pub const kFirstEmbedderWrappableTag: u16 = kFirstObjectWrappableTag;
    pub const kLastEmbedderWrappableTag: u16 = 0x6eff;
    pub const kFirstV8InternalWrappableTag: u16 = 0x6f00;
    pub const kFirstV8InternalTag: u16 = kFirstV8InternalWrappableTag;
    pub const kLastV8InternalWrappableTag: u16 = 0x6fff;
    pub const kLastObjectWrappableTag: u16 = kLastV8InternalWrappableTag;
    pub const kFirstNonWrappableTag: u16 = 0x7000;
    pub const kFirstV8InternalNonWrappableTag: u16 = kFirstNonWrappableTag;
    pub const kExternalStringResourceTag: u16 = 0x7003;
    pub const kLastV8InternalNonWrappableTag: u16 = 0x70ff;
    pub const kFirstEmbedderNonWrappableTag: u16 = 0x7100;
    pub const kLastEmbedderNonWrappableTag: u16 = 0x7ffc;
    pub const kLastNonWrappableTag: u16 = kLastEmbedderNonWrappableTag;
    pub const kZappedEntryTag: u16 = 0x7ffd;
    pub const kEvacuationEntryTag: u16 = 0x7ffe;
    pub const kFreeEntryTag: u16 = 0x7fff;
    pub const kLastTag: u16 = 0x7fff;
}

pub const kAnyCppHeapPointer: CppHeapPointerTagRange =
    CppHeapPointerTagRange { first: cpp_heap_pointer_tag::kFirstTag, last: cpp_heap_pointer_tag::kZappedEntryTag };

// *
// Hardware support for the V8 Sandbox.
//
// This is an experimental feature that may change or be removed without
// further notice. Use at your own risk.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxHardwareSupport {
    pub _empty: u8,
}

#[inline(always)]
pub unsafe fn GetCppHeapPointerTableBase(isolate: *mut Isolate) -> *mut usize {
    let addr: usize = (isolate as usize)
        .wrapping_add(Internals::kIsolateCppHeapPointerTableOffset as usize)
        .wrapping_add(Internals::kExternalEntityTableBasePointerOffset as usize);
    *(addr as *mut *mut usize)
}

#[inline(always)]
pub unsafe fn ReadCppHeapPointerField_WasmMemoryMapDescriptor(
    isolate: *mut Isolate,
    heap_object_ptr: usize,
    offset: i32,
    tag_range: CppHeapPointerTagRange,
) -> *mut WasmMemoryMapDescriptor {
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
    rt::load_volatile(&raw mut safe_entry) as *mut WasmMemoryMapDescriptor
}

#[inline(always)]
pub unsafe fn ReadCppHeapPointerField_TaskInfo(
    isolate: *mut Isolate,
    heap_object_ptr: usize,
    offset: i32,
    tag_range: CppHeapPointerTagRange,
) -> *mut TaskInfo {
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
    rt::load_volatile(&raw mut safe_entry) as *mut TaskInfo
}

#[inline(always)]
pub unsafe fn ExternalPointerCanBeEmpty(tag_range: CppHeapPointerTagRange) -> bool { true }
