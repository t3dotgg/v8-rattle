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
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::factory_base::New;
use crate::src::heap::heap_layout::{HeapLayout, TrustedHeapLayout};
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTable, CppHeapPointerTableSpace};
use crate::src::sandbox::external_entity_table::ExternalEntityTableSpace;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ExternalPointerTableSpace};
use crate::src::sandbox::trusted_pointer_table::{TrustedPointerTable, TrustedPointerTableEntry};
use crate::src::sandbox::trusted_pointer_tag::is_shared_trusted_pointer_type;
use rt::{Place as _, Ptr, Text as _};

// A reference to an Isolate that only exposes the pointer-compression- and
// sandbox-related parts of an isolate, in particular the various pointer
// tables. Can be used off-thread and implicitly constructed from both an
// Isolate* and a LocalIsolate*.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateForSandbox {
    pub isolate: Ptr<Isolate>,
}

impl IsolateForSandbox {
    #[inline]
    pub unsafe fn from_isolate(isolate: Ptr<Isolate>) -> Self { Self { isolate: isolate.for_sandbox() } }

    #[inline]
    pub unsafe fn from_local_isolate(isolate: Ptr<LocalIsolate>) -> Self { Self { isolate: isolate.for_sandbox() } }

    #[inline]
    pub unsafe fn get_isolate(self) -> Ptr<Isolate> { self.isolate }
}

rt::forward!(IsolateForSandbox as New<Isolate>: new(isolate: Ptr<Isolate>) -> Self = Self::from_isolate);
rt::forward!(IsolateForSandbox as New<LocalIsolate>: new(isolate: Ptr<LocalIsolate>) -> Self = Self::from_local_isolate);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateForPointerCompression {
    pub isolate: Ptr<Isolate>,
}

impl IsolateForPointerCompression {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { isolate: isolate.for_sandbox() } }
}

impl IsolateForSandbox {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn get_external_pointer_table_for(
        &self,
        tag_range: CppHeapPointerTagRange,
    ) -> Ptr<ExternalPointerTable> {
        let isolate = IsolateForPointerCompression::new(self.isolate);
        isolate.get_external_pointer_table_for(tag_range)
    }

    #[inline]
    pub unsafe fn get_external_pointer_table_space_for(
        &self,
        tag_range: CppHeapPointerTagRange,
        host: usize,
    ) -> Ptr<ExternalPointerTableSpace> {
        let isolate = IsolateForPointerCompression::new(self.isolate);
        isolate.get_external_pointer_table_space_for(tag_range, host)
    }

    #[inline]
    pub unsafe fn get_trusted_pointer_table_for(&self, tag_range: CppHeapPointerTagRange) -> Ptr<TrustedPointerTable> {
        if is_shared_trusted_pointer_type(tag_range) {
            self.isolate.shared_trusted_pointer_table()
        } else {
            self.isolate.trusted_pointer_table()
        }
    }

    #[inline]
    pub unsafe fn get_trusted_pointer_table_space_for(
        &self,
        tag_range: CppHeapPointerTagRange,
        host: usize,
    ) -> Ptr<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>> {
        if is_shared_trusted_pointer_type(tag_range) {
            rt::dcheck!(!ReadOnlyHeap::contains(host));
            return self.isolate.shared_trusted_pointer_space();
        }
        if ReadOnlyHeap::contains(host) {
            return self.isolate.heap_mut().read_only_trusted_pointer_space();
        }
        self.isolate.heap_mut().trusted_pointer_space()
    }

    /// Object is needed in case it comes from shared space.
    #[inline]
    pub unsafe fn get_external_pointer_table_tag_for(
        &self,
        witness: TaggedHeapObject,
        handle: u32,
    ) -> ExternalPointerTag {
        if HeapLayout::in_writable_shared_space(witness) {
            self.isolate.shared_external_pointer_table().get_tag(handle)
        } else {
            self.isolate.external_pointer_table().get_tag(handle)
        }
    }
}

#[inline(always)]
pub unsafe fn get_current_isolate_for_sandbox() -> IsolateForSandbox {
    IsolateForSandbox::from_isolate(Isolate::Current())
}

impl IsolateForPointerCompression {
    #[inline]
    pub unsafe fn get_external_pointer_table_for(
        &self,
        tag_range: CppHeapPointerTagRange,
    ) -> Ptr<ExternalPointerTable> {
        // DCHECK(!tag_range.is_empty());
        if is_shared_external_pointer_type(tag_range) {
            self.isolate.shared_external_pointer_table()
        } else {
            self.isolate.external_pointer_table()
        }
    }

    #[inline]
    pub unsafe fn get_external_pointer_table_space_for(
        &self,
        tag_range: CppHeapPointerTagRange,
        host: usize,
    ) -> Ptr<ExternalPointerTableSpace> {
        // DCHECK(!tag_range.is_empty());
        if is_shared_external_pointer_type(tag_range) {
            rt::dcheck!(!ReadOnlyHeap::contains(host));
            return self.isolate.shared_external_pointer_space();
        }
        if is_maybe_read_only_external_pointer_type(tag_range) && ReadOnlyHeap::contains(host) {
            return self.isolate.heap_mut().read_only_external_pointer_space();
        }
        if TrustedHeapLayout::in_young_generation(HeapObject::from_address(host)) {
            return self.isolate.heap_mut().young_external_pointer_space();
        }
        self.isolate.heap_mut().old_external_pointer_space()
    }

    #[inline]
    pub unsafe fn get_cpp_heap_pointer_table(&self) -> Ptr<CppHeapPointerTable> {
        self.isolate.cpp_heap_pointer_table()
    }

    #[inline]
    pub unsafe fn get_cpp_heap_pointer_table_space(&self) -> Ptr<CppHeapPointerTableSpace> {
        self.isolate.heap_mut().cpp_heap_pointer_space()
    }
}
