// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/map-word-inl.h, src/objects/map-word.h

use crate::src::common::globals::{OBJECT_ALIGNMENT, OBJECT_ALIGNMENT_BITS, has_smi_tag};
use crate::src::objects::casting::unchecked_cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;
#[cfg(feature = "dchecks")]
use crate::{src::copies::base::macros::is_aligned_isize_isize};

/// Heap objects typically have a map pointer in their first word.  However,
/// during GC other data (e.g. mark bits, forwarding addresses) is sometimes
/// encoded in the first word.  The class MapWord is an abstraction of the
/// value in a heap object's first word.
///
/// When external code space is enabled forwarding pointers are encoded as
/// Smi values representing a diff from the source or map word host object
/// address in OBJECT_ALIGNMENT chunks. Such a representation has the following
/// properties:
/// a) it can hold both positive an negative diffs for full pointer compression
///    cage size (HeapObject address has only valuable 30 bits while Smis have
///    31 bits),
/// b) it's independent of the pointer compression base and pointer compression
///    scheme.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapWord {
    pub value: usize,
}

impl MapWord {
    #[inline]
    pub unsafe fn ptr(self) -> usize { self.value }

    /// When pointer compression is enabled, MapWord is uniquely identified by
    /// the lower 32 bits. On the other hand full-value comparison is not correct
    /// because map word in a forwarding state might have corrupted upper part.
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.ptr() as u32 == other.ptr() as u32 }

    #[inline]
    pub unsafe fn new(value: usize) -> Self { Self { value } }

    // Normal state: the map word contains a map pointer.

    // Include the non-inl header before the rest of the headers.

    /// Create a map word from a map pointer.
    #[inline]
    // DCHECK(map.is_null() || !MapWord::IsPacked(map.ptr()));
    pub unsafe fn from_map(map: Tagged<Map>) -> Self { Self::new(map.base.base.ptr()) }

    /// View this map word as a map pointer.
    #[inline]
    pub unsafe fn to_map(self) -> Tagged<Map> { unchecked_cast(TaggedObject::with_usize(self.value)) }

    // Scavenge collection: the map word of live objects in the from space
    // contains a forwarding address (a heap object pointer in the to space).

    /// True if this map word is a forwarding address for a scavenge
    /// collection.  Only valid during a scavenge collection (specifically,
    /// when all map words are heap object pointers, i.e. not during a full GC).
    #[inline]
    pub unsafe fn is_forwarding_address(self) -> bool {
        // When external code space is enabled forwarding pointers are encoded as
        // Smi representing a diff from the source object address in OBJECT_ALIGNMENT
        // chunks.
        has_smi_tag!(self.value as u32)
    }

    /// Create a map word from a forwarding address.
    #[inline]
    pub unsafe fn from_forwarding_address(map_word_host: TaggedHeapObject, object: TaggedHeapObject) -> Self {
        // When external code space is enabled forwarding pointers are encoded as
        // Smi representing a diff from the source object address in OBJECT_ALIGNMENT
        // chunks.
        let diff = object.base.ptr().wrapping_sub(map_word_host.base.ptr()) as isize;
        rt::dcheck!(is_aligned_isize_isize(diff, OBJECT_ALIGNMENT));
        let map_word = Self::new(Smi::from_intptr(diff >> OBJECT_ALIGNMENT_BITS).ptr());
        rt::dcheck!(map_word.is_forwarding_address());
        map_word
    }

    /// View this map word as a forwarding address.
    #[inline]
    pub unsafe fn to_forwarding_address(self, map_word_host: TaggedHeapObject) -> TaggedHeapObject {
        rt::dcheck!(self.is_forwarding_address());
        // When the sandbox or the external code space is enabled, forwarding
        // pointers are encoded as Smi representing a diff from the source object
        // address in OBJECT_ALIGNMENT chunks. This is required as we are using
        // multiple pointer compression cages in these scenarios.
        let diff = TaggedSmi::with_ptr(self.value).value() as isize * OBJECT_ALIGNMENT;
        let address = map_word_host.address().wrapping_add(diff as usize);
        HeapObject::from_address(address)
    }
}
