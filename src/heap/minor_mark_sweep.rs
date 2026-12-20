// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/minor-mark-sweep-inl.h, src/heap/minor-mark-sweep.cc, src/heap/minor-mark-sweep.h

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::v8_internal::kAnyExternalPointerTagRange;
use crate::include::v8_platform::task_priority;
use crate::include::v8_sandbox::kAnyCppHeapPointer;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_bool_0, __atomic_base_usize_0,
};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__hash_table::__hash_iterator_7535;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_7f51_77f51, make_unique, unique_ptr_8dff, unique_ptr_MarkingWorklists,
    unique_ptr_YoungGenerationMarkingVisitor_0,
};
use crate::lib::__optional::optional::{__Cr___optional_destruct_base_48189, __Cr_optional_15d95};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b};
use crate::lib::__vector::vector::vector_MarkingItem;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_5a3f};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{GarbageCollector, OLD_SPACE, garbage_collector, thread_kind};
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_38ac, make_unique_MarkingWorklists_0, make_unique_d908};
use crate::src::copies::lib::__optional::comparison::op_lt_usize_usize_0;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::array_buffer_sweeper::{
    ArrayBufferSweeper, array_buffer_sweeper_sweeping_type, array_buffer_sweeper_treat_all_young_as_promoted,
};
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, FREE_EMPTY_BUCKETS, KEEP_SLOT, REMOVE_SLOT, SlotCallbackResult};
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::worklist::{
    Worklist_Tagged_EphemeronHashTable_128, Worklist_Tagged_EphemeronHashTable_128_Local,
};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::{BaseSpace, BaseSpace_vtable};
use crate::src::heap::concurrent_marking::ConcurrentMarking;
use crate::src::heap::conservative_stack_visitor::ConservativeStackVisitorBase;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::collection_type;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::free_list::kDoNotLinkCategory;
use crate::src::heap::gc_tracer::{GCTracer, GCTracer_Scope};
use crate::src::heap::heap::{Heap, heap_iterate_roots_mode, heap_stack_scan_mode};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::HeapVisitor;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::index_generator::IndexGenerator;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::{LargeObjectSpace, OldLargeObjectSpace};
use crate::src::heap::live_object_range::{LiveObjectRange, LiveObjectRange_iterator};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_sweep_utilities::IsCppHeapMarkingFinished;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::marking_state::{MarkingState, NonAtomicMarkingState};
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklists_Local};
use crate::src::heap::memory_allocator::{MemoryAllocator, memory_allocator_free_mode};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{NewSpace, NewSpace_vtable, PagedNewSpace, PagedSpaceForNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{OldGenerationMemoryChunkIterator, PagedSpaceBase, StickySpace};
use crate::src::heap::parallel_work_item::ParallelWorkItem;
use crate::src::heap::remembered_set::{RememberedSet, UpdateTypedSlotHelper};
use crate::src::heap::slot_set::{SlotSet, SlotType, TypedSlotSet, TypedSlotSet_vtable};
use crate::src::heap::spaces::PageIteratorImpl;
use crate::src::heap::sweeper::{Sweeper, Sweeper_PauseMajorSweepingScope};
use crate::src::heap::young_generation_marking_visitor::YoungGenerationMarkingVisitor;
use crate::src::objects::casting::{Cast_HeapObject_Object_Tagged, internal_Cast_Tagged_Object_SourceLocation_520_19179};
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase, ObjectHashTableBase, kElementsStartIndex,
    kEntrySize,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::slots::{
    FullMaybeObjectSlot, FullObjectSlot, SlotBase_FullObjectSlot_usize_8, internal_kSlotDataSize_e5c4a,
};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_351e1, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::Union_JSObject_bc8a;
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag, root};
use crate::src::sandbox::compactible_external_entity_table::evacuate_mark_mode;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ExternalPointerTable_Space};
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::utils::PrintIsolate;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set_i32_Hash_i32_e113};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, container_internal_raw_hash_set_60269,
    raw_hash_set_FlatHashSetPolicy_i32_iterator,
};

impl YoungGenerationRootMarkingVisitor {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn VisitRootPointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::VisitPointersImpl_FullObjectSlot(this, root, p, p.base.internal_op_add_u32_const_8235e(1));
    }

    #[inline(always)]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        Self::VisitPointersImpl_FullObjectSlot(this, root, start, end);
    }

    pub unsafe fn VisitPointersImpl_FullObjectSlot(
        this: *mut Self,
        root: Root,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        if root == root::kStackRoots {
            let mut slot = start;
            while slot.base.op_lt(end.base) {
                YoungGenerationMarkingVisitor::<0>::VisitObjectViaSlot((*this).main_marking_visitor_, slot);
                SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(
                    &raw mut slot as *mut SlotBase_FullObjectSlot_usize_8,
                );
            }
        } else {
            let mut slot = start;
            while slot.base.op_lt(end.base) {
                YoungGenerationMarkingVisitor::<0>::VisitObjectViaSlot((*this).main_marking_visitor_, slot);
                SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(
                    &raw mut slot as *mut SlotBase_FullObjectSlot_usize_8,
                );
            }
        }
    }
}

impl YoungGenerationRememberedSetsMarkingWorklist {
    pub unsafe fn ProcessNextItem_YoungGenerationMarkingVisitor_1(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitor<1>,
        index: *mut __Cr_optional_15d95<usize>,
    ) -> bool {
        if __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).remaining_remembered_sets_marking_items_.base.base,
            memory_order_relaxed,
        ) == 0
        {
            return false;
        }
        loop {
            if (*index).__Cr_to_bool_const_b2e93()
                && op_lt_usize_usize_0(
                    index,
                    &vector_MarkingItem::size(&raw const (*this).remembered_sets_marking_items_),
                )
            {
                let work_item = vector_MarkingItem::op_index(
                    &raw mut (*this).remembered_sets_marking_items_,
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(index),
                );
                if ParallelWorkItem::TryAcquire(work_item as *mut ParallelWorkItem) {
                    __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
                        &raw mut (*this).remaining_remembered_sets_marking_items_.base,
                        1,
                        memory_order_relaxed,
                    );
                    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem::Process_YoungGenerationMarkingVisitor_1(
                        work_item, visitor,
                    );
                    let p_1 = __Cr_optional_15d95::<usize>::__Cr_op_deref_67575(index);
                    *p_1 = (*p_1).wrapping_add(1);
                    return true;
                }
            }
            __Cr_optional_15d95::<usize>::__Cr_op_assign_T_23e35(
                index,
                &mut IndexGenerator::GetNext(&raw mut (*this).remembered_sets_marking_index_generator_),
            );
            if !(*index).__Cr_to_bool_const_b2e93() {
                return false;
            }
        }
    }

    pub unsafe fn ProcessNextItem_YoungGenerationMarkingVisitor_0(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitor<0>,
        index: *mut __Cr_optional_15d95<usize>,
    ) -> bool {
        if __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).remaining_remembered_sets_marking_items_.base.base,
            memory_order_relaxed,
        ) == 0
        {
            return false;
        }
        loop {
            if (*index).__Cr_to_bool_const_b2e93()
                && op_lt_usize_usize_0(
                    index,
                    &vector_MarkingItem::size(&raw const (*this).remembered_sets_marking_items_),
                )
            {
                let work_item = vector_MarkingItem::op_index(
                    &raw mut (*this).remembered_sets_marking_items_,
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(index),
                );
                if ParallelWorkItem::TryAcquire(work_item as *mut ParallelWorkItem) {
                    __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
                        &raw mut (*this).remaining_remembered_sets_marking_items_.base,
                        1,
                        memory_order_relaxed,
                    );
                    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem::Process_YoungGenerationMarkingVisitor_0(
                        work_item, visitor,
                    );
                    let p_1 = __Cr_optional_15d95::<usize>::__Cr_op_deref_67575(index);
                    *p_1 = (*p_1).wrapping_add(1);
                    return true;
                }
            }
            __Cr_optional_15d95::<usize>::__Cr_op_assign_T_23e35(
                index,
                &mut IndexGenerator::GetNext(&raw mut (*this).remembered_sets_marking_index_generator_),
            );
            if !(*index).__Cr_to_bool_const_b2e93() {
                return false;
            }
        }
    }
}

impl YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
    pub unsafe fn Process_YoungGenerationMarkingVisitor_1(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitor<1>,
    ) {
        if (*this).slots_type_
            == young_generation_remembered_sets_marking_worklist_marking_item_slots_type::kRegularSlots
        {
            Self::MarkUntypedPointers_YoungGenerationMarkingVisitor_1(this, visitor);
        } else {
            Self::MarkTypedPointers_YoungGenerationMarkingVisitor_1(this, visitor);
        }
    }

    pub unsafe fn Process_YoungGenerationMarkingVisitor_0(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitor<0>,
    ) {
        if (*this).slots_type_
            == young_generation_remembered_sets_marking_worklist_marking_item_slots_type::kRegularSlots
        {
            Self::MarkUntypedPointers_YoungGenerationMarkingVisitor_0(this, visitor);
        } else {
            Self::MarkTypedPointers_YoungGenerationMarkingVisitor_0(this, visitor);
        }
    }

    pub unsafe fn MarkUntypedPointers_YoungGenerationMarkingVisitor_1(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitor<1>,
    ) {
        let callback = YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_Lambda::<
            YoungGenerationMarkingVisitor<1>,
        > {
            this_: this,
            visitor,
        };
        if !(*this).slot_set_.is_null() {
            let slot_count = RememberedSet::<0>::internal_Iterate_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_99ce3(
                (*this).slot_set_,
                (*this).chunk_,
                callback,
                FREE_EMPTY_BUCKETS,
            );
            if slot_count == 0 {
                BasicSlotSet::<4>::Delete((*this).slot_set_ as *mut BasicSlotSet<4>);
                (*this).slot_set_ = std::ptr::null_mut::<SlotSet>();
            }
        }
        if !(*this).background_slot_set_.is_null() {
            let slot_count = RememberedSet::<1>::internal_Iterate_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_99ce3(
                (*this).background_slot_set_,
                (*this).chunk_,
                callback,
                FREE_EMPTY_BUCKETS,
            );
            if slot_count == 0 {
                BasicSlotSet::<4>::Delete((*this).background_slot_set_ as *mut BasicSlotSet<4>);
                (*this).background_slot_set_ = std::ptr::null_mut::<SlotSet>();
            }
        }
    }

    pub unsafe fn MarkUntypedPointers_YoungGenerationMarkingVisitor_0(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitor<0>,
    ) {
        let callback = YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_Lambda::<
            YoungGenerationMarkingVisitor<0>,
        > {
            this_: this,
            visitor,
        };
        if !(*this).slot_set_.is_null() {
            let slot_count = RememberedSet::<0>::internal_Iterate_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_7ed51(
                (*this).slot_set_,
                (*this).chunk_,
                callback,
                FREE_EMPTY_BUCKETS,
            );
            if slot_count == 0 {
                BasicSlotSet::<4>::Delete((*this).slot_set_ as *mut BasicSlotSet<4>);
                (*this).slot_set_ = std::ptr::null_mut::<SlotSet>();
            }
        }
        if !(*this).background_slot_set_.is_null() {
            let slot_count = RememberedSet::<1>::internal_Iterate_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_7ed51(
                (*this).background_slot_set_,
                (*this).chunk_,
                callback,
                FREE_EMPTY_BUCKETS,
            );
            if slot_count == 0 {
                BasicSlotSet::<4>::Delete((*this).background_slot_set_ as *mut BasicSlotSet<4>);
                (*this).background_slot_set_ = std::ptr::null_mut::<SlotSet>();
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_Lambda<Visitor> {
    pub this_: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
    pub visitor: *mut Visitor,
}

impl
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_Lambda<
        YoungGenerationMarkingVisitor<1>,
    >
{
    #[inline]
    pub unsafe fn internal_call_CompressedMaybeObjectSlot_const_587ce(
        this: *const Self,
        slot: CompressedMaybeObjectSlot,
    ) -> SlotCallbackResult {
        YoungGenerationRememberedSetsMarkingWorklist_MarkingItem::CheckAndMarkObject_5f0c(
            (*this).this_,
            (*this).visitor,
            slot,
        )
    }
}

impl
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_Lambda<
        YoungGenerationMarkingVisitor<0>,
    >
{
    #[inline]
    pub unsafe fn internal_call_CompressedMaybeObjectSlot_const_da9f5(
        this: *const Self,
        slot: CompressedMaybeObjectSlot,
    ) -> SlotCallbackResult {
        YoungGenerationRememberedSetsMarkingWorklist_MarkingItem::CheckAndMarkObject_e60d(
            (*this).this_,
            (*this).visitor,
            slot,
        )
    }
}

impl YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
    pub unsafe fn MarkTypedPointers_YoungGenerationMarkingVisitor_1(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitor<1>,
    ) {
        let slot_count = RememberedSet::<0>::internal_IterateTyped_Lambda_TypedSlotSet_ptr_Lambda_281_d7e83(
            *(*this).typed_slot_set_(),
            YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkTypedPointers_Lambda::<
                YoungGenerationMarkingVisitor<1>,
            > {
                this_: this,
                visitor,
            },
        );
        if slot_count == 0 {
            let p_1 = *(*this).typed_slot_set_();
            if !p_1.is_null() {
                ((**(p_1 as *const *const TypedSlotSet_vtable)).delete)(p_1);
            }
            *(*this).typed_slot_set_() = std::ptr::null_mut::<TypedSlotSet>();
        }
    }

    pub unsafe fn MarkTypedPointers_YoungGenerationMarkingVisitor_0(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitor<0>,
    ) {
        let slot_count = RememberedSet::<0>::internal_IterateTyped_Lambda_TypedSlotSet_ptr_Lambda_281_575a6(
            *(*this).typed_slot_set_(),
            YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkTypedPointers_Lambda::<
                YoungGenerationMarkingVisitor<0>,
            > {
                this_: this,
                visitor,
            },
        );
        if slot_count == 0 {
            let p_1 = *(*this).typed_slot_set_();
            if !p_1.is_null() {
                ((**(p_1 as *const *const TypedSlotSet_vtable)).delete)(p_1);
            }
            *(*this).typed_slot_set_() = std::ptr::null_mut::<TypedSlotSet>();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkTypedPointers_Lambda<Visitor> {
    pub this_: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
    pub visitor: *mut Visitor,
}

impl
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkTypedPointers_Lambda<YoungGenerationMarkingVisitor<1>>
{
    #[inline]
    pub unsafe fn internal_call_SlotType_usize_const_51600(
        this: *const Self,
        slot_type: SlotType,
        slot_address: usize,
    ) -> SlotCallbackResult {
        let mut object = UpdateTypedSlotHelper::GetTargetObject(
            YoungGenerationRememberedSetsMarkingWorklist_MarkingItem::heap((*this).this_),
            slot_type,
            slot_address,
        );
        let slot = FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut object as *mut TaggedImpl<1, usize>);
        YoungGenerationRememberedSetsMarkingWorklist_MarkingItem::CheckAndMarkObject_c129(
            (*this).this_,
            (*this).visitor,
            slot,
        )
    }
}

impl
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkTypedPointers_Lambda<YoungGenerationMarkingVisitor<0>>
{
    #[inline]
    pub unsafe fn internal_call_SlotType_usize_const_f954e(
        this: *const Self,
        slot_type: SlotType,
        slot_address: usize,
    ) -> SlotCallbackResult {
        let mut object = UpdateTypedSlotHelper::GetTargetObject(
            YoungGenerationRememberedSetsMarkingWorklist_MarkingItem::heap((*this).this_),
            slot_type,
            slot_address,
        );
        let slot = FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut object as *mut TaggedImpl<1, usize>);
        YoungGenerationRememberedSetsMarkingWorklist_MarkingItem::CheckAndMarkObject_b6a6(
            (*this).this_,
            (*this).visitor,
            slot,
        )
    }
}

impl YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
    #[inline(always)]
    pub unsafe fn CheckAndMarkObject_5f0c(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitor<1>,
        slot: CompressedMaybeObjectSlot,
    ) -> SlotCallbackResult {
        if YoungGenerationMarkingVisitor::<1>::internal_VisitObjectViaSlotInRememberedSet_CompressedMaybeObjectSlot_CompressedMaybeObjectSlot_147_10a57(visitor, slot) { KEEP_SLOT } else { REMOVE_SLOT }
    }

    #[inline(always)]
    pub unsafe fn CheckAndMarkObject_c129(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitor<1>,
        slot: FullMaybeObjectSlot,
    ) -> SlotCallbackResult {
        if YoungGenerationMarkingVisitor::<1>::internal_VisitObjectViaSlotInRememberedSet_FullMaybeObjectSlot_FullMaybeObjectSlot_147_906b5(visitor, slot) { KEEP_SLOT } else { REMOVE_SLOT }
    }

    #[inline(always)]
    pub unsafe fn CheckAndMarkObject_e60d(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitor<0>,
        slot: CompressedMaybeObjectSlot,
    ) -> SlotCallbackResult {
        if YoungGenerationMarkingVisitor::<0>::internal_VisitObjectViaSlotInRememberedSet_CompressedMaybeObjectSlot_CompressedMaybeObjectSlot_147_3622f(visitor, slot) { KEEP_SLOT } else { REMOVE_SLOT }
    }

    #[inline(always)]
    pub unsafe fn CheckAndMarkObject_b6a6(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitor<0>,
        slot: FullMaybeObjectSlot,
    ) -> SlotCallbackResult {
        if YoungGenerationMarkingVisitor::<0>::internal_VisitObjectViaSlotInRememberedSet_FullMaybeObjectSlot_FullMaybeObjectSlot_147_479b3(visitor, slot) { KEEP_SLOT } else { REMOVE_SLOT }
    }
}

// =============================================================================
// MinorMarkSweepCollector
// =============================================================================

pub unsafe fn EstimateMaxNumberOfRemeberedSets(heap: *mut Heap) -> i32 {
    // old space, lo space, trusted space and trusted lo space can have a maximum
    // of two remembered sets (OLD_TO_NEW and OLD_TO_NEW_BACKGROUND).
    // Code space and code lo space can have typed OLD_TO_NEW in addition.
    2i32.wrapping_mul(
        PagedSpaceBase::CountTotalPages(Heap::old_space(heap) as *const PagedSpaceBase)
            .wrapping_add(LargeObjectSpace::PageCount(Heap::lo_space(heap) as *const LargeObjectSpace))
            .wrapping_add(PagedSpaceBase::CountTotalPages(Heap::trusted_space(heap) as *const PagedSpaceBase))
            .wrapping_add(LargeObjectSpace::PageCount(Heap::trusted_lo_space(heap) as *const LargeObjectSpace)),
    )
    .wrapping_add(
        3i32.wrapping_mul(
            PagedSpaceBase::CountTotalPages(Heap::code_space(heap) as *const PagedSpaceBase)
                .wrapping_add(LargeObjectSpace::PageCount(Heap::code_lo_space(heap) as *const LargeObjectSpace)),
        ),
    )
}

impl YoungGenerationRememberedSetsMarkingWorklist {
    pub unsafe fn CollectItems(ret: *mut vector_MarkingItem, heap: *mut Heap) {
        *ret = vector_MarkingItem::new();
        let _items = rt::guard(ret);
        let max_remembered_set_count = EstimateMaxNumberOfRemeberedSets(heap);
        vector_MarkingItem::__Cr_reserve_usize_4df19(ret, max_remembered_set_count as usize);
        OldGenerationMemoryChunkIterator::internal_ForAll_Lambda_Heap_ptr_Lambda_561_d995e(
            heap,
            YoungGenerationRememberedSetsMarkingWorklist_CollectItems_Lambda { items: ret },
        );
        core::mem::forget(_items);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationRememberedSetsMarkingWorklist_CollectItems_Lambda {
    pub items: *mut vector_MarkingItem,
}

impl YoungGenerationRememberedSetsMarkingWorklist_CollectItems_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, chunk: *mut MutablePage) {
        let slot_set = MutablePage::ExtractSlotSet::<0>(chunk);
        let background_slot_set = MutablePage::ExtractSlotSet::<1>(chunk);
        if !slot_set.is_null() || !background_slot_set.is_null() {
            vector_MarkingItem::emplace_back_870a(
                (*this).items,
                chunk,
                young_generation_remembered_sets_marking_worklist_marking_item_slots_type::kRegularSlots,
                slot_set,
                background_slot_set,
            );
        }
        let typed_slot_set = MutablePage::ExtractTypedSlotSet_0(chunk);
        if !typed_slot_set.is_null() {
            vector_MarkingItem::emplace_back_bc9c(
                (*this).items,
                chunk,
                young_generation_remembered_sets_marking_worklist_marking_item_slots_type::kTypedSlots,
                typed_slot_set,
            );
        }
    }
}

impl YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
    pub unsafe fn MergeAndDeleteRememberedSets(this: *mut Self) {
        if (*this).slots_type_
            == young_generation_remembered_sets_marking_worklist_marking_item_slots_type::kRegularSlots
        {
            if !(*this).slot_set_.is_null() {
                RememberedSet::<0>::MergeAndDelete::<0>((*this).chunk_, (*this).slot_set_);
            }
            if !(*this).background_slot_set_.is_null() {
                RememberedSet::<1>::MergeAndDelete::<1>((*this).chunk_, (*this).background_slot_set_);
            }
        } else if !(*(*this).typed_slot_set_()).is_null() {
            RememberedSet::<0>::MergeAndDeleteTyped((*this).chunk_, *(*this).typed_slot_set_());
        }
    }

    pub unsafe fn DeleteRememberedSets(this: *mut Self) {
        if (*this).slots_type_
            == young_generation_remembered_sets_marking_worklist_marking_item_slots_type::kRegularSlots
        {
            if !(*this).slot_set_.is_null() {
                BasicSlotSet::<4>::Delete((*this).slot_set_ as *mut BasicSlotSet<4>);
            }
            if !(*this).background_slot_set_.is_null() {
                BasicSlotSet::<4>::Delete((*this).background_slot_set_ as *mut BasicSlotSet<4>);
            }
        } else if !(*(*this).typed_slot_set_()).is_null() {
            RememberedSet::<0>::DeleteTyped(*(*this).typed_slot_set_());
        }
    }

    pub unsafe fn DeleteSetsOnTearDown(this: *mut Self) {
        if (*this).slots_type_
            == young_generation_remembered_sets_marking_worklist_marking_item_slots_type::kRegularSlots
        {
            if !(*this).slot_set_.is_null() {
                BasicSlotSet::<4>::Delete((*this).slot_set_ as *mut BasicSlotSet<4>);
            }
            if !(*this).background_slot_set_.is_null() {
                BasicSlotSet::<4>::Delete((*this).background_slot_set_ as *mut BasicSlotSet<4>);
            }
        } else if !(*(*this).typed_slot_set_()).is_null() {
            let p_1 = *(*this).typed_slot_set_();
            if !p_1.is_null() {
                ((**(p_1 as *const *const TypedSlotSet_vtable)).delete)(p_1);
            }
        }
    }
}

impl YoungGenerationRememberedSetsMarkingWorklist {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        Self::CollectItems(&raw mut (*this).remembered_sets_marking_items_, heap);
        (*this).remaining_remembered_sets_marking_items_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(vector_MarkingItem::size(
                &raw const (*this).remembered_sets_marking_items_,
            ));
        IndexGenerator::ctor(
            &raw mut (*this).remembered_sets_marking_index_generator_,
            vector_MarkingItem::size(&raw const (*this).remembered_sets_marking_items_),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        for item in rt::each(
            vector_MarkingItem::begin(&raw mut (*this).remembered_sets_marking_items_).__i_,
            vector_MarkingItem::end(&raw mut (*this).remembered_sets_marking_items_).__i_,
        ) {
            if FlagValues::sticky_mark_bits.to_bool() {
                YoungGenerationRememberedSetsMarkingWorklist_MarkingItem::DeleteRememberedSets(item);
            } else {
                YoungGenerationRememberedSetsMarkingWorklist_MarkingItem::MergeAndDeleteRememberedSets(item);
            }
        }
        IndexGenerator::dtor(&raw mut (*this).remembered_sets_marking_index_generator_);
        vector_MarkingItem::__Cr_dtor_6810b(&raw mut (*this).remembered_sets_marking_items_);
    }

    pub unsafe fn TearDown(this: *mut Self) {
        for item in rt::each(
            vector_MarkingItem::begin(&raw mut (*this).remembered_sets_marking_items_).__i_,
            vector_MarkingItem::end(&raw mut (*this).remembered_sets_marking_items_).__i_,
        ) {
            YoungGenerationRememberedSetsMarkingWorklist_MarkingItem::DeleteSetsOnTearDown(item);
        }
        vector_MarkingItem::__Cr_clear_b473f(&raw mut (*this).remembered_sets_marking_items_);
        __atomic_base_usize_0::store(
            &raw mut (*this).remaining_remembered_sets_marking_items_.base.base,
            0,
            memory_order_relaxed,
        );
    }
}

impl YoungGenerationRootMarkingVisitor {
    pub unsafe fn ctor(this: *mut Self, collector: *mut MinorMarkSweepCollector) {
        *(this as *mut RootVisitor) = RootVisitor::new();
        (*this).base.vptr = &raw const YoungGenerationRootMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).main_marking_visitor_ = MinorMarkSweepCollector::main_marking_visitor(collector);
    }

    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }
}

impl MinorMarkSweepCollector {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        (*this).marking_worklists_ = unique_ptr_MarkingWorklists::new_157();
        (*this).ephemeron_table_list_ = unique_ptr_8dff::new_157();
        (*this).main_marking_visitor_ = unique_ptr_YoungGenerationMarkingVisitor_0::new_157();
        (*this).marking_state_ = Heap::marking_state((*this).heap_);
        (*this).non_atomic_marking_state_ = Heap::non_atomic_marking_state((*this).heap_);
        (*this).sweeper_ = Heap::sweeper((*this).heap_);
        (*this).remembered_sets_marking_handler_ = __Cr_unique_ptr_7f51_77f51::new_157();
        (*this).use_background_threads_in_cycle_ = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).is_in_atomic_pause_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
        (*this).gc_finalization_requested_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
    }

    /// Perform Wrapper Tracing if in use.
    pub unsafe fn PerformWrapperTracing(this: *mut Self) {
        let _gc_tracer_scope0 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MINOR_MS_MARK_EMBEDDER_TRACING,
            thread_kind::kMain,
        ));
        MarkingWorklists_Local::PublishCppHeapObjects(Self::local_marking_worklists(this));
        CppHeap::AdvanceMarking(
            CppHeap::From((*(*this).heap_).cpp_heap_),
            TimeDelta::Max(),
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(usize::MAX),
            embedder_stack_state::kMayContainHeapPointers,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_7f51_77f51::__Cr_dtor_5f148(&raw mut (*this).remembered_sets_marking_handler_);
        unique_ptr_YoungGenerationMarkingVisitor_0::__Cr_dtor_815bc(&raw mut (*this).main_marking_visitor_);
        unique_ptr_8dff::__Cr_dtor_c1ecd(&raw mut (*this).ephemeron_table_list_);
        unique_ptr_MarkingWorklists::__Cr_dtor_168cd(&raw mut (*this).marking_worklists_);
    }

    pub unsafe fn TearDown(this: *mut Self) {
        if IncrementalMarking::IsMinorMarking(Heap::incremental_marking((*this).heap_)) {
            YoungGenerationRememberedSetsMarkingWorklist::TearDown((*this).remembered_sets_marking_handler_.op_arrow());
            YoungGenerationMarkingVisitor::<0>::PublishWorklists((*this).main_marking_visitor_.op_arrow());
            MarkingBarrier::PublishIfNeeded(LocalHeap::marking_barrier((*(*this).heap_).main_thread_local_heap_));
            // Marking barriers of LocalHeaps will be published in their destructors.
            MarkingWorklists::Clear((*this).marking_worklists_.op_arrow());
            Worklist_Tagged_EphemeronHashTable_128::Clear((*this).ephemeron_table_list_.op_arrow());
        }
    }

    pub unsafe fn FinishConcurrentMarking(this: *mut Self) {
        if (*v8_flags.p()).concurrent_minor_ms_marking.to_bool() || (*v8_flags.p()).parallel_marking.to_bool() {
            ConcurrentMarking::Join(Heap::concurrent_marking((*this).heap_));
        }
        rt::check!(
            ConcurrentMarking::IsStopped(Heap::concurrent_marking((*this).heap_)),
            V8_Fatal,
            c"heap_->concurrent_marking()->IsStopped()"
        );
        GCTracer::SampleConcurrencyEsimate(
            Heap::tracer((*this).heap_),
            ConcurrentMarking::FetchAndResetConcurrencyEstimate(Heap::concurrent_marking((*this).heap_)),
        );
        CppHeap::FinishConcurrentMarkingIfNeeded(CppHeap::From((*(*this).heap_).cpp_heap_));
    }

    pub unsafe fn StartMarking(this: *mut Self, force_use_background_threads: bool) {
        // The state for background thread is saved here and maintained for the whole
        // GC cycle. Both CppHeap and regular V8 heap will refer to this flag.
        rt::check!(
            !(*this).use_background_threads_in_cycle_.base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"!use_background_threads_in_cycle_.has_value()"
        );
        // Once we decided to start concurrent marking we always need to use
        // background threads, this is because Minor MS doesn't perform incremental
        // marking. ShouldUseBackgroundThreads() on worker isolates can be updated
        // concurrently from the main thread outside a task, so we shouldn't invoke it
        // here again as it could return a different result.
        (*this).use_background_threads_in_cycle_ = __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
            force_use_background_threads || Heap::ShouldUseBackgroundThreads((*this).heap_),
        );
        let cpp_heap = CppHeap::From((*(*this).heap_).cpp_heap_);
        // CppHeap's marker must be initialized before the V8 marker to allow
        // exchanging of worklists.
        if HeapBase::generational_gc_supported(cpp_heap as *const HeapBase) {
            let _gc_tracer_scope1 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MINOR_MS_MARK_EMBEDDER_PROLOGUE,
                thread_kind::kMain,
            ));
            CppHeap::InitializeMarking(
                cpp_heap,
                collection_type::kMinor,
                shared_ptr::<IncrementalMarkingSchedule, *mut IncrementalMarkingSchedule>::__Cr_new_2f63b(),
                Flags::<u8, u8>::base_new_T_a7beb(CppHeap::kNoFlags),
            );
        }
        unique_ptr_8dff::op_assign_unique_ptr_8dff_ref(
            &raw mut (*this).ephemeron_table_list_,
            &mut rt::scoped(make_unique::<internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>, 128>()).0,
        );
        unique_ptr_MarkingWorklists::op_assign_unique_ptr_MarkingWorklists_ref(
            &raw mut (*this).marking_worklists_,
            &mut rt::scoped(make_unique_MarkingWorklists_0()).0,
        );
        FlagValues::sticky_mark_bits.to_bool();
        unique_ptr_YoungGenerationMarkingVisitor_0::op_assign_unique_ptr_YoungGenerationMarkingVisitor_0_ref(
            &raw mut (*this).main_marking_visitor_,
            &mut rt::scoped(make_unique_d908((*this).heap_)).0,
        );
        __Cr_unique_ptr_7f51_77f51::op_assign_unique_ptr_7f51_ref(
            &raw mut (*this).remembered_sets_marking_handler_,
            &mut rt::scoped(make_unique_38ac((*this).heap_)).0,
        );
        if !cpp_heap.is_null() && HeapBase::generational_gc_supported(cpp_heap as *const HeapBase) {
            let _gc_tracer_scope2 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MINOR_MS_MARK_EMBEDDER_PROLOGUE,
                thread_kind::kMain,
            ));
            // StartTracing immediately starts marking which requires V8 worklists to
            // be set up.
            CppHeap::StartMarking(cpp_heap);
        }
    }

    pub unsafe fn Finish(this: *mut Self) {
        let _gc_tracer_scope3 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MINOR_MS_FINISH,
            thread_kind::kMain,
        ));
        __Cr___optional_destruct_base_48189::<bool>::reset(
            &raw mut (*this).use_background_threads_in_cycle_.base.base.base.base.base.base,
        );
        {
            let _gc_tracer_scope4 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MINOR_MS_FINISH_ENSURE_CAPACITY,
                thread_kind::kMain,
            ));
            Heap::ResizeNewSpace((*this).heap_);
        }
        if !FlagValues::sticky_mark_bits.to_bool() {
            let this_1 = Heap::new_space((*this).heap_);
            ((**(this_1 as *const *const NewSpace_vtable)).GarbageCollectionEpilogue)(this_1);
        }
    }

    pub unsafe fn CollectGarbage(this: *mut Self) {
        FlagValues::sticky_mark_bits.to_bool();
        __atomic_base_bool_0::store(&raw mut (*this).is_in_atomic_pause_.base, true, memory_order_relaxed);
        Self::MarkLiveObjects(this);
        CppHeap::ProcessCrossThreadWeakness(CppHeap::From((*(*this).heap_).cpp_heap_));
        Self::ClearNonLiveReferences(this);
        CppHeap::FinishMarkingAndProcessWeakness(CppHeap::From((*(*this).heap_).cpp_heap_));
        Self::Sweep(this);
        Self::Finish(this);
        let isolate = Heap::isolate((*this).heap_);
        GlobalHandles::UpdateListOfYoungNodes(Isolate::global_handles(isolate));
        TracedHandles::UpdateListOfYoungNodes(Isolate::traced_handles(isolate));
        StackGuard::ClearGC(Isolate::stack_guard(isolate));
        __atomic_base_bool_0::store(&raw mut (*this).gc_finalization_requested_.base, false, memory_order_relaxed);
        __atomic_base_bool_0::store(&raw mut (*this).is_in_atomic_pause_.base, false, memory_order_relaxed);
    }
}

pub unsafe fn IsUnmarkedObjectInYoungGeneration(heap: *mut Heap, p: FullObjectSlot) -> bool {
    if FlagValues::sticky_mark_bits.to_bool() {
        return HeapLayout::InYoungGeneration(p.op_deref());
    }
    HeapLayout::InYoungGeneration(p.op_deref())
        && !(*Heap::non_atomic_marking_state(heap)).base.internal_IsMarked_Tagged_HeapObject_const_7a5c7(
            Cast_HeapObject_Object_Tagged(p.op_deref(), SourceLocation::CurrentIfDebug()),
        )
}

pub unsafe fn IsUnmarkedObjectInYoungGeneration_plain(p0: *mut Heap, p1: usize) -> bool {
    IsUnmarkedObjectInYoungGeneration(p0, rt::same_bytes(p1))
}

impl MinorMarkSweepCollector {
    pub unsafe fn ClearNonLiveReferences(this: *mut Self) {
        let _gc_tracer_scope5 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MINOR_MS_CLEAR,
            thread_kind::kMain,
        ));
        let isolate = Heap::isolate((*this).heap_);
        if GlobalHandles::HasYoung(Isolate::global_handles(isolate))
            || TracedHandles::HasYoung(Isolate::traced_handles(isolate))
        {
            let _gc_tracer_scope6 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MINOR_MS_CLEAR_WEAK_GLOBAL_HANDLES,
                thread_kind::kMain,
            ));
            GlobalHandles::ProcessWeakYoungObjects(
                Isolate::global_handles(isolate),
                std::ptr::null_mut::<RootVisitor>(),
                Some(IsUnmarkedObjectInYoungGeneration_plain),
            );
            if HeapBase::generational_gc_supported(CppHeap::From((*(*this).heap_).cpp_heap_) as *const HeapBase) {
                TracedHandles::ResetYoungDeadNodes(
                    Isolate::traced_handles(isolate),
                    Some(IsUnmarkedObjectInYoungGeneration_plain),
                );
            } else {
                TracedHandles::ProcessWeakYoungObjects(
                    Isolate::traced_handles(isolate),
                    std::ptr::null_mut::<RootVisitor>(),
                    Some(IsUnmarkedObjectInYoungGeneration_plain),
                );
            }
        }
        // Clear ephemeron entries from EphemeronHashTables in the young generation
        // whenever the entry has a dead young generation key.
        //
        // Worklist is collected during marking.
        {
            let mut local_ephemeron_table_list =
                Worklist_Tagged_EphemeronHashTable_128_Local::new((*this).ephemeron_table_list_.op_deref());
            let _local_ephemeron_table_list = rt::guard(&raw mut local_ephemeron_table_list);
            let mut table = internal_Tagged_c3d49::<EphemeronHashTable, Tagged_HeapObject>::new();
            while Worklist_Tagged_EphemeronHashTable_128_Local::Pop(&raw mut local_ephemeron_table_list, &raw mut table)
            {
                let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
                let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
                let end_1 = InternalIndex_Range::end(&raw mut range_1);
                while begin_1.op_ne(end_1) {
                    let i = InternalIndex::op_deref(&raw mut begin_1);
                    // Keys in EphemeronHashTables must be heap objects.
                    let key_slot = CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(
                        TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
                            table.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            HashTable::<EphemeronHashTable, EphemeronHashTableShape>::EntryToIndex::<
                                { kEntrySize },
                                { kElementsStartIndex },
                            >(i) as u32,
                        )
                        .base,
                    );
                    let key = key_slot.ToHeapObject();
                    if HeapLayout::InYoungGeneration_Tagged_HeapObject(key)
                        && (*(*this).non_atomic_marking_state_)
                            .base
                            .internal_IsUnmarked_Tagged_HeapObject_const_bd07a(key)
                    {
                        ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::RemoveEntry(
                            table.op_arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                            i,
                        );
                    }
                    InternalIndex::op_inc(&raw mut begin_1);
                }
            }
        }
        unique_ptr_8dff::__Cr_reset_T_6ea35(
            &raw mut (*this).ephemeron_table_list_,
            std::ptr::null_mut::<Worklist_Tagged_EphemeronHashTable_128>(),
        );
        // Clear ephemeron entries from EphemeronHashTables in the old generation
        // whenever the entry has a dead young generation key.
        //
        // Does not need to be iterated as roots but is maintained in the GC to avoid
        // treating keys as strong. The set is populated from the write barrier and
        // the sweeper during promoted pages iteration.
        let table_map = EphemeronRememberedSet::tables(Heap::ephemeron_remembered_set((*this).heap_));
        let mut it = unordered_map_5a3f::begin(table_map);
        while !__Cr_op_eq_T_T_95895::<
            internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
            flat_hash_set_i32_Hash_i32_e113,
        >(it, unordered_map_5a3f::end(table_map))
        {
            let mut table = (*it.op_arrow()).first;
            let indices = &raw mut (*it.op_arrow()).second;
            let mut iti = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::begin::<i32>(
                indices as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>,
            );
            while container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<FlatHashSetPolicy<i32>, i32>(
                &raw const iti,
                &container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::end::<i32>(
                    indices as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>,
                ),
            ) {
                // Keys in EphemeronHashTables must be heap objects.
                let key_slot = CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(
                    TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
                        table.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        HashTable::<EphemeronHashTable, EphemeronHashTableShape>::EntryToIndex::<
                            { kEntrySize },
                            { kElementsStartIndex },
                        >(InternalIndex::new(
                            *raw_hash_set_FlatHashSetPolicy_i32_iterator::container_internal_op_deref_const_e3293(
                                &raw const iti,
                            ) as usize,
                        )) as u32,
                    )
                    .base,
                );
                let key = key_slot.ToHeapObject();
                // There may be old generation entries left in the remembered set as
                // MinorMS only promotes pages after clearing non-live references.
                if !HeapLayout::InYoungGeneration_Tagged_HeapObject(key) {
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::container_internal_erase_iterator_9df0f::<i32>(indices as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>, raw_hash_set_FlatHashSetPolicy_i32_iterator::op_post_inc(&raw mut iti, 0));
                } else if (*(*this).non_atomic_marking_state_)
                    .base
                    .internal_IsUnmarked_Tagged_HeapObject_const_bd07a(key)
                {
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::RemoveEntry(
                        table.op_arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        InternalIndex::new(
                            *raw_hash_set_FlatHashSetPolicy_i32_iterator::container_internal_op_deref_const_e3293(
                                &raw const iti,
                            ) as usize,
                        ),
                    );
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::container_internal_erase_iterator_9df0f::<i32>(indices as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>, raw_hash_set_FlatHashSetPolicy_i32_iterator::op_post_inc(&raw mut iti, 0));
                } else {
                    raw_hash_set_FlatHashSetPolicy_i32_iterator::op_inc(&raw mut iti);
                }
            }
            if container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::empty(
                indices as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>,
            ) {
                it = unordered_map_5a3f::__Cr_erase_T_d10a5(table_map, it);
            } else {
                __hash_map_iterator::<__hash_iterator_7535>::op_inc(&raw mut it);
            }
        }
    }
}

pub unsafe fn VisitObjectWithCppHeapPointerField(
    isolate: *mut Isolate,
    object: internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
    worklist: *mut MarkingWorklists_Local,
) {
    // Wrapper using cpp_heap_wrappable field.
    let wrappable = CppHeapObjectWrapper::From(object)
        .GetCppHeapWrappable(IsolateForPointerCompression::new_Isolate(isolate), kAnyCppHeapPointer);
    if !wrappable.is_null() {
        CppMarkingState::MarkAndPush(MarkingWorklists_Local::cpp_marking_state(worklist), wrappable);
    }
}

impl MinorMarkSweepCollector {
    pub unsafe fn MarkRootsFromTracedHandles(this: *mut Self, root_visitor: *mut YoungGenerationRootMarkingVisitor) {
        let _gc_tracer_scope7 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MINOR_MS_MARK_TRACED_HANDLES,
            thread_kind::kMain,
        ));
        let cpp_heap = CppHeap::From((*(*this).heap_).cpp_heap_);
        if HeapBase::generational_gc_supported(cpp_heap as *const HeapBase) {
            // Visit the Oilpan-to-V8 remembered set.
            TracedHandles::IterateAndMarkYoungRootsWithOldHosts(
                Isolate::traced_handles(Heap::isolate((*this).heap_)),
                root_visitor as *mut RootVisitor,
            );
            // Visit the V8-to-Oilpan remembered set.
            CppHeap::VisitCrossHeapRememberedSetIfNeeded_Lambda(
                cpp_heap,
                MinorMarkSweepCollector_MarkRootsFromTracedHandles_Lambda { this_: this },
            );
        } else {
            // Otherwise, visit all young roots.
            TracedHandles::IterateYoungRoots(
                Isolate::traced_handles(Heap::isolate((*this).heap_)),
                root_visitor as *mut RootVisitor,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorMarkSweepCollector_MarkRootsFromTracedHandles_Lambda {
    pub this_: *mut MinorMarkSweepCollector,
}

impl MinorMarkSweepCollector_MarkRootsFromTracedHandles_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>) {
        VisitObjectWithCppHeapPointerField(
            Heap::isolate((*(*this).this_).heap_),
            obj,
            MinorMarkSweepCollector::local_marking_worklists((*this).this_),
        );
    }
}

impl MinorMarkSweepCollector {
    pub unsafe fn MarkRoots(
        this: *mut Self,
        root_visitor: *mut YoungGenerationRootMarkingVisitor,
        was_marked_incrementally: bool,
    ) {
        let isolate = Heap::isolate((*this).heap_);
        // Seed the root set.
        {
            let _gc_tracer_scope8 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MINOR_MS_MARK_SEED,
                thread_kind::kMain,
            ));
            TracedHandles::ComputeWeaknessForYoungObjects(Isolate::traced_handles(isolate));
            // MinorMS treats all weak roots except for global handles as strong.
            // That is why we don't set skip_weak = true here and instead visit
            // global handles separately.
            Heap::IterateRoots(
                (*this).heap_,
                root_visitor as *mut RootVisitor,
                EnumSet::<i32, i32> { bits_: 783, _of: std::marker::PhantomData },
                heap_iterate_roots_mode::kMainIsolate,
            );
            GlobalHandles::IterateYoungStrongAndDependentRoots(
                Isolate::global_handles(isolate),
                root_visitor as *mut RootVisitor,
            );
            Self::MarkRootsFromTracedHandles(this, root_visitor);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorMSConservativeStackVisitor {
    pub base: ConservativeStackVisitorBase<MinorMSConservativeStackVisitor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorMSConservativeStackVisitor_vtable {
    pub destroy: unsafe fn(*mut MinorMSConservativeStackVisitor),
    pub delete: unsafe fn(*mut MinorMSConservativeStackVisitor),
    pub VisitPointer: unsafe fn(*mut MinorMSConservativeStackVisitor, *const rt::c_void),
}

pub static MinorMSConservativeStackVisitor_VTABLE: rt::Const<(rt::VTable<MinorMSConservativeStackVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MinorMSConservativeStackVisitor_vtable {
            destroy: MinorMSConservativeStackVisitor::dtor,
            delete: |p0| unsafe {
                MinorMSConservativeStackVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointer: |p0, p1| unsafe {
                ConservativeStackVisitorBase::<MinorMSConservativeStackVisitor>::internal_VisitPointer_void_ptr_3345c(
                    p0 as *mut ConservativeStackVisitorBase<MinorMSConservativeStackVisitor>,
                    p1,
                )
            },
        },
    },));

impl MinorMSConservativeStackVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConservativeStackVisitorBase::<Self>::internal_dtor_6d416(this as *mut ConservativeStackVisitorBase<Self>);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, root_visitor: *mut YoungGenerationRootMarkingVisitor) -> Self {
        let mut this = Self {
            base: ConservativeStackVisitorBase::<Self>::internal_new_Isolate_ptr_RootVisitor_ptr_3172d(
                isolate,
                root_visitor as *mut RootVisitor,
            ),
        };
        this.base.base.vptr = &raw const MinorMSConservativeStackVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn FilterPage(chunk: *const MemoryChunk) -> bool {
        if FlagValues::sticky_mark_bits.to_bool() {
            !(*chunk).ContainsOnlyOldObjects()
        } else {
            MemoryChunk::IsToPage(chunk)
        }
    }

    #[inline]
    pub unsafe fn FilterLargeObject(p1: Tagged_HeapObject, p2: MapWord) -> bool { true }

    #[inline]
    pub unsafe fn FilterNormalObject(p1: Tagged_HeapObject, p2: MapWord, p3: *mut MarkingBitmap) -> bool { true }
}

impl MinorMarkSweepCollector {
    pub unsafe fn MarkRootsFromConservativeStack(
        this: *mut Self,
        root_visitor: *mut YoungGenerationRootMarkingVisitor,
    ) {
        let stack_scan_mode = Heap::ConservativeStackScanningModeForMinorGC((*this).heap_);
        if stack_scan_mode == heap_stack_scan_mode::kNone || !Heap::IsGCWithStack((*this).heap_) {
            return;
        }
        let _gc_tracer_scope9 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::CONSERVATIVE_STACK_SCANNING,
            thread_kind::kMain,
        ));
        let mut stack_visitor = MinorMSConservativeStackVisitor::new(Heap::isolate((*this).heap_), root_visitor);
        Heap::IterateConservativeStackRoots((*this).heap_, &raw mut stack_visitor.base.base, stack_scan_mode);
    }

    pub unsafe fn MarkLiveObjects(this: *mut Self) {
        let _gc_tracer_scope10 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MINOR_MS_MARK,
            thread_kind::kMain,
        ));
        let was_marked_incrementally = !IncrementalMarking::IsStopped(Heap::incremental_marking((*this).heap_));
        if !was_marked_incrementally {
            Self::StartMarking(this, false);
        } else {
            let incremental_marking = Heap::incremental_marking((*this).heap_);
            let _gc_tracer_scope11 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MINOR_MS_MARK_FINISH_INCREMENTAL,
                thread_kind::kMain,
            ));
            IncrementalMarking::Stop(incremental_marking);
            MarkingBarrier::PublishYoung((*this).heap_);
        }
        rt::local!(root_visitor, YoungGenerationRootMarkingVisitor);
        YoungGenerationRootMarkingVisitor::ctor(root_visitor, this);
        let _root_visitor = rt::guard(root_visitor);
        Self::MarkRoots(this, root_visitor, was_marked_incrementally);
        // CppGC starts parallel marking tasks that will trace TracedReferences.
        CppHeap::EnterFinalPause(CppHeap::From(Heap::cpp_heap((*this).heap_)), (*(*this).heap_).embedder_stack_state_);
        {
            // Mark the transitive closure in parallel.
            let _gc_tracer_scope12 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MINOR_MS_MARK_CLOSURE_PARALLEL,
                thread_kind::kMain,
            ));
            if (*v8_flags.p()).parallel_marking.to_bool() {
                ConcurrentMarking::RescheduleJobIfNeeded(
                    Heap::concurrent_marking((*this).heap_),
                    garbage_collector::MINOR_MARK_SWEEPER,
                    task_priority::kUserBlocking,
                );
            }
            Self::DrainMarkingWorklist(this);
            Self::FinishConcurrentMarking(this);
        }
        {
            let _gc_tracer_scope13 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MINOR_MS_MARK_CONSERVATIVE_STACK,
                thread_kind::kMain,
            ));
            Self::MarkRootsFromConservativeStack(this, root_visitor);
        }
        {
            let _gc_tracer_scope14 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MINOR_MS_MARK_CLOSURE,
                thread_kind::kMain,
            ));
            CppHeap::EnterProcessGlobalAtomicPause(CppHeap::From(Heap::cpp_heap((*this).heap_)));
            Self::DrainMarkingWorklist(this);
        }
        rt::check!(
            MarkingWorklists_Local::IsEmpty(Self::local_marking_worklists(this)),
            V8_Fatal,
            c"local_marking_worklists()->IsEmpty()"
        );
        if was_marked_incrementally {
            // Disable the marking barrier after concurrent/parallel marking has
            // finished as it will reset page flags.
            rt::local!(pause_sweeping_scope, Sweeper_PauseMajorSweepingScope);
            Sweeper_PauseMajorSweepingScope::ctor(pause_sweeping_scope, Heap::sweeper((*this).heap_));
            let _pause_sweeping_scope = rt::guard(pause_sweeping_scope);
            MarkingBarrier::DeactivateYoung((*this).heap_);
        }
        unique_ptr_YoungGenerationMarkingVisitor_0::reset_YoungGenerationMarkingVisitor_0_ptr(
            &raw mut (*this).main_marking_visitor_,
            std::ptr::null_mut::<YoungGenerationMarkingVisitor<0>>(),
        );
        unique_ptr_MarkingWorklists::reset_MarkingWorklists_ptr(
            &raw mut (*this).marking_worklists_,
            std::ptr::null_mut::<MarkingWorklists>(),
        );
        __Cr_unique_ptr_7f51_77f51::reset_YoungGenerationRememberedSetsMarkingWorklist_ptr(
            &raw mut (*this).remembered_sets_marking_handler_,
            std::ptr::null_mut::<YoungGenerationRememberedSetsMarkingWorklist>(),
        );
        if (*v8_flags.p()).minor_ms_trace_fragmentation.to_bool() {
            Self::TraceFragmentation(this);
        }
    }

    pub unsafe fn DrainMarkingWorklist(this: *mut Self) {
        let mut remembered_sets =
            YoungGenerationRememberedSetsMarkingWorklist_Local::new((*this).remembered_sets_marking_handler_.get());
        let marking_worklists_local = Self::local_marking_worklists(this);
        loop {
            MarkingWorklists_Local::MergeOnHold(marking_worklists_local);
            Self::PerformWrapperTracing(this);
            let mut heap_object = Tagged_HeapObject::new();
            while MarkingWorklists_Local::Pop(marking_worklists_local, &raw mut heap_object) {
                // Maps won't change in the atomic pause, so the map can be read without
                // atomics.
                let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                    HeapObject::map_slot(heap_object.op_arrow()).op_deref(),
                    SourceLocation::CurrentIfDebug(),
                );
                let visited_size =
                    HeapVisitor::<YoungGenerationMarkingVisitor<0>>::internal_Visit_Tagged_Map_Tagged_HeapObject_481ad(
                        (*this).main_marking_visitor_.op_arrow() as *mut HeapVisitor<YoungGenerationMarkingVisitor<0>>,
                        map,
                        heap_object,
                    );
                if visited_size != 0 {
                    YoungGenerationMarkingVisitor::<0>::IncrementLiveBytesCached::<
                        { YoungGenerationMarkingVisitor::<0>::internal_kEntriesMask_92283 },
                    >(
                        (*this).main_marking_visitor_.op_arrow(),
                        MutablePage::FromHeapObject(Heap::isolate((*this).heap_), heap_object),
                        visited_size as isize,
                    );
                }
            }
            if !(YoungGenerationRememberedSetsMarkingWorklist_Local::ProcessNextItem_YoungGenerationMarkingVisitor_0(
                &raw mut remembered_sets,
                (*this).main_marking_visitor_.get(),
            ) || !IsCppHeapMarkingFinished((*this).heap_, marking_worklists_local))
            {
                break;
            }
        }
    }

    pub unsafe fn TraceFragmentation(this: *mut Self) {
        let new_space: *mut PagedSpaceBase = if FlagValues::sticky_mark_bits.to_bool() {
            Heap::sticky_space((*this).heap_) as *mut PagedSpaceBase
        } else {
            PagedNewSpace::paged_space(Heap::paged_new_space((*this).heap_)) as *mut PagedSpaceBase
        };
        let mut free_bytes_of_class: [usize; 4] = [0, 0, 0, 0];
        let mut live_bytes: usize = 0;
        let mut allocatable_bytes: usize = 0;
        let mut begin_1 = PagedSpaceBase::begin(new_space);
        let end_1 = PagedSpaceBase::end(new_space);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
            let mut free_start = BasePage::area_start(p as *const BasePage);
            let mut range_2 = LiveObjectRange::<0>::new(p);
            let mut begin_2 = LiveObjectRange::<0>::internal_begin_129a0(&raw mut range_2);
            let end_2 = LiveObjectRange::<0>::end(&raw mut range_2);
            while LiveObjectRange_iterator::<0>::op_ne(&raw const begin_2, end_2) {
                let mut parts = LiveObjectRange_iterator::<0>::op_deref(&raw mut begin_2);
                let object =
                    __Cr_get_T_610_8d36b::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
                let size =
                    __Cr_get_T_610_04e97::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
                let free_end = (*object).address();
                if free_end != free_start {
                    let free_bytes = free_end.wrapping_sub(free_start);
                    let mut free_bytes_index: i32 = 0;
                    for free_size_class_limit in rt::values(
                        __Cr_array_b7f31::<usize, 4>::begin_const(
                            MinorMarkSweepCollector_TraceFragmentation_free_size_class_limits.p(),
                        )
                        .__i_,
                        __Cr_array_b7f31::<usize, 4>::end_const(
                            MinorMarkSweepCollector_TraceFragmentation_free_size_class_limits.p(),
                        )
                        .__i_,
                    ) {
                        if free_bytes >= free_size_class_limit {
                            let p_1 = (&raw mut free_bytes_of_class as *mut usize).offset(free_bytes_index as isize);
                            *p_1 = (*p_1).wrapping_add(free_bytes);
                        }
                        free_bytes_index = free_bytes_index.wrapping_add(1);
                    }
                }
                live_bytes =
                    live_bytes.wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(size) as usize);
                free_start =
                    free_end.wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(size) as usize);
                LiveObjectRange_iterator::<0>::internal_op_inc_a3102(&raw mut begin_2);
            }
            let top = Heap::NewSpaceTop((*this).heap_);
            let area_end: usize = if BasePage::Contains(p as *const BasePage, top) {
                top
            } else {
                BasePage::area_end(p as *const BasePage)
            };
            if free_start != area_end {
                let free_bytes = area_end.wrapping_sub(free_start);
                let mut free_bytes_index: i32 = 0;
                for free_size_class_limit in rt::values(
                    __Cr_array_b7f31::<usize, 4>::begin_const(
                        MinorMarkSweepCollector_TraceFragmentation_free_size_class_limits.p(),
                    )
                    .__i_,
                    __Cr_array_b7f31::<usize, 4>::end_const(
                        MinorMarkSweepCollector_TraceFragmentation_free_size_class_limits.p(),
                    )
                    .__i_,
                ) {
                    if free_bytes >= free_size_class_limit {
                        let p_2 = (&raw mut free_bytes_of_class as *mut usize).offset(free_bytes_index as isize);
                        *p_2 = (*p_2).wrapping_add(free_bytes);
                    }
                    free_bytes_index = free_bytes_index.wrapping_add(1);
                }
            }
            allocatable_bytes =
                allocatable_bytes.wrapping_add(area_end.wrapping_sub(BasePage::area_start(p as *const BasePage)));
            let _cmp = CmpEQImpl_usize_usize(allocatable_bytes, live_bytes.wrapping_add(free_bytes_of_class[0]));
            rt::check!(_cmp, V8_Fatal, c"allocatable_bytes == live_bytes + free_bytes_of_class[0]");
            PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
        }
        PrintIsolate(Heap::isolate((*this).heap_) as *mut rt::c_void, c"Minor Mark-Sweep Fragmentation: allocatable_bytes=%zu live_bytes=%zu free_bytes=%zu free_bytes_1K=%zu free_bytes_2K=%zu free_bytes_4K=%zu\n".as_ptr(), rt::va!(allocatable_bytes, live_bytes, free_bytes_of_class[0], free_bytes_of_class[1], free_bytes_of_class[2], free_bytes_of_class[3]));
    }
}

pub static MinorMarkSweepCollector_TraceFragmentation_free_size_class_limits: rt::Const<__Cr_array_b7f31<usize, 4>> =
    rt::Const::new(__Cr_array_b7f31::<usize, 4> { __elems_: [0, 1024, 2048, 4096] });

/// NewSpacePages with more live bytes than this threshold qualify for fast
/// evacuation.
pub unsafe fn NewSpacePageEvacuationThreshold() -> isize {
    (((*v8_flags.p()).minor_ms_page_promotion_threshold.to_i32() as usize)
        .wrapping_mul(MemoryChunkLayout::AllocatableMemoryInDataPage())
        / 100) as isize
}

pub unsafe fn ShouldMovePage(p: *mut NormalPage, live_bytes: isize, wasted_bytes: isize) -> bool {
    let heap = BasePage::heap(p as *const BasePage);
    let should_move_page = (live_bytes.wrapping_add(wasted_bytes) > NewSpacePageEvacuationThreshold()
        || MutablePage::AllocatedLabSize(p as *const MutablePage) == 0)
        && {
            let this_1 = Heap::new_space(heap) as *const NewSpace;
            ((**(this_1 as *const *const NewSpace_vtable)).IsPromotionCandidate)(this_1, p as *const MutablePage)
        }
        && Heap::CanExpandOldGeneration(heap, live_bytes as usize);
    if (*v8_flags.p()).trace_page_promotions.to_bool() {
        PrintIsolate(Heap::isolate(heap) as *mut rt::c_void, c"[Page Promotion] %p: collector=mms, should move: %d, live bytes = %zu, wasted bytes = %zu, promotion threshold = %zu, allocated labs size = %zu\n".as_ptr(), rt::va!(p, should_move_page as i32, live_bytes, wasted_bytes, NewSpacePageEvacuationThreshold(), MutablePage::AllocatedLabSize(p as *const MutablePage)));
    }
    if !should_move_page
        && MutablePage::AgeInNewSpace(p as *const MutablePage)
            == (*v8_flags.p()).minor_ms_max_page_age.to_u32() as usize
    {
        // Don't allocate on old pages so that recently allocated objects on the
        // page get a chance to die young. The page will be force promoted on the
        // next GC because `AllocatedLabSize` will be 0.
        BasePage::set_never_allocate_on_chunk(p as *mut BasePage, true);
    }
    should_move_page
}

impl MinorMarkSweepCollector {
    pub unsafe fn EvacuateExternalPointerReferencesDuringSweeping(this: *mut Self, p: *mut MutablePage) {
        let slots = MutablePage::internal_slot_set_127_3b083::<7>(p) as *mut BasicSlotSet<4>;
        if slots.is_null() {
            return;
        }
        let table = Isolate::external_pointer_table(Heap::isolate((*this).heap_));
        let young = Heap::young_external_pointer_space((*this).heap_);
        let old = Heap::old_external_pointer_space((*this).heap_);
        let callback =
            MinorMarkSweepCollector_EvacuateExternalPointerReferencesDuringSweeping_Lambda { table, young, old };
        BasicSlotSet::<4>::Iterate_1_Lambda(
            slots,
            BasePage::ChunkAddress(p as *const BasePage),
            0,
            MutablePage::BucketsInSlotSet(p),
            callback,
            FREE_EMPTY_BUCKETS,
        );
        // SURVIVOR_TO_EXTERNAL_POINTER remembered set will be freed later by the
        // sweeper.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorMarkSweepCollector_EvacuateExternalPointerReferencesDuringSweeping_Lambda {
    pub table: *mut ExternalPointerTable,
    pub young: *mut ExternalPointerTable_Space,
    pub old: *mut ExternalPointerTable_Space,
}

impl MinorMarkSweepCollector_EvacuateExternalPointerReferencesDuringSweeping_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, handle_location: usize) -> SlotCallbackResult {
        let handle = *(handle_location as *mut u32);
        ExternalPointerTable::Evacuate(
            (*this).table,
            (*this).young,
            (*this).old,
            handle,
            handle_location,
            evacuate_mark_mode::kClearMark,
            kAnyExternalPointerTagRange,
        );
        KEEP_SLOT
    }
}

impl MinorMarkSweepCollector {
    /// 'StartSweepNewSpace' and 'SweepNewLargeSpace' return true if any pages were
    /// promoted.
    pub unsafe fn StartSweepNewSpace(this: *mut Self) -> bool {
        let _gc_tracer_scope15 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MINOR_MS_SWEEP_NEW,
            thread_kind::kMain,
        ));
        let paged_space = PagedNewSpace::paged_space(Heap::paged_new_space((*this).heap_));
        PagedSpaceBase::ClearAllocatorState(paged_space as *mut PagedSpaceBase);
        let mut has_promoted_pages = false;
        Heap::StartResizeNewSpace((*this).heap_);
        let mut it = PagedSpaceBase::begin(paged_space as *mut PagedSpaceBase);
        while it.internal_op_ne_T_const_55b61(PagedSpaceBase::end(paged_space as *mut PagedSpaceBase)) {
            let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&mut PageIteratorImpl::<
                NormalPage,
                *mut NormalPage,
            >::internal_op_post_inc_i32_97e02(
                &raw mut it, 0
            ));
            let live_bytes_on_page = MutablePage::live_bytes(p as *const MutablePage) as isize;
            if live_bytes_on_page == 0 {
                if PagedSpaceForNewSpace::ShouldReleaseEmptyPage(paged_space) {
                    PagedSpaceForNewSpace::RemovePageFromSpace(paged_space, p);
                    MemoryAllocator::Free(
                        Heap::memory_allocator((*this).heap_),
                        memory_allocator_free_mode::kPool,
                        p as *mut MutablePage,
                    );
                } else {
                    Sweeper::SweepEmptyNewSpacePage(Self::sweeper(this), p);
                }
                continue;
            }
            if ShouldMovePage(p, live_bytes_on_page, BasePage::wasted_memory(p as *const BasePage) as isize) {
                Self::EvacuateExternalPointerReferencesDuringSweeping(this, p as *mut MutablePage);
                // free list categories will be relinked by the sweeper after sweeping is
                // done.
                BasePage::set_will_be_promoted(p as *mut BasePage, true);
                NewSpace::PromotePageToOldSpace(Heap::new_space((*this).heap_), p, kDoNotLinkCategory);
                has_promoted_pages = true;
                Sweeper::AddPromotedPage(Self::sweeper(this), p as *mut MutablePage);
            } else {
                // Page is not promoted. Sweep it instead.
                Sweeper::AddNewSpacePage(Self::sweeper(this), p);
            }
        }
        // Now that we have evacuated any external pointers, rebuild EPT free-lists
        // for the new space.
        ExternalPointerTable::SweepAndCompact(
            Isolate::external_pointer_table(Heap::isolate((*this).heap_)),
            Heap::young_external_pointer_space((*this).heap_),
            Isolate::counters(Heap::isolate((*this).heap_)),
        );
        has_promoted_pages
    }

    pub unsafe fn StartSweepNewSpaceWithStickyBits(this: *mut Self) {
        let _gc_tracer_scope16 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MINOR_MS_SWEEP_NEW,
            thread_kind::kMain,
        ));
        let paged_space = Heap::sticky_space((*this).heap_) as *mut PagedSpaceBase;
        PagedSpaceBase::ClearAllocatorState(paged_space);
        let mut it = PagedSpaceBase::begin(paged_space);
        while it.internal_op_ne_T_const_55b61(PagedSpaceBase::end(paged_space)) {
            let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&mut PageIteratorImpl::<
                NormalPage,
                *mut NormalPage,
            >::internal_op_post_inc_i32_97e02(
                &raw mut it, 0
            ));
            let live_bytes_on_page = MutablePage::live_bytes(p as *const MutablePage) as isize;
            if live_bytes_on_page == 0 {
                // Don't release empty pages with sticky bits, since there may be other
                // live old objects not accounted in current live bytes.
                Sweeper::SweepEmptyNewSpacePage(Self::sweeper(this), p);
                continue;
            }
            // TODO(333906585): Fix the promotion counter.
            Sweeper::AddPage(Self::sweeper(this), OLD_SPACE, p);
        }
        StickySpace::set_old_objects_size(paged_space as *mut StickySpace, PagedSpaceBase::Size(paged_space));
        // Now that we have evacuated any external pointers, rebuild EPT free-lists
        // for the new space.
        ExternalPointerTable::SweepAndCompact(
            Isolate::external_pointer_table(Heap::isolate((*this).heap_)),
            Heap::young_external_pointer_space((*this).heap_),
            Isolate::counters(Heap::isolate((*this).heap_)),
        );
    }

    pub unsafe fn SweepNewLargeSpace(this: *mut Self) -> bool {
        let _gc_tracer_scope17 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MINOR_MS_SWEEP_NEW_LO,
            thread_kind::kMain,
        ));
        let new_lo_space = Heap::new_lo_space((*this).heap_);
        let mut has_promoted_pages = false;
        let old_lo_space = Heap::lo_space((*this).heap_);
        let mut it = LargeObjectSpace::begin(new_lo_space as *mut LargeObjectSpace);
        while it.internal_op_ne_T_const_55b61(LargeObjectSpace::end(new_lo_space as *mut LargeObjectSpace)) {
            let current = PageIteratorImpl::<LargePage, *mut LargePage>::op_deref(&raw mut it);
            PageIteratorImpl::<LargePage, *mut LargePage>::internal_op_post_inc_i32_b3744(&raw mut it, 0);
            let object = LargePage::GetObject(current);
            if !(*(*this).non_atomic_marking_state_).base.internal_IsMarked_Tagged_HeapObject_const_7a5c7(object) {
                // Object is dead and page can be released.
                LargeObjectSpace::RemovePage(new_lo_space as *mut LargeObjectSpace, current);
                MemoryAllocator::Free(
                    Heap::memory_allocator((*this).heap_),
                    memory_allocator_free_mode::kImmediately,
                    current as *mut MutablePage,
                );
                continue;
            }
            MutablePage::ClearFlagNonExecutable(current as *mut MutablePage, MemoryChunk::TO_PAGE);
            MutablePage::SetFlagNonExecutable(current as *mut MutablePage, MemoryChunk::FROM_PAGE);
            MarkingProgressTracker::ResetIfEnabled(MutablePage::marking_progress_tracker(current as *mut MutablePage));
            Self::EvacuateExternalPointerReferencesDuringSweeping(this, current as *mut MutablePage);
            OldLargeObjectSpace::PromoteNewLargeObject(old_lo_space, current);
            has_promoted_pages = true;
            Sweeper::AddPromotedPage(Self::sweeper(this), current as *mut MutablePage);
        }
        LargeObjectSpace::set_objects_size(new_lo_space as *mut LargeObjectSpace, 0);
        has_promoted_pages
    }

    pub unsafe fn Sweep(this: *mut Self) {
        Sweeper::InitializeMinorSweeping((*this).sweeper_);
        let _gc_tracer_scope18 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MINOR_MS_SWEEP,
            thread_kind::kMain,
        ));
        if FlagValues::sticky_mark_bits.to_bool() {
            Self::StartSweepNewSpaceWithStickyBits(this);
        } else {
            Self::StartSweepNewSpace(this);
        }
        Self::SweepNewLargeSpace(this);
        Sweeper::StartMinorSweeping((*this).sweeper_);
        Sweeper::StartMinorSweeperTasks(Self::sweeper(this));
        let empty_new_space: bool = if FlagValues::sticky_mark_bits.to_bool() {
            StickySpace::young_objects_size(Heap::sticky_space((*this).heap_)) == 0
        } else {
            let this_1 = Heap::new_space((*this).heap_) as *const BaseSpace;
            ((**(this_1 as *const *const BaseSpace_vtable)).Size)(this_1) == 0
        };
        ArrayBufferSweeper::RequestSweep(
            Heap::array_buffer_sweeper((*this).heap_),
            array_buffer_sweeper_sweeping_type::kYoung,
            if empty_new_space {
                array_buffer_sweeper_treat_all_young_as_promoted::kYes
            } else {
                array_buffer_sweeper_treat_all_young_as_promoted::kNo
            },
        );
    }

    pub unsafe fn RequestGC(this: *mut Self) {
        if Self::is_in_atomic_pause(this) {
            return;
        }
        if __atomic_base_bool_0::exchange(&raw mut (*this).gc_finalization_requested_.base, true, memory_order_relaxed)
        {
            return;
        }
        StackGuard::RequestGC(Isolate::stack_guard(Heap::isolate((*this).heap_)));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationRememberedSetsMarkingWorklist {
    pub remembered_sets_marking_items_: vector_MarkingItem,
    pub remaining_remembered_sets_marking_items_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub remembered_sets_marking_index_generator_: IndexGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationRememberedSetsMarkingWorklist_Local {
    pub handler_: *mut YoungGenerationRememberedSetsMarkingWorklist,
    pub index_: __Cr_optional_15d95<usize>,
}

impl YoungGenerationRememberedSetsMarkingWorklist_Local {
    #[inline]
    pub unsafe fn new(handler: *mut YoungGenerationRememberedSetsMarkingWorklist) -> Self {
        Self { handler_: handler, index_: __Cr_optional_15d95::<usize>::__Cr_new_2e22f() }
    }

    #[inline]
    pub unsafe fn ProcessNextItem_YoungGenerationMarkingVisitor_1(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitor<1>,
    ) -> bool {
        YoungGenerationRememberedSetsMarkingWorklist::ProcessNextItem_YoungGenerationMarkingVisitor_1(
            (*this).handler_,
            visitor,
            &raw mut (*this).index_,
        )
    }

    #[inline]
    pub unsafe fn ProcessNextItem_YoungGenerationMarkingVisitor_0(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitor<0>,
    ) -> bool {
        YoungGenerationRememberedSetsMarkingWorklist::ProcessNextItem_YoungGenerationMarkingVisitor_0(
            (*this).handler_,
            visitor,
            &raw mut (*this).index_,
        )
    }
}

impl YoungGenerationRememberedSetsMarkingWorklist {
    #[inline]
    pub unsafe fn RemainingRememberedSetsMarkingIteams(this: *const Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).remaining_remembered_sets_marking_items_.base.base,
            memory_order_relaxed,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
    pub base: ParallelWorkItem,
    pub chunk_: *mut MutablePage,
    pub slots_type_: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_SlotsType,
    pub slot_set_: *mut SlotSet,
    pub background_slot_set_: *mut SlotSet,
}

impl YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
    #[inline(always)]
    pub unsafe fn typed_slot_set_(&self) -> *mut *mut TypedSlotSet {
        (&raw const *self as *mut u8).add(24) as *mut *mut TypedSlotSet
    }
}

pub type YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_SlotsType = i32;
pub mod young_generation_remembered_sets_marking_worklist_marking_item_slots_type {
    pub const kRegularSlots: i32 = 0;
    pub const kTypedSlots: i32 = 1;
}

impl YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
    #[inline]
    pub unsafe fn new_SlotSet_ptr(
        chunk: *mut MutablePage,
        slots_type: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_SlotsType,
        slot_set: *mut SlotSet,
        background_slot_set: *mut SlotSet,
    ) -> Self {
        Self {
            base: ParallelWorkItem::new(),
            chunk_: chunk,
            slots_type_: slots_type,
            slot_set_: slot_set,
            background_slot_set_: background_slot_set,
        }
    }

    #[inline]
    pub unsafe fn new(
        chunk: *mut MutablePage,
        slots_type: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_SlotsType,
        typed_slot_set: *mut TypedSlotSet,
    ) -> Self {
        let mut this = Self {
            base: ParallelWorkItem::new(),
            chunk_: chunk,
            slots_type_: slots_type,
            slot_set_: std::ptr::null_mut::<SlotSet>(),
            background_slot_set_: std::ptr::null_mut::<SlotSet>(),
        };
        *this.typed_slot_set_() = typed_slot_set;
        this
    }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut Heap { BasePage::heap((*this).chunk_ as *const BasePage) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationRootMarkingVisitor {
    pub base: RootVisitor,
    pub main_marking_visitor_: *mut YoungGenerationMarkingVisitor<0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationRootMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut YoungGenerationRootMarkingVisitor),
    pub delete: unsafe fn(*mut YoungGenerationRootMarkingVisitor),
    pub VisitRootPointers: unsafe fn(*mut YoungGenerationRootMarkingVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut YoungGenerationRootMarkingVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut YoungGenerationRootMarkingVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut YoungGenerationRootMarkingVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut YoungGenerationRootMarkingVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const YoungGenerationRootMarkingVisitor) -> GarbageCollector,
}

impl rt::Destroy for YoungGenerationRootMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungGenerationRootMarkingVisitor) { YoungGenerationRootMarkingVisitor::dtor(this) }
}

pub static YoungGenerationRootMarkingVisitor_VTABLE: rt::Const<
    (rt::VTable<YoungGenerationRootMarkingVisitor_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungGenerationRootMarkingVisitor_vtable {
        destroy: YoungGenerationRootMarkingVisitor::dtor,
        delete: |p0| unsafe {
            YoungGenerationRootMarkingVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
            YoungGenerationRootMarkingVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        VisitRootPointer: |p0, p1, p2, p3| unsafe {
            YoungGenerationRootMarkingVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3))
        },
        VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::VisitCompressedRootPointers(
                p0 as *mut RootVisitor,
                p1,
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitRunningCode: |p0, p1, p2| unsafe {
            RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
        collector: YoungGenerationRootMarkingVisitor::collector,
    },
},));

impl YoungGenerationRootMarkingVisitor {
    #[inline]
    pub unsafe fn collector(this: *const Self) -> GarbageCollector { garbage_collector::MINOR_MARK_SWEEPER }
}

/// Collector for young-generation only.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorMarkSweepCollector {
    pub heap_: *mut Heap,
    pub marking_worklists_: unique_ptr_MarkingWorklists,
    pub ephemeron_table_list_: unique_ptr_8dff,
    pub main_marking_visitor_: unique_ptr_YoungGenerationMarkingVisitor_0,
    pub marking_state_: *mut MarkingState,
    pub non_atomic_marking_state_: *mut NonAtomicMarkingState,
    pub sweeper_: *mut Sweeper,
    pub remembered_sets_marking_handler_: __Cr_unique_ptr_7f51_77f51,
    pub use_background_threads_in_cycle_: __Cr_optional_15d95<bool>,
    pub is_in_atomic_pause_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    pub gc_finalization_requested_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
}

impl MinorMarkSweepCollector {
    pub const kMaxParallelTasks: usize = 8;

    #[inline]
    pub unsafe fn ephemeron_table_list(this: *const Self) -> *mut Worklist_Tagged_EphemeronHashTable_128 {
        (*this).ephemeron_table_list_.get()
    }

    #[inline]
    pub unsafe fn marking_worklists(this: *mut Self) -> *mut MarkingWorklists { (*this).marking_worklists_.get() }

    #[inline]
    pub unsafe fn local_marking_worklists(this: *mut Self) -> *mut MarkingWorklists_Local {
        YoungGenerationMarkingVisitor::<0>::marking_worklists_local((*this).main_marking_visitor_.op_arrow())
    }

    #[inline]
    pub unsafe fn remembered_sets_marking_handler(
        this: *mut Self,
    ) -> *mut YoungGenerationRememberedSetsMarkingWorklist {
        (*this).remembered_sets_marking_handler_.get()
    }

    #[inline]
    pub unsafe fn main_marking_visitor(this: *mut Self) -> *mut YoungGenerationMarkingVisitor<0> {
        (*this).main_marking_visitor_.get()
    }

    #[inline]
    pub unsafe fn is_in_atomic_pause(this: *const Self) -> bool {
        __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).is_in_atomic_pause_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn gc_finalization_requsted(this: *const Self) -> bool {
        __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).gc_finalization_requested_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn UseBackgroundThreadsInCycle(this: *const Self) -> bool {
        *__Cr_optional_15d95::<bool>::__Cr_value_const_f94f7(&raw const (*this).use_background_threads_in_cycle_)
    }

    #[inline]
    pub unsafe fn sweeper(this: *mut Self) -> *mut Sweeper { (*this).sweeper_ }
}
