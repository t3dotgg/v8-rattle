// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/isolate-utils-inl.h

use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::tagged::Tagged_HeapObject;

// Include the non-inl header before the rest of the headers.

/// Returns true if it succeeded to obtain isolate from given object.
/// If it fails then the object is definitely a read-only object but it may also
/// succeed for read only objects if pointer compression is enabled.
#[inline(always)]
pub unsafe fn GetIsolateFromHeapObject(object: Tagged_HeapObject, isolate: *mut *mut Isolate) -> bool {
    let chunk = MemoryChunk::FromHeapObject_HeapObject(object);
    if MemoryChunk::InReadOnlySpace(chunk) {
        *isolate = std::ptr::null_mut::<Isolate>();
        return false;
    }
    *isolate = Isolate::FromHeap(BasePage::heap(MemoryChunk::Metadata(chunk)));
    true
}
