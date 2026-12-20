// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/heap-object-set-map-inl.h

use std::ptr;
use crate::src::common::code_memory_access::WritableFreeSpace;
use crate::src::common::globals::{AllocationType, RELAXED_STORE, RELEASE_STORE, RelaxedStoreTag, ReleaseStoreTag};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::heap_object::{AllocationWitness, EmitWriteBarrier, HeapObject, VerificationMode};
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedHeapObject, TaggedReadOnly};
use crate::src::objects::tagged_field::{TaggedField, TaggedMember};
use crate::src::roots::roots::ReadOnlyRoots;

impl HeapObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn set_map(this: *mut Self, isolate: *mut Isolate, value: Tagged<Map>) {
        Self::set_map_isolate_order::<{ EmitWriteBarrier::Yes as i32 }, _, _>(
            this,
            isolate,
            value,
            RELAXED_STORE,
            VerificationMode::PotentialLayoutChange,
        );
    }

    #[inline]
    pub unsafe fn set_map_isolate<IsolateT: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        value: Tagged<Map>,
        tag: ReleaseStoreTag,
    ) {
        Self::set_map_isolate_order::<{ EmitWriteBarrier::Yes as i32 }, _, _>(
            this,
            isolate,
            value,
            RELEASE_STORE,
            VerificationMode::PotentialLayoutChange,
        );
    }

    #[inline]
    pub unsafe fn set_map_safe_transition<IsolateT: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        value: Tagged<Map>,
        tag: ReleaseStoreTag,
    ) {
        Self::set_map_isolate_order::<{ EmitWriteBarrier::Yes as i32 }, _, _>(
            this,
            isolate,
            value,
            RELEASE_STORE,
            VerificationMode::SafeMapTransition,
        );
    }

    #[inline(always)]
    pub unsafe fn set_map_isolate_order<const EMIT_WRITE_BARRIER: i32, MemoryOrder: Copy, IsolateT: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        value: Tagged<Map>,
        order: MemoryOrder,
        mode: VerificationMode,
    ) where
        Self: SetMapWord<MemoryOrder>,
    {
        // In {WasmGraphBuilder::set_map} and {WasmGraphBuilder::load_map}, we treat
        // maps as immutable. Therefore we are not allowed to mutate them here.
        // DCHECK(!is_wasm_struct_map(value) && !is_wasm_array_map(value) && !is_wasm_custom_map_map(value));
        // DCHECK_EQ(mode, VerificationMode::PotentialLayoutChange);
        FlagValues::VERIFY_HEAP.to_value();
        <Self as SetMapWord<MemoryOrder>>::set_map_word(this, value, order);
        Heap::notify_object_layout_change_done(TaggedHeapObject::from_heap_object(this));
        if EMIT_WRITE_BARRIER == EmitWriteBarrier::Yes as i32 {
            WriteBarrier::for_value_ptr_compressed_maybe_object_slot(
                this,
                CompressedMaybeObjectSlot::from_slot_base(Self::map_slot(this).base),
                value,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // DCHECK_EQ(emit_write_barrier, EmitWriteBarrier::No);
        }
    }

    /// Initialize the map immediately after the object is allocated.
    /// Do not use this outside Heap.
    #[inline]
    pub unsafe fn set_map_after_allocation<IsolateT: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        value: Tagged<Map>,
        mode: WriteBarrierMode,
    ) {
        Self::set_map_word(this, value, RELAXED_STORE);
        if !matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            // DCHECK(!value.is_null());
            WriteBarrier::for_value_ptr_compressed_maybe_object_slot(
                this,
                CompressedMaybeObjectSlot::from_slot_base(Self::map_slot(this).base),
                value,
                mode,
            );
        }
    }

    #[inline]
    pub unsafe fn set_map_safe_transition_no_write_barrier(this: *mut Self, isolate: *mut Isolate, value: Tagged<Map>) {
        Self::set_map_isolate_order::<{ EmitWriteBarrier::No as i32 }, _, _>(
            this,
            isolate,
            value,
            RELAXED_STORE,
            VerificationMode::SafeMapTransition,
        );
    }

    /// The no-write-barrier version.  This is OK if the object is white and in
    /// new space, or if the value is an immortal immutable object, like the maps
    /// of primitive (non-JS) objects like strings, heap numbers etc.
    /// Unsafe accessor omitting write barrier.
    #[inline]
    pub unsafe fn set_map_no_write_barrier(this: *mut Self, isolate: *mut Isolate, value: Tagged<Map>) {
        Self::set_map_isolate_order::<{ EmitWriteBarrier::No as i32 }, _, _>(
            this,
            isolate,
            value,
            RELAXED_STORE,
            VerificationMode::PotentialLayoutChange,
        );
    }
}

pub trait SetMapWord<T>: Sized {
    unsafe fn set_map_word(this: *mut HeapObject, map: Tagged<Map>, p2: T);
}

impl AllocationWitness {
    #[inline]
    pub unsafe fn write_barrier_mode_for_allocation(
        object: TaggedHeapObject,
        allocation: AllocationType,
    ) -> WriteBarrierMode {
        if FlagValues::DISABLE_WRITE_BARRIERS.to_value() {
            return WriteBarrierMode::SKIP_WRITE_BARRIER;
        }
        if matches!(allocation, AllocationType::ReadOnly) {
            return WriteBarrierMode::SKIP_WRITE_BARRIER;
        }
        if matches!(allocation, AllocationType::Young) && !FlagValues::SINGLE_GENERATION.value() {
            return WriteBarrierMode::SKIP_WRITE_BARRIER;
        }
        WriteBarrierMode::UPDATE_WRITE_BARRIER
    }

    #[inline]
    pub unsafe fn new(object: TaggedHeapObject, roots: ReadOnlyRoots, allocation: AllocationType) -> Self {
        Self::with_write_barrier_mode(object, roots, Self::write_barrier_mode_for_allocation(object, allocation))
    }

    #[inline]
    pub unsafe fn with_write_barrier_mode(
        object: TaggedHeapObject,
        roots: ReadOnlyRoots,
        write_barrier_mode: WriteBarrierMode,
    ) -> Self {
        Self { object, roots, write_barrier_mode }
    }
}

impl HeapObject {
    #[inline]
    pub unsafe fn construct(this: *mut Self, map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>) {
        (*this).map = TaggedMember::new();
        rt::dcheck!(!map.base.base.is_null());
        Self::set_map_after_allocation::<Isolate>(
            this,
            ptr::null_mut(),
            Tagged::from_tagged_read_only(map),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn construct_with_witness(this: *mut Self, witness: *const AllocationWitness, map: Tagged<Map>) {
        (*this).map = TaggedMember::new();
        rt::dcheck!(AllocationWitness::object(witness) == this);
        rt::dcheck!(!map.base.is_null());
        Self::set_map_after_allocation::<Isolate>(
            this,
            ptr::null_mut(),
            map,
            AllocationWitness::write_barrier_mode(witness),
        );
    }
}

impl PrimitiveHeapObject {
    #[inline]
    pub unsafe fn construct(this: *mut Self, map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>) {
        HeapObject::construct(this as *mut HeapObject, map);
    }
}

impl HeapObject {
    #[inline]
    pub unsafe fn set_filler_map(writable_space: *const WritableFreeSpace, value: Tagged<Map>) {
        WritableFreeSpace::write_header_slot_map(writable_space, value, RELAXED_STORE);
    }

    #[inline]
    pub unsafe fn map_slot(this: *const Self) -> CompressedObjectSlot {
        CompressedObjectSlot::new(<TaggedField<MapWord>>::address(TaggedHeapObject::from_heap_object(this), 0))
    }

    #[inline]
    pub unsafe fn set_map_word(this: *mut Self, map: Tagged<Map>, p2: RelaxedStoreTag) {
        <TaggedField<MapWord>>::relaxed_store_map_word(
            TaggedHeapObject::from_heap_object(this),
            MapWord::from_map(map),
        );
    }
}

rt::forward!(HeapObject as SetMapWord<RelaxedStoreTag>: set_map_word(this: *mut Self, map: Tagged<Map>, p2: RelaxedStoreTag) = Self::set_map_word);

impl HeapObject {
    #[inline]
    pub unsafe fn set_map_word_forwarded(this: *mut Self, target_object: TaggedHeapObject, p2: RelaxedStoreTag) {
        <TaggedField<MapWord>>::relaxed_store_map_word(
            TaggedHeapObject::from_heap_object(this),
            MapWord::from_forwarding_address(TaggedHeapObject::from_heap_object(this), target_object),
        );
    }

    #[inline]
    pub unsafe fn set_map_word_release_store_tag(this: *mut Self, map: Tagged<Map>, p2: ReleaseStoreTag) {
        <TaggedField<MapWord>>::release_store_map_word(
            TaggedHeapObject::from_heap_object(this),
            MapWord::from_map(map),
        );
    }
}

rt::forward!(HeapObject as SetMapWord<ReleaseStoreTag>: set_map_word(this: *mut Self, map: Tagged<Map>, p2: ReleaseStoreTag) = Self::set_map_word_release_store_tag);

impl HeapObject {
    /// Compare-and-swaps map word using relaxed store, returns true if the map
    /// word was actually swapped.
    #[inline]
    pub unsafe fn relaxed_compare_and_swap_map_word_forwarded(
        this: *mut Self,
        old_map_word: MapWord,
        new_target_object: TaggedHeapObject,
    ) -> bool {
        let result = <TaggedField<MapWord>>::relaxed_compare_and_swap(
            TaggedHeapObject::from_heap_object(this),
            old_map_word,
            MapWord::from_forwarding_address(TaggedHeapObject::from_heap_object(this), new_target_object),
        );
        result == old_map_word.ptr() as u32
    }
}
