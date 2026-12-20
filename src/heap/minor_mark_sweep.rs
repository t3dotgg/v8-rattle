// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/minor-mark-sweep-inl.h, src/heap/minor-mark-sweep.cc, src/heap/minor-mark-sweep.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::v8_profiler;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_internal::ANY_EXTERNAL_POINTER_TAG_RANGE;
use crate::include::v8_platform::TaskPriority;
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseBool, AtomicBaseTrue, AtomicBaseUsize, AtomicUsize, MEMORY_ORDER_RELAXED, atomic};
use crate::lib::hash_table::HashIteratorEphemeronHashTable;
use crate::lib::memory::{
    UniquePtrEphemeronHashTableTaggedWorklist, UniquePtrMarkingWorklists, UniquePtrYoungGenerationMarkingVisitor,
    UniquePtrYoungGenerationRememberedSetsMarkingWorklist, make_unique_3, make_unique_4, shared_ptr,
};
use crate::lib::optional::{OptionalDestructBaseTrue, optional};
use crate::lib::unordered_map::{UnorderedMapI32FlatHashSet, __hash_map_iterator, eq};
use crate::lib::utility::PairHeapObjectTagged;
use crate::lib::vector::VectorMarkingItem;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq_3};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::safepoint_table::New;
use crate::src::common::globals::{
    AccessMode, AllocationSpace, ConcurrencyMode, GarbageCollector, HeapObjectReferenceType, ThreadKind,
};
use crate::src::common::ptr_compr::MainCage;
use crate::src::copies::lib::optional::lt_usize;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::mark_compact;
use crate::src::heap::array_buffer_sweeper::{ArrayBufferSweeper, ArrayBufferSweeperSweepingType, TreatAllYoungAsPromoted};
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, EmptyBucketMode, SlotCallbackResult};
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::worklist::{WorklistEphemeronHashTable128, WorklistLocalEphemeronHashTable128};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::{BaseSpace, BaseSpaceVtable};
use crate::src::heap::collection_barrier::Construct;
use crate::src::heap::concurrent_marking::ConcurrentMarking;
use crate::src::heap::conservative_stack_visitor::{
    ConservativeStackVisitorBase, FilterLargeObject, FilterNormalObject, FilterPage,
};
use crate::src::heap::cppgc_internal::remembered_set;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::cppgc_js::cpp_heap::{CppHeap, GarbageCollectionFlagValues};
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::free_list::FreeMode;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerScope, ScopeId};
use crate::src::heap::heap::{Heap, IterateRootsMode, SkipRoot, StackScanMode};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::HeapVisitorVtable;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::index_generator::IndexGenerator;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::{LargeObjectSpace, OldLargeObjectSpace};
use crate::src::heap::live_object_range::{LiveObjectRange, LiveObjectRangeIterator};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::Call_2;
use crate::src::heap::mark_sweep_utilities::is_cpp_heap_marking_finished;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::marking_state::{MarkingState, NonAtomicMarkingState};
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklistsLocal};
use crate::src::heap::memory_allocator::{MemoryAllocator, MemoryAllocatorFreeMode};
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunkFlag};
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::{MutablePage, RememberedSetType};
use crate::src::heap::new_spaces::{NewSpace, NewSpaceVtable, PagedNewSpace, PagedSpaceForNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{OldGenerationMemoryChunkIterator, PagedSpaceBase, StickySpace};
use crate::src::heap::parallel_work_item::ParallelWorkItem;
use crate::src::heap::remembered_set::{RememberedSet, UpdateTypedSlotHelper};
use crate::src::heap::slot_set::{SlotSet, SlotType, TypedSlotSet, TypedSlotSetVtable};
use crate::src::heap::spaces::PageIteratorImpl;
use crate::src::heap::sweeper::{PauseMajorSweepingScope, Sweeper};
use crate::src::heap::young_generation_marking_visitor::{
    VisitObjectViaSlotInRememberedSet, YoungGenerationMarkingVisitationMode, YoungGenerationMarkingVisitorVtable,
};
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase,
    ObjectHashTableBase,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::{FullMaybeObjectSlot, FullObjectSlot, SlotBaseFullObjectSlot};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::UnionCppHeapExternalObject;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::sandbox::compactible_external_entity_table::EvacuateMarkMode;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ExternalPointerTableSpace};
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::utils::print_isolate;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetI32Allocator, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorI32FlatHashSetPolicy, ne, raw_hash_set,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationRememberedSetsMarkingWorklist {
    pub remembered_sets_marking_items: VectorMarkingItem,
    pub remaining_remembered_sets_marking_items: AtomicUsize,
    pub remembered_sets_marking_index_generator: IndexGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationRememberedSetsMarkingWorklistLocal {
    pub handler: *mut YoungGenerationRememberedSetsMarkingWorklist,
    pub index: optional<usize>,
}

impl YoungGenerationRememberedSetsMarkingWorklistLocal {
    #[inline]
    pub unsafe fn new(handler: *mut YoungGenerationRememberedSetsMarkingWorklist) -> Self {
        Self { handler, index: optional::<usize>::new_2() }
    }

    #[inline]
    pub unsafe fn process_next_item<const N: i32>(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) -> bool
    where
        YoungGenerationMarkingVisitorVtable<N>: VisitObjectViaSlotInRememberedSet<CompressedMaybeObjectSlot>
            + VisitObjectViaSlotInRememberedSet<FullMaybeObjectSlot>,
    {
        YoungGenerationRememberedSetsMarkingWorklist::process_next_item::<N>(
            (*this).handler,
            visitor,
            &raw mut (*this).index,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingItem {
    pub base: ParallelWorkItem,
    pub chunk: *mut MutablePage,
    pub slots_type: SlotsType,
    pub slot_set: *mut SlotSet,
    pub background_slot_set: *mut SlotSet,
}

impl MarkingItem {
    #[inline(always)]
    pub unsafe fn typed_slot_set(&self) -> *mut *mut TypedSlotSet { &raw const self.slot_set as *mut *mut TypedSlotSet }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SlotsType {
    RegularSlots,
    TypedSlots,
}

impl MarkingItem {
    #[inline]
    pub unsafe fn with_slot_set(
        chunk: *mut MutablePage,
        slots_type: SlotsType,
        slot_set: *mut SlotSet,
        background_slot_set: *mut SlotSet,
    ) -> Self {
        Self { base: ParallelWorkItem::new(), chunk, slots_type, slot_set, background_slot_set }
    }

    #[inline]
    pub unsafe fn new(chunk: *mut MutablePage, slots_type: SlotsType, typed_slot_set: *mut TypedSlotSet) -> Self {
        let mut this = Self {
            base: ParallelWorkItem::new(),
            chunk,
            slots_type,
            slot_set: std::ptr::null_mut::<SlotSet>(),
            background_slot_set: std::ptr::null_mut::<SlotSet>(),
        };
        *this.typed_slot_set() = typed_slot_set;
        this
    }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut Heap { BasePage::heap((*this).chunk as *const BasePage) }
}

impl YoungGenerationRememberedSetsMarkingWorklist {
    #[inline]
    pub unsafe fn remaining_remembered_sets_marking_iteams(this: *const Self) -> usize {
        AtomicBaseUsize::load(
            &raw const (*this).remaining_remembered_sets_marking_items.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }
}

impl New<*mut MutablePage, SlotsType, *mut SlotSet, *mut SlotSet> for MarkingItem {
    #[inline(always)]
    unsafe fn new(
        chunk: *mut MutablePage,
        slots_type: SlotsType,
        slot_set: *mut SlotSet,
        background_slot_set: *mut SlotSet,
    ) -> Self {
        MarkingItem::with_slot_set(chunk, slots_type, slot_set, background_slot_set)
    }
}

impl v8_profiler::New<*mut MutablePage, SlotsType, *mut TypedSlotSet> for MarkingItem {
    #[inline(always)]
    unsafe fn new(chunk: *mut MutablePage, slots_type: SlotsType, typed_slot_set: *mut TypedSlotSet) -> Self {
        MarkingItem::new(chunk, slots_type, typed_slot_set)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationRootMarkingVisitor {
    pub base: RootVisitor,
    pub main_marking_visitor:
        *mut YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
}

impl YoungGenerationRootMarkingVisitor {
    #[inline]
    pub unsafe fn collector(this: *const Self) -> GarbageCollector { GarbageCollector::MINOR_MARK_SWEEPER }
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
    unsafe fn destroy(this: *mut YoungGenerationRootMarkingVisitor) { YoungGenerationRootMarkingVisitor::destroy(this) }
}

pub static YOUNG_GENERATION_ROOT_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<YoungGenerationRootMarkingVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungGenerationRootMarkingVisitorVtable {
        destroy: YoungGenerationRootMarkingVisitor::destroy,
        delete: |p0| unsafe {
            YoungGenerationRootMarkingVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            YoungGenerationRootMarkingVisitor::visit_root_pointers(
                p0,
                Root::root(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            YoungGenerationRootMarkingVisitor::visit_root_pointer(p0, Root::root(p1), p2, rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::visit_compressed_root_pointers(
                p0 as *mut RootVisitor,
                Root::root(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe {
            RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::sync_tag(p1)) },
        collector: |p0| unsafe { YoungGenerationRootMarkingVisitor::collector(p0) as i32 },
    },
},));

/// Collector for young-generation only.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorMarkSweepCollector {
    pub heap: *mut Heap,
    pub marking_worklists: UniquePtrMarkingWorklists,
    pub ephemeron_table_list: UniquePtrEphemeronHashTableTaggedWorklist,
    pub main_marking_visitor: UniquePtrYoungGenerationMarkingVisitor,
    pub marking_state: *mut MarkingState,
    pub non_atomic_marking_state: *mut NonAtomicMarkingState,
    pub sweeper: *mut Sweeper,
    pub remembered_sets_marking_handler: UniquePtrYoungGenerationRememberedSetsMarkingWorklist,
    pub use_background_threads_in_cycle: optional<bool>,
    pub is_in_atomic_pause: atomic<bool, AtomicBaseBool>,
    pub gc_finalization_requested: atomic<bool, AtomicBaseBool>,
}

impl MinorMarkSweepCollector {
    pub const MAX_PARALLEL_TASKS: usize = 8;

    #[inline]
    pub unsafe fn ephemeron_table_list(this: *const Self) -> *mut WorklistEphemeronHashTable128 {
        (*this).ephemeron_table_list.get()
    }

    #[inline]
    pub unsafe fn marking_worklists(this: *mut Self) -> *mut MarkingWorklists { (*this).marking_worklists.get() }

    #[inline]
    pub unsafe fn local_marking_worklists(this: *mut Self) -> *mut MarkingWorklistsLocal {
        YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::marking_worklists_local((*this).main_marking_visitor.arrow())
    }

    #[inline]
    pub unsafe fn remembered_sets_marking_handler(
        this: *mut Self,
    ) -> *mut YoungGenerationRememberedSetsMarkingWorklist {
        (*this).remembered_sets_marking_handler.get()
    }

    #[inline]
    pub unsafe fn main_marking_visitor(
        this: *mut Self,
    ) -> *mut YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }> {
        (*this).main_marking_visitor.get()
    }

    #[inline]
    pub unsafe fn is_in_atomic_pause(this: *const Self) -> bool {
        AtomicBaseBool::load(&raw const (*this).is_in_atomic_pause.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn gc_finalization_requsted(this: *const Self) -> bool {
        AtomicBaseBool::load(&raw const (*this).gc_finalization_requested.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn use_background_threads_in_cycle(this: *const Self) -> bool {
        *optional::<bool>::value(&raw const (*this).use_background_threads_in_cycle)
    }

    #[inline]
    pub unsafe fn sweeper(this: *mut Self) -> *mut Sweeper { (*this).sweeper }
}

impl YoungGenerationRootMarkingVisitor {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn visit_root_pointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::visit_pointers_impl(this, root, p, p.base.add_u32(1));
    }

    #[inline(always)]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        Self::visit_pointers_impl(this, root, start, end);
    }

    pub unsafe fn visit_pointers_impl(this: *mut Self, root: Root, start: FullObjectSlot, end: FullObjectSlot) {
        if matches!(root, Root::StackRoots) {
            let mut slot = start;
            while slot.base.lt(end.base) {
                YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::visit_object_via_slot::<FullObjectSlot>((*this).main_marking_visitor, slot);
                SlotBaseFullObjectSlot::inc_2(&raw mut slot as *mut SlotBaseFullObjectSlot);
            }
        } else {
            let mut slot = start;
            while slot.base.lt(end.base) {
                YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::visit_object_via_slot::<FullObjectSlot>((*this).main_marking_visitor, slot);
                SlotBaseFullObjectSlot::inc_2(&raw mut slot as *mut SlotBaseFullObjectSlot);
            }
        }
    }
}

impl YoungGenerationRememberedSetsMarkingWorklist {
    pub unsafe fn process_next_item<const N: i32>(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitorVtable<N>,
        index: *mut optional<usize>,
    ) -> bool
    where
        YoungGenerationMarkingVisitorVtable<N>: VisitObjectViaSlotInRememberedSet<CompressedMaybeObjectSlot>
            + VisitObjectViaSlotInRememberedSet<FullMaybeObjectSlot>,
    {
        if AtomicBaseUsize::load(
            &raw const (*this).remaining_remembered_sets_marking_items.base.base,
            MEMORY_ORDER_RELAXED,
        ) == 0
        {
            return false;
        }
        loop {
            if (*index).to_bool()
                && lt_usize(index, &VectorMarkingItem::size(&raw const (*this).remembered_sets_marking_items))
            {
                let work_item = VectorMarkingItem::index(
                    &raw mut (*this).remembered_sets_marking_items,
                    *optional::<usize>::deref_mut(index),
                );
                if ParallelWorkItem::try_acquire(work_item as *mut ParallelWorkItem) {
                    AtomicBaseTrue::<usize>::fetch_sub(
                        &raw mut (*this).remaining_remembered_sets_marking_items.base,
                        1,
                        MEMORY_ORDER_RELAXED,
                    );
                    MarkingItem::process::<N>(work_item, visitor);
                    let p = optional::<usize>::deref_mut(index);
                    *p = (*p).wrapping_add(1);
                    return true;
                }
            }
            optional::<usize>::assign_move(
                index,
                &mut IndexGenerator::get_next(&raw mut (*this).remembered_sets_marking_index_generator),
            );
            if !(*index).to_bool() {
                return false;
            }
        }
    }
}

impl MarkingItem {
    pub unsafe fn process<const N: i32>(this: *mut Self, visitor: *mut YoungGenerationMarkingVisitorVtable<N>)
    where
        YoungGenerationMarkingVisitorVtable<N>: VisitObjectViaSlotInRememberedSet<CompressedMaybeObjectSlot>
            + VisitObjectViaSlotInRememberedSet<FullMaybeObjectSlot>,
    {
        if matches!((*this).slots_type, SlotsType::RegularSlots) {
            Self::mark_untyped_pointers::<N>(this, visitor);
        } else {
            Self::mark_typed_pointers::<N>(this, visitor);
        }
    }

    pub unsafe fn mark_untyped_pointers<const N: i32>(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) where
        YoungGenerationMarkingVisitorVtable<N>: VisitObjectViaSlotInRememberedSet<CompressedMaybeObjectSlot>,
    {
        let callback = MarkUntypedPointersClosure::<YoungGenerationMarkingVisitorVtable<N>> { this_: this, visitor };
        if !(*this).slot_set.is_null() {
            let slot_count =
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::iterate_slot_set::<
                    MarkUntypedPointersClosure<YoungGenerationMarkingVisitorVtable<N>>,
                    { AccessMode::NON_ATOMIC as i32 },
                    { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                >((*this).slot_set, (*this).chunk, callback, EmptyBucketMode::FREE_EMPTY_BUCKETS);
            if slot_count == 0 {
                BasicSlotSet::<4>::delete((*this).slot_set as *mut BasicSlotSet<4>);
                (*this).slot_set = std::ptr::null_mut::<SlotSet>();
            }
        }
        if !(*this).background_slot_set.is_null() {
            let slot_count =
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::iterate_slot_set::<
                    MarkUntypedPointersClosure<YoungGenerationMarkingVisitorVtable<N>>,
                    { AccessMode::NON_ATOMIC as i32 },
                    { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                >(
                    (*this).background_slot_set, (*this).chunk, callback, EmptyBucketMode::FREE_EMPTY_BUCKETS
                );
            if slot_count == 0 {
                BasicSlotSet::<4>::delete((*this).background_slot_set as *mut BasicSlotSet<4>);
                (*this).background_slot_set = std::ptr::null_mut::<SlotSet>();
            }
        }
    }

    pub unsafe fn mark_typed_pointers<const N: i32>(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) where
        YoungGenerationMarkingVisitorVtable<N>: VisitObjectViaSlotInRememberedSet<FullMaybeObjectSlot>,
    {
        let slot_count = RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::iterate_typed_typed_slot_set::<
            MarkTypedPointersClosure<YoungGenerationMarkingVisitorVtable<N>>,
        >(
            *(*this).typed_slot_set(),
            MarkTypedPointersClosure::<YoungGenerationMarkingVisitorVtable<N>> { this_: this, visitor },
        );
        if slot_count == 0 {
            let p = *(*this).typed_slot_set();
            if !p.is_null() {
                ((**(p as *const *const TypedSlotSetVtable)).delete)(p);
            }
            *(*this).typed_slot_set() = std::ptr::null_mut::<TypedSlotSet>();
        }
    }

    #[inline(always)]
    pub unsafe fn check_and_mark_object<const N: i32, TSlot: Copy>(
        this: *mut Self,
        visitor: *mut YoungGenerationMarkingVisitorVtable<N>,
        slot: TSlot,
    ) -> SlotCallbackResult
    where
        YoungGenerationMarkingVisitorVtable<N>: VisitObjectViaSlotInRememberedSet<TSlot>,
    {
        if <YoungGenerationMarkingVisitorVtable<N> as VisitObjectViaSlotInRememberedSet<TSlot>>::visit_object_via_slot_in_remembered_set(visitor, slot) { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkUntypedPointersClosure<Visitor> {
    pub this_: *mut MarkingItem,
    pub visitor: *mut Visitor,
}

impl<const N: i32> MarkUntypedPointersClosure<YoungGenerationMarkingVisitorVtable<N>> {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult
    where
        YoungGenerationMarkingVisitorVtable<N>: VisitObjectViaSlotInRememberedSet<CompressedMaybeObjectSlot>,
    {
        MarkingItem::check_and_mark_object::<N, CompressedMaybeObjectSlot>((*this).this_, (*this).visitor, slot)
    }
}

impl<const N: i32> mark_compact::Call for MarkUntypedPointersClosure<YoungGenerationMarkingVisitorVtable<N>>
where
    YoungGenerationMarkingVisitorVtable<N>: VisitObjectViaSlotInRememberedSet<CompressedMaybeObjectSlot>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        MarkUntypedPointersClosure::<YoungGenerationMarkingVisitorVtable<N>>::call(this, slot)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkTypedPointersClosure<Visitor> {
    pub this_: *mut MarkingItem,
    pub visitor: *mut Visitor,
}

impl<const N: i32> MarkTypedPointersClosure<YoungGenerationMarkingVisitorVtable<N>> {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot_address: usize) -> SlotCallbackResult
    where
        YoungGenerationMarkingVisitorVtable<N>: VisitObjectViaSlotInRememberedSet<FullMaybeObjectSlot>,
    {
        let mut object =
            UpdateTypedSlotHelper::get_target_object(MarkingItem::heap((*this).this_), slot_type, slot_address);
        let slot = FullMaybeObjectSlot::from_tagged_impl(
            &raw mut object as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
        );
        MarkingItem::check_and_mark_object::<N, FullMaybeObjectSlot>((*this).this_, (*this).visitor, slot)
    }
}

impl<const N: i32> Call_2 for MarkTypedPointersClosure<YoungGenerationMarkingVisitorVtable<N>>
where
    YoungGenerationMarkingVisitorVtable<N>: VisitObjectViaSlotInRememberedSet<FullMaybeObjectSlot>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, slot_type: SlotType, slot_address: usize) -> SlotCallbackResult {
        MarkTypedPointersClosure::<YoungGenerationMarkingVisitorVtable<N>>::call(this, slot_type, slot_address)
    }
}

// =============================================================================
// MinorMarkSweepCollector
// =============================================================================

pub unsafe fn estimate_max_number_of_remebered_sets(heap: *mut Heap) -> i32 {
    // old space, lo space, trusted space and trusted lo space can have a maximum
    // of two remembered sets (OLD_TO_NEW and OLD_TO_NEW_BACKGROUND).
    // Code space and code lo space can have typed OLD_TO_NEW in addition.
    2i32.wrapping_mul(
        PagedSpaceBase::count_total_pages(Heap::old_space(heap) as *const PagedSpaceBase)
            .wrapping_add(LargeObjectSpace::page_count(Heap::lo_space(heap) as *const LargeObjectSpace))
            .wrapping_add(PagedSpaceBase::count_total_pages(Heap::trusted_space(heap) as *const PagedSpaceBase))
            .wrapping_add(LargeObjectSpace::page_count(Heap::trusted_lo_space(heap) as *const LargeObjectSpace)),
    )
    .wrapping_add(
        3i32.wrapping_mul(
            PagedSpaceBase::count_total_pages(Heap::code_space(heap) as *const PagedSpaceBase)
                .wrapping_add(LargeObjectSpace::page_count(Heap::code_lo_space(heap) as *const LargeObjectSpace)),
        ),
    )
}

impl YoungGenerationRememberedSetsMarkingWorklist {
    pub unsafe fn collect_items(ret: *mut VectorMarkingItem, heap: *mut Heap) {
        *ret = VectorMarkingItem::new();
        let _items = rt::guard(ret);
        let max_remembered_set_count = estimate_max_number_of_remebered_sets(heap);
        VectorMarkingItem::reserve(ret, max_remembered_set_count as usize);
        OldGenerationMemoryChunkIterator::for_all::<CollectItemsClosure>(heap, CollectItemsClosure { items: ret });
        core::mem::forget(_items);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectItemsClosure {
    pub items: *mut VectorMarkingItem,
}

impl CollectItemsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, chunk: *mut MutablePage) {
        let slot_set = MutablePage::extract_slot_set::<0>(chunk);
        let background_slot_set = MutablePage::extract_slot_set::<1>(chunk);
        if !slot_set.is_null() || !background_slot_set.is_null() {
            VectorMarkingItem::emplace_back_ref_ref::<*mut MutablePage, SlotsType, *mut SlotSet, *mut SlotSet>(
                (*this).items,
                chunk,
                SlotsType::RegularSlots,
                slot_set,
                background_slot_set,
            );
        }
        let typed_slot_set = MutablePage::extract_typed_slot_set(chunk);
        if !typed_slot_set.is_null() {
            VectorMarkingItem::emplace_back_21::<*mut MutablePage, SlotsType, *mut TypedSlotSet>(
                (*this).items,
                chunk,
                SlotsType::TypedSlots,
                typed_slot_set,
            );
        }
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, chunk: *mut MutablePage);
}

impl Call for CollectItemsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, chunk: *mut MutablePage) { CollectItemsClosure::call(this, chunk) }
}

impl MarkingItem {
    pub unsafe fn merge_and_delete_remembered_sets(this: *mut Self) {
        if matches!((*this).slots_type, SlotsType::RegularSlots) {
            if !(*this).slot_set.is_null() {
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::merge_and_delete::<0>(
                    (*this).chunk,
                    (*this).slot_set,
                );
            }
            if !(*this).background_slot_set.is_null() {
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::merge_and_delete::<1>(
                    (*this).chunk,
                    (*this).background_slot_set,
                );
            }
        } else if !(*(*this).typed_slot_set()).is_null() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::merge_and_delete_typed(
                (*this).chunk,
                *(*this).typed_slot_set(),
            );
        }
    }

    pub unsafe fn delete_remembered_sets(this: *mut Self) {
        if matches!((*this).slots_type, SlotsType::RegularSlots) {
            if !(*this).slot_set.is_null() {
                BasicSlotSet::<4>::delete((*this).slot_set as *mut BasicSlotSet<4>);
            }
            if !(*this).background_slot_set.is_null() {
                BasicSlotSet::<4>::delete((*this).background_slot_set as *mut BasicSlotSet<4>);
            }
        } else if !(*(*this).typed_slot_set()).is_null() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::delete_typed(*(*this).typed_slot_set());
        }
    }

    pub unsafe fn delete_sets_on_tear_down(this: *mut Self) {
        if matches!((*this).slots_type, SlotsType::RegularSlots) {
            if !(*this).slot_set.is_null() {
                BasicSlotSet::<4>::delete((*this).slot_set as *mut BasicSlotSet<4>);
            }
            if !(*this).background_slot_set.is_null() {
                BasicSlotSet::<4>::delete((*this).background_slot_set as *mut BasicSlotSet<4>);
            }
        } else if !(*(*this).typed_slot_set()).is_null() {
            let p = *(*this).typed_slot_set();
            if !p.is_null() {
                ((**(p as *const *const TypedSlotSetVtable)).delete)(p);
            }
        }
    }
}

impl YoungGenerationRememberedSetsMarkingWorklist {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        Self::collect_items(&raw mut (*this).remembered_sets_marking_items, heap);
        (*this).remaining_remembered_sets_marking_items =
            AtomicUsize::from_d(VectorMarkingItem::size(&raw const (*this).remembered_sets_marking_items));
        IndexGenerator::construct(
            &raw mut (*this).remembered_sets_marking_index_generator,
            VectorMarkingItem::size(&raw const (*this).remembered_sets_marking_items),
        );
    }
}

impl Construct<Heap> for YoungGenerationRememberedSetsMarkingWorklist {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        YoungGenerationRememberedSetsMarkingWorklist::construct(this, heap)
    }
}

impl YoungGenerationRememberedSetsMarkingWorklist {
    pub unsafe fn destroy(this: *mut Self) {
        for item in rt::each(
            VectorMarkingItem::begin(&raw mut (*this).remembered_sets_marking_items).__i,
            VectorMarkingItem::end(&raw mut (*this).remembered_sets_marking_items).__i,
        ) {
            if FlagValues::STICKY_MARK_BITS.to_bool() {
                MarkingItem::delete_remembered_sets(item);
            } else {
                MarkingItem::merge_and_delete_remembered_sets(item);
            }
        }
        IndexGenerator::destroy(&raw mut (*this).remembered_sets_marking_index_generator);
        VectorMarkingItem::destroy(&raw mut (*this).remembered_sets_marking_items);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for YoungGenerationRememberedSetsMarkingWorklist {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { YoungGenerationRememberedSetsMarkingWorklist::destroy(this) }
}

impl YoungGenerationRememberedSetsMarkingWorklist {
    pub unsafe fn tear_down(this: *mut Self) {
        for item in rt::each(
            VectorMarkingItem::begin(&raw mut (*this).remembered_sets_marking_items).__i,
            VectorMarkingItem::end(&raw mut (*this).remembered_sets_marking_items).__i,
        ) {
            MarkingItem::delete_sets_on_tear_down(item);
        }
        VectorMarkingItem::clear(&raw mut (*this).remembered_sets_marking_items);
        AtomicBaseUsize::store(
            &raw mut (*this).remaining_remembered_sets_marking_items.base.base,
            0,
            MEMORY_ORDER_RELAXED,
        );
    }
}

impl YoungGenerationRootMarkingVisitor {
    pub unsafe fn construct(this: *mut Self, collector: *mut MinorMarkSweepCollector) {
        *(this as *mut RootVisitor) = RootVisitor::new();
        (*this).base.vptr = &raw const YOUNG_GENERATION_ROOT_MARKING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).main_marking_visitor = MinorMarkSweepCollector::main_marking_visitor(collector);
    }

    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }
}

impl MinorMarkSweepCollector {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        (*this).marking_worklists = UniquePtrMarkingWorklists::new();
        (*this).ephemeron_table_list = UniquePtrEphemeronHashTableTaggedWorklist::new();
        (*this).main_marking_visitor = UniquePtrYoungGenerationMarkingVisitor::new();
        (*this).marking_state = Heap::marking_state((*this).heap);
        (*this).non_atomic_marking_state = Heap::non_atomic_marking_state((*this).heap);
        (*this).sweeper = Heap::sweeper((*this).heap);
        (*this).remembered_sets_marking_handler = UniquePtrYoungGenerationRememberedSetsMarkingWorklist::new();
        (*this).use_background_threads_in_cycle = optional::<bool>::new_bool();
        (*this).is_in_atomic_pause = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).gc_finalization_requested = atomic::<bool, AtomicBaseBool>::from_d(false);
    }

    /// Perform Wrapper Tracing if in use.
    pub unsafe fn perform_wrapper_tracing(this: *mut Self) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MINOR_MS_MARK_EMBEDDER_TRACING,
            ThreadKind::Main,
        ));
        MarkingWorklistsLocal::publish_cpp_heap_objects(Self::local_marking_worklists(this));
        CppHeap::advance_marking(
            CppHeap::from((*(*this).heap).cpp_heap),
            TimeDelta::max(),
            optional::<usize>::from_v(usize::MAX),
            EmbedderStackState::MayContainHeapPointers,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrYoungGenerationRememberedSetsMarkingWorklist::destroy_2::<()>(
            &raw mut (*this).remembered_sets_marking_handler,
        );
        UniquePtrYoungGenerationMarkingVisitor::destroy::<(), (), ()>(&raw mut (*this).main_marking_visitor);
        UniquePtrEphemeronHashTableTaggedWorklist::destroy_2::<()>(&raw mut (*this).ephemeron_table_list);
        UniquePtrMarkingWorklists::destroy_2::<()>(&raw mut (*this).marking_worklists);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for MinorMarkSweepCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MinorMarkSweepCollector::destroy(this) }
}

impl MinorMarkSweepCollector {
    pub unsafe fn tear_down(this: *mut Self) {
        if IncrementalMarking::is_minor_marking(Heap::incremental_marking((*this).heap)) {
            YoungGenerationRememberedSetsMarkingWorklist::tear_down((*this).remembered_sets_marking_handler.arrow());
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::publish_worklists((*this).main_marking_visitor.arrow());
            MarkingBarrier::publish_if_needed(LocalHeap::marking_barrier((*(*this).heap).main_thread_local_heap));
            // Marking barriers of LocalHeaps will be published in their destructors.
            MarkingWorklists::clear((*this).marking_worklists.arrow());
            WorklistEphemeronHashTable128::clear((*this).ephemeron_table_list.arrow());
        }
    }

    pub unsafe fn finish_concurrent_marking(this: *mut Self) {
        if (*V8_FLAGS.p()).concurrent_minor_ms_marking.to_bool() || (*V8_FLAGS.p()).parallel_marking.to_bool() {
            ConcurrentMarking::join(Heap::concurrent_marking((*this).heap));
        }
        check!(
            ConcurrentMarking::is_stopped(Heap::concurrent_marking((*this).heap)),
            c"heap_->concurrent_marking()->IsStopped()"
        );
        GCTracer::sample_concurrency_esimate(
            Heap::tracer((*this).heap),
            ConcurrentMarking::fetch_and_reset_concurrency_estimate(Heap::concurrent_marking((*this).heap)),
        );
        CppHeap::finish_concurrent_marking_if_needed(CppHeap::from((*(*this).heap).cpp_heap));
    }

    pub unsafe fn start_marking(this: *mut Self, force_use_background_threads: bool) {
        // The state for background thread is saved here and maintained for the whole
        // GC cycle. Both CppHeap and regular V8 heap will refer to this flag.
        check!(
            !(*this).use_background_threads_in_cycle.base.base.base.base.base.has_value(),
            c"!use_background_threads_in_cycle_.has_value()"
        );
        // Once we decided to start concurrent marking we always need to use
        // background threads, this is because Minor MS doesn't perform incremental
        // marking. should_use_background_threads() on worker isolates can be updated
        // concurrently from the main thread outside a task, so we shouldn't invoke it
        // here again as it could return a different result.
        (*this).use_background_threads_in_cycle =
            optional::<bool>::from_v(force_use_background_threads || Heap::should_use_background_threads((*this).heap));
        let cpp_heap = CppHeap::from((*(*this).heap).cpp_heap);
        // CppHeap's marker must be initialized before the V8 marker to allow
        // exchanging of worklists.
        if HeapBase::generational_gc_supported(cpp_heap as *const HeapBase) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MINOR_MS_MARK_EMBEDDER_PROLOGUE,
                ThreadKind::Main,
            ));
            CppHeap::initialize_marking(
                cpp_heap,
                CollectionType::Minor,
                <shared_ptr<IncrementalMarkingSchedule>>::new(),
                <Flags<GarbageCollectionFlagValues, u8>>::from_flag_garbage_collection_flag_values(
                    GarbageCollectionFlagValues::NoFlags,
                ),
            );
        }
        UniquePtrEphemeronHashTableTaggedWorklist::assign_move_unique_ptr_move(
            &raw mut (*this).ephemeron_table_list,
            &mut rt::scoped(make_unique_3::<WorklistEphemeronHashTable128>()).0,
        );
        UniquePtrMarkingWorklists::assign_move_unique_ptr_move(
            &raw mut (*this).marking_worklists,
            &mut rt::scoped(make_unique_3::<MarkingWorklists>()).0,
        );
        FlagValues::STICKY_MARK_BITS.to_bool();
        UniquePtrYoungGenerationMarkingVisitor::assign_move::<(), ()>(
            &raw mut (*this).main_marking_visitor,
            &mut rt::scoped(make_unique_4::<
                Heap,
                YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
            >((*this).heap))
            .0,
        );
        UniquePtrYoungGenerationRememberedSetsMarkingWorklist::assign_move_unique_ptr_move(
            &raw mut (*this).remembered_sets_marking_handler,
            &mut rt::scoped(make_unique_4::<Heap, YoungGenerationRememberedSetsMarkingWorklist>((*this).heap)).0,
        );
        if !cpp_heap.is_null() && HeapBase::generational_gc_supported(cpp_heap as *const HeapBase) {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MINOR_MS_MARK_EMBEDDER_PROLOGUE,
                ThreadKind::Main,
            ));
            // start_tracing immediately starts marking which requires V8 worklists to
            // be set up.
            CppHeap::start_marking(cpp_heap);
        }
    }

    pub unsafe fn finish(this: *mut Self) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MINOR_MS_FINISH,
            ThreadKind::Main,
        ));
        OptionalDestructBaseTrue::<bool>::reset(
            &raw mut (*this).use_background_threads_in_cycle.base.base.base.base.base.base,
        );
        {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MINOR_MS_FINISH_ENSURE_CAPACITY,
                ThreadKind::Main,
            ));
            Heap::resize_new_space((*this).heap);
        }
        if !FlagValues::STICKY_MARK_BITS.to_bool() {
            let object = Heap::new_space((*this).heap);
            ((**(object as *const *const NewSpaceVtable)).garbage_collection_epilogue)(object);
        }
    }

    pub unsafe fn collect_garbage(this: *mut Self) {
        FlagValues::STICKY_MARK_BITS.to_bool();
        AtomicBaseBool::store(&raw mut (*this).is_in_atomic_pause.base, true, MEMORY_ORDER_RELAXED);
        Self::mark_live_objects(this);
        CppHeap::process_cross_thread_weakness(CppHeap::from((*(*this).heap).cpp_heap));
        Self::clear_non_live_references(this);
        CppHeap::finish_marking_and_process_weakness(CppHeap::from((*(*this).heap).cpp_heap));
        Self::sweep(this);
        Self::finish(this);
        let isolate = Heap::isolate((*this).heap);
        GlobalHandles::update_list_of_young_nodes(Isolate::global_handles(isolate));
        TracedHandles::update_list_of_young_nodes(Isolate::traced_handles(isolate));
        StackGuard::clear_gc(Isolate::stack_guard(isolate));
        AtomicBaseBool::store(&raw mut (*this).gc_finalization_requested.base, false, MEMORY_ORDER_RELAXED);
        AtomicBaseBool::store(&raw mut (*this).is_in_atomic_pause.base, false, MEMORY_ORDER_RELAXED);
    }
}

pub unsafe fn is_unmarked_object_in_young_generation(heap: *mut Heap, p: FullObjectSlot) -> bool {
    if FlagValues::STICKY_MARK_BITS.to_bool() {
        return HeapLayout::in_young_generation(p.deref());
    }
    HeapLayout::in_young_generation(p.deref())
        && !(*Heap::non_atomic_marking_state(heap)).base.is_marked(cast::<
            TaggedObject,
            TaggedHeapObject,
            HeapObject,
            Object,
        >(p.deref()))
}

pub unsafe fn is_unmarked_object_in_young_generation_plain(p0: *mut Heap, p1: usize) -> bool {
    is_unmarked_object_in_young_generation(p0, rt::same_bytes(p1))
}

impl MinorMarkSweepCollector {
    pub unsafe fn clear_non_live_references(this: *mut Self) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MINOR_MS_CLEAR,
            ThreadKind::Main,
        ));
        let isolate = Heap::isolate((*this).heap);
        if GlobalHandles::has_young(Isolate::global_handles(isolate))
            || TracedHandles::has_young(Isolate::traced_handles(isolate))
        {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MINOR_MS_CLEAR_WEAK_GLOBAL_HANDLES,
                ThreadKind::Main,
            ));
            GlobalHandles::process_weak_young_objects(
                Isolate::global_handles(isolate),
                std::ptr::null_mut::<RootVisitor>(),
                Some(is_unmarked_object_in_young_generation_plain),
            );
            if HeapBase::generational_gc_supported(CppHeap::from((*(*this).heap).cpp_heap) as *const HeapBase) {
                TracedHandles::reset_young_dead_nodes(
                    Isolate::traced_handles(isolate),
                    Some(is_unmarked_object_in_young_generation_plain),
                );
            } else {
                TracedHandles::process_weak_young_objects(
                    Isolate::traced_handles(isolate),
                    std::ptr::null_mut::<RootVisitor>(),
                    Some(is_unmarked_object_in_young_generation_plain),
                );
            }
        }
        // Clear ephemeron entries from EphemeronHashTables in the young generation
        // whenever the entry has a dead young generation key.
        //
        // Worklist is collected during marking.
        {
            rt::scoped!(
                WorklistLocalEphemeronHashTable128,
                local_ephemeron_table_list =
                    WorklistLocalEphemeronHashTable128::new((*this).ephemeron_table_list.deref())
            );
            let mut table = <Tagged<EphemeronHashTable>>::new();
            while WorklistLocalEphemeronHashTable128::pop(&raw mut local_ephemeron_table_list, &raw mut table) {
                let mut range = HashTableBase::iterate_entries(table.arrow() as *const HashTableBase);
                let mut begin = InternalIndexRange::begin(&raw mut range);
                let end = InternalIndexRange::end(&raw mut range);
                while begin.ne(end) {
                    let i = InternalIndex::deref(&raw mut begin);
                    // Keys in EphemeronHashTables must be heap objects.
                    let key_slot =
                        CompressedHeapObjectSlot::with_slot::<CompressedObjectSlot>(
                            <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<
                                CompressedObjectSlot,
                                MainCage,
                            >(
                                table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                                HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                                    { ENTRY_SIZE },
                                    { ELEMENTS_START_INDEX },
                                >(i) as u32,
                            )
                            .base,
                        );
                    let key = key_slot.to_heap_object();
                    if HeapLayout::in_young_generation_heap_object(key)
                        && (*(*this).non_atomic_marking_state).base.is_unmarked(key)
                    {
                        ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::remove_entry(
                            table.arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                            i,
                        );
                    }
                    InternalIndex::inc(&raw mut begin);
                }
            }
        }
        UniquePtrEphemeronHashTableTaggedWorklist::reset::<()>(
            &raw mut (*this).ephemeron_table_list,
            std::ptr::null_mut::<WorklistEphemeronHashTable128>(),
        );
        // Clear ephemeron entries from EphemeronHashTables in the old generation
        // whenever the entry has a dead young generation key.
        //
        // Does not need to be iterated as roots but is maintained in the GC to avoid
        // treating keys as strong. The set is populated from the write barrier and
        // the sweeper during promoted pages iteration.
        let table_map = EphemeronRememberedSet::tables(Heap::ephemeron_remembered_set((*this).heap));
        let mut it = UnorderedMapI32FlatHashSet::begin(table_map);
        while !eq::<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>(it, UnorderedMapI32FlatHashSet::end(table_map))
        {
            let mut table = (*it.arrow()).first;
            let indices = &raw mut (*it.arrow()).second;
            let mut iti = raw_hash_set::<FlatHashSetPolicy<i32>>::begin::<i32>(
                indices as *mut raw_hash_set<FlatHashSetPolicy<i32>>,
            );
            while ne::<FlatHashSetPolicy<i32>, i32>(
                &raw const iti,
                &raw_hash_set::<FlatHashSetPolicy<i32>>::end::<i32>(
                    indices as *mut raw_hash_set<FlatHashSetPolicy<i32>>,
                ),
            ) {
                // Keys in EphemeronHashTables must be heap objects.
                let key_slot = CompressedHeapObjectSlot::with_slot::<CompressedObjectSlot>(
                    <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                        table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                            { ENTRY_SIZE },
                            { ELEMENTS_START_INDEX },
                        >(InternalIndex::new(*RawHashSetIteratorI32FlatHashSetPolicy::deref(
                            &raw const iti,
                        ) as usize)) as u32,
                    )
                    .base,
                );
                let key = key_slot.to_heap_object();
                // There may be old generation entries left in the remembered set as
                // MinorMS only promotes pages after clearing non-live references.
                if !HeapLayout::in_young_generation_heap_object(key) {
                    raw_hash_set::<FlatHashSetPolicy<i32>>::erase_raw_hash_set_iterator::<i32>(
                        indices as *mut raw_hash_set<FlatHashSetPolicy<i32>>,
                        RawHashSetIteratorI32FlatHashSetPolicy::post_inc(&raw mut iti, 0),
                    );
                } else if (*(*this).non_atomic_marking_state).base.is_unmarked(key) {
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::remove_entry(
                        table.arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        InternalIndex::new(*RawHashSetIteratorI32FlatHashSetPolicy::deref(&raw const iti) as usize),
                    );
                    raw_hash_set::<FlatHashSetPolicy<i32>>::erase_raw_hash_set_iterator::<i32>(
                        indices as *mut raw_hash_set<FlatHashSetPolicy<i32>>,
                        RawHashSetIteratorI32FlatHashSetPolicy::post_inc(&raw mut iti, 0),
                    );
                } else {
                    RawHashSetIteratorI32FlatHashSetPolicy::inc(&raw mut iti);
                }
            }
            if raw_hash_set::<FlatHashSetPolicy<i32>>::empty(indices as *const raw_hash_set<FlatHashSetPolicy<i32>>) {
                it = UnorderedMapI32FlatHashSet::erase(table_map, it);
            } else {
                __hash_map_iterator::<HashIteratorEphemeronHashTable>::inc(&raw mut it);
            }
        }
    }
}

pub unsafe fn visit_object_with_cpp_heap_pointer_field(
    isolate: *mut Isolate,
    object: TaggedUnion<UnionCppHeapExternalObject>,
    worklist: *mut MarkingWorklistsLocal,
) {
    // Wrapper using cpp_heap_wrappable field.
    let wrappable = CppHeapObjectWrapper::from(object)
        .get_cpp_heap_wrappable(IsolateForPointerCompression::new(isolate), ANY_CPP_HEAP_POINTER);
    if !wrappable.is_null() {
        CppMarkingState::mark_and_push(MarkingWorklistsLocal::cpp_marking_state(worklist), wrappable);
    }
}

impl MinorMarkSweepCollector {
    pub unsafe fn mark_roots_from_traced_handles(
        this: *mut Self,
        root_visitor: *mut YoungGenerationRootMarkingVisitor,
    ) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MINOR_MS_MARK_TRACED_HANDLES,
            ThreadKind::Main,
        ));
        let cpp_heap = CppHeap::from((*(*this).heap).cpp_heap);
        if HeapBase::generational_gc_supported(cpp_heap as *const HeapBase) {
            // Visit the Oilpan-to-V8 remembered set.
            TracedHandles::iterate_and_mark_young_roots_with_old_hosts(
                Isolate::traced_handles(Heap::isolate((*this).heap)),
                root_visitor as *mut RootVisitor,
            );
            // Visit the V8-to-Oilpan remembered set.
            CppHeap::visit_cross_heap_remembered_set_if_needed(
                cpp_heap,
                MarkRootsFromTracedHandlesClosure { this_: this },
            );
        } else {
            // Otherwise, visit all young roots.
            TracedHandles::iterate_young_roots(
                Isolate::traced_handles(Heap::isolate((*this).heap)),
                root_visitor as *mut RootVisitor,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkRootsFromTracedHandlesClosure {
    pub this_: *mut MinorMarkSweepCollector,
}

impl MarkRootsFromTracedHandlesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: TaggedUnion<UnionCppHeapExternalObject>) {
        visit_object_with_cpp_heap_pointer_field(
            Heap::isolate((*(*this).this_).heap),
            obj,
            MinorMarkSweepCollector::local_marking_worklists((*this).this_),
        );
    }
}

impl MinorMarkSweepCollector {
    pub unsafe fn mark_roots(
        this: *mut Self,
        root_visitor: *mut YoungGenerationRootMarkingVisitor,
        was_marked_incrementally: bool,
    ) {
        let isolate = Heap::isolate((*this).heap);
        // Seed the root set.
        {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MINOR_MS_MARK_SEED,
                ThreadKind::Main,
            ));
            TracedHandles::compute_weakness_for_young_objects(Isolate::traced_handles(isolate));
            // MinorMS treats all weak roots except for global handles as strong.
            // That is why we don't set skip_weak = true here and instead visit
            // global handles separately.
            Heap::iterate_roots(
                (*this).heap,
                root_visitor as *mut RootVisitor,
                EnumSet::<SkipRoot, i32> { bits: 783, _of: std::marker::PhantomData },
                IterateRootsMode::MainIsolate,
            );
            GlobalHandles::iterate_young_strong_and_dependent_roots(
                Isolate::global_handles(isolate),
                root_visitor as *mut RootVisitor,
            );
            Self::mark_roots_from_traced_handles(this, root_visitor);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorMSConservativeStackVisitor {
    pub base: ConservativeStackVisitorBase<MinorMSConservativeStackVisitor>,
}

impl MinorMSConservativeStackVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConservativeStackVisitorBase::<Self>::destroy(this as *mut ConservativeStackVisitorBase<Self>);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, root_visitor: *mut YoungGenerationRootMarkingVisitor) -> Self {
        let mut this =
            Self { base: ConservativeStackVisitorBase::<Self>::new(isolate, root_visitor as *mut RootVisitor) };
        this.base.base.vptr = &raw const MINOR_MS_CONSERVATIVE_STACK_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn filter_page(chunk: *const MemoryChunk) -> bool {
        if FlagValues::STICKY_MARK_BITS.to_bool() {
            !(*chunk).contains_only_old_objects()
        } else {
            MemoryChunk::is_to_page(chunk)
        }
    }

    #[inline]
    pub unsafe fn filter_large_object(p1: TaggedHeapObject, p2: MapWord) -> bool { true }

    #[inline]
    pub unsafe fn filter_normal_object(p1: TaggedHeapObject, p2: MapWord, p3: *mut MarkingBitmap) -> bool { true }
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
        type_info: std::ptr::null(),
        slots: MinorMSConservativeStackVisitorVtable {
            destroy: MinorMSConservativeStackVisitor::destroy,
            delete: |p0| unsafe {
                MinorMSConservativeStackVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointer: |p0, p1| unsafe {
                ConservativeStackVisitorBase::<MinorMSConservativeStackVisitor>::visit_pointer(
                    p0 as *mut ConservativeStackVisitorBase<MinorMSConservativeStackVisitor>,
                    p1,
                )
            },
        },
    },));

impl FilterPage for MinorMSConservativeStackVisitor {
    #[inline(always)]
    unsafe fn filter_page(chunk: *const MemoryChunk) -> bool { MinorMSConservativeStackVisitor::filter_page(chunk) }
}

impl FilterLargeObject for MinorMSConservativeStackVisitor {
    #[inline(always)]
    unsafe fn filter_large_object(p1: TaggedHeapObject, p2: MapWord) -> bool {
        MinorMSConservativeStackVisitor::filter_large_object(p1, p2)
    }
}

impl FilterNormalObject for MinorMSConservativeStackVisitor {
    #[inline(always)]
    unsafe fn filter_normal_object(p1: TaggedHeapObject, p2: MapWord, p3: *mut MarkingBitmap) -> bool {
        MinorMSConservativeStackVisitor::filter_normal_object(p1, p2, p3)
    }
}

impl MinorMarkSweepCollector {
    pub unsafe fn mark_roots_from_conservative_stack(
        this: *mut Self,
        root_visitor: *mut YoungGenerationRootMarkingVisitor,
    ) {
        let stack_scan_mode = Heap::conservative_stack_scanning_mode_for_minor_gc((*this).heap);
        if matches!(stack_scan_mode, StackScanMode::None) || !Heap::is_gc_with_stack((*this).heap) {
            return;
        }
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::CONSERVATIVE_STACK_SCANNING,
            ThreadKind::Main,
        ));
        let mut stack_visitor = MinorMSConservativeStackVisitor::new(Heap::isolate((*this).heap), root_visitor);
        Heap::iterate_conservative_stack_roots_stack_visitor(
            (*this).heap,
            &raw mut stack_visitor.base.base,
            stack_scan_mode,
        );
    }

    pub unsafe fn mark_live_objects(this: *mut Self) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MINOR_MS_MARK,
            ThreadKind::Main,
        ));
        let was_marked_incrementally = !IncrementalMarking::is_stopped(Heap::incremental_marking((*this).heap));
        if !was_marked_incrementally {
            Self::start_marking(this, false);
        } else {
            let incremental_marking = Heap::incremental_marking((*this).heap);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MINOR_MS_MARK_FINISH_INCREMENTAL,
                ThreadKind::Main,
            ));
            IncrementalMarking::stop(incremental_marking);
            MarkingBarrier::publish_young((*this).heap);
        }
        rt::object!(root_visitor = YoungGenerationRootMarkingVisitor::construct(this));
        Self::mark_roots(this, root_visitor, was_marked_incrementally);
        // CppGC starts parallel marking tasks that will trace TracedReferences.
        CppHeap::enter_final_pause(CppHeap::from(Heap::cpp_heap((*this).heap)), (*(*this).heap).embedder_stack_state);
        {
            // Mark the transitive closure in parallel.
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MINOR_MS_MARK_CLOSURE_PARALLEL,
                ThreadKind::Main,
            ));
            if (*V8_FLAGS.p()).parallel_marking.to_bool() {
                ConcurrentMarking::reschedule_job_if_needed(
                    Heap::concurrent_marking((*this).heap),
                    GarbageCollector::MINOR_MARK_SWEEPER,
                    TaskPriority::UserBlocking,
                );
            }
            Self::drain_marking_worklist(this);
            Self::finish_concurrent_marking(this);
        }
        {
            let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MINOR_MS_MARK_CONSERVATIVE_STACK,
                ThreadKind::Main,
            ));
            Self::mark_roots_from_conservative_stack(this, root_visitor);
        }
        {
            let _gc_tracer_scope_5 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MINOR_MS_MARK_CLOSURE,
                ThreadKind::Main,
            ));
            CppHeap::enter_process_global_atomic_pause(CppHeap::from(Heap::cpp_heap((*this).heap)));
            Self::drain_marking_worklist(this);
        }
        check!(
            MarkingWorklistsLocal::is_empty(Self::local_marking_worklists(this)),
            c"local_marking_worklists()->IsEmpty()"
        );
        if was_marked_incrementally {
            // Disable the marking barrier after concurrent/parallel marking has
            // finished as it will reset page flags.
            rt::object!(pause_sweeping_scope = PauseMajorSweepingScope::construct(Heap::sweeper((*this).heap)));
            MarkingBarrier::deactivate_young((*this).heap);
        }
        UniquePtrYoungGenerationMarkingVisitor::reset_young_generation_marking_visitor(
            &raw mut (*this).main_marking_visitor,
            std::ptr::null_mut::<
                YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
            >(),
        );
        UniquePtrMarkingWorklists::reset::<()>(
            &raw mut (*this).marking_worklists,
            std::ptr::null_mut::<MarkingWorklists>(),
        );
        UniquePtrYoungGenerationRememberedSetsMarkingWorklist::reset::<()>(
            &raw mut (*this).remembered_sets_marking_handler,
            std::ptr::null_mut::<YoungGenerationRememberedSetsMarkingWorklist>(),
        );
        if (*V8_FLAGS.p()).minor_ms_trace_fragmentation.to_bool() {
            Self::trace_fragmentation(this);
        }
    }

    pub unsafe fn drain_marking_worklist(this: *mut Self) {
        let mut remembered_sets =
            YoungGenerationRememberedSetsMarkingWorklistLocal::new((*this).remembered_sets_marking_handler.get());
        let marking_worklists_local = Self::local_marking_worklists(this);
        loop {
            MarkingWorklistsLocal::merge_on_hold(marking_worklists_local);
            Self::perform_wrapper_tracing(this);
            let mut heap_object = TaggedHeapObject::new();
            while MarkingWorklistsLocal::pop(marking_worklists_local, &raw mut heap_object) {
                // Maps won't change in the atomic pause, so the map can be read without
                // atomics.
                let map =
                    cast::<TaggedObject, Tagged<Map>, Map, Object>(HeapObject::map_slot(heap_object.arrow()).deref());
                let visited_size = HeapVisitorVtable::<
                    YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
                >::visit_map_(
                    (*this).main_marking_visitor.arrow()
                        as *mut HeapVisitorVtable<
                            YoungGenerationMarkingVisitorVtable<
                                { YoungGenerationMarkingVisitationMode::Parallel as i32 },
                            >,
                        >,
                    map,
                    heap_object,
                );
                if visited_size != 0 {
                    YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::increment_live_bytes_cached::<{ YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::ENTRIES_MASK }>((*this).main_marking_visitor.arrow(), MutablePage::from_heap_object(Heap::isolate((*this).heap), heap_object), visited_size as isize);
                }
            }
            if !(YoungGenerationRememberedSetsMarkingWorklistLocal::process_next_item::<
                { YoungGenerationMarkingVisitationMode::Parallel as i32 },
            >(&raw mut remembered_sets, (*this).main_marking_visitor.get())
                || !is_cpp_heap_marking_finished((*this).heap, marking_worklists_local))
            {
                break;
            }
        }
    }

    pub unsafe fn trace_fragmentation(this: *mut Self) {
        let new_space: *mut PagedSpaceBase = if FlagValues::STICKY_MARK_BITS.to_bool() {
            Heap::sticky_space((*this).heap) as *mut PagedSpaceBase
        } else {
            PagedNewSpace::paged_space(Heap::paged_new_space((*this).heap)) as *mut PagedSpaceBase
        };
        let mut free_bytes_of_class: [usize; 4] = [0; 4];
        let mut live_bytes: usize = 0;
        let mut allocatable_bytes: usize = 0;
        let mut begin = PagedSpaceBase::begin(new_space);
        let end = PagedSpaceBase::end(new_space);
        while begin.ne(end) {
            let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::deref(&raw mut begin);
            let mut free_start = BasePage::area_start(p as *const BasePage);
            let mut range = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::new(p);
            let mut begin_2 = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::begin(&raw mut range);
            let end_2 = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::end(&raw mut range);
            while LiveObjectRangeIterator::<{ ConcurrencyMode::Synchronous as u8 }>::ne(&raw const begin_2, end_2) {
                let PairHeapObjectTagged { first: object, second: mut size } =
                    LiveObjectRangeIterator::<{ ConcurrencyMode::Synchronous as u8 }>::deref(&raw mut begin_2);
                let free_end = object.address();
                if free_end != free_start {
                    let free_bytes = free_end.wrapping_sub(free_start);
                    let mut free_bytes_index: i32 = 0;
                    for free_size_class_limit in rt::values(
                        array::<usize, 4>::begin_const(FREE_SIZE_CLASS_LIMITS.p()).__i,
                        array::<usize, 4>::end_const(FREE_SIZE_CLASS_LIMITS.p()).__i,
                    ) {
                        if free_bytes >= free_size_class_limit {
                            let p_2 = (&raw mut free_bytes_of_class as *mut usize).offset(free_bytes_index as isize);
                            *p_2 = (*p_2).wrapping_add(free_bytes);
                        }
                        free_bytes_index = free_bytes_index.wrapping_add(1);
                    }
                }
                live_bytes =
                    live_bytes.wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value(&raw mut size) as usize);
                free_start =
                    free_end.wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value(&raw mut size) as usize);
                LiveObjectRangeIterator::<{ ConcurrencyMode::Synchronous as u8 }>::inc(&raw mut begin_2);
            }
            let top = Heap::new_space_top((*this).heap);
            let area_end: usize = if BasePage::contains(p as *const BasePage, top) {
                top
            } else {
                BasePage::area_end(p as *const BasePage)
            };
            if free_start != area_end {
                let free_bytes = area_end.wrapping_sub(free_start);
                let mut free_bytes_index: i32 = 0;
                for free_size_class_limit in rt::values(
                    array::<usize, 4>::begin_const(FREE_SIZE_CLASS_LIMITS.p()).__i,
                    array::<usize, 4>::end_const(FREE_SIZE_CLASS_LIMITS.p()).__i,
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
            check_eq_3!(
                allocatable_bytes,
                live_bytes.wrapping_add(free_bytes_of_class[0]),
                c"allocatable_bytes == live_bytes + free_bytes_of_class[0]"
            );
            PageIteratorImpl::<NormalPage, *mut NormalPage>::inc(&raw mut begin);
        }
        print_isolate(Heap::isolate((*this).heap) as *mut rt::c_void, c"Minor Mark-Sweep Fragmentation: allocatable_bytes=%zu live_bytes=%zu free_bytes=%zu free_bytes_1K=%zu free_bytes_2K=%zu free_bytes_4K=%zu\n".as_ptr(), rt::va!(allocatable_bytes, live_bytes, free_bytes_of_class[0], free_bytes_of_class[1], free_bytes_of_class[2], free_bytes_of_class[3]));
    }
}

pub static FREE_SIZE_CLASS_LIMITS: rt::Const<array<usize, 4>> =
    rt::Const::new(array::<usize, 4> { __elems: [0, 1024, 2048, 4096] });

/// NewSpacePages with more live bytes than this threshold qualify for fast
/// evacuation.
pub unsafe fn new_space_page_evacuation_threshold() -> isize {
    (((*V8_FLAGS.p()).minor_ms_page_promotion_threshold.to_i32() as usize)
        .wrapping_mul(MemoryChunkLayout::allocatable_memory_in_data_page())
        / 100) as isize
}

pub unsafe fn should_move_page(p: *mut NormalPage, live_bytes: isize, wasted_bytes: isize) -> bool {
    let heap = BasePage::heap(p as *const BasePage);
    let should_move_page = (live_bytes.wrapping_add(wasted_bytes) > new_space_page_evacuation_threshold()
        || MutablePage::allocated_lab_size(p as *const MutablePage) == 0)
        && {
            let object = Heap::new_space(heap) as *const NewSpace;
            ((**(object as *const *const NewSpaceVtable)).is_promotion_candidate)(object, p as *const MutablePage)
        }
        && Heap::can_expand_old_generation(heap, live_bytes as usize);
    if (*V8_FLAGS.p()).trace_page_promotions.to_bool() {
        print_isolate(Heap::isolate(heap) as *mut rt::c_void, c"[Page Promotion] %p: collector=mms, should move: %d, live bytes = %zu, wasted bytes = %zu, promotion threshold = %zu, allocated labs size = %zu\n".as_ptr(), rt::va!(p, should_move_page as i32, live_bytes, wasted_bytes, new_space_page_evacuation_threshold(), MutablePage::allocated_lab_size(p as *const MutablePage)));
    }
    if !should_move_page
        && MutablePage::age_in_new_space(p as *const MutablePage)
            == (*V8_FLAGS.p()).minor_ms_max_page_age.to_u32() as usize
    {
        // Don't allocate on old pages so that recently allocated objects on the
        // page get a chance to die young. The page will be force promoted on the
        // next GC because `allocated_lab_size` will be 0.
        BasePage::set_never_allocate_on_chunk(p as *mut BasePage, true);
    }
    should_move_page
}

impl MinorMarkSweepCollector {
    pub unsafe fn evacuate_external_pointer_references_during_sweeping(this: *mut Self, p: *mut MutablePage) {
        let slots = MutablePage::slot_set::<7>(p) as *mut BasicSlotSet<4>;
        if slots.is_null() {
            return;
        }
        let table = Isolate::external_pointer_table(Heap::isolate((*this).heap));
        let young = Heap::young_external_pointer_space((*this).heap);
        let old = Heap::old_external_pointer_space((*this).heap);
        let callback = EvacuateExternalPointerReferencesDuringSweepingClosure { table, young, old };
        BasicSlotSet::<4>::iterate::<
            EvacuateExternalPointerReferencesDuringSweepingClosure,
            { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
            { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
        >(
            slots,
            BasePage::chunk_address(p as *const BasePage),
            0,
            MutablePage::buckets_in_slot_set(p),
            callback,
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
        // SURVIVOR_TO_EXTERNAL_POINTER remembered set will be freed later by the
        // sweeper.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateExternalPointerReferencesDuringSweepingClosure {
    pub table: *mut ExternalPointerTable,
    pub young: *mut ExternalPointerTableSpace,
    pub old: *mut ExternalPointerTableSpace,
}

impl EvacuateExternalPointerReferencesDuringSweepingClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, handle_location: usize) -> SlotCallbackResult {
        let handle = *(handle_location as *mut u32);
        ExternalPointerTable::evacuate(
            (*this).table,
            (*this).young,
            (*this).old,
            handle,
            handle_location,
            EvacuateMarkMode::ClearMark,
            ANY_EXTERNAL_POINTER_TAG_RANGE,
        );
        SlotCallbackResult::KEEP_SLOT
    }
}

impl remembered_set::Call for EvacuateExternalPointerReferencesDuringSweepingClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, handle_location: usize) -> SlotCallbackResult {
        EvacuateExternalPointerReferencesDuringSweepingClosure::call(this, handle_location)
    }
}

impl MinorMarkSweepCollector {
    /// 'StartSweepNewSpace' and 'SweepNewLargeSpace' return true if any pages were
    /// promoted.
    pub unsafe fn start_sweep_new_space(this: *mut Self) -> bool {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MINOR_MS_SWEEP_NEW,
            ThreadKind::Main,
        ));
        let paged_space = PagedNewSpace::paged_space(Heap::paged_new_space((*this).heap));
        PagedSpaceBase::clear_allocator_state(paged_space as *mut PagedSpaceBase);
        let mut has_promoted_pages = false;
        Heap::start_resize_new_space((*this).heap);
        let mut it = PagedSpaceBase::begin(paged_space as *mut PagedSpaceBase);
        while it.ne(PagedSpaceBase::end(paged_space as *mut PagedSpaceBase)) {
            let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::deref(&mut PageIteratorImpl::<
                NormalPage,
                *mut NormalPage,
            >::post_inc(&raw mut it, 0));
            let live_bytes_on_page = MutablePage::live_bytes(p as *const MutablePage) as isize;
            if live_bytes_on_page == 0 {
                if PagedSpaceForNewSpace::should_release_empty_page(paged_space) {
                    PagedSpaceForNewSpace::remove_page_from_space(paged_space, p);
                    MemoryAllocator::free(
                        Heap::memory_allocator((*this).heap),
                        MemoryAllocatorFreeMode::Pool,
                        p as *mut MutablePage,
                    );
                } else {
                    Sweeper::sweep_empty_new_space_page(Self::sweeper(this), p);
                }
                continue;
            }
            if should_move_page(p, live_bytes_on_page, BasePage::wasted_memory(p as *const BasePage) as isize) {
                Self::evacuate_external_pointer_references_during_sweeping(this, p as *mut MutablePage);
                // free list categories will be relinked by the sweeper after sweeping is
                // done.
                BasePage::set_will_be_promoted(p as *mut BasePage, true);
                NewSpace::promote_page_to_old_space(Heap::new_space((*this).heap), p, FreeMode::DoNotLinkCategory);
                has_promoted_pages = true;
                Sweeper::add_promoted_page(Self::sweeper(this), p as *mut MutablePage);
            } else {
                // Page is not promoted. Sweep it instead.
                Sweeper::add_new_space_page(Self::sweeper(this), p);
            }
        }
        // Now that we have evacuated any external pointers, rebuild EPT free-lists
        // for the new space.
        ExternalPointerTable::sweep_and_compact(
            Isolate::external_pointer_table(Heap::isolate((*this).heap)),
            Heap::young_external_pointer_space((*this).heap),
            Isolate::counters(Heap::isolate((*this).heap)),
        );
        has_promoted_pages
    }

    pub unsafe fn start_sweep_new_space_with_sticky_bits(this: *mut Self) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MINOR_MS_SWEEP_NEW,
            ThreadKind::Main,
        ));
        let paged_space = Heap::sticky_space((*this).heap) as *mut PagedSpaceBase;
        PagedSpaceBase::clear_allocator_state(paged_space);
        let mut it = PagedSpaceBase::begin(paged_space);
        while it.ne(PagedSpaceBase::end(paged_space)) {
            let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::deref(&mut PageIteratorImpl::<
                NormalPage,
                *mut NormalPage,
            >::post_inc(&raw mut it, 0));
            let live_bytes_on_page = MutablePage::live_bytes(p as *const MutablePage) as isize;
            if live_bytes_on_page == 0 {
                // Don't release empty pages with sticky bits, since there may be other
                // live old objects not accounted in current live bytes.
                Sweeper::sweep_empty_new_space_page(Self::sweeper(this), p);
                continue;
            }
            // TODO(333906585): Fix the promotion counter.
            Sweeper::add_page(Self::sweeper(this), AllocationSpace::OLD_SPACE, p);
        }
        StickySpace::set_old_objects_size(paged_space as *mut StickySpace, PagedSpaceBase::size(paged_space));
        // Now that we have evacuated any external pointers, rebuild EPT free-lists
        // for the new space.
        ExternalPointerTable::sweep_and_compact(
            Isolate::external_pointer_table(Heap::isolate((*this).heap)),
            Heap::young_external_pointer_space((*this).heap),
            Isolate::counters(Heap::isolate((*this).heap)),
        );
    }

    pub unsafe fn sweep_new_large_space(this: *mut Self) -> bool {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MINOR_MS_SWEEP_NEW_LO,
            ThreadKind::Main,
        ));
        let new_lo_space = Heap::new_lo_space((*this).heap);
        let mut has_promoted_pages = false;
        let old_lo_space = Heap::lo_space((*this).heap);
        let mut it = LargeObjectSpace::begin(new_lo_space as *mut LargeObjectSpace);
        while it.ne(LargeObjectSpace::end(new_lo_space as *mut LargeObjectSpace)) {
            let current = PageIteratorImpl::<LargePage, *mut LargePage>::deref(&raw mut it);
            PageIteratorImpl::<LargePage, *mut LargePage>::post_inc(&raw mut it, 0);
            let object = LargePage::get_object(current);
            if !(*(*this).non_atomic_marking_state).base.is_marked(object) {
                // Object is dead and page can be released.
                LargeObjectSpace::remove_page(new_lo_space as *mut LargeObjectSpace, current);
                MemoryAllocator::free(
                    Heap::memory_allocator((*this).heap),
                    MemoryAllocatorFreeMode::Immediately,
                    current as *mut MutablePage,
                );
                continue;
            }
            MutablePage::clear_flag_non_executable(current as *mut MutablePage, MemoryChunkFlag::TO_PAGE);
            MutablePage::set_flag_non_executable(current as *mut MutablePage, MemoryChunkFlag::FROM_PAGE);
            MarkingProgressTracker::reset_if_enabled(MutablePage::marking_progress_tracker(
                current as *mut MutablePage,
            ));
            Self::evacuate_external_pointer_references_during_sweeping(this, current as *mut MutablePage);
            OldLargeObjectSpace::promote_new_large_object(old_lo_space, current);
            has_promoted_pages = true;
            Sweeper::add_promoted_page(Self::sweeper(this), current as *mut MutablePage);
        }
        LargeObjectSpace::set_objects_size(new_lo_space as *mut LargeObjectSpace, 0);
        has_promoted_pages
    }

    pub unsafe fn sweep(this: *mut Self) {
        Sweeper::initialize_minor_sweeping((*this).sweeper);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MINOR_MS_SWEEP,
            ThreadKind::Main,
        ));
        if FlagValues::STICKY_MARK_BITS.to_bool() {
            Self::start_sweep_new_space_with_sticky_bits(this);
        } else {
            Self::start_sweep_new_space(this);
        }
        Self::sweep_new_large_space(this);
        Sweeper::start_minor_sweeping((*this).sweeper);
        Sweeper::start_minor_sweeper_tasks(Self::sweeper(this));
        let empty_new_space: bool = if FlagValues::STICKY_MARK_BITS.to_bool() {
            StickySpace::young_objects_size(Heap::sticky_space((*this).heap)) == 0
        } else {
            let object = Heap::new_space((*this).heap) as *const BaseSpace;
            ((**(object as *const *const BaseSpaceVtable)).size)(object) == 0
        };
        ArrayBufferSweeper::request_sweep(
            Heap::array_buffer_sweeper((*this).heap),
            ArrayBufferSweeperSweepingType::Young,
            if empty_new_space { TreatAllYoungAsPromoted::Yes } else { TreatAllYoungAsPromoted::No },
        );
    }

    pub unsafe fn request_gc(this: *mut Self) {
        if Self::is_in_atomic_pause(this) {
            return;
        }
        if AtomicBaseBool::exchange(&raw mut (*this).gc_finalization_requested.base, true, MEMORY_ORDER_RELAXED) {
            return;
        }
        StackGuard::request_gc(Isolate::stack_guard(Heap::isolate((*this).heap)));
    }
}
