// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/isolate-inl.h, src/sandbox/isolate.h

use crate::include::v8_internal::{
    CppHeapPointerTagRange, ExternalPointerTag, is_maybe_read_only_external_pointer_type,
    is_shared_external_pointer_type,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::{HeapLayout, TrustedHeapLayout};
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTable, CppHeapPointerTableSpace};
use crate::src::sandbox::external_entity_table::ExternalEntityTableSpace;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ExternalPointerTableSpace};
use crate::src::sandbox::trusted_pointer_table::{TrustedPointerTable, TrustedPointerTableEntry};
use crate::src::sandbox::trusted_pointer_tag::is_shared_trusted_pointer_type;

// A reference to an Isolate that only exposes the pointer-compression- and
// sandbox-related parts of an isolate, in particular the various pointer
// tables. Can be used off-thread and implicitly constructed from both an
// Isolate* and a LocalIsolate*.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateForSandbox {
    pub isolate: *mut Isolate,
}

impl IsolateForSandbox {
    #[inline]
    pub unsafe fn new<IsolateT: Copy>(isolate: *mut IsolateT) -> Self
    where
        IsolateT: ForSandbox,
    {
        Self { isolate: <IsolateT as ForSandbox>::for_sandbox(isolate) }
    }

    #[inline]
    pub unsafe fn get_isolate(self) -> *mut Isolate { self.isolate }
}

pub trait ForSandbox: Sized {
    unsafe fn for_sandbox(this: *mut Self) -> *mut Isolate;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateForPointerCompression {
    pub isolate: *mut Isolate,
}

impl IsolateForPointerCompression {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { isolate: Isolate::for_sandbox(isolate) } }
}

impl IsolateForSandbox {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn get_external_pointer_table_for(
        this: *mut Self,
        tag_range: CppHeapPointerTagRange,
    ) -> *mut ExternalPointerTable {
        let mut isolate = IsolateForPointerCompression::new((*this).isolate);
        IsolateForPointerCompression::get_external_pointer_table_for(&raw mut isolate, tag_range)
    }

    #[inline]
    pub unsafe fn get_external_pointer_table_space_for(
        this: *mut Self,
        tag_range: CppHeapPointerTagRange,
        host: usize,
    ) -> *mut ExternalPointerTableSpace {
        let mut isolate = IsolateForPointerCompression::new((*this).isolate);
        IsolateForPointerCompression::get_external_pointer_table_space_for(&raw mut isolate, tag_range, host)
    }

    #[inline]
    pub unsafe fn get_trusted_pointer_table_for(
        this: *mut Self,
        tag_range: CppHeapPointerTagRange,
    ) -> *mut TrustedPointerTable {
        if is_shared_trusted_pointer_type(tag_range) {
            Isolate::shared_trusted_pointer_table((*this).isolate)
        } else {
            Isolate::trusted_pointer_table((*this).isolate)
        }
    }

    #[inline]
    pub unsafe fn get_trusted_pointer_table_space_for(
        this: *mut Self,
        tag_range: CppHeapPointerTagRange,
        host: usize,
    ) -> *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864> {
        if is_shared_trusted_pointer_type(tag_range) {
            rt::dcheck!(!ReadOnlyHeap::contains(host));
            return Isolate::shared_trusted_pointer_space((*this).isolate);
        }
        if ReadOnlyHeap::contains(host) {
            return Heap::read_only_trusted_pointer_space(Isolate::heap_mut((*this).isolate));
        }
        Heap::trusted_pointer_space(Isolate::heap_mut((*this).isolate))
    }

    /// Object is needed in case it comes from shared space.
    #[inline]
    pub unsafe fn get_external_pointer_table_tag_for(
        this: *mut Self,
        witness: TaggedHeapObject,
        handle: u32,
    ) -> ExternalPointerTag {
        if HeapLayout::in_writable_shared_space(witness) {
            ExternalPointerTable::get_tag(Isolate::shared_external_pointer_table((*this).isolate), handle)
        } else {
            ExternalPointerTable::get_tag(Isolate::external_pointer_table((*this).isolate), handle)
        }
    }
}

#[inline(always)]
pub unsafe fn get_current_isolate_for_sandbox() -> IsolateForSandbox { IsolateForSandbox::new(Isolate::Current()) }

impl IsolateForPointerCompression {
    #[inline]
    pub unsafe fn get_external_pointer_table_for(
        this: *mut Self,
        tag_range: CppHeapPointerTagRange,
    ) -> *mut ExternalPointerTable {
        // DCHECK(!tag_range.IsEmpty());
        if is_shared_external_pointer_type(tag_range) {
            Isolate::shared_external_pointer_table((*this).isolate)
        } else {
            Isolate::external_pointer_table((*this).isolate)
        }
    }

    #[inline]
    pub unsafe fn get_external_pointer_table_space_for(
        this: *mut Self,
        tag_range: CppHeapPointerTagRange,
        host: usize,
    ) -> *mut ExternalPointerTableSpace {
        // DCHECK(!tag_range.IsEmpty());
        if is_shared_external_pointer_type(tag_range) {
            rt::dcheck!(!ReadOnlyHeap::contains(host));
            return Isolate::shared_external_pointer_space((*this).isolate);
        }
        if is_maybe_read_only_external_pointer_type(tag_range) && ReadOnlyHeap::contains(host) {
            return Heap::read_only_external_pointer_space(Isolate::heap_mut((*this).isolate));
        }
        if TrustedHeapLayout::in_young_generation(HeapObject::from_address(host)) {
            return Heap::young_external_pointer_space(Isolate::heap_mut((*this).isolate));
        }
        Heap::old_external_pointer_space(Isolate::heap_mut((*this).isolate))
    }

    #[inline]
    pub unsafe fn get_cpp_heap_pointer_table(this: *mut Self) -> *mut CppHeapPointerTable {
        Isolate::cpp_heap_pointer_table((*this).isolate)
    }

    #[inline]
    pub unsafe fn get_cpp_heap_pointer_table_space(this: *mut Self) -> *mut CppHeapPointerTableSpace {
        Heap::cpp_heap_pointer_space(Isolate::heap_mut((*this).isolate))
    }
}
