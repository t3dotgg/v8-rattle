// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/minor-mark-sweep-inl.h, src/heap/minor-mark-sweep.cc, src/heap/minor-mark-sweep.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_internal::ANY_EXTERNAL_POINTER_TAG_RANGE;
use crate::include::v8_platform::TaskPriority;
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::memory::{
    NewWith3Values, NewWithIsolateAndState, UniquePtrEphemeronHashTable, UniquePtrYoungGenerationMarkingVisitor,
    allocator, default_delete, make_unique_tagged_worklist, shared_ptr, unique_ptr,
};
use crate::lib::optional::optional_2;
use crate::lib::unordered_map::eq;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::platform::time::TimeDelta;
use crate::src::common::globals::{AllocationSpace, ConcurrencyMode, GarbageCollector, ThreadKind};
use crate::src::copies::lib::memory::{
    make_unique_marking_worklists, make_unique_young_generation_marking_visitor,
    make_unique_young_generation_remembered_sets_marking_worklist,
};
use crate::src::copies::lib::optional::lt_usize;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::array_buffer_sweeper::{ArrayBufferSweeperSweepingType, TreatAllYoungAsPromoted};
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, EmptyBucketMode, SlotCallbackResult};
use crate::src::heap::base::worklist::{Worklist, WorklistLocal};
use crate::src::heap::conservative_stack_visitor::{
    ConservativeStackVisitorBase, FilterLargeObject, FilterNormalObject, FilterPage,
};
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::cppgc_js::cpp_heap::{CppHeap, GarbageCollectionFlagValues};
use crate::src::heap::free_list::FreeMode;
use crate::src::heap::gc_tracer::{GCTracerScope, ScopeId};
use crate::src::heap::heap::{Heap, IterateRootsMode, SkipRoot, StackScanMode};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::HeapVisitor;
use crate::src::heap::index_generator::IndexGenerator;
use crate::src::heap::live_object_range::LiveObjectRange;
use crate::src::heap::mark_sweep_utilities::is_cpp_heap_marking_finished;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::marking_state::{MarkingState, NonAtomicMarkingState};
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklistsLocal};
use crate::src::heap::memory_allocator::MemoryAllocatorFreeMode;
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunkFlag};
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::{MutablePage, RememberedSetType};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{OldGenerationMemoryChunkIterator, PagedSpaceBase, StickySpace};
use crate::src::heap::parallel_work_item::ParallelWorkItem;
use crate::src::heap::remembered_set::{RememberedSet, UpdateTypedSlotHelper};
use crate::src::heap::slot_set::{SlotSet, SlotType, TypedSlotSet};
use crate::src::heap::sweeper::{PauseMajorSweepingScope, Sweeper};
use crate::src::heap::young_generation_marking_visitor::{
    YoungGenerationMarkingVisitationMode, YoungGenerationMarkingVisitor,
};
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, CompressedMaybeObjectSlot};
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTable,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::{FullMaybeObjectSlot, FullObjectSlot, SLOT_DATA_SIZE_USIZE};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
use crate::src::objects::union::UnionCppGCManagedBase;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::sandbox::compactible_external_entity_table::EvacuateMarkMode;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::utils::print_isolate;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne_2, raw_hash_set_2};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::is_any_code_space, src::heap::base_page::BasePage,
    src::objects::heap_object::is_free_space_or_filler, src::objects::object_predicates::is_heap_object_heap_object,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationRememberedSetsMarkingWorklist {
    pub remembered_sets_marking_items: vector<MarkingItem, allocator<MarkingItem>>,
    pub remaining_remembered_sets_marking_items: atomic<usize, __atomic_base<usize>>,
    pub remembered_sets_marking_index_generator: IndexGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationRememberedSetsMarkingWorklistLocal {
    pub handler: Ptr<YoungGenerationRememberedSetsMarkingWorklist>,
    pub index: optional_2<usize>,
}

impl YoungGenerationRememberedSetsMarkingWorklistLocal {
    #[inline]
    pub unsafe fn new(handler: Ptr<YoungGenerationRememberedSetsMarkingWorklist>) -> Self {
        Self { handler, index: optional_2::new() }
    }

    #[inline]
    pub unsafe fn process_next_item<const N: i32>(&self, visitor: Ptr<YoungGenerationMarkingVisitor<N>>) -> bool
    where
        YoungGenerationMarkingVisitor<N>: VisitObjectViaSlotInRememberedSet<CompressedMaybeObjectSlot>
            + VisitObjectViaSlotInRememberedSet<FullMaybeObjectSlot>,
    {
        self.handler.process_next_item(visitor, self.index.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingItem {
    pub base: ParallelWorkItem,
    pub chunk: Ptr<MutablePage>,
    pub slots_type: SlotsType,
    pub slot_set: Ptr<SlotSet>,
    pub background_slot_set: Ptr<SlotSet>,
}

impl MarkingItem {
    #[inline(always)]
    pub unsafe fn typed_slot_set(&self) -> Ptr<Ptr<TypedSlotSet>> {
        Ptr::new(&raw const self.slot_set as *mut Ptr<TypedSlotSet>)
    }
}

rt::derives!(MarkingItem, base: ParallelWorkItem);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SlotsType {
    RegularSlots,
    TypedSlots,
}

impl MarkingItem {
    #[inline]
    pub unsafe fn with_slot_set(
        chunk: Ptr<MutablePage>,
        slots_type: SlotsType,
        slot_set: Ptr<SlotSet>,
        background_slot_set: Ptr<SlotSet>,
    ) -> Self {
        Self { base: ParallelWorkItem::new(), chunk, slots_type, slot_set, background_slot_set }
    }

    #[inline]
    pub unsafe fn new(chunk: Ptr<MutablePage>, slots_type: SlotsType, typed_slot_set: Ptr<TypedSlotSet>) -> Self {
        let this = Self {
            base: ParallelWorkItem::new(),
            chunk,
            slots_type,
            slot_set: Ptr::null(),
            background_slot_set: Ptr::null(),
        };
        *this.typed_slot_set().m() = typed_slot_set;
        this
    }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.chunk.heap() }
}

impl YoungGenerationRememberedSetsMarkingWorklist {
    #[inline]
    pub unsafe fn remaining_remembered_sets_marking_iteams(&self) -> usize {
        self.remaining_remembered_sets_marking_items.load(MEMORY_ORDER_RELAXED)
    }
}

rt::forward!(MarkingItem as NewWithIsolateAndState<Ptr<MutablePage>, SlotsType, Ptr<SlotSet>, Ptr<SlotSet>>: new(chunk: Ptr<MutablePage>, slots_type: SlotsType, slot_set: Ptr<SlotSet>, background_slot_set: Ptr<SlotSet>) -> Self = Self::with_slot_set);
rt::forward!(MarkingItem as NewWith3Values<Ptr<MutablePage>, SlotsType, Ptr<TypedSlotSet>>: new(chunk: Ptr<MutablePage>, slots_type: SlotsType, typed_slot_set: Ptr<TypedSlotSet>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationRootMarkingVisitor {
    pub base: RootVisitor,
    pub main_marking_visitor:
        Ptr<YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>>,
}

rt::derives!(YoungGenerationRootMarkingVisitor, base: RootVisitor);

impl YoungGenerationRootMarkingVisitor {
    #[inline]
    pub unsafe fn collector(&self) -> GarbageCollector { GarbageCollector::MINOR_MARK_SWEEPER }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationRootMarkingVisitorVtable {
    pub destroy: unsafe fn(*mut YoungGenerationRootMarkingVisitor),
    pub delete: unsafe fn(*mut YoungGenerationRootMarkingVisitor),
    pub visit_root_pointers: unsafe fn(*mut YoungGenerationRootMarkingVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut YoungGenerationRootMarkingVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut YoungGenerationRootMarkingVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut YoungGenerationRootMarkingVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut YoungGenerationRootMarkingVisitor, u32),
    pub collector: unsafe fn(*const YoungGenerationRootMarkingVisitor) -> i32,
}

impl rt::Destroy for YoungGenerationRootMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungGenerationRootMarkingVisitor) {
        YoungGenerationRootMarkingVisitor::destroy(&*this)
    }
}

pub static YOUNG_GENERATION_ROOT_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<YoungGenerationRootMarkingVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: YoungGenerationRootMarkingVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            (*p0).visit_root_pointer(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut RootVisitor).visit_compressed_root_pointers(
                Root::from_raw(p1),
                Ptr::new(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut RootVisitor).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootVisitor).synchronize(SyncTag::from_raw(p1)) },
        collector: |p0| unsafe { (*p0).collector() as i32 },
    },
},));

/// Collector for young-generation only.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorMarkSweepCollector {
    pub heap: Ptr<Heap>,
    pub marking_worklists: unique_ptr<MarkingWorklists, default_delete<MarkingWorklists>>,
    pub ephemeron_table_list: UniquePtrEphemeronHashTable,
    pub main_marking_visitor: UniquePtrYoungGenerationMarkingVisitor,
    pub marking_state: Ptr<MarkingState>,
    pub non_atomic_marking_state: Ptr<NonAtomicMarkingState>,
    pub sweeper: Ptr<Sweeper>,
    pub remembered_sets_marking_handler: unique_ptr<
        YoungGenerationRememberedSetsMarkingWorklist,
        default_delete<YoungGenerationRememberedSetsMarkingWorklist>,
    >,
    pub use_background_threads_in_cycle: optional_2<bool>,
    pub is_in_atomic_pause: AtomicBool,
    pub gc_finalization_requested: AtomicBool,
}

impl MinorMarkSweepCollector {
    pub const MAX_PARALLEL_TASKS: usize = 8;

    #[inline]
    pub unsafe fn ephemeron_table_list(&self) -> Ptr<Worklist<Tagged<EphemeronHashTable>, 128>> {
        self.ephemeron_table_list.get()
    }

    #[inline]
    pub unsafe fn marking_worklists(&self) -> Ptr<MarkingWorklists> { self.marking_worklists.get() }

    #[inline]
    pub unsafe fn local_marking_worklists(&self) -> Ptr<MarkingWorklistsLocal> {
        self.main_marking_visitor.arrow().marking_worklists_local()
    }

    #[inline]
    // DCHECK_NOT_NULL(remembered_sets_marking_handler);
    pub unsafe fn remembered_sets_marking_handler(&self) -> Ptr<YoungGenerationRememberedSetsMarkingWorklist> {
        self.remembered_sets_marking_handler.get()
    }

    #[inline]
    pub unsafe fn main_marking_visitor(
        &self,
    ) -> Ptr<YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>> {
        self.main_marking_visitor.get()
    }

    #[inline]
    pub unsafe fn is_in_atomic_pause(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.is_in_atomic_pause, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn gc_finalization_requsted(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
            &self.gc_finalization_requested,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn use_background_threads_in_cycle(&self) -> bool { *self.use_background_threads_in_cycle.value() }

    #[inline]
    pub unsafe fn sweeper(&self) -> Ptr<Sweeper> { self.sweeper }
}

impl YoungGenerationRootMarkingVisitor {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn visit_root_pointer(&self, root: Root, description: Ptr<i8>, p: FullObjectSlot) {
        self.visit_pointers_impl(root, p, p.add(1));
    }

    #[inline(always)]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        self.visit_pointers_impl(root, start, end);
    }

    pub unsafe fn visit_pointers_impl(&self, root: Root, start: FullObjectSlot, end: FullObjectSlot) {
        if matches!(root, Root::StackRoots) {
            let mut slot = start;
            while slot.lt(end.base) {
                self.main_marking_visitor.visit_object_via_slot(slot);
                slot.inc::<{ SLOT_DATA_SIZE_USIZE }>();
            }
        } else {
            let mut slot = start;
            while slot.lt(end.base) {
                self.main_marking_visitor.visit_object_via_slot(slot);
                slot.inc::<{ SLOT_DATA_SIZE_USIZE }>();
            }
        }
    }
}

impl YoungGenerationRememberedSetsMarkingWorklist {
    pub unsafe fn process_next_item<const N: i32>(
        &self,
        visitor: Ptr<YoungGenerationMarkingVisitor<N>>,
        index: Ptr<optional_2<usize>>,
    ) -> bool
    where
        YoungGenerationMarkingVisitor<N>: VisitObjectViaSlotInRememberedSet<CompressedMaybeObjectSlot>
            + VisitObjectViaSlotInRememberedSet<FullMaybeObjectSlot>,
    {
        if self.remaining_remembered_sets_marking_items.load(MEMORY_ORDER_RELAXED) == 0 {
            return false;
        }
        loop {
            if index.to_bool() && lt_usize(index, Ptr::to(&mut self.remembered_sets_marking_items.size())) {
                let work_item = self.remembered_sets_marking_items.index_mut(*(*index).deref_mut());
                if work_item.try_acquire() {
                    self.remaining_remembered_sets_marking_items.fetch_sub(1, MEMORY_ORDER_RELAXED);
                    work_item.process(visitor);
                    let p = (*index).deref_mut();
                    *p.m() = (*p).wrapping_add(1);
                    return true;
                }
            }
            index.assign_move(Ptr::to(&mut self.remembered_sets_marking_index_generator.get_next()));
            if !index.to_bool() {
                return false;
            }
        }
    }
}

impl MarkingItem {
    pub unsafe fn process<const N: i32>(&self, visitor: Ptr<YoungGenerationMarkingVisitor<N>>)
    where
        YoungGenerationMarkingVisitor<N>: VisitObjectViaSlotInRememberedSet<CompressedMaybeObjectSlot>
            + VisitObjectViaSlotInRememberedSet<FullMaybeObjectSlot>,
    {
        if matches!(self.slots_type, SlotsType::RegularSlots) {
            self.mark_untyped_pointers(visitor);
        } else {
            self.mark_typed_pointers(visitor);
        }
    }

    pub unsafe fn mark_untyped_pointers<const N: i32>(&self, visitor: Ptr<YoungGenerationMarkingVisitor<N>>)
    where
        YoungGenerationMarkingVisitor<N>: VisitObjectViaSlotInRememberedSet<CompressedMaybeObjectSlot>,
    {
        let callback = move |slot: CompressedMaybeObjectSlot| self.check_and_mark_object(visitor, slot);
        if !self.slot_set.is_null() {
            let slot_count = RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::iterate_slot_set::<
                { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
            >(self.slot_set, self.chunk, callback, EmptyBucketMode::FREE_EMPTY_BUCKETS);
            if slot_count == 0 {
                BasicSlotSet::<4>::delete(self.slot_set.cast());
                self.m().slot_set = Ptr::null();
            }
        }
        if !self.background_slot_set.is_null() {
            let slot_count =
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::iterate_slot_set::<
                    { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                >(self.background_slot_set, self.chunk, callback, EmptyBucketMode::FREE_EMPTY_BUCKETS);
            if slot_count == 0 {
                BasicSlotSet::<4>::delete(self.background_slot_set.cast());
                self.m().background_slot_set = Ptr::null();
            }
        }
    }

    pub unsafe fn mark_typed_pointers<const N: i32>(&self, visitor: Ptr<YoungGenerationMarkingVisitor<N>>)
    where
        YoungGenerationMarkingVisitor<N>: VisitObjectViaSlotInRememberedSet<FullMaybeObjectSlot>,
    {
        // DCHECK_NULL(background_slot_set);
        // DCHECK_NOT_NULL(typed_slot_set);
        let slot_count = RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::iterate_typed_typed_slot_set(
            *self.typed_slot_set(),
            move |slot_type: SlotType, slot_address: usize| -> SlotCallbackResult {
                let mut object = UpdateTypedSlotHelper::get_target_object(self.heap(), slot_type, slot_address);
                let slot = FullMaybeObjectSlot::from_tagged_impl(object.p().cast());
                self.check_and_mark_object(visitor, slot)
            },
        );
        if slot_count == 0 {
            let p = *self.typed_slot_set();
            if !p.is_null() {
                p.delete();
            }
            *self.typed_slot_set().m() = Ptr::null();
        }
    }

    #[inline(always)]
    pub unsafe fn check_and_mark_object<TSlot: Copy, const N: i32>(
        &self,
        visitor: Ptr<YoungGenerationMarkingVisitor<N>>,
        slot: TSlot,
    ) -> SlotCallbackResult
    where
        YoungGenerationMarkingVisitor<N>: VisitObjectViaSlotInRememberedSet<TSlot>,
    {
        if <YoungGenerationMarkingVisitor<N> as VisitObjectViaSlotInRememberedSet<TSlot>>::visit_object_via_slot_in_remembered_set(&visitor, slot) { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT }
    }
}

pub trait VisitObjectViaSlotInRememberedSet<TSlot>: Sized {
    unsafe fn visit_object_via_slot_in_remembered_set(&self, slot: TSlot) -> bool;
}

// =============================================================================
// MinorMarkSweepCollector
// =============================================================================

pub unsafe fn estimate_max_number_of_remebered_sets(heap: Ptr<Heap>) -> i32 {
    // old space, lo space, trusted space and trusted lo space can have a maximum
    // of two remembered sets (OLD_TO_NEW and OLD_TO_NEW_BACKGROUND).
    // Code space and code lo space can have typed OLD_TO_NEW in addition.
    2i32.wrapping_mul(
        heap.old_space()
            .count_total_pages()
            .wrapping_add(heap.lo_space().page_count())
            .wrapping_add(heap.trusted_space().count_total_pages())
            .wrapping_add(heap.trusted_lo_space().page_count()),
    )
    .wrapping_add(
        3i32.wrapping_mul(heap.code_space().count_total_pages().wrapping_add(heap.code_lo_space().page_count())),
    )
}

impl YoungGenerationRememberedSetsMarkingWorklist {
    pub unsafe fn collect_items(ret: Ptr<vector<MarkingItem, allocator<MarkingItem>>>, heap: Ptr<Heap>) {
        *ret.m() = vector::new();
        let _items = rt::guard(ret);
        let max_remembered_set_count = estimate_max_number_of_remebered_sets(heap);
        ret.reserve(max_remembered_set_count as usize);
        OldGenerationMemoryChunkIterator::for_all(heap, move |chunk: Ptr<MutablePage>| {
            let slot_set = chunk.extract_slot_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>();
            let background_slot_set = chunk.extract_slot_set::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>();
            if !slot_set.is_null() || !background_slot_set.is_null() {
                ret.emplace_back_ref_ref(chunk, SlotsType::RegularSlots, slot_set, background_slot_set);
            }
            let typed_slot_set = chunk.extract_typed_slot_set();
            if !typed_slot_set.is_null() {
                rt::dcheck!(is_any_code_space(BasePage::owner_identity(&*chunk)));
                ret.emplace_back_with_3_args(chunk, SlotsType::TypedSlots, typed_slot_set);
            }
        });
        // DCHECK_LE(items.size(), max_remembered_set_count);
        core::mem::forget(_items);
    }
}

impl MarkingItem {
    pub unsafe fn merge_and_delete_remembered_sets(&self) {
        // DCHECK(IsAcquired());
        if matches!(self.slots_type, SlotsType::RegularSlots) {
            if !self.slot_set.is_null() {
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::merge_and_delete(self.chunk, self.slot_set);
            }
            if !self.background_slot_set.is_null() {
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::merge_and_delete(
                    self.chunk,
                    self.background_slot_set,
                );
            }
        } else if !(*self.typed_slot_set()).is_null() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::merge_and_delete_typed(
                self.chunk,
                *self.typed_slot_set(),
            );
        }
    }

    pub unsafe fn delete_remembered_sets(&self) {
        // DCHECK(IsAcquired());
        if matches!(self.slots_type, SlotsType::RegularSlots) {
            if !self.slot_set.is_null() {
                BasicSlotSet::<4>::delete(self.slot_set.cast());
            }
            if !self.background_slot_set.is_null() {
                BasicSlotSet::<4>::delete(self.background_slot_set.cast());
            }
        } else if !(*self.typed_slot_set()).is_null() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::delete_typed(*self.typed_slot_set());
        }
    }

    pub unsafe fn delete_sets_on_tear_down(&self) {
        if matches!(self.slots_type, SlotsType::RegularSlots) {
            if !self.slot_set.is_null() {
                BasicSlotSet::<4>::delete(self.slot_set.cast());
            }
            if !self.background_slot_set.is_null() {
                BasicSlotSet::<4>::delete(self.background_slot_set.cast());
            }
        } else if !(*self.typed_slot_set()).is_null() {
            let p = *self.typed_slot_set();
            if !p.is_null() {
                p.delete();
            }
        }
    }
}

impl YoungGenerationRememberedSetsMarkingWorklist {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        Self::collect_items(self.remembered_sets_marking_items.p(), heap);
        self.m().remaining_remembered_sets_marking_items =
            atomic::<usize, __atomic_base<usize>>::from_value(self.remembered_sets_marking_items.size());
        self.remembered_sets_marking_index_generator.construct(self.remembered_sets_marking_items.size());
    }

    pub unsafe fn destroy(&self) {
        for item in rt::each(
            self.remembered_sets_marking_items.begin_mut().__i,
            self.remembered_sets_marking_items.end_mut().__i,
        ) {
            if FlagValues::STICKY_MARK_BITS.to_value() {
                item.delete_remembered_sets();
            } else {
                item.merge_and_delete_remembered_sets();
            }
        }
        self.remembered_sets_marking_index_generator.destroy();
        self.remembered_sets_marking_items.destroy();
    }

    pub unsafe fn tear_down(&self) {
        for item in rt::each(
            self.remembered_sets_marking_items.begin_mut().__i,
            self.remembered_sets_marking_items.end_mut().__i,
        ) {
            item.delete_sets_on_tear_down();
        }
        self.remembered_sets_marking_items.clear();
        self.remaining_remembered_sets_marking_items.store(0, MEMORY_ORDER_RELAXED);
    }
}

impl YoungGenerationRootMarkingVisitor {
    pub unsafe fn construct(&self, collector: Ptr<MinorMarkSweepCollector>) {
        *self.p().cast::<RootVisitor>().m() = RootVisitor::new();
        self.m().vptr = Ptr::new(rt::table!(YOUNG_GENERATION_ROOT_MARKING_VISITOR_VTABLE));
        self.m().main_marking_visitor = collector.main_marking_visitor();
    }

    pub unsafe fn destroy(&self) { RootVisitor::destroy(self); }
}

impl MinorMarkSweepCollector {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().heap = heap;
        self.m().marking_worklists = unique_ptr::<MarkingWorklists, default_delete<MarkingWorklists>>::new();
        self.m().ephemeron_table_list = UniquePtrEphemeronHashTable::new();
        self.m().main_marking_visitor = UniquePtrYoungGenerationMarkingVisitor::new();
        self.m().marking_state = self.heap.marking_state();
        self.m().non_atomic_marking_state = self.heap.non_atomic_marking_state();
        self.m().sweeper = self.heap.sweeper();
        self.m().remembered_sets_marking_handler = unique_ptr::<
            YoungGenerationRememberedSetsMarkingWorklist,
            default_delete<YoungGenerationRememberedSetsMarkingWorklist>,
        >::new();
        self.m().use_background_threads_in_cycle = optional_2::<bool>::new();
        self.m().is_in_atomic_pause = AtomicBool::from_value(false);
        self.m().gc_finalization_requested = AtomicBool::from_value(false);
    }

    /// Perform Wrapper Tracing if in use.
    pub unsafe fn perform_wrapper_tracing(&self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_MARK_EMBEDDER_TRACING);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_MARK_EMBEDDER_TRACING);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::MINOR_MS_MARK_EMBEDDER_TRACING,
            ThreadKind::Main,
        ));
        self.local_marking_worklists().publish_cpp_heap_objects();
        CppHeap::from(self.heap.cpp_heap).advance_marking(
            TimeDelta::max(),
            optional_2::<usize>::from_value(usize::MAX),
            EmbedderStackState::MayContainHeapPointers,
        );
    }

    pub unsafe fn destroy(&self) {
        self.remembered_sets_marking_handler.destroy::<(), (), (), ()>();
        self.main_marking_visitor.destroy::<(), (), (), ()>();
        self.ephemeron_table_list.destroy::<(), (), (), ()>();
        self.marking_worklists.destroy::<(), (), (), ()>();
    }

    pub unsafe fn tear_down(&self) {
        if self.heap.incremental_marking().is_minor_marking() {
            rt::dcheck!(self.heap.concurrent_marking().is_stopped());
            self.remembered_sets_marking_handler.tear_down();
            self.main_marking_visitor.arrow().publish_worklists();
            self.heap.main_thread_local_heap.marking_barrier().publish_if_needed();
            // Marking barriers of LocalHeaps will be published in their destructors.
            self.marking_worklists.clear();
            self.ephemeron_table_list.arrow().clear();
        }
    }

    pub unsafe fn finish_concurrent_marking(&self) {
        if V8_FLAGS.concurrent_minor_ms_marking.to_value() || V8_FLAGS.parallel_marking.to_value() {
            // DCHECK_IMPLIES(!heap->concurrent_marking()->is_stopped(), heap->concurrent_marking()->garbage_collector()
            //     == GarbageCollector::MINOR_MARK_SWEEPER);
            self.heap.concurrent_marking().join();
        }
        check!(self.heap.concurrent_marking().is_stopped(), c"heap_->concurrent_marking()->IsStopped()");
        self.heap
            .tracer()
            .sample_concurrency_esimate(self.heap.concurrent_marking().fetch_and_reset_concurrency_estimate());
        CppHeap::from(self.heap.cpp_heap).finish_concurrent_marking_if_needed();
    }

    pub unsafe fn start_marking(&self, force_use_background_threads: bool) {
        // The state for background thread is saved here and maintained for the whole
        // GC cycle. Both CppHeap and regular V8 heap will refer to this flag.
        check!(!self.use_background_threads_in_cycle.has_value(), c"!use_background_threads_in_cycle_.has_value()");
        // Once we decided to start concurrent marking we always need to use
        // background threads, this is because Minor MS doesn't perform incremental
        // marking. should_use_background_threads() on worker isolates can be updated
        // concurrently from the main thread outside a task, so we shouldn't invoke it
        // here again as it could return a different result.
        self.m().use_background_threads_in_cycle =
            optional_2::from_value(force_use_background_threads || self.heap.should_use_background_threads());
        let cpp_heap = CppHeap::from(self.heap.cpp_heap);
        // CppHeap's marker must be initialized before the V8 marker to allow
        // exchanging of worklists.
        if cpp_heap.generational_gc_supported() {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_MARK_EMBEDDER_PROLOGUE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_MARK_EMBEDDER_PROLOGUE);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MINOR_MS_MARK_EMBEDDER_PROLOGUE,
                ThreadKind::Main,
            ));
            cpp_heap.initialize_marking(
                CollectionType::Minor,
                shared_ptr::new(),
                <Flags<GarbageCollectionFlagValues, u8>>::from_flag_garbage_collection_flag_values(
                    GarbageCollectionFlagValues::NoFlags,
                ),
            );
        }
        // DCHECK_NULL(ephemeron_table_list);
        self.ephemeron_table_list.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_tagged_worklist::<Tagged<EphemeronHashTable>, 128>()).0,
        ));
        // DCHECK_NULL(marking_worklists);
        self.marking_worklists.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_marking_worklists()).0));
        // DCHECK_NULL(main_marking_visitor);
        // DCHECK(ExternalPointerRememberedSetsEmpty(heap->sticky_space()));
        // DCHECK(ExternalPointerRememberedSetsEmpty(heap->paged_new_space()->paged_space()));
        FlagValues::STICKY_MARK_BITS.to_value();
        self.main_marking_visitor.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_young_generation_marking_visitor(self.heap)).0,
        ));
        // DCHECK_NULL(remembered_sets_marking_handler);
        self.remembered_sets_marking_handler.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_young_generation_remembered_sets_marking_worklist(self.heap)).0,
        ));
        if !cpp_heap.is_null() && cpp_heap.generational_gc_supported() {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_MARK_EMBEDDER_PROLOGUE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_MARK_EMBEDDER_PROLOGUE);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MINOR_MS_MARK_EMBEDDER_PROLOGUE,
                ThreadKind::Main,
            ));
            // start_tracing immediately starts marking which requires V8 worklists to
            // be set up.
            cpp_heap.start_marking();
        }
    }

    pub unsafe fn finish(&self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_FINISH);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_FINISH);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), ScopeId::MINOR_MS_FINISH, ThreadKind::Main));
        self.use_background_threads_in_cycle.reset();
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_FINISH_ENSURE_CAPACITY);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_FINISH_ENSURE_CAPACITY);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MINOR_MS_FINISH_ENSURE_CAPACITY,
                ThreadKind::Main,
            ));
            self.heap.resize_new_space();
        }
        if !FlagValues::STICKY_MARK_BITS.to_value() {
            self.heap.new_space().garbage_collection_epilogue();
        }
    }

    pub unsafe fn collect_garbage(&self) {
        // DCHECK(!heap->mark_compact_collector()->in_use());
        rt::dcheck!(self.heap.use_new_space());
        rt::dcheck!(!self.heap.array_buffer_sweeper().sweeping_in_progress());
        rt::dcheck!(!self.sweeper().are_minor_sweeper_tasks_running());
        // DCHECK(sweeper()->is_sweeping_done_for_space(OLD_SPACE));
        // DCHECK(sweeper()->is_sweeping_done_for_space(NEW_SPACE));
        FlagValues::STICKY_MARK_BITS.to_value();
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.is_in_atomic_pause,
            true,
            MEMORY_ORDER_RELAXED,
        );
        self.mark_live_objects();
        CppHeap::from(self.heap.cpp_heap).process_cross_thread_weakness();
        self.clear_non_live_references();
        CppHeap::from(self.heap.cpp_heap).finish_marking_and_process_weakness();
        self.sweep();
        self.finish();
        let isolate = self.heap.isolate();
        isolate.global_handles().update_list_of_young_nodes();
        isolate.traced_handles().update_list_of_young_nodes();
        isolate.stack_guard().clear_gc();
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.gc_finalization_requested,
            false,
            MEMORY_ORDER_RELAXED,
        );
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.is_in_atomic_pause,
            false,
            MEMORY_ORDER_RELAXED,
        );
    }
}

pub unsafe fn is_unmarked_object_in_young_generation(heap: Ptr<Heap>, p: FullObjectSlot) -> bool {
    if FlagValues::STICKY_MARK_BITS.to_value() {
        return HeapLayout::in_young_generation(p.deref());
    }
    // DCHECK_IMPLIES(HeapLayout::in_young_generation(*p), Heap::in_to_page(*p));
    HeapLayout::in_young_generation(p.deref())
        && !heap.non_atomic_marking_state().is_marked(cast::<HeapObject, Object, _, _>(p.deref()))
}

pub unsafe fn is_unmarked_object_in_young_generation_plain(p0: *mut Heap, p1: usize) -> bool {
    is_unmarked_object_in_young_generation(Ptr::new(p0), rt::same_bytes(p1))
}

impl MinorMarkSweepCollector {
    pub unsafe fn clear_non_live_references(&self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_CLEAR);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_CLEAR);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), ScopeId::MINOR_MS_CLEAR, ThreadKind::Main));
        let isolate = self.heap.isolate();
        if isolate.global_handles().has_young() || isolate.traced_handles().has_young() {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_CLEAR_WEAK_GLOBAL_HANDLES);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_CLEAR_WEAK_GLOBAL_HANDLES);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MINOR_MS_CLEAR_WEAK_GLOBAL_HANDLES,
                ThreadKind::Main,
            ));
            isolate
                .global_handles()
                .process_weak_young_objects(Ptr::null(), Some(is_unmarked_object_in_young_generation_plain));
            if CppHeap::from(self.heap.cpp_heap).generational_gc_supported() {
                isolate.traced_handles().reset_young_dead_nodes(Some(is_unmarked_object_in_young_generation_plain));
            } else {
                isolate
                    .traced_handles()
                    .process_weak_young_objects(Ptr::null(), Some(is_unmarked_object_in_young_generation_plain));
            }
        }
        // Clear ephemeron entries from EphemeronHashTables in the young generation
        // whenever the entry has a dead young generation key.
        //
        // Worklist is collected during marking.
        {
            // DCHECK_NOT_NULL(ephemeron_table_list);
            rt::scoped!(
                WorklistLocal<Tagged<EphemeronHashTable>, 128>,
                local_ephemeron_table_list = WorklistLocal::new(self.ephemeron_table_list.deref())
            );
            let mut table = <Tagged<EphemeronHashTable>>::new();
            while local_ephemeron_table_list.pop(table.p()) {
                let range = table.iterate_entries();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let i = begin.deref();
                    // Keys in EphemeronHashTables must be heap objects.
                    let key_slot = CompressedHeapObjectSlot::with_slot(
                        table
                            .raw_field_of_element_at(
                                HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                                    { ENTRY_SIZE },
                                    { ELEMENTS_START_INDEX },
                                >(i) as u32,
                            )
                            .base,
                    );
                    let key = key_slot.to_heap_object();
                    if HeapLayout::in_young_generation_heap_object(key)
                        && self.non_atomic_marking_state.is_unmarked(key)
                    {
                        table.remove_entry(i);
                    }
                    begin.inc();
                }
            }
        }
        self.ephemeron_table_list.reset::<(), (), (), ()>(Ptr::null());
        // Clear ephemeron entries from EphemeronHashTables in the old generation
        // whenever the entry has a dead young generation key.
        //
        // Does not need to be iterated as roots but is maintained in the GC to avoid
        // treating keys as strong. The set is populated from the write barrier and
        // the sweeper during promoted pages iteration.
        let table_map = self.heap.ephemeron_remembered_set().tables();
        let mut it = table_map.begin_mut();
        while !eq(it, table_map.end_mut()) {
            let mut table = it.first;
            let indices = it.second.p();
            let iti = raw_hash_set_2::<FlatHashSetPolicy<i32>>::begin_mut::<i32>(&*indices);
            while ne_2(iti.p(), Ptr::to(&mut raw_hash_set_2::<FlatHashSetPolicy<i32>>::end_mut::<i32>(&*indices))) {
                // Keys in EphemeronHashTables must be heap objects.
                let key_slot = CompressedHeapObjectSlot::with_slot(
                    table
                        .raw_field_of_element_at(
                            HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                                { ENTRY_SIZE },
                                { ELEMENTS_START_INDEX },
                            >(InternalIndex::new(*iti.deref::<i32>() as usize)) as u32,
                        )
                        .base,
                );
                let key = key_slot.to_heap_object();
                // There may be old generation entries left in the remembered set as
                // MinorMS only promotes pages after clearing non-live references.
                if !HeapLayout::in_young_generation_heap_object(key) {
                    raw_hash_set_2::<FlatHashSetPolicy<i32>>::erase_raw_hash_set_iterator::<i32>(
                        &*indices,
                        iti.post_inc(0),
                    );
                } else if self.non_atomic_marking_state.is_unmarked(key) {
                    table.remove_entry(InternalIndex::new(*iti.deref::<i32>() as usize));
                    raw_hash_set_2::<FlatHashSetPolicy<i32>>::erase_raw_hash_set_iterator::<i32>(
                        &*indices,
                        iti.post_inc(0),
                    );
                } else {
                    iti.inc();
                }
            }
            if raw_hash_set_2::<FlatHashSetPolicy<i32>>::empty(&*indices) {
                it = table_map.erase(it);
            } else {
                it.inc();
            }
        }
    }
}

pub unsafe fn visit_object_with_cpp_heap_pointer_field(
    isolate: Ptr<Isolate>,
    object: TaggedUnion<UnionCppGCManagedBase>,
    worklist: Ptr<MarkingWorklistsLocal>,
) {
    // DCHECK(is_cpp_heap_pointer_wrapper_object(object));
    rt::dcheck!(!HeapLayout::in_young_generation_heap_object(object.base));
    // Wrapper using cpp_heap_wrappable field.
    let wrappable = CppHeapObjectWrapper::from(object)
        .get_cpp_heap_wrappable(IsolateForPointerCompression::new(isolate), ANY_CPP_HEAP_POINTER);
    if !wrappable.is_null() {
        worklist.cpp_marking_state().mark_and_push(wrappable);
    }
}

impl MinorMarkSweepCollector {
    pub unsafe fn mark_roots_from_traced_handles(&self, root_visitor: Ptr<YoungGenerationRootMarkingVisitor>) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_MARK_TRACED_HANDLES);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_MARK_TRACED_HANDLES);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::MINOR_MS_MARK_TRACED_HANDLES,
            ThreadKind::Main,
        ));
        let cpp_heap = CppHeap::from(self.heap.cpp_heap);
        if cpp_heap.generational_gc_supported() {
            // Visit the Oilpan-to-V8 remembered set.
            self.heap.isolate().traced_handles().iterate_and_mark_young_roots_with_old_hosts(root_visitor.cast());
            // Visit the V8-to-Oilpan remembered set.
            cpp_heap.visit_cross_heap_remembered_set_if_needed(move |obj: TaggedUnion<UnionCppGCManagedBase>| {
                visit_object_with_cpp_heap_pointer_field(self.heap.isolate(), obj, self.local_marking_worklists());
            });
        } else {
            // Otherwise, visit all young roots.
            self.heap.isolate().traced_handles().iterate_young_roots(root_visitor.cast());
        }
    }

    pub unsafe fn mark_roots(
        &self,
        root_visitor: Ptr<YoungGenerationRootMarkingVisitor>,
        was_marked_incrementally: bool,
    ) {
        let isolate = self.heap.isolate();
        // Seed the root set.
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_MARK_SEED);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_MARK_SEED);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::MINOR_MS_MARK_SEED,
            ThreadKind::Main,
        ));
        isolate.traced_handles().compute_weakness_for_young_objects();
        // MinorMS treats all weak roots except for global handles as strong.
        // That is why we don't set skip_weak = true here and instead visit
        // global handles separately.
        self.heap.iterate_roots(
            root_visitor.cast(),
            EnumSet::<SkipRoot, i32> { bits: 783, _of: PhantomData },
            IterateRootsMode::MainIsolate,
        );
        isolate.global_handles().iterate_young_strong_and_dependent_roots(root_visitor.cast());
        self.mark_roots_from_traced_handles(root_visitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorMSConservativeStackVisitor {
    pub base: ConservativeStackVisitorBase<MinorMSConservativeStackVisitor>,
}

rt::derives!(MinorMSConservativeStackVisitor, base: ConservativeStackVisitorBase<MinorMSConservativeStackVisitor>);

impl MinorMSConservativeStackVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { ConservativeStackVisitorBase::<Self>::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, root_visitor: Ptr<YoungGenerationRootMarkingVisitor>) -> Self {
        let mut this = Self { base: ConservativeStackVisitorBase::<Self>::new(isolate, root_visitor.cast()) };
        this.vptr = Ptr::new(rt::table!(MINOR_MS_CONSERVATIVE_STACK_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn filter_page(chunk: Ptr<MemoryChunk>) -> bool {
        if FlagValues::STICKY_MARK_BITS.to_value() { !chunk.contains_only_old_objects() } else { chunk.is_to_page() }
    }

    #[inline]
    pub unsafe fn filter_large_object(p1: TaggedHeapObject, p2: MapWord) -> bool { true }

    #[inline]
    pub unsafe fn filter_normal_object(p1: TaggedHeapObject, p2: MapWord, p3: Ptr<MarkingBitmap>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorMSConservativeStackVisitorVtable {
    pub destroy: unsafe fn(*mut MinorMSConservativeStackVisitor),
    pub delete: unsafe fn(*mut MinorMSConservativeStackVisitor),
    pub visit_pointer: unsafe fn(*mut MinorMSConservativeStackVisitor, *const rt::c_void),
}

pub static MINOR_MS_CONSERVATIVE_STACK_VISITOR_VTABLE: rt::Const<(rt::VTable<MinorMSConservativeStackVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MinorMSConservativeStackVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_pointer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ConservativeStackVisitorBase<MinorMSConservativeStackVisitor>)
                    .visit_pointer(Ptr::new(p1))
            },
        },
    },));

rt::forward!(MinorMSConservativeStackVisitor as FilterPage: filter_page(chunk: Ptr<MemoryChunk>) -> bool = Self::filter_page);
rt::forward!(MinorMSConservativeStackVisitor as FilterLargeObject: filter_large_object(p1: TaggedHeapObject, p2: MapWord) -> bool = Self::filter_large_object);
rt::forward!(MinorMSConservativeStackVisitor as FilterNormalObject: filter_normal_object(p1: TaggedHeapObject, p2: MapWord, p3: Ptr<MarkingBitmap>) -> bool = Self::filter_normal_object);

impl MinorMarkSweepCollector {
    pub unsafe fn mark_roots_from_conservative_stack(&self, root_visitor: Ptr<YoungGenerationRootMarkingVisitor>) {
        let stack_scan_mode = self.heap.conservative_stack_scanning_mode_for_minor_gc();
        if matches!(stack_scan_mode, StackScanMode::None) || !self.heap.is_gc_with_stack() {
            return;
        }
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::CONSERVATIVE_STACK_SCANNING);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::CONSERVATIVE_STACK_SCANNING);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::CONSERVATIVE_STACK_SCANNING,
            ThreadKind::Main,
        ));
        let mut stack_visitor = MinorMSConservativeStackVisitor::new(self.heap.isolate(), root_visitor);
        self.heap.iterate_conservative_stack_roots_stack_visitor(stack_visitor.base.base.p(), stack_scan_mode);
    }

    pub unsafe fn mark_live_objects(&self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_MARK);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_MARK);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), ScopeId::MINOR_MS_MARK, ThreadKind::Main));
        let was_marked_incrementally = !self.heap.incremental_marking().is_stopped();
        if !was_marked_incrementally {
            self.start_marking(false);
        } else {
            let incremental_marking = self.heap.incremental_marking();
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_MARK_FINISH_INCREMENTAL);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_MARK_FINISH_INCREMENTAL);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MINOR_MS_MARK_FINISH_INCREMENTAL,
                ThreadKind::Main,
            ));
            rt::dcheck!(incremental_marking.is_minor_marking());
            // DCHECK(v8_flags.concurrent_minor_ms_marking);
            incremental_marking.stop();
            MarkingBarrier::publish_young(self.heap);
        }
        // DCHECK_NOT_NULL(marking_worklists);
        // DCHECK_NOT_NULL(main_marking_visitor);
        rt::object!(root_visitor = YoungGenerationRootMarkingVisitor::construct(self.p()));
        self.mark_roots(root_visitor, was_marked_incrementally);
        // CppGC starts parallel marking tasks that will trace TracedReferences.
        CppHeap::from(self.heap.cpp_heap()).enter_final_pause(self.heap.embedder_stack_state);
        {
            // Mark the transitive closure in parallel.
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_MARK_CLOSURE_PARALLEL);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_MARK_CLOSURE_PARALLEL);
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MINOR_MS_MARK_CLOSURE_PARALLEL,
                ThreadKind::Main,
            ));
            if V8_FLAGS.parallel_marking.to_value() {
                self.heap
                    .concurrent_marking()
                    .reschedule_job_if_needed(GarbageCollector::MINOR_MARK_SWEEPER, TaskPriority::UserBlocking);
            }
            self.drain_marking_worklist();
            self.finish_concurrent_marking();
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_MARK_CONSERVATIVE_STACK);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_MARK_CONSERVATIVE_STACK);
            let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MINOR_MS_MARK_CONSERVATIVE_STACK,
                ThreadKind::Main,
            ));
            self.mark_roots_from_conservative_stack(root_visitor);
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_MARK_CLOSURE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_MARK_CLOSURE);
            let _gc_tracer_scope_5 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MINOR_MS_MARK_CLOSURE,
                ThreadKind::Main,
            ));
            CppHeap::from(self.heap.cpp_heap()).enter_process_global_atomic_pause();
            self.drain_marking_worklist();
        }
        check!(self.local_marking_worklists().is_empty(), c"local_marking_worklists()->IsEmpty()");
        if was_marked_incrementally {
            // Disable the marking barrier after concurrent/parallel marking has
            // finished as it will reset page flags.
            rt::object!(pause_sweeping_scope = PauseMajorSweepingScope::construct(self.heap.sweeper()));
            MarkingBarrier::deactivate_young(self.heap);
        }
        self.main_marking_visitor.reset::<(), (), (), ()>(Ptr::null());
        self.marking_worklists.reset::<(), (), (), ()>(Ptr::null());
        self.remembered_sets_marking_handler.reset::<(), (), (), ()>(Ptr::null());
        if V8_FLAGS.minor_ms_trace_fragmentation.to_value() {
            self.trace_fragmentation();
        }
    }

    pub unsafe fn drain_marking_worklist(&self) {
        let remembered_sets =
            YoungGenerationRememberedSetsMarkingWorklistLocal::new(self.remembered_sets_marking_handler.get());
        let marking_worklists_local = self.local_marking_worklists();
        loop {
            marking_worklists_local.merge_on_hold();
            self.perform_wrapper_tracing();
            let mut heap_object = TaggedHeapObject::new();
            while marking_worklists_local.pop(heap_object.p()) {
                rt::dcheck!(!is_free_space_or_filler(heap_object));
                rt::dcheck!(is_heap_object_heap_object(heap_object));
                rt::dcheck!(self.heap.contains(heap_object));
                // DCHECK(!marking_state->is_unmarked(heap_object));
                // Maps won't change in the atomic pause, so the map can be read without
                // atomics.
                let map = cast::<Map, Object, _, Tagged<Map>>(heap_object.map_slot().deref());
                let visited_size = HeapVisitor::<
                    YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
                >::visit_map_young_generation_marking_visitor_parallel(
                    &self.main_marking_visitor, map, heap_object
                );
                if visited_size != 0 {
                    self.main_marking_visitor.arrow().increment_live_bytes_cached::<{ YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::ENTRIES_MASK_PARALLEL }>(MutablePage::from_heap_object(self.heap.isolate(), heap_object), visited_size as isize);
                }
            }
            if !(remembered_sets.process_next_item(self.main_marking_visitor.get())
                || !is_cpp_heap_marking_finished(self.heap, marking_worklists_local))
            {
                break;
            }
        }
    }

    pub unsafe fn trace_fragmentation(&self) {
        let new_space: Ptr<PagedSpaceBase> = if FlagValues::STICKY_MARK_BITS.to_value() {
            self.heap.sticky_space().cast()
        } else {
            self.heap.paged_new_space().paged_space_mut().cast()
        };
        let mut free_bytes_of_class: [usize; 4] = [0; 4];
        let mut live_bytes: usize = 0;
        let mut allocatable_bytes: usize = 0;
        let begin = new_space.begin_mut();
        let end = new_space.end_mut();
        while begin.ne(end) {
            let p = begin.deref();
            let mut free_start = p.area_start();
            let range = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::new(p);
            let begin_2 = range.begin();
            let end_2 = range.end();
            while begin_2.ne(end_2) {
                let pair { first: object, second: size } = begin_2.deref();
                let free_end = object.address();
                if free_end != free_start {
                    let free_bytes = free_end.wrapping_sub(free_start);
                    let mut free_bytes_index: i32 = 0;
                    for free_size_class_limit in
                        rt::values(FREE_SIZE_CLASS_LIMITS.p().begin().__i, FREE_SIZE_CLASS_LIMITS.p().end().__i)
                    {
                        if free_bytes >= free_size_class_limit {
                            let p_2 = free_bytes_of_class.p().cast::<usize>().offset(free_bytes_index as isize);
                            *p_2.m() = (*p_2).wrapping_add(free_bytes);
                        }
                        free_bytes_index = free_bytes_index.wrapping_add(1);
                    }
                }
                live_bytes = live_bytes.wrapping_add(*size.value_mut() as usize);
                free_start = free_end.wrapping_add(*size.value_mut() as usize);
                begin_2.inc();
            }
            let top = self.heap.new_space_top();
            let area_end: usize = if p.contains(top) { top } else { p.area_end() };
            if free_start != area_end {
                let free_bytes = area_end.wrapping_sub(free_start);
                let mut free_bytes_index: i32 = 0;
                for free_size_class_limit in
                    rt::values(FREE_SIZE_CLASS_LIMITS.p().begin().__i, FREE_SIZE_CLASS_LIMITS.p().end().__i)
                {
                    if free_bytes >= free_size_class_limit {
                        let p_2 = free_bytes_of_class.p().cast::<usize>().offset(free_bytes_index as isize);
                        *p_2.m() = (*p_2).wrapping_add(free_bytes);
                    }
                    free_bytes_index = free_bytes_index.wrapping_add(1);
                }
            }
            allocatable_bytes = allocatable_bytes.wrapping_add(area_end.wrapping_sub(p.area_start()));
            check_eq!(
                allocatable_bytes,
                live_bytes.wrapping_add(free_bytes_of_class[0]),
                c"allocatable_bytes == live_bytes + free_bytes_of_class[0]"
            );
            begin.inc_normal_page();
        }
        print_isolate(self.heap.isolate().cast(), c"Minor Mark-Sweep Fragmentation: allocatable_bytes=%zu live_bytes=%zu free_bytes=%zu free_bytes_1K=%zu free_bytes_2K=%zu free_bytes_4K=%zu\n".p(), rt::va!(allocatable_bytes, live_bytes, free_bytes_of_class[0], free_bytes_of_class[1], free_bytes_of_class[2], free_bytes_of_class[3]));
    }
}

pub static FREE_SIZE_CLASS_LIMITS: rt::Const<array<usize, 4>> =
    rt::Const::new(array::<usize, 4> { __elems: [0, 1024, 2048, 4096] });

/// NewSpacePages with more live bytes than this threshold qualify for fast
/// evacuation.
pub unsafe fn new_space_page_evacuation_threshold() -> isize {
    ((V8_FLAGS.minor_ms_page_promotion_threshold.to_value() as usize)
        .wrapping_mul(MemoryChunkLayout::allocatable_memory_in_data_page())
        / 100) as isize
}

pub unsafe fn should_move_page(p: Ptr<NormalPage>, live_bytes: isize, wasted_bytes: isize) -> bool {
    // DCHECK(v8_flags.page_promotion);
    // DCHECK(!v8_flags.sticky_mark_bits);
    let heap = p.heap();
    rt::dcheck!(!BasePage::never_evacuate(&*p));
    let should_move_page = (live_bytes.wrapping_add(wasted_bytes) > new_space_page_evacuation_threshold()
        || p.allocated_lab_size() == 0)
        && heap.new_space().is_promotion_candidate(p.cast())
        && heap.can_expand_old_generation(live_bytes as usize);
    if V8_FLAGS.trace_page_promotions.to_value() {
        print_isolate(heap.isolate().cast(), c"[Page Promotion] %p: collector=mms, should move: %d, live bytes = %zu, wasted bytes = %zu, promotion threshold = %zu, allocated labs size = %zu\n".p(), rt::va!(p, should_move_page as i32, live_bytes, wasted_bytes, new_space_page_evacuation_threshold(), p.allocated_lab_size()));
    }
    if !should_move_page && p.age_in_new_space() == V8_FLAGS.minor_ms_max_page_age.to_value() as usize {
        // Don't allocate on old pages so that recently allocated objects on the
        // page get a chance to die young. The page will be force promoted on the
        // next GC because `allocated_lab_size` will be 0.
        p.set_never_allocate_on_chunk(true);
    }
    should_move_page
}

impl MinorMarkSweepCollector {
    pub unsafe fn evacuate_external_pointer_references_during_sweeping(&self, p: Ptr<MutablePage>) {
        let slots =
            p.slot_set::<{ RememberedSetType::SURVIVOR_TO_EXTERNAL_POINTER as u32 }>().cast::<BasicSlotSet<4>>();
        if slots.is_null() {
            return;
        }
        let table = self.heap.isolate().external_pointer_table();
        let young = self.heap.young_external_pointer_space();
        let old = self.heap.old_external_pointer_space();
        let callback = move |handle_location: usize| -> SlotCallbackResult {
            let handle = *Ptr::new(handle_location as *mut u32);
            table.evacuate(
                young,
                old,
                handle,
                handle_location,
                EvacuateMarkMode::ClearMark,
                ANY_EXTERNAL_POINTER_TAG_RANGE,
            );
            SlotCallbackResult::KEEP_SLOT
        };
        slots.iterate::<{ BasicSlotSetAccessMode::NON_ATOMIC as u8 }, { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 }>(
            p.chunk_address(),
            0,
            p.buckets_in_slot_set(),
            callback,
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
        // DCHECK(slot_count);
        // SURVIVOR_TO_EXTERNAL_POINTER remembered set will be freed later by the
        // sweeper.
    }

    /// 'StartSweepNewSpace' and 'SweepNewLargeSpace' return true if any pages were
    /// promoted.
    pub unsafe fn start_sweep_new_space(&self) -> bool {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_SWEEP_NEW);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_SWEEP_NEW);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::MINOR_MS_SWEEP_NEW,
            ThreadKind::Main,
        ));
        let paged_space = self.heap.paged_new_space().paged_space_mut();
        paged_space.clear_allocator_state();
        let mut has_promoted_pages = false;
        self.heap.start_resize_new_space();
        let it = paged_space.begin_mut();
        while it.ne(paged_space.end_mut()) {
            let p = (*Ptr::to(&mut it.post_inc_normal_page(0))).deref();
            rt::dcheck!(MutablePage::sweeping_done(&*p));
            let live_bytes_on_page = p.live_bytes() as isize;
            if live_bytes_on_page == 0 {
                if paged_space.should_release_empty_page() {
                    paged_space.remove_page_from_space(p);
                    self.heap.memory_allocator_mut().free(MemoryAllocatorFreeMode::Pool, p.cast());
                } else {
                    self.sweeper().sweep_empty_new_space_page(p);
                }
                continue;
            }
            if should_move_page(p, live_bytes_on_page, p.wasted_memory() as isize) {
                self.evacuate_external_pointer_references_during_sweeping(p.cast());
                // free list categories will be relinked by the sweeper after sweeping is
                // done.
                p.set_will_be_promoted(true);
                self.heap.new_space().promote_page_to_old_space(p, FreeMode::DoNotLinkCategory);
                has_promoted_pages = true;
                self.sweeper().add_promoted_page(p.cast());
            } else {
                // Page is not promoted. Sweep it instead.
                self.sweeper().add_new_space_page(p);
            }
        }
        // Now that we have evacuated any external pointers, rebuild EPT free-lists
        // for the new space.
        self.heap
            .isolate()
            .external_pointer_table()
            .sweep_and_compact(self.heap.young_external_pointer_space(), self.heap.isolate().counters());
        has_promoted_pages
    }

    pub unsafe fn start_sweep_new_space_with_sticky_bits(&self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_SWEEP_NEW);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_SWEEP_NEW);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::MINOR_MS_SWEEP_NEW,
            ThreadKind::Main,
        ));
        let paged_space = self.heap.sticky_space().cast::<PagedSpaceBase>();
        paged_space.clear_allocator_state();
        let it = paged_space.begin_mut();
        while it.ne(paged_space.end_mut()) {
            let p = (*Ptr::to(&mut it.post_inc_normal_page(0))).deref();
            rt::dcheck!(MutablePage::sweeping_done(&*p));
            let live_bytes_on_page = p.live_bytes() as isize;
            if live_bytes_on_page == 0 {
                // Don't release empty pages with sticky bits, since there may be other
                // live old objects not accounted in current live bytes.
                self.sweeper().sweep_empty_new_space_page(p);
                continue;
            }
            // TODO(333906585): Fix the promotion counter.
            self.sweeper().add_page(AllocationSpace::OLD_SPACE, p);
        }
        paged_space.cast::<StickySpace>().set_old_objects_size(paged_space.size());
        // Now that we have evacuated any external pointers, rebuild EPT free-lists
        // for the new space.
        self.heap
            .isolate()
            .external_pointer_table()
            .sweep_and_compact(self.heap.young_external_pointer_space(), self.heap.isolate().counters());
    }

    pub unsafe fn sweep_new_large_space(&self) -> bool {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_SWEEP_NEW_LO);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_SWEEP_NEW_LO);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::MINOR_MS_SWEEP_NEW_LO,
            ThreadKind::Main,
        ));
        let new_lo_space = self.heap.new_lo_space();
        rt::dcheck!(!new_lo_space.is_null());
        let mut has_promoted_pages = false;
        let old_lo_space = self.heap.lo_space();
        let it = new_lo_space.begin_mut();
        while it.ne(new_lo_space.end_mut()) {
            let current = it.deref();
            it.post_inc(0);
            let object = current.get_object();
            if !self.non_atomic_marking_state.is_marked(object) {
                // Object is dead and page can be released.
                new_lo_space.remove_page(current);
                self.heap.memory_allocator_mut().free(MemoryAllocatorFreeMode::Immediately, current.cast());
                continue;
            }
            current.clear_flag_non_executable(MemoryChunkFlag::TO_PAGE);
            current.set_flag_non_executable(MemoryChunkFlag::FROM_PAGE);
            current.marking_progress_tracker().reset_if_enabled();
            self.evacuate_external_pointer_references_during_sweeping(current.cast());
            old_lo_space.promote_new_large_object(current);
            has_promoted_pages = true;
            self.sweeper().add_promoted_page(current.cast());
        }
        new_lo_space.set_objects_size(0);
        has_promoted_pages
    }

    pub unsafe fn sweep(&self) {
        rt::dcheck!(!self.sweeper().are_minor_sweeper_tasks_running());
        self.sweeper.initialize_minor_sweeping();
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_SWEEP);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_SWEEP);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), ScopeId::MINOR_MS_SWEEP, ThreadKind::Main));
        if FlagValues::STICKY_MARK_BITS.to_value() {
            self.start_sweep_new_space_with_sticky_bits();
        } else {
            self.start_sweep_new_space();
        }
        self.sweep_new_large_space();
        self.sweeper.start_minor_sweeping();
        self.sweeper().start_minor_sweeper_tasks();
        rt::dcheck!(0 == self.heap.new_lo_space().size());
        let empty_new_space: bool = if FlagValues::STICKY_MARK_BITS.to_value() {
            self.heap.sticky_space().young_objects_size() == 0
        } else {
            self.heap.new_space().size() == 0
        };
        self.heap.array_buffer_sweeper().request_sweep(
            ArrayBufferSweeperSweepingType::Young,
            if empty_new_space { TreatAllYoungAsPromoted::Yes } else { TreatAllYoungAsPromoted::No },
        );
    }

    pub unsafe fn request_gc(&self) {
        if self.is_in_atomic_pause() {
            return;
        }
        // DCHECK(v8_flags.concurrent_minor_ms_marking);
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            &self.gc_finalization_requested,
            true,
            MEMORY_ORDER_RELAXED,
        ) {
            return;
        }
        self.heap.isolate().stack_guard().request_gc();
    }
}
