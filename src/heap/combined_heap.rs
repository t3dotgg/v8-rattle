// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/combined-heap.cc, src/heap/combined-heap.h

use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::{Heap, HeapObjectIterator, HeapObjectsFiltering};
use crate::src::heap::read_only_heap::{ReadOnlyHeap, ReadOnlyHeapObjectIterator};
use crate::src::objects::tagged::TaggedHeapObject;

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
    pub unsafe fn destroy(this: *mut Self) { HeapObjectIterator::destroy(&raw mut (*this).heap_iterator); }
}

impl rt::Destroy for CombinedHeapObjectIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CombinedHeapObjectIterator) { CombinedHeapObjectIterator::destroy(this) }
}

#[inline]
pub unsafe fn is_valid_heap_object(heap: *mut Heap, object: TaggedHeapObject) -> bool {
    ReadOnlyHeap::contains_heap_object(object)
        || Heap::contains(heap, object)
        || Heap::shared_heap_contains(heap, object)
}

impl CombinedHeapObjectIterator {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, filtering: HeapObjectsFiltering) {
        HeapObjectIterator::construct(&raw mut (*this).heap_iterator, heap, filtering);
        ReadOnlyHeapObjectIterator::construct(
            &raw mut (*this).ro_heap_iterator,
            Isolate::read_only_heap(Heap::isolate(heap)),
        );
    }
}

pub trait Next: Sized {
    unsafe fn next(this: *mut Self) -> TaggedHeapObject;
}

impl CombinedHeapObjectIterator {
    pub unsafe fn next(this: *mut Self) -> TaggedHeapObject {
        let object = ReadOnlyHeapObjectIterator::next(&raw mut (*this).ro_heap_iterator);
        if !object.is_null() {
            return object;
        }
        HeapObjectIterator::next(&raw mut (*this).heap_iterator)
    }
}

impl Next for CombinedHeapObjectIterator {
    #[inline(always)]
    unsafe fn next(this: *mut Self) -> TaggedHeapObject { CombinedHeapObjectIterator::next(this) }
}
