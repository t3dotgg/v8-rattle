// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-chunk.h

use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::tagged::{Tagged_BytecodeArray, Tagged_FixedArray, Tagged_TrustedByteArray};

impl MemoryChunk {
    #[inline(always)]
    pub unsafe fn FromHeapObject_BytecodeArray(object: Tagged_BytecodeArray) -> *mut Self {
        Self::FromAddress(object.base.base.ptr())
    }

    #[inline(always)]
    pub unsafe fn FromHeapObject_FixedArray(object: Tagged_FixedArray) -> *mut Self {
        Self::FromAddress(object.base.base.ptr())
    }

    #[inline(always)]
    pub unsafe fn FromHeapObject_TrustedByteArray(object: Tagged_TrustedByteArray) -> *mut Self {
        Self::FromAddress(object.base.base.ptr())
    }
}
