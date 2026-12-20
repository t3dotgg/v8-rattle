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
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::isolate::IsolateForPointerCompression;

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
    pub unsafe fn storage_address(this: *const Self) -> usize { &raw const (*this).storage as *const i8 as usize }
}

const _: () = assert!(size_of::<CppHeapPointerMember>() == CPP_HEAP_POINTER_SLOT_SIZE as usize);

// Include the non-inl header before the rest of the headers.

/// TODO(saelo): consider passing a CppHeapPointerTagRange as template parameter
/// once C++20 is supported everywhere.
#[inline(always)]
pub unsafe fn read_cpp_heap_pointer_field(field_address: usize, mut isolate: IsolateForPointerCompression) -> usize {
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
    CppHeapPointerTable::get(
        IsolateForPointerCompression::get_cpp_heap_pointer_table(&raw mut isolate),
        handle,
        tag_range,
    )
}

#[inline(always)]
pub unsafe fn read_cpp_heap_pointer_field_with_tag_range(
    field_address: usize,
    mut isolate: IsolateForPointerCompression,
    tag_range: CppHeapPointerTagRange,
) -> usize {
    let slot = CppHeapPointerSlot::new(field_address);
    // Handles may be written to objects from other threads so the handle needs
    // to be loaded atomically. We assume that the load from the table cannot
    // be reordered before the load of the handle due to the data dependency
    // between the two loads and therefore use relaxed memory ordering, but
    // technically we should use memory_order_consume here.
    let handle = slot.relaxed_load_handle();
    CppHeapPointerTable::get(
        IsolateForPointerCompression::get_cpp_heap_pointer_table(&raw mut isolate),
        handle,
        tag_range,
    )
}

#[inline(always)]
pub unsafe fn write_lazily_initialized_cpp_heap_pointer_field(
    field_address: usize,
    mut isolate: IsolateForPointerCompression,
    value: usize,
    tag: CppHeapPointerTag,
) {
    let slot = CppHeapPointerSlot::new(field_address);
    rt::dcheck!(tag != cpp_heap_pointer_tag::NULL_TAG);
    // See comment above for why this uses a relaxed_load and release_store.
    let table = IsolateForPointerCompression::get_cpp_heap_pointer_table(&raw mut isolate);
    let handle = slot.relaxed_load_handle();
    if handle == NULL_CPP_HEAP_POINTER_HANDLE {
        // Field has not been initialized yet.
        let new_handle = CppHeapPointerTable::allocate_and_initialize_entry(
            table,
            IsolateForPointerCompression::get_cpp_heap_pointer_table_space(&raw mut isolate),
            value,
            tag,
        );
        slot.release_store_handle(new_handle);
    } else {
        CppHeapPointerTable::set(table, handle, value, tag);
    }
}

impl CppHeapPointerMember {
    /// Set the slot to its "lazy-null" state: NULL_CPP_HEAP_POINTER_HANDLE under
    /// pointer compression, NULL_ADDRESS otherwise. No table entry is allocated.
    #[inline]
    pub unsafe fn setup_lazily_initialized(this: *mut Self) {
        CppHeapPointerSlot::new(Self::storage_address(this)).init();
    }

    /// Write a value. If the slot is still in its lazy-null state, a table entry
    /// is allocated on the fly.
    #[inline]
    pub unsafe fn store_lazy(
        this: *mut Self,
        isolate: IsolateForPointerCompression,
        value: usize,
        tag: CppHeapPointerTag,
    ) {
        write_lazily_initialized_cpp_heap_pointer_field(Self::storage_address(this), isolate, value, tag);
    }

    #[inline]
    pub unsafe fn load(
        this: *const Self,
        isolate: IsolateForPointerCompression,
        tag_range: CppHeapPointerTagRange,
    ) -> usize {
        read_cpp_heap_pointer_field_with_tag_range(Self::storage_address(this), isolate, tag_range)
    }
}
