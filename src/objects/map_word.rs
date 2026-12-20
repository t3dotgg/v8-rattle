// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/map-word-inl.h, src/objects/map-word.h

use crate::include::v8_internal::{kSmiTag, kSmiTagMask};
use crate::src::common::globals::{kObjectAlignment, kObjectAlignmentBits};
use crate::src::objects::casting::internal_UncheckedCast_Tagged_Object_244_56155;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};

impl MapWord {
    // Normal state: the map word contains a map pointer.

    // Include the non-inl header before the rest of the headers.

    /// Create a map word from a map pointer.
    #[inline]
    pub unsafe fn FromMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> Self { Self::new(map.base.base.ptr()) }

    /// View this map word as a map pointer.
    #[inline]
    pub unsafe fn ToMap(self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_UncheckedCast_Tagged_Object_244_56155::<Map>(Tagged_Object::new_usize(self.value_))
    }

    // Scavenge collection: the map word of live objects in the from space
    // contains a forwarding address (a heap object pointer in the to space).

    /// True if this map word is a forwarding address for a scavenge
    /// collection.  Only valid during a scavenge collection (specifically,
    /// when all map words are heap object pointers, i.e. not during a full GC).
    #[inline]
    pub unsafe fn IsForwardingAddress(self) -> bool {
        // When external code space is enabled forwarding pointers are encoded as
        // Smi representing a diff from the source object address in kObjectAlignment
        // chunks.
        (self.value_ as u32 as isize & kSmiTagMask) == kSmiTag as isize
    }

    /// Create a map word from a forwarding address.
    #[inline]
    pub unsafe fn FromForwardingAddress(map_word_host: Tagged_HeapObject, object: Tagged_HeapObject) -> Self {
        // When external code space is enabled forwarding pointers are encoded as
        // Smi representing a diff from the source object address in kObjectAlignment
        // chunks.
        let diff = object.base.ptr().wrapping_sub(map_word_host.base.ptr()) as isize;
        let map_word = Self::new(Smi::FromIntptr(diff.wrapping_shr(kObjectAlignmentBits as u32)).base.ptr());
        map_word
    }

    /// View this map word as a forwarding address.
    #[inline]
    pub unsafe fn ToForwardingAddress(self, map_word_host: Tagged_HeapObject) -> Tagged_HeapObject {
        // When the sandbox or the external code space is enabled, forwarding
        // pointers are encoded as Smi representing a diff from the source object
        // address in kObjectAlignment chunks. This is required as we are using
        // multiple pointer compression cages in these scenarios.
        let diff = (Tagged_Smi::new_usize(self.value_).value() as isize).wrapping_mul(kObjectAlignment);
        let address = map_word_host.address().wrapping_add(diff as usize);
        HeapObject::FromAddress(address)
    }
}

/// Heap objects typically have a map pointer in their first word.  However,
/// during GC other data (e.g. mark bits, forwarding addresses) is sometimes
/// encoded in the first word.  The class MapWord is an abstraction of the
/// value in a heap object's first word.
///
/// When external code space is enabled forwarding pointers are encoded as
/// Smi values representing a diff from the source or map word host object
/// address in kObjectAlignment chunks. Such a representation has the following
/// properties:
/// a) it can hold both positive an negative diffs for full pointer compression
///    cage size (HeapObject address has only valuable 30 bits while Smis have
///    31 bits),
/// b) it's independent of the pointer compression base and pointer compression
///    scheme.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapWord {
    pub value_: usize,
}

impl MapWord {
    #[inline]
    pub unsafe fn ptr(self) -> usize { self.value_ }

    /// When pointer compression is enabled, MapWord is uniquely identified by
    /// the lower 32 bits. On the other hand full-value comparison is not correct
    /// because map word in a forwarding state might have corrupted upper part.
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr() as u32 == other.ptr() as u32 }

    #[inline]
    pub unsafe fn new(value: usize) -> Self { Self { value_: value } }
}
