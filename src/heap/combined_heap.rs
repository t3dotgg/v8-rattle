// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/combined-heap.cc, src/heap/combined-heap.h

use crate::src::heap::heap::{Heap, HeapObjectIterator, HeapObjectsFiltering};
use crate::src::heap::read_only_heap::{ReadOnlyHeap, ReadOnlyHeapObjectIterator};
use crate::src::objects::tagged::TaggedHeapObject;
use rt::{Place as _, Ptr, Text as _};

/// This class allows iteration over the entire heap (Heap and ReadOnlyHeap). It
/// uses the HeapObjectIterator to iterate over non-read-only objects and accepts
/// the same filtering option.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombinedHeapObjectIterator {
    pub heap_iterator: HeapObjectIterator,
    pub ro_heap_iterator: ReadOnlyHeapObjectIterator,
}

impl CombinedHeapObjectIterator {
    #[inline]
    pub unsafe fn destroy(&self) { self.heap_iterator.destroy(); }
}

impl rt::Destroy for CombinedHeapObjectIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CombinedHeapObjectIterator) { CombinedHeapObjectIterator::destroy(&*this) }
}

#[inline]
pub unsafe fn is_valid_heap_object(heap: Ptr<Heap>, object: TaggedHeapObject) -> bool {
    ReadOnlyHeap::contains_heap_object(object) || heap.contains(object) || heap.shared_heap_contains(object)
}

impl CombinedHeapObjectIterator {
    pub unsafe fn construct(&self, heap: Ptr<Heap>, filtering: HeapObjectsFiltering) {
        self.heap_iterator.construct(heap, filtering);
        self.ro_heap_iterator.construct(heap.isolate().read_only_heap());
    }

    pub unsafe fn next(&self) -> TaggedHeapObject {
        let object = self.ro_heap_iterator.next();
        if !object.is_null() {
            return object;
        }
        self.heap_iterator.next()
    }
}
