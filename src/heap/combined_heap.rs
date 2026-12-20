// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/combined-heap.cc, src/heap/combined-heap.h

use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::{Heap, HeapObjectIterator, HeapObjectIterator_HeapObjectsFiltering};
use crate::src::heap::read_only_heap::{ReadOnlyHeap, ReadOnlyHeapObjectIterator};
use crate::src::objects::tagged::Tagged_HeapObject;

impl CombinedHeapObjectIterator {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, filtering: HeapObjectIterator_HeapObjectsFiltering) {
        HeapObjectIterator::ctor(&raw mut (*this).heap_iterator_, heap, filtering);
        ReadOnlyHeapObjectIterator::ctor(
            &raw mut (*this).ro_heap_iterator_,
            Isolate::read_only_heap(Heap::isolate(heap)),
        );
    }

    pub unsafe fn Next(this: *mut Self) -> Tagged_HeapObject {
        let object = ReadOnlyHeapObjectIterator::Next(&raw mut (*this).ro_heap_iterator_);
        if !object.is_null() {
            return object;
        }
        HeapObjectIterator::Next(&raw mut (*this).heap_iterator_)
    }
}

/// This class allows iteration over the entire heap (Heap and ReadOnlyHeap). It
/// uses the HeapObjectIterator to iterate over non-read-only objects and accepts
/// the same filtering option.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombinedHeapObjectIterator {
    pub heap_iterator_: HeapObjectIterator,
    pub ro_heap_iterator_: ReadOnlyHeapObjectIterator,
}

impl rt::Destroy for CombinedHeapObjectIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CombinedHeapObjectIterator) { CombinedHeapObjectIterator::dtor(this) }
}

impl CombinedHeapObjectIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapObjectIterator::dtor(&raw mut (*this).heap_iterator_); }
}

#[inline]
pub unsafe fn IsValidHeapObject(heap: *mut Heap, object: Tagged_HeapObject) -> bool {
    ReadOnlyHeap::Contains_Tagged_HeapObject(object)
        || Heap::Contains(heap, object)
        || Heap::SharedHeapContains(heap, object)
}
