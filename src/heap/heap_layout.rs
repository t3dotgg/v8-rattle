// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-layout-inl.h, src/heap/heap-layout.cc, src/heap/heap-layout.h

use crate::src::base::logging::check;
use crate::src::common::globals::{AllocationSpace, HeapObjectReferenceType, RELAXED_LOAD};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::marking::{MarkBit, MarkingBitmap};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::objects::casting::{CastTraitsReadOnly, cast};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{ReadOnly, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;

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

impl HeapLayout {
    // Include the non-inl header before the rest of the headers.

    /// Returns whether `object` is part of a read-only space.
    #[inline(always)]
    pub unsafe fn in_read_only_space(object: TaggedHeapObject) -> bool {
        MemoryChunk::in_read_only_space(MemoryChunk::from_heap_object_heap_object(object))
    }
}

impl<T: Copy> CastTraitsReadOnly<ReadOnly<T>> {
    #[inline]
    pub unsafe fn allow_from_heap_object<U: Copy>(value: TaggedHeapObject) -> bool
    where
        U: AllowFrom<TaggedHeapObject, ()>,
    {
        HeapLayout::in_read_only_space(value) && <U as AllowFrom<TaggedHeapObject, ()>>::allow_from(value)
    }
}

pub trait AllowFrom<T, U>: Sized {
    unsafe fn allow_from(value: T) -> bool;
}

impl<T: Copy, U: Copy> AllowFrom<TaggedHeapObject, U> for CastTraitsReadOnly<ReadOnly<T>>
where
    U: AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        CastTraitsReadOnly::<ReadOnly<T>>::allow_from_heap_object::<U>(value)
    }
}

impl HeapLayout {
    #[inline(always)]
    pub unsafe fn in_young_generation_memory_chunk(chunk: *const MemoryChunk, object: TaggedHeapObject) -> bool {
        let in_young_generation = (*chunk).in_young_generation();
        in_young_generation
    }

    #[inline(always)]
    pub unsafe fn in_young_generation(object: TaggedObject) -> bool {
        if object.base.is_smi() {
            return false;
        }
        Self::in_young_generation_heap_object(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object))
    }

    #[inline(always)]
    pub unsafe fn in_young_generation_maybe_object(
        object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        let mut heap_object = TaggedHeapObject::new();
        object.base.get_heap_object_with_result_weak(&raw mut heap_object)
            && Self::in_young_generation_heap_object(heap_object)
    }

    #[inline(always)]
    pub unsafe fn in_young_generation_heap_object(object: TaggedHeapObject) -> bool {
        Self::in_young_generation_memory_chunk(MemoryChunk::from_heap_object_heap_object(object), object)
    }

    /// Returns whether `object` is in a writable shared space. The is agnostic to
    /// how the shared space itself is managed.
    #[inline(always)]
    pub unsafe fn in_writable_shared_space(object: TaggedHeapObject) -> bool {
        MemoryChunk::in_writable_shared_space(MemoryChunk::from_heap_object_heap_object(object))
    }

    /// Returns whether `object` is in a shared space.
    #[inline(always)]
    pub unsafe fn in_any_shared_space(object: TaggedHeapObject) -> bool {
        if Self::in_read_only_space(object) {
            return true;
        }
        Self::in_writable_shared_space(object)
    }

    /// Returns whether `object` is allocated in a large space which could be
    /// either young or old generation large space.
    #[inline(always)]
    pub unsafe fn in_any_large_space(object: TaggedHeapObject) -> bool {
        MemoryChunk::is_large_page(MemoryChunk::from_heap_object_heap_object(object))
    }
}

impl TrustedHeapLayout {
    /// Returns whether `object` is in code space. Note that there's various kinds
    /// of different code spaces (regular, external, large object) which are all
    /// covered by this check.
    #[inline(always)]
    pub unsafe fn in_code_space(object: TaggedHeapObject) -> bool {
        BasePage::is_executable(MemoryChunk::metadata_no_isolate_check_mut(MemoryChunk::from_heap_object_heap_object(
            object,
        )))
    }

    /// Returns whether `object` is allocated in trusted space. See
    /// src/sandbox/GLOSSARY.md for details.
    #[inline(always)]
    pub unsafe fn in_trusted_space(object: TaggedHeapObject) -> bool {
        BasePage::is_trusted(MemoryChunk::metadata_no_isolate_check_mut(MemoryChunk::from_heap_object_heap_object(
            object,
        )))
    }

    /// Returns whether `object` is allocated on a black page (during
    /// incremental/concurrent marking).
    #[inline(always)]
    pub unsafe fn in_black_allocated_page(object: TaggedHeapObject) -> bool {
        BasePage::is_black_allocated(MemoryChunk::metadata(MemoryChunk::from_heap_object_heap_object(object)))
    }

    /// Returns whether `object` is in the young generation.
    #[inline(always)]
    pub unsafe fn in_young_generation(object: TaggedHeapObject) -> bool {
        let owner_identity = BasePage::owner_identity(BasePage::from_heap_object(object));
        matches!(owner_identity, AllocationSpace::NEW_SPACE | AllocationSpace::NEW_LO_SPACE)
    }
}

impl HeapLayout {
    /// TODO(333906585): Due to cyclic dependency, we cannot pull in marking-inl.h
    /// here. Fix it and make the call inlined.
    pub unsafe fn in_young_generation_for_sticky_markbits(chunk: *const MemoryChunk, object: TaggedHeapObject) -> bool {
        check!(FlagValues::STICKY_MARK_BITS.value(), c"v8_flags.sticky_mark_bits.value()");
        !(*chunk).is_only_old_or_major_marking_on()
            && !MarkBit::get_atomic(&MarkingBitmap::mark_bit_from_address_isolate(Isolate::Current(), object.address()))
    }
}

impl TrustedHeapLayout {
    pub unsafe fn in_young_generation_for_sticky_markbits(object: TaggedHeapObject) -> bool {
        check!(FlagValues::STICKY_MARK_BITS.value(), c"v8_flags.sticky_mark_bits.value()");
        let isolate = Isolate::Current();
        let page = MutablePage::from_heap_object(isolate, object);
        !MutablePage::is_only_old_or_major_marking_on(page)
            && !MarkBit::get_atomic(&MarkingBitmap::mark_bit_from_address_isolate_marking_bitmap(
                isolate,
                MutablePage::marking_bitmap_mut(page),
                object.address(),
            ))
    }
}

impl HeapLayout {
    pub unsafe fn check_young_generation_consistency(chunk: *const MemoryChunk) {}

    pub unsafe fn is_self_forwarded(object: TaggedHeapObject) -> bool {
        Self::is_self_forwarded_with_map_word(object, HeapObject::map_word(object.arrow(), RELAXED_LOAD))
    }

    pub unsafe fn is_self_forwarded_with_map_word(object: TaggedHeapObject, map_word: MapWord) -> bool {
        map_word.eq(MapWord::from_forwarding_address(object, object))
    }

    pub unsafe fn is_forwarded_pointer_to(src: TaggedHeapObject, dest: TaggedHeapObject) -> bool {
        HeapObject::map_word(src.arrow(), RELAXED_LOAD).to_forwarding_address(src).base.eq(dest.base)
    }
}
