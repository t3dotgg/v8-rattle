// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/isolate-utils-inl.h

use crate::src::execution::isolate::Isolate;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::tagged::TaggedHeapObject;
use rt::{Place as _, Ptr, Text as _};

// Include the non-inl header before the rest of the headers.

/// Returns true if it succeeded to obtain isolate from given object.
/// If it fails then the object is definitely a read-only object but it may also
/// succeed for read only objects if pointer compression is enabled.
#[inline(always)]
pub unsafe fn get_isolate_from_heap_object(object: TaggedHeapObject, isolate: Ptr<Ptr<Isolate>>) -> bool {
    let chunk = MemoryChunk::from_heap_object_heap_object(object);
    if chunk.in_read_only_space() {
        *isolate.m() = Ptr::null();
        return false;
    }
    *isolate.m() = Isolate::from_heap(chunk.metadata().heap());
    true
}
