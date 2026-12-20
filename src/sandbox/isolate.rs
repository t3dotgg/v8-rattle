// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/isolate-inl.h, src/sandbox/isolate.h

use crate::include::v8_internal::{
    ExternalPointerTag, IsMaybeReadOnlyExternalPointerType, IsSharedExternalPointerType, TagRange,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::{HeapLayout, TrustedHeapLayout};
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTable, CppHeapPointerTable_Space};
use crate::src::sandbox::external_entity_table::ExternalEntityTable_Space;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ExternalPointerTable_Space};
use crate::src::sandbox::trusted_pointer_table::{TrustedPointerTable, TrustedPointerTableEntry};
use crate::src::sandbox::trusted_pointer_tag::IsSharedTrustedPointerType;

impl IsolateForSandbox {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn GetExternalPointerTableFor(this: *mut Self, tag_range: TagRange) -> *mut ExternalPointerTable {
        let mut isolate = IsolateForPointerCompression::new_Isolate((*this).isolate_);
        IsolateForPointerCompression::GetExternalPointerTableFor(&raw mut isolate, tag_range)
    }

    #[inline]
    pub unsafe fn GetExternalPointerTableSpaceFor(
        this: *mut Self,
        tag_range: TagRange,
        host: usize,
    ) -> *mut ExternalPointerTable_Space {
        let mut isolate = IsolateForPointerCompression::new_Isolate((*this).isolate_);
        IsolateForPointerCompression::GetExternalPointerTableSpaceFor(&raw mut isolate, tag_range, host)
    }

    #[inline]
    pub unsafe fn GetTrustedPointerTableFor(this: *mut Self, tag_range: TagRange) -> *mut TrustedPointerTable {
        if IsSharedTrustedPointerType(tag_range) {
            Isolate::shared_trusted_pointer_table((*this).isolate_)
        } else {
            Isolate::trusted_pointer_table((*this).isolate_)
        }
    }

    #[inline]
    pub unsafe fn GetTrustedPointerTableSpaceFor(
        this: *mut Self,
        tag_range: TagRange,
        host: usize,
    ) -> *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864> {
        if IsSharedTrustedPointerType(tag_range) {
            return Isolate::shared_trusted_pointer_space((*this).isolate_);
        }
        if ReadOnlyHeap::Contains(host) {
            return Heap::read_only_trusted_pointer_space(Isolate::heap((*this).isolate_));
        }
        Heap::trusted_pointer_space(Isolate::heap((*this).isolate_))
    }

    /// Object is needed in case it comes from shared space.
    #[inline]
    pub unsafe fn GetExternalPointerTableTagFor(
        this: *mut Self,
        witness: Tagged_HeapObject,
        handle: u32,
    ) -> ExternalPointerTag {
        if HeapLayout::InWritableSharedSpace(witness) {
            ExternalPointerTable::GetTag(Isolate::shared_external_pointer_table((*this).isolate_), handle)
        } else {
            ExternalPointerTable::GetTag(Isolate::external_pointer_table((*this).isolate_), handle)
        }
    }
}

#[inline(always)]
pub unsafe fn GetCurrentIsolateForSandbox() -> IsolateForSandbox { IsolateForSandbox::new_Isolate(Isolate::Current()) }

impl IsolateForPointerCompression {
    #[inline]
    pub unsafe fn GetExternalPointerTableFor(this: *mut Self, tag_range: TagRange) -> *mut ExternalPointerTable {
        if IsSharedExternalPointerType(tag_range) {
            Isolate::shared_external_pointer_table((*this).isolate_)
        } else {
            Isolate::external_pointer_table((*this).isolate_)
        }
    }

    #[inline]
    pub unsafe fn GetExternalPointerTableSpaceFor(
        this: *mut Self,
        tag_range: TagRange,
        host: usize,
    ) -> *mut ExternalPointerTable_Space {
        if IsSharedExternalPointerType(tag_range) {
            return Isolate::shared_external_pointer_space((*this).isolate_);
        }
        if IsMaybeReadOnlyExternalPointerType(tag_range) && ReadOnlyHeap::Contains(host) {
            return Heap::read_only_external_pointer_space(Isolate::heap((*this).isolate_));
        }
        if TrustedHeapLayout::InYoungGeneration(HeapObject::FromAddress(host)) {
            return Heap::young_external_pointer_space(Isolate::heap((*this).isolate_));
        }
        Heap::old_external_pointer_space(Isolate::heap((*this).isolate_))
    }

    #[inline]
    pub unsafe fn GetCppHeapPointerTable(this: *mut Self) -> *mut CppHeapPointerTable {
        Isolate::cpp_heap_pointer_table((*this).isolate_)
    }

    #[inline]
    pub unsafe fn GetCppHeapPointerTableSpace(this: *mut Self) -> *mut CppHeapPointerTable_Space {
        Heap::cpp_heap_pointer_space(Isolate::heap((*this).isolate_))
    }
}

// A reference to an Isolate that only exposes the pointer-compression- and
// sandbox-related parts of an isolate, in particular the various pointer
// tables. Can be used off-thread and implicitly constructed from both an
// Isolate* and a LocalIsolate*.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateForSandbox {
    pub isolate_: *mut Isolate,
}

impl IsolateForSandbox {
    #[inline]
    pub unsafe fn new_Isolate(isolate: *mut Isolate) -> Self { Self { isolate_: Isolate::ForSandbox(isolate) } }

    #[inline]
    pub unsafe fn new_LocalIsolate(isolate: *mut LocalIsolate) -> Self {
        Self { isolate_: LocalIsolate::ForSandbox(isolate) }
    }

    #[inline]
    pub unsafe fn GetIsolate(self) -> *mut Isolate { self.isolate_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateForPointerCompression {
    pub isolate_: *mut Isolate,
}

impl IsolateForPointerCompression {
    #[inline]
    pub unsafe fn new_Isolate(isolate: *mut Isolate) -> Self { Self { isolate_: Isolate::ForSandbox(isolate) } }
}
