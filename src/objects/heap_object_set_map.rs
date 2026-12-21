// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/heap-object-set-map-inl.h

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
use rt::{Place as _, Ptr, Text as _};

impl HeapObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn set_map(&self, isolate: Ptr<Isolate>, value: Tagged<Map>) {
        self.set_map_isolate_order::<{ EmitWriteBarrier::Yes as i32 }, _, _>(
            isolate,
            value,
            RELAXED_STORE,
            VerificationMode::PotentialLayoutChange,
        );
    }

    #[inline]
    pub unsafe fn set_map_isolate<IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
        value: Tagged<Map>,
        tag: ReleaseStoreTag,
    ) {
        self.set_map_isolate_order::<{ EmitWriteBarrier::Yes as i32 }, _, _>(
            isolate,
            value,
            RELEASE_STORE,
            VerificationMode::PotentialLayoutChange,
        );
    }

    #[inline]
    pub unsafe fn set_map_safe_transition<IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
        value: Tagged<Map>,
        tag: ReleaseStoreTag,
    ) {
        self.set_map_isolate_order::<{ EmitWriteBarrier::Yes as i32 }, _, _>(
            isolate,
            value,
            RELEASE_STORE,
            VerificationMode::SafeMapTransition,
        );
    }

    #[inline(always)]
    pub unsafe fn set_map_isolate_order<const EMIT_WRITE_BARRIER: i32, MemoryOrder: Copy, IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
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
        <Self as SetMapWord<MemoryOrder>>::set_map_word(self, value, order);
        Heap::notify_object_layout_change_done(TaggedHeapObject::from_heap_object(self.p()));
        if EMIT_WRITE_BARRIER == EmitWriteBarrier::Yes as i32 {
            WriteBarrier::for_value_ptr_compressed_maybe_object_slot(
                self.p(),
                CompressedMaybeObjectSlot::from_slot_base(self.map_slot().base),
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
        &self,
        isolate: Ptr<IsolateT>,
        value: Tagged<Map>,
        mode: WriteBarrierMode,
    ) {
        self.set_map_word(value, RELAXED_STORE);
        if !matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            // DCHECK(!value.is_null());
            WriteBarrier::for_value_ptr_compressed_maybe_object_slot(
                self.p(),
                CompressedMaybeObjectSlot::from_slot_base(self.map_slot().base),
                value,
                mode,
            );
        }
    }

    #[inline]
    pub unsafe fn set_map_safe_transition_no_write_barrier(&self, isolate: Ptr<Isolate>, value: Tagged<Map>) {
        self.set_map_isolate_order::<{ EmitWriteBarrier::No as i32 }, _, _>(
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
    pub unsafe fn set_map_no_write_barrier(&self, isolate: Ptr<Isolate>, value: Tagged<Map>) {
        self.set_map_isolate_order::<{ EmitWriteBarrier::No as i32 }, _, _>(
            isolate,
            value,
            RELAXED_STORE,
            VerificationMode::PotentialLayoutChange,
        );
    }
}

pub trait SetMapWord<T>: Sized {
    unsafe fn set_map_word(&self, map: Tagged<Map>, p2: T);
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
    pub unsafe fn construct(&self, map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>) {
        self.m().map = <TaggedMember<Map>>::new();
        rt::dcheck!(!map.base.base.is_null());
        self.set_map_after_allocation::<Isolate>(
            Ptr::null(),
            Tagged::from_tagged_read_only(map),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn construct_with_witness(&self, witness: Ptr<AllocationWitness>, map: Tagged<Map>) {
        self.m().map = <TaggedMember<Map>>::new();
        rt::dcheck!(witness.object() == self.p());
        rt::dcheck!(!map.base.is_null());
        self.set_map_after_allocation::<Isolate>(Ptr::null(), map, witness.write_barrier_mode());
    }
}

impl PrimitiveHeapObject {
    #[inline]
    pub unsafe fn construct(&self, map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>) {
        HeapObject::construct(self, map);
    }
}

impl HeapObject {
    #[inline]
    pub unsafe fn set_filler_map(writable_space: Ptr<WritableFreeSpace>, value: Tagged<Map>) {
        writable_space.write_header_slot_map(value, RELAXED_STORE);
    }

    #[inline]
    pub unsafe fn map_slot(&self) -> CompressedObjectSlot {
        CompressedObjectSlot::new(<TaggedField<MapWord>>::address(TaggedHeapObject::from_heap_object(self.p()), 0))
    }

    #[inline]
    pub unsafe fn set_map_word(&self, map: Tagged<Map>, p2: RelaxedStoreTag) {
        <TaggedField<MapWord>>::relaxed_store_map_word(
            TaggedHeapObject::from_heap_object(self.p()),
            MapWord::from_map(map),
        );
    }
}

rt::forward!(HeapObject as SetMapWord<RelaxedStoreTag>: set_map_word(&self, map: Tagged<Map>, p2: RelaxedStoreTag) = Self::set_map_word);

impl HeapObject {
    #[inline]
    pub unsafe fn set_map_word_forwarded(&self, target_object: TaggedHeapObject, p2: RelaxedStoreTag) {
        <TaggedField<MapWord>>::relaxed_store_map_word(
            TaggedHeapObject::from_heap_object(self.p()),
            MapWord::from_forwarding_address(TaggedHeapObject::from_heap_object(self.p()), target_object),
        );
    }

    #[inline]
    pub unsafe fn set_map_word_release_store_tag(&self, map: Tagged<Map>, p2: ReleaseStoreTag) {
        <TaggedField<MapWord>>::release_store_map_word(
            TaggedHeapObject::from_heap_object(self.p()),
            MapWord::from_map(map),
        );
    }
}

rt::forward!(HeapObject as SetMapWord<ReleaseStoreTag>: set_map_word(&self, map: Tagged<Map>, p2: ReleaseStoreTag) = Self::set_map_word_release_store_tag);

impl HeapObject {
    /// Compare-and-swaps map word using relaxed store, returns true if the map
    /// word was actually swapped.
    #[inline]
    pub unsafe fn relaxed_compare_and_swap_map_word_forwarded(
        &self,
        old_map_word: MapWord,
        new_target_object: TaggedHeapObject,
    ) -> bool {
        let result = <TaggedField<MapWord>>::relaxed_compare_and_swap(
            TaggedHeapObject::from_heap_object(self.p()),
            old_map_word,
            MapWord::from_forwarding_address(TaggedHeapObject::from_heap_object(self.p()), new_target_object),
        );
        result == old_map_word.ptr() as u32
    }
}
