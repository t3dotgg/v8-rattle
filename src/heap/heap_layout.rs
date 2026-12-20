// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-layout-inl.h, src/heap/heap-layout.cc, src/heap/heap-layout.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{NEW_LO_SPACE, NEW_SPACE, kRelaxedLoad};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::marking::{MarkBit, MarkingBitmap};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::objects::casting::Cast_HeapObject_Object_Tagged;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object};
use crate::src::objects::tagged_impl::TaggedImpl;

impl HeapLayout {
    // Include the non-inl header before the rest of the headers.

    /// Returns whether `object` is part of a read-only space.
    #[inline(always)]
    pub unsafe fn InReadOnlySpace(object: Tagged_HeapObject) -> bool {
        MemoryChunk::InReadOnlySpace(MemoryChunk::FromHeapObject_HeapObject(object))
    }

    #[inline(always)]
    pub unsafe fn InYoungGeneration_MemoryChunk_ptr(chunk: *const MemoryChunk, object: Tagged_HeapObject) -> bool {
        let in_young_generation = (*chunk).InYoungGeneration();
        in_young_generation
    }

    #[inline(always)]
    pub unsafe fn InYoungGeneration(object: Tagged_Object) -> bool {
        if object.base.internal_IsSmi_const_be119() {
            return false;
        }
        Self::InYoungGeneration_Tagged_HeapObject(Cast_HeapObject_Object_Tagged(
            object,
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline(always)]
    pub unsafe fn InYoungGeneration_Tagged_MaybeObject(object: Tagged_MaybeObject) -> bool {
        let mut heap_object = Tagged_HeapObject::new();
        object.base.GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
            &raw mut heap_object,
        ) && Self::InYoungGeneration_Tagged_HeapObject(heap_object)
    }

    #[inline(always)]
    pub unsafe fn InYoungGeneration_Tagged_HeapObject(object: Tagged_HeapObject) -> bool {
        Self::InYoungGeneration_MemoryChunk_ptr(MemoryChunk::FromHeapObject_HeapObject(object), object)
    }

    /// Returns whether `object` is in a writable shared space. The is agnostic to
    /// how the shared space itself is managed.
    #[inline(always)]
    pub unsafe fn InWritableSharedSpace(object: Tagged_HeapObject) -> bool {
        MemoryChunk::InWritableSharedSpace(MemoryChunk::FromHeapObject_HeapObject(object))
    }

    /// Returns whether `object` is in a shared space.
    #[inline(always)]
    pub unsafe fn InAnySharedSpace(object: Tagged_HeapObject) -> bool {
        if Self::InReadOnlySpace(object) {
            return true;
        }
        Self::InWritableSharedSpace(object)
    }

    /// Returns whether `object` is allocated in a large space which could be
    /// either young or old generation large space.
    #[inline(always)]
    pub unsafe fn InAnyLargeSpace(object: Tagged_HeapObject) -> bool {
        MemoryChunk::IsLargePage(MemoryChunk::FromHeapObject_HeapObject(object))
    }
}

impl TrustedHeapLayout {
    /// Returns whether `object` is in code space. Note that there's various kinds
    /// of different code spaces (regular, external, large object) which are all
    /// covered by this check.
    #[inline(always)]
    pub unsafe fn InCodeSpace(object: Tagged_HeapObject) -> bool {
        BasePage::is_executable(MemoryChunk::MetadataNoIsolateCheck(MemoryChunk::FromHeapObject_HeapObject(object)))
    }

    /// Returns whether `object` is allocated in trusted space. See
    /// src/sandbox/GLOSSARY.md for details.
    #[inline(always)]
    pub unsafe fn InTrustedSpace(object: Tagged_HeapObject) -> bool {
        BasePage::is_trusted(MemoryChunk::MetadataNoIsolateCheck(MemoryChunk::FromHeapObject_HeapObject(object)))
    }

    /// Returns whether `object` is allocated on a black page (during
    /// incremental/concurrent marking).
    #[inline(always)]
    pub unsafe fn InBlackAllocatedPage(object: Tagged_HeapObject) -> bool {
        BasePage::is_black_allocated(MemoryChunk::Metadata(MemoryChunk::FromHeapObject_HeapObject(object)))
    }

    /// Returns whether `object` is in the young generation.
    #[inline(always)]
    pub unsafe fn InYoungGeneration(object: Tagged_HeapObject) -> bool {
        let owner_identity = BasePage::owner_identity(BasePage::FromHeapObject(object));
        owner_identity == NEW_SPACE || owner_identity == NEW_LO_SPACE
    }
}

impl HeapLayout {
    /// TODO(333906585): Due to cyclic dependency, we cannot pull in marking-inl.h
    /// here. Fix it and make the call inlined.
    ///
    /// static
    pub unsafe fn InYoungGenerationForStickyMarkbits(chunk: *const MemoryChunk, object: Tagged_HeapObject) -> bool {
        rt::check!(FlagValues::sticky_mark_bits.value(), V8_Fatal, c"v8_flags.sticky_mark_bits.value()");
        !(*chunk).IsOnlyOldOrMajorMarkingOn()
            && !MarkBit::Get_0(&MarkingBitmap::MarkBitFromAddress(Isolate::Current(), object.address()))
    }
}

impl TrustedHeapLayout {
    pub unsafe fn InYoungGenerationForStickyMarkbits(object: Tagged_HeapObject) -> bool {
        rt::check!(FlagValues::sticky_mark_bits.value(), V8_Fatal, c"v8_flags.sticky_mark_bits.value()");
        let isolate = Isolate::Current();
        let page = MutablePage::FromHeapObject(isolate, object);
        !MutablePage::IsOnlyOldOrMajorMarkingOn(page)
            && !MarkBit::Get_0(&MarkingBitmap::MarkBitFromAddress_Isolate_ptr_MarkingBitmap_ptr_usize(
                isolate,
                MutablePage::marking_bitmap(page),
                object.address(),
            ))
    }
}

impl HeapLayout {
    pub unsafe fn CheckYoungGenerationConsistency(chunk: *const MemoryChunk) {}

    pub unsafe fn IsSelfForwarded(object: Tagged_HeapObject) -> bool {
        Self::IsSelfForwarded_MapWord(object, HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad))
    }

    pub unsafe fn IsSelfForwarded_MapWord(object: Tagged_HeapObject, map_word: MapWord) -> bool {
        map_word.op_eq(MapWord::FromForwardingAddress(object, object))
    }

    pub unsafe fn IsForwardedPointerTo(src: Tagged_HeapObject, dest: Tagged_HeapObject) -> bool {
        HeapObject::map_word_RelaxedLoadTag(src.op_arrow(), kRelaxedLoad)
            .ToForwardingAddress(src)
            .base
            .op_eq::<1>(dest.base)
    }
}

/// Checks for heap layouts. The checks generally use Heap infrastructure (heap,
/// space, page, mark bits, etc) and do not rely on instance types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapLayout {
    pub _empty: u8,
}

/// Similar to `HeapLayout` except only using trusted metadata in case of V8
/// sandbox builds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedHeapLayout {
    pub _empty: u8,
}
