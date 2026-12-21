// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/cppheap-pointer-inl.h, src/sandbox/cppheap-pointer.h

use crate::include::v8_internal::{CppHeapPointerTagRange, NULL_CPP_HEAP_POINTER_HANDLE};
use crate::include::v8_sandbox::{CppHeapPointerTag, cpp_heap_pointer_tag};
use crate::src::common::globals::CPP_HEAP_POINTER_SLOT_SIZE;
use crate::src::objects::slots::CppHeapPointerSlot;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// In-object member holding a CppHeapPointer. Mirror of ExternalPointerMember
/// (see src/sandbox/external-pointer.h), but backed by the CppHeapPointerTable.
/// The tag is always provided at the call site since cpp_heap_wrappable fields
/// are shared across multiple embedder tag ranges.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerMember {
    pub storage: rt::Room<u32>,
}

impl CppHeapPointerMember {
    #[inline]
    pub unsafe fn storage_address(&self) -> usize { self.storage.p().cast::<i8>().raw() as usize }
}

const _: () = assert!(size_of::<CppHeapPointerMember>() == CPP_HEAP_POINTER_SLOT_SIZE as usize);

// Include the non-inl header before the rest of the headers.

/// TODO(saelo): consider passing a CppHeapPointerTagRange as template parameter
/// once C++20 is supported everywhere.
#[inline(always)]
pub unsafe fn read_cpp_heap_pointer_field(field_address: usize, isolate: IsolateForPointerCompression) -> usize {
    let slot = CppHeapPointerSlot::new(field_address);
    let tag_range = CppHeapPointerTagRange::with_last(
        cpp_heap_pointer_tag::FIRST_NON_WRAPPABLE_TAG,
        cpp_heap_pointer_tag::FIRST_NON_WRAPPABLE_TAG,
    );
    // Handles may be written to objects from other threads so the handle needs
    // to be loaded atomically. We assume that the load from the table cannot
    // be reordered before the load of the handle due to the data dependency
    // between the two loads and therefore use relaxed memory ordering, but
    // technically we should use memory_order_consume here.
    let handle = slot.relaxed_load_handle();
    isolate.get_cpp_heap_pointer_table().get(handle, tag_range)
}

#[inline(always)]
pub unsafe fn read_cpp_heap_pointer_field_with_tag_range(
    field_address: usize,
    isolate: IsolateForPointerCompression,
    tag_range: CppHeapPointerTagRange,
) -> usize {
    let slot = CppHeapPointerSlot::new(field_address);
    // Handles may be written to objects from other threads so the handle needs
    // to be loaded atomically. We assume that the load from the table cannot
    // be reordered before the load of the handle due to the data dependency
    // between the two loads and therefore use relaxed memory ordering, but
    // technically we should use memory_order_consume here.
    let handle = slot.relaxed_load_handle();
    isolate.get_cpp_heap_pointer_table().get(handle, tag_range)
}

#[inline(always)]
pub unsafe fn write_lazily_initialized_cpp_heap_pointer_field(
    field_address: usize,
    isolate: IsolateForPointerCompression,
    value: usize,
    tag: CppHeapPointerTag,
) {
    let slot = CppHeapPointerSlot::new(field_address);
    rt::dcheck!(tag != cpp_heap_pointer_tag::NULL_TAG);
    // See comment above for why this uses a relaxed_load and release_store.
    let table = isolate.get_cpp_heap_pointer_table();
    let handle = slot.relaxed_load_handle();
    if handle == NULL_CPP_HEAP_POINTER_HANDLE {
        // Field has not been initialized yet.
        let new_handle = table.allocate_and_initialize_entry(isolate.get_cpp_heap_pointer_table_space(), value, tag);
        slot.release_store_handle(new_handle);
    } else {
        table.set(handle, value, tag);
    }
}

impl CppHeapPointerMember {
    /// Set the slot to its "lazy-null" state: NULL_CPP_HEAP_POINTER_HANDLE under
    /// pointer compression, NULL_ADDRESS otherwise. No table entry is allocated.
    #[inline]
    pub unsafe fn setup_lazily_initialized(&self) { CppHeapPointerSlot::new(self.storage_address()).init(); }

    /// Write a value. If the slot is still in its lazy-null state, a table entry
    /// is allocated on the fly.
    #[inline]
    pub unsafe fn store_lazy(&self, isolate: IsolateForPointerCompression, value: usize, tag: CppHeapPointerTag) {
        write_lazily_initialized_cpp_heap_pointer_field(self.storage_address(), isolate, value, tag);
    }

    #[inline]
    pub unsafe fn load(&self, isolate: IsolateForPointerCompression, tag_range: CppHeapPointerTagRange) -> usize {
        read_cpp_heap_pointer_field_with_tag_range(self.storage_address(), isolate, tag_range)
    }
}
