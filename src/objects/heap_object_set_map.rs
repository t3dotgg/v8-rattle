// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/heap-object-set-map-inl.h

use crate::src::common::code_memory_access::WritableFreeSpace;
use crate::src::common::globals::{
    AllocationType, RelaxedStoreTag, ReleaseStoreTag, allocation_type, kRelaxedStore, kReleaseStore,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, HeapObject_VerificationMode, heap_object_emit_write_barrier,
    heap_object_verification_mode,
};
use crate::src::objects::map_word::MapWord;
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Map, Tagged_ReadOnly_Map};
use crate::src::objects::tagged_field::{TaggedField_MapWord, TaggedMember_Map};
use crate::src::roots::roots::ReadOnlyRoots;

impl HeapObject {
    #[inline]
    pub unsafe fn set_map(this: *mut Self, isolate: *mut Isolate, value: Tagged_Map) {
        Self::set_map_0_RelaxedStoreTag_Isolate(
            this,
            isolate,
            value,
            kRelaxedStore,
            heap_object_verification_mode::kPotentialLayoutChange,
        );
    }

    #[inline]
    pub unsafe fn set_map_Isolate(this: *mut Self, isolate: *mut Isolate, value: Tagged_Map, tag: ReleaseStoreTag) {
        Self::set_map_0_ReleaseStoreTag_Isolate(
            this,
            isolate,
            value,
            kReleaseStore,
            heap_object_verification_mode::kPotentialLayoutChange,
        );
    }

    #[inline]
    pub unsafe fn set_map_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        value: Tagged_Map,
        tag: ReleaseStoreTag,
    ) {
        Self::set_map_0_ReleaseStoreTag_LocalIsolate(
            this,
            isolate,
            value,
            kReleaseStore,
            heap_object_verification_mode::kPotentialLayoutChange,
        );
    }

    #[inline]
    pub unsafe fn set_map_safe_transition_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        value: Tagged_Map,
        tag: ReleaseStoreTag,
    ) {
        Self::set_map_0_ReleaseStoreTag_Isolate(
            this,
            isolate,
            value,
            kReleaseStore,
            heap_object_verification_mode::kSafeMapTransition,
        );
    }

    #[inline]
    pub unsafe fn set_map_safe_transition_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        value: Tagged_Map,
        tag: ReleaseStoreTag,
    ) {
        Self::set_map_0_ReleaseStoreTag_LocalIsolate(
            this,
            isolate,
            value,
            kReleaseStore,
            heap_object_verification_mode::kSafeMapTransition,
        );
    }

    #[inline]
    pub unsafe fn set_map_safe_transition_no_write_barrier(
        this: *mut Self,
        isolate: *mut Isolate,
        value: Tagged_Map,
        tag: RelaxedStoreTag,
    ) {
        Self::set_map_1_RelaxedStoreTag_Isolate(
            this,
            isolate,
            value,
            kRelaxedStore,
            heap_object_verification_mode::kSafeMapTransition,
        );
    }

    // Unsafe accessor omitting write barrier.
    #[inline]
    pub unsafe fn set_map_no_write_barrier(
        this: *mut Self,
        isolate: *mut Isolate,
        value: Tagged_Map,
        tag: RelaxedStoreTag,
    ) {
        Self::set_map_1_RelaxedStoreTag_Isolate(
            this,
            isolate,
            value,
            kRelaxedStore,
            heap_object_verification_mode::kPotentialLayoutChange,
        );
    }

    #[inline(always)]
    pub unsafe fn set_map_1_RelaxedStoreTag_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        value: Tagged_Map,
        order: RelaxedStoreTag,
        mode: HeapObject_VerificationMode,
    ) {
        if FlagValues::verify_heap.to_bool() {
            if mode == heap_object_verification_mode::kSafeMapTransition {}
        }
        Self::set_map_word(this, value, order);
        Heap::NotifyObjectLayoutChangeDone(Tagged_HeapObject::new_HeapObject_ptr(this));
        if 1 == heap_object_emit_write_barrier::kYes {
            WriteBarrier::ForValue_Map_CompressedMaybeObjectSlot(
                this,
                CompressedMaybeObjectSlot::new_CompressedObjectSlot(Self::map_slot(this).base),
                value,
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn set_map_0_RelaxedStoreTag_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        value: Tagged_Map,
        order: RelaxedStoreTag,
        mode: HeapObject_VerificationMode,
    ) {
        if FlagValues::verify_heap.to_bool() {
            if mode == heap_object_verification_mode::kSafeMapTransition {}
        }
        Self::set_map_word(this, value, order);
        Heap::NotifyObjectLayoutChangeDone(Tagged_HeapObject::new_HeapObject_ptr(this));
        if 0 == heap_object_emit_write_barrier::kYes {
            WriteBarrier::ForValue_Map_CompressedMaybeObjectSlot(
                this,
                CompressedMaybeObjectSlot::new_CompressedObjectSlot(Self::map_slot(this).base),
                value,
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn set_map_0_ReleaseStoreTag_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        value: Tagged_Map,
        order: ReleaseStoreTag,
        mode: HeapObject_VerificationMode,
    ) {
        if FlagValues::verify_heap.to_bool() {
            if mode == heap_object_verification_mode::kSafeMapTransition {}
        }
        Self::set_map_word_ReleaseStoreTag(this, value, order);
        Heap::NotifyObjectLayoutChangeDone(Tagged_HeapObject::new_HeapObject_ptr(this));
        if 0 == heap_object_emit_write_barrier::kYes {
            WriteBarrier::ForValue_Map_CompressedMaybeObjectSlot(
                this,
                CompressedMaybeObjectSlot::new_CompressedObjectSlot(Self::map_slot(this).base),
                value,
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn set_map_0_ReleaseStoreTag_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        value: Tagged_Map,
        order: ReleaseStoreTag,
        mode: HeapObject_VerificationMode,
    ) {
        if FlagValues::verify_heap.to_bool() {
            if mode == heap_object_verification_mode::kSafeMapTransition {}
        }
        Self::set_map_word_ReleaseStoreTag(this, value, order);
        Heap::NotifyObjectLayoutChangeDone(Tagged_HeapObject::new_HeapObject_ptr(this));
        if 0 == heap_object_emit_write_barrier::kYes {
            WriteBarrier::ForValue_Map_CompressedMaybeObjectSlot(
                this,
                CompressedMaybeObjectSlot::new_CompressedObjectSlot(Self::map_slot(this).base),
                value,
                UPDATE_WRITE_BARRIER,
            );
        }
    }
}

impl AllocationWitness {
    // static
    #[inline]
    pub unsafe fn WriteBarrierModeForAllocation(
        object: Tagged_HeapObject,
        allocation: AllocationType,
    ) -> WriteBarrierMode {
        if FlagValues::disable_write_barriers.to_bool() {
            return SKIP_WRITE_BARRIER;
        }
        if allocation == allocation_type::kReadOnly {
            return SKIP_WRITE_BARRIER;
        }
        if allocation == allocation_type::kYoung && !FlagValues::single_generation.value() {
            return SKIP_WRITE_BARRIER;
        }
        UPDATE_WRITE_BARRIER
    }

    #[inline]
    pub unsafe fn new(object: Tagged_HeapObject, roots: ReadOnlyRoots, allocation: AllocationType) -> Self {
        Self::new_WriteBarrierMode(object, roots, Self::WriteBarrierModeForAllocation(object, allocation))
    }

    #[inline]
    pub unsafe fn new_WriteBarrierMode(
        object: Tagged_HeapObject,
        roots: ReadOnlyRoots,
        write_barrier_mode: WriteBarrierMode,
    ) -> Self {
        Self { object_: object, roots_: roots, write_barrier_mode_: write_barrier_mode }
    }
}

impl HeapObject {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, map: Tagged_ReadOnly_Map) {
        (*this).map_ = TaggedMember_Map::new();
        Self::set_map_after_allocation_Isolate(
            this,
            std::ptr::null_mut::<Isolate>(),
            Tagged_Map::new_ReadOnly_Map(map),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn ctor_AllocationWitness_ref(this: *mut Self, witness: *const AllocationWitness, map: Tagged_Map) {
        (*this).map_ = TaggedMember_Map::new();
        Self::set_map_after_allocation_Isolate(
            this,
            std::ptr::null_mut::<Isolate>(),
            map,
            AllocationWitness::write_barrier_mode(witness),
        );
    }
}

impl PrimitiveHeapObject {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, map: Tagged_ReadOnly_Map) { HeapObject::ctor(this as *mut HeapObject, map); }
}

impl HeapObject {
    #[inline]
    pub unsafe fn set_map_after_allocation_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        value: Tagged_Map,
        mode: WriteBarrierMode,
    ) {
        Self::set_map_word(this, value, kRelaxedStore);
        if mode as i32 != SKIP_WRITE_BARRIER as i32 {
            WriteBarrier::ForValue_Map_CompressedMaybeObjectSlot(
                this,
                CompressedMaybeObjectSlot::new_CompressedObjectSlot(Self::map_slot(this).base),
                value,
                mode,
            );
        }
    }

    #[inline]
    pub unsafe fn set_map_after_allocation_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        value: Tagged_Map,
        mode: WriteBarrierMode,
    ) {
        Self::set_map_word(this, value, kRelaxedStore);
        if mode as i32 != SKIP_WRITE_BARRIER as i32 {
            WriteBarrier::ForValue_Map_CompressedMaybeObjectSlot(
                this,
                CompressedMaybeObjectSlot::new_CompressedObjectSlot(Self::map_slot(this).base),
                value,
                mode,
            );
        }
    }

    // static
    #[inline]
    pub unsafe fn SetFillerMap(writable_space: *const WritableFreeSpace, value: Tagged_Map) {
        WritableFreeSpace::WriteHeaderSlot_Map_0(writable_space, value, kRelaxedStore);
    }

    #[inline]
    pub unsafe fn map_slot(this: *const Self) -> CompressedObjectSlot {
        CompressedObjectSlot::new(TaggedField_MapWord::address(Tagged_HeapObject::new_HeapObject_ptr(this), 0))
    }

    #[inline]
    pub unsafe fn set_map_word(this: *mut Self, map: Tagged_Map, p2: RelaxedStoreTag) {
        TaggedField_MapWord::Relaxed_Store_Map_Word(Tagged_HeapObject::new_HeapObject_ptr(this), MapWord::FromMap(map));
    }

    #[inline]
    pub unsafe fn set_map_word_forwarded(this: *mut Self, target_object: Tagged_HeapObject, p2: RelaxedStoreTag) {
        TaggedField_MapWord::Relaxed_Store_Map_Word(
            Tagged_HeapObject::new_HeapObject_ptr(this),
            MapWord::FromForwardingAddress(Tagged_HeapObject::new_HeapObject_ptr(this), target_object),
        );
    }

    #[inline]
    pub unsafe fn set_map_word_ReleaseStoreTag(this: *mut Self, map: Tagged_Map, p2: ReleaseStoreTag) {
        TaggedField_MapWord::Release_Store_Map_Word(Tagged_HeapObject::new_HeapObject_ptr(this), MapWord::FromMap(map));
    }

    #[inline]
    pub unsafe fn relaxed_compare_and_swap_map_word_forwarded(
        this: *mut Self,
        old_map_word: MapWord,
        new_target_object: Tagged_HeapObject,
    ) -> bool {
        let result = TaggedField_MapWord::Relaxed_CompareAndSwap(
            Tagged_HeapObject::new_HeapObject_ptr(this),
            old_map_word,
            MapWord::FromForwardingAddress(Tagged_HeapObject::new_HeapObject_ptr(this), new_target_object),
        );
        result == old_map_word.ptr() as u32
    }
}
