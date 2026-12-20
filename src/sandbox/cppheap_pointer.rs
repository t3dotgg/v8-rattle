// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/cppheap-pointer-inl.h, src/sandbox/cppheap-pointer.h

use crate::include::v8_internal::{TagRange, kNullCppHeapPointerHandle};
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::src::common::globals::kCppHeapPointerSlotSize;
use crate::src::objects::slots::CppHeapPointerSlot;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::isolate::IsolateForPointerCompression;

// Include the non-inl header before the rest of the headers.

/// TODO(saelo): consider passing a CppHeapPointerTagRange as template parameter
/// once C++20 is supported everywhere.
#[inline(always)]
pub unsafe fn ReadCppHeapPointerField_28672_28672(
    field_address: usize,
    mut isolate: IsolateForPointerCompression,
) -> usize {
    let slot = CppHeapPointerSlot::new(field_address);
    let tag_range = TagRange::new_T(28672, 28672);
    // Handles may be written to objects from other threads so the handle needs
    // to be loaded atomically. We assume that the load from the table cannot
    // be reordered before the load of the handle due to the data dependency
    // between the two loads and therefore use relaxed memory ordering, but
    // technically we should use memory_order_consume here.
    let handle = slot.Relaxed_LoadHandle();
    CppHeapPointerTable::Get(IsolateForPointerCompression::GetCppHeapPointerTable(&raw mut isolate), handle, tag_range)
}

#[inline(always)]
pub unsafe fn ReadCppHeapPointerField(
    field_address: usize,
    mut isolate: IsolateForPointerCompression,
    tag_range: TagRange,
) -> usize {
    let slot = CppHeapPointerSlot::new(field_address);
    // Handles may be written to objects from other threads so the handle needs
    // to be loaded atomically. We assume that the load from the table cannot
    // be reordered before the load of the handle due to the data dependency
    // between the two loads and therefore use relaxed memory ordering, but
    // technically we should use memory_order_consume here.
    let handle = slot.Relaxed_LoadHandle();
    CppHeapPointerTable::Get(IsolateForPointerCompression::GetCppHeapPointerTable(&raw mut isolate), handle, tag_range)
}

#[inline(always)]
pub unsafe fn WriteLazilyInitializedCppHeapPointerField(
    field_address: usize,
    mut isolate: IsolateForPointerCompression,
    value: usize,
    tag: CppHeapPointerTag,
) {
    let slot = CppHeapPointerSlot::new(field_address);
    // See comment above for why this uses a Relaxed_Load and Release_Store.
    let table = IsolateForPointerCompression::GetCppHeapPointerTable(&raw mut isolate);
    let handle = slot.Relaxed_LoadHandle();
    if handle == kNullCppHeapPointerHandle {
        // Field has not been initialized yet.
        let new_handle = CppHeapPointerTable::AllocateAndInitializeEntry(
            table,
            IsolateForPointerCompression::GetCppHeapPointerTableSpace(&raw mut isolate),
            value,
            tag,
        );
        slot.Release_StoreHandle(new_handle);
    } else {
        CppHeapPointerTable::Set(table, handle, value, tag);
    }
}

impl CppHeapPointerMember {
    /// Set the slot to its "lazy-null" state: kNullCppHeapPointerHandle under
    /// pointer compression, kNullAddress otherwise. No table entry is allocated.
    #[inline]
    pub unsafe fn SetupLazilyInitialized(this: *mut Self) {
        CppHeapPointerSlot::new(Self::storage_address(this)).init();
    }

    /// Write a value. If the slot is still in its lazy-null state, a table entry
    /// is allocated on the fly.
    #[inline]
    pub unsafe fn StoreLazy(
        this: *mut Self,
        isolate: IsolateForPointerCompression,
        value: usize,
        tag: CppHeapPointerTag,
    ) {
        WriteLazilyInitializedCppHeapPointerField(Self::storage_address(this), isolate, value, tag);
    }

    #[inline]
    pub unsafe fn load(this: *const Self, isolate: IsolateForPointerCompression, tag_range: TagRange) -> usize {
        ReadCppHeapPointerField(Self::storage_address(this), isolate, tag_range)
    }
}

/// In-object member holding a CppHeapPointer. Mirror of ExternalPointerMember
/// (see src/sandbox/external-pointer.h), but backed by the CppHeapPointerTable.
/// The tag is always provided at the call site since cpp_heap_wrappable fields
/// are shared across multiple embedder tag ranges.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerMember {
    pub storage_: rt::Room<u32>,
}

impl CppHeapPointerMember {
    #[inline]
    pub unsafe fn storage_address(this: *const Self) -> usize { &raw const (*this).storage_ as *const i8 as usize }
}

const _: () = assert!(size_of::<CppHeapPointerMember>() == kCppHeapPointerSlotSize as usize);
